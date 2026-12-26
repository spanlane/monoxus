//! Host-neutral dialog nesting context and shared [`DialogRuntime`] orchestration.

use std::{
    collections::{HashMap, HashSet},
    rc::Rc,
    sync::atomic::{AtomicU64, Ordering},
};

use dioxus::prelude::*;
use ui_sdk::dialog::{
    DIALOG_FOCUSABLE_SELECTOR, Dialog, DialogCloseAttributes, DialogCloseFocusPolicy,
    DialogContentAttributes, DialogDescriptionAttributes, DialogLifecycle, DialogOpenFocusPolicy,
    DialogOutsideInteractionPolicy, DialogOverlayAttributes, DialogPortalAttributes,
    DialogRelationships, DialogRootAttributes, DialogScrollLockPolicy, DialogTitleAttributes,
    DialogTriggerAttributes, DialogViewportAttributes,
};
use ui_sdk::foundation::overlay::coordinator::OverlayLayerSpec;
use ui_sdk::kernel::{ChangeContext, ChangeEvent, ChangeReason, ChangeSource};

use crate::{
    foundation::{
        overlay::{
            AnyDialogHandle, DismissBehavior, DismissCallbacks, DismissEvent, FocusReturnMode,
            OverlayDismissConfig, OverlayDismissLayerHandle, OverlayFocusScopeConfig,
            OverlayFocusScopeHandle, PresenceHandle, PressGestureState,
            grace::{GuardSlot, use_guard_slot},
            use_overlay_dismiss_layer_with_host, use_overlay_focus_scope_with_host,
            use_overlay_handle_version, use_presence_with_keep_mounted_and_host,
        },
        shared::{
            CloseAutoFocusEvent, EscapeKeyDownEvent, InteractOutsideEvent, OpenAutoFocusEvent,
            PointerDownOutsideEvent, PreventableEvent,
        },
        state::{ControllableSignal, DataState, sync_signal},
    },
    host::{HostFocusTarget, HostGuard, HostHandle},
};

/// Mounted element handle captured by dialog parts.
pub type DialogMountedHandle = Rc<MountedData>;

static NEXT_DIALOG_NESTING_ID: AtomicU64 = AtomicU64::new(1);

/// Context tracking nested open dialog counts across `DialogRoot` and `AlertDialogRoot`
/// hierarchies (`S2-LD-08`).
#[derive(Clone, Copy)]
pub struct DialogNestingContext {
    pub dialog_id: u64,
    pub child_counts: Signal<HashMap<u64, usize>>,
}

/// Tracks whether the current dialog is nested inside an ancestor dialog and how many
/// descendant dialogs are currently open.
pub fn use_dialog_nesting(is_open: bool) -> (bool, usize) {
    // Capture parent BEFORE providing our own context so re-renders never read self.
    let parent_nesting = use_hook(try_consume_context::<DialogNestingContext>);
    let own_dialog_id = use_hook(|| NEXT_DIALOG_NESTING_ID.fetch_add(1, Ordering::Relaxed));
    let own_child_counts = use_signal(HashMap::<u64, usize>::new);
    use_context_provider(|| DialogNestingContext {
        dialog_id: own_dialog_id,
        child_counts: own_child_counts,
    });

    let is_nested = parent_nesting.is_some();
    let own_nested_open_count: usize = own_child_counts.read().values().copied().sum();
    let mut reported_open = use_hook(|| CopyValue::new(false));

    if let Some(mut parent) = parent_nesting {
        if is_open {
            let report_count = 1usize.saturating_add(own_nested_open_count);
            let needs_update = parent
                .child_counts
                .try_peek()
                .is_ok_and(|map| map.get(&own_dialog_id).copied() != Some(report_count));
            if needs_update && let Ok(mut map) = parent.child_counts.try_write() {
                map.insert(own_dialog_id, report_count);
            }
            if reported_open.try_read().is_ok_and(|flag| !*flag) {
                reported_open.set(true);
            }
        } else if reported_open.try_read().is_ok_and(|flag| *flag) {
            let has_entry = parent
                .child_counts
                .try_peek()
                .is_ok_and(|map| map.contains_key(&own_dialog_id));
            if has_entry && let Ok(mut map) = parent.child_counts.try_write() {
                map.remove(&own_dialog_id);
            }
            reported_open.set(false);
        }
    }

    use_drop(move || {
        let was_reported = reported_open
            .try_write()
            .map(|mut flag| {
                let prev = *flag;
                *flag = false;
                prev
            })
            .unwrap_or(false);
        if was_reported
            && let Some(mut parent) = parent_nesting
            && let Ok(mut map) = parent.child_counts.try_write()
        {
            map.remove(&own_dialog_id);
        }
    });

    (is_nested, own_nested_open_count)
}

/// Host-neutral detached [`AnyDialogHandle`] root attachment, trigger-ID synchronization,
/// open-state sync, and unmount cleanup shared across DOM and GPU `Dialog` / `AlertDialog` roots.
#[allow(clippy::too_many_arguments)]
pub fn use_dialog_handle_attachment(
    handle: Option<AnyDialogHandle>,
    root_id: String,
    is_open: bool,
    trigger_id: Option<String>,
    default_trigger_id: Option<String>,
    open_signal: Signal<bool>,
    open_ctl: ControllableSignal<bool>,
    runtime: &DialogRuntime,
) {
    let _handle_version = use_overlay_handle_version(handle.as_ref());
    let mut latest_rt: CopyValue<DialogRuntime> = use_hook(|| CopyValue::new(runtime.clone()));
    if latest_rt
        .try_read()
        .is_ok_and(|cur| cur.dialog() != runtime.dialog())
    {
        latest_rt.set(runtime.clone());
    }
    let mut attached: CopyValue<Option<(AnyDialogHandle, String)>> =
        use_hook(|| CopyValue::new(None));
    let mut applied_default_trigger: CopyValue<bool> = use_hook(|| CopyValue::new(false));

    let needs_rebind = {
        let current = attached.try_read().ok().and_then(|g| g.clone());
        match (&current, &handle) {
            (Some((prev_h, prev_id)), Some(next_h)) => prev_h != next_h || prev_id != &root_id,
            (Some(_), None) | (None, Some(_)) => true,
            (None, None) => false,
        }
    };

    if needs_rebind {
        if let Some((prev_h, prev_id)) = attached.try_write().ok().and_then(|mut g| g.take()) {
            prev_h.set_root_popup_id(&prev_id, None);
            prev_h.detach_root(&prev_id);
        }
        if let Some(ref next_h) = handle {
            let open_sig_cb = open_signal;
            let open_sig_for_setter = open_signal;
            let open_ctl_cb = open_ctl;
            let rt_slot_cb = latest_rt;
            let handle_for_setter = next_h.clone();
            next_h.attach_root(
                root_id.clone(),
                Rc::new(move || open_sig_cb.try_peek().map(|v| *v).unwrap_or(false)),
                Rc::new(move |next: bool| {
                    let already_open = open_sig_for_setter.try_peek().map(|v| *v).unwrap_or(false);
                    if let Ok(rt) = rt_slot_cb.try_read() {
                        rt.clear_pointer_dismiss();
                        if next && handle_for_setter.take_pending_trigger_open() {
                            rt.mark_trigger_open();
                        }
                    }
                    let reason = if next {
                        ChangeReason::Open
                    } else {
                        ChangeReason::Close
                    };
                    let ctx = ChangeContext::new(reason, ChangeSource::Programmatic);
                    if next && already_open {
                        open_ctl_cb.set_by_with_context(next, ctx, |_, _| false);
                    } else {
                        open_ctl_cb.set_with_context(next, ctx);
                    }
                }),
            );
            next_h.set_root_popup_id(&root_id, Some(runtime.content_element_id()));
            runtime.set_attached_handle(Some((next_h.clone(), root_id.clone())));
            attached.set(Some((next_h.clone(), root_id.clone())));
        } else {
            runtime.set_attached_handle(None);
        }
    }

    if let Some(ref tid) = trigger_id
        && !tid.is_empty()
    {
        if let Some(ref h) = handle
            && h.active_trigger_id().as_deref() != Some(tid.as_str())
        {
            h.activate_trigger(tid, false);
        }
        runtime.register_trigger_id(tid);
        runtime.set_restore_focus_target(Some(tid.clone()));
    } else if !applied_default_trigger.try_read().map(|g| *g).unwrap_or(false) {
        if let Ok(mut w) = applied_default_trigger.try_write() {
            *w = true;
        }
        if let Some(ref tid) = default_trigger_id
            && !tid.is_empty()
        {
            if let Some(ref h) = handle
                && h.active_trigger_id().is_none()
                && !h.opened_without_trigger()
            {
                h.activate_trigger(tid, false);
            }
            runtime.register_trigger_id(tid);
            runtime.set_restore_focus_target(Some(tid.clone()));
        }
    }

    if let Some(ref h) = handle {
        if h.take_pending_trigger_open() {
            runtime.mark_trigger_open();
        }
        h.sync_open_state_for_root(&root_id, is_open);
        if let Some(active_tid) = h.active_trigger_id() {
            runtime.register_trigger_id(&active_tid);
            runtime.set_restore_focus_target(Some(active_tid));
        } else if h.opened_without_trigger() {
            runtime.set_restore_focus_target(None);
        }
    }

    let rt_for_drop = latest_rt;
    use_drop(move || {
        if let Some((prev_h, prev_id)) = attached.try_write().ok().and_then(|mut g| g.take()) {
            prev_h.set_root_popup_id(&prev_id, None);
            prev_h.detach_root(&prev_id);
        }
        if let Ok(rt) = rt_for_drop.try_read() {
            rt.set_attached_handle(None);
        }
    });
}

/// Narrow substrate adapter for host-specific dialog operations.
pub trait DialogHostAdapter {
    /// Returns `true` when the host document body currently has pointer events locked.
    fn is_body_pointer_events_locked(&self) -> bool {
        false
    }

    /// Returns `true` when the element with `id` is currently focused.
    fn is_element_focused_by_id(&self, _id: &str) -> bool {
        false
    }

    /// Synchronizes the DOM overlay coordinator layer spec (no-op on Canvas).
    fn sync_overlay_layer_spec(&self, _spec: OverlayLayerSpec) {}

    /// Whether `use_dialog_runtime_with_host` should register a root-level
    /// [`OverlayDismissLayerHandle`] (`true` on DOM; `false` on Canvas where
    /// `DialogPopup` registers its own dismiss layer).
    fn register_root_dismiss_layer(&self) -> bool {
        true
    }

    /// Whether `OverlayFocusScopeHandle` performs open autofocus (`true` on DOM;
    /// `false` on Canvas where `DialogPopup` calls `apply_open_focus_for_content`).
    fn auto_focus_on_open_in_scope(&self) -> bool {
        true
    }

    /// Whether close focus restoration runs via `apply_close_focus` (`true` on DOM)
    /// or `restore_close_focus_with_fallback(None)` (`false` on Canvas).
    fn restore_close_focus_via_simple_apply(&self) -> bool {
        true
    }

    /// Subscribes to global pointer-down events for topmost press latching (Canvas).
    fn subscribe_pointer_down(&self, _on_down: Rc<dyn Fn()>) -> Option<HostGuard> {
        None
    }

    /// Returns `true` when a live canvas host bridge is attached.
    fn has_live_host_bridge(&self) -> bool {
        false
    }

    /// Returns `true` when the latest user input modality was keyboard.
    fn had_keyboard_event(&self) -> bool {
        true
    }
}

/// Default no-op [`DialogHostAdapter`] for headless tests and SSR.
#[derive(Clone, Copy, Debug, Default)]
pub struct NoopDialogHost;

impl DialogHostAdapter for NoopDialogHost {}

/// Shared static [`NoopDialogHost`] instance.
pub static NOOP_DIALOG_HOST: NoopDialogHost = NoopDialogHost;

/// Shared reactive and non-reactive state bag for [`DialogRuntime`].
#[derive(Clone, Copy)]
pub struct DialogRuntimeState {
    pub trigger_handle: Signal<Option<DialogMountedHandle>>,
    pub content_handle: Signal<Option<DialogMountedHandle>>,
    pub focus_targets: Signal<HashMap<String, DialogMountedHandle>>,
    pub disabled_focus_targets: Signal<HashSet<String>>,
    pub overlay_presence: PresenceHandle,
    pub content_presence: PresenceHandle,
    pub dismiss_layer: OverlayDismissLayerHandle,
    pub focus_scope: OverlayFocusScopeHandle,
    pub open_focus_override: Signal<Option<DialogOpenFocusPolicy>>,
    pub close_focus_override: Signal<Option<DialogCloseFocusPolicy>>,
    pub scroll_lock_override: Signal<Option<DialogScrollLockPolicy>>,
    pub outside_interaction_override: Signal<Option<DialogOutsideInteractionPolicy>>,
    pub prevent_body_pointer_events_override: Signal<Option<bool>>,
    pub escape_key_down_behavior: Signal<Option<DismissBehavior>>,
    pub interact_outside_behavior: Signal<Option<DismissBehavior>>,
    pub content_keep_mounted: Signal<bool>,
    pub overlay_keep_mounted: Signal<bool>,
    pub portal_keep_mounted: Signal<bool>,
    pub last_dismiss_was_pointer: CopyValue<bool>,
    pub last_dismiss_was_outside: CopyValue<bool>,
    pub overlay_id: Signal<Option<String>>,
    pub viewport_id: Signal<Option<String>>,
    pub content_id: Signal<Option<String>>,
    pub trigger_id: Signal<Option<String>>,
    pub branches: Signal<Vec<String>>,
    pub child_branch_count: CopyValue<usize>,
    pub attached_handle: CopyValue<Option<(AnyDialogHandle, String)>>,
    pub open_focus_target: Signal<Option<String>>,
    pub is_alert_override: Signal<bool>,
    pub is_nested: Signal<bool>,
    pub nested_open_count: Signal<usize>,
    pub pending_open_focus: CopyValue<bool>,
    pub opened_via_keyboard: CopyValue<Option<bool>>,
    pub press_gesture: CopyValue<PressGestureState>,
    pub pointer_down_was_topmost: CopyValue<bool>,
    pub on_dismiss_request: CopyValue<Option<EventHandler<bool>>>,
    #[allow(clippy::type_complexity)]
    pub on_dismiss_details_request:
        CopyValue<Option<EventHandler<(DismissEvent, ChangeEvent<bool>)>>>,
    pub on_open_change: CopyValue<Option<EventHandler<bool>>>,
    pub has_on_open_change_slot: CopyValue<bool>,
    pub on_open_change_complete: CopyValue<Option<EventHandler<bool>>>,
    pub on_open_auto_focus: CopyValue<Option<EventHandler<OpenAutoFocusEvent>>>,
    pub on_close_auto_focus: CopyValue<Option<EventHandler<CloseAutoFocusEvent>>>,
    pub on_escape_key_down: CopyValue<Option<EventHandler<EscapeKeyDownEvent>>>,
    pub on_pointer_down_outside: CopyValue<Option<EventHandler<PointerDownOutsideEvent>>>,
    pub on_interact_outside: CopyValue<Option<EventHandler<InteractOutsideEvent>>>,
}

/// Host-neutral dialog runtime managing presence, dismiss layering, focus scope,
/// policy overrides, and attribute projection.
#[derive(Clone)]
pub struct DialogRuntime {
    dialog: Dialog,
    pub state: DialogRuntimeState,
    adapter: &'static dyn DialogHostAdapter,
}

/// Initializes a host-neutral [`DialogRuntime`] over `host` and `adapter`.
pub fn use_dialog_runtime_with_host(
    dialog: Dialog,
    host: HostHandle,
    adapter: &'static dyn DialogHostAdapter,
) -> DialogRuntime {
    let trigger_handle = use_signal(|| None::<DialogMountedHandle>);
    let content_handle = use_signal(|| None::<DialogMountedHandle>);
    let focus_targets = use_signal(HashMap::<String, DialogMountedHandle>::new);
    let disabled_focus_targets = use_signal(HashSet::<String>::new);
    let open_focus_override = use_signal(|| None::<DialogOpenFocusPolicy>);
    let close_focus_override = use_signal(|| None::<DialogCloseFocusPolicy>);
    let scroll_lock_override = use_signal(|| None::<DialogScrollLockPolicy>);
    let outside_interaction_override = use_signal(|| None::<DialogOutsideInteractionPolicy>);
    let prevent_body_pointer_events_override = use_signal(|| None::<bool>);
    let escape_key_down_behavior = use_signal(|| None::<DismissBehavior>);
    let interact_outside_behavior = use_signal(|| None::<DismissBehavior>);
    let content_keep_mounted = use_signal(|| false);
    let overlay_keep_mounted = use_signal(|| false);
    let portal_keep_mounted = use_signal(|| false);
    let last_dismiss_was_pointer = use_hook(|| CopyValue::new(false));
    let last_dismiss_was_outside = use_hook(|| CopyValue::new(false));
    let overlay_id_sig = use_signal(|| None::<String>);
    let viewport_id_sig = use_signal(|| None::<String>);
    let content_id_sig = use_signal(|| None::<String>);
    let trigger_id_sig = use_signal(|| None::<String>);
    let branches = use_signal(Vec::<String>::new);
    let child_branch_count = use_hook(|| CopyValue::new(0usize));
    let attached_handle = use_hook(|| CopyValue::new(Option::<(AnyDialogHandle, String)>::None));
    let open_focus_target_sig = use_signal(|| None::<String>);
    let is_alert_override = use_signal(|| false);
    let mut is_nested = use_signal(|| dialog.nested_state().is_nested());
    sync_signal(&mut is_nested, dialog.nested_state().is_nested());
    let mut nested_open_count = use_signal(|| dialog.nested_state().nested_open_dialog_count());
    sync_signal(
        &mut nested_open_count,
        dialog.nested_state().nested_open_dialog_count(),
    );

    let last_open = use_hook(|| CopyValue::new(dialog.is_open()));
    let pending_open_focus = use_hook(|| CopyValue::new(dialog.is_open()));
    let opened_via_keyboard = use_hook(|| CopyValue::new(Option::<bool>::None));
    let press_gesture = use_hook(|| CopyValue::new(PressGestureState::default()));
    let pointer_down_was_topmost = use_hook(|| CopyValue::new(false));
    let pointer_down_guard: GuardSlot = use_guard_slot();

    let on_dismiss_request = use_hook(|| CopyValue::new(Option::<EventHandler<bool>>::None));
    let on_dismiss_details_request = use_hook(|| {
        CopyValue::new(Option::<EventHandler<(DismissEvent, ChangeEvent<bool>)>>::None)
    });
    let on_open_change_slot = use_hook(|| CopyValue::new(Option::<EventHandler<bool>>::None));
    let has_on_open_change_slot = use_hook(|| CopyValue::new(false));
    let on_open_change_complete = use_hook(|| CopyValue::new(Option::<EventHandler<bool>>::None));
    let on_open_auto_focus =
        use_hook(|| CopyValue::new(Option::<EventHandler<OpenAutoFocusEvent>>::None));
    let on_close_auto_focus =
        use_hook(|| CopyValue::new(Option::<EventHandler<CloseAutoFocusEvent>>::None));
    let on_escape_key_down =
        use_hook(|| CopyValue::new(Option::<EventHandler<EscapeKeyDownEvent>>::None));
    let on_pointer_down_outside =
        use_hook(|| CopyValue::new(Option::<EventHandler<PointerDownOutsideEvent>>::None));
    let on_interact_outside =
        use_hook(|| CopyValue::new(Option::<EventHandler<InteractOutsideEvent>>::None));

    let is_open = dialog.is_open();
    let retain_mount = dialog.lifecycle().presence().retain_mount();
    let effective_overlay_id = overlay_id_sig
        .read()
        .clone()
        .unwrap_or_else(|| dialog.relationships().overlay_id().to_string());
    let effective_content_id = content_id_sig
        .read()
        .clone()
        .unwrap_or_else(|| dialog.relationships().content_id().to_string());
    let effective_trigger_id = trigger_id_sig
        .read()
        .clone()
        .unwrap_or_else(|| dialog.relationships().trigger_id().to_string());

    let on_presence_complete = use_hook(move || {
        EventHandler::new(move |open: bool| {
            if let Some(cb) = on_open_change_complete.try_read().ok().and_then(|s| *s) {
                cb.call(open);
            }
        })
    });

    let portal_keep = *portal_keep_mounted.read();
    let overlay_presence = use_presence_with_keep_mounted_and_host(
        host,
        is_open,
        &effective_overlay_id,
        retain_mount,
        *overlay_keep_mounted.read() || portal_keep,
        None,
    );
    let content_presence = use_presence_with_keep_mounted_and_host(
        host,
        is_open,
        &effective_content_id,
        retain_mount,
        *content_keep_mounted.read() || portal_keep,
        Some(on_presence_complete),
    );

    let outside_policy = outside_interaction_override
        .read()
        .unwrap_or_else(|| *dialog.lifecycle().outside_interaction_policy());
    let is_alert = *is_alert_override.read();
    let disable_pointer_dismissal = dialog.lifecycle().disable_pointer_dismissal();
    let escape_behavior = escape_key_down_behavior
        .read()
        .unwrap_or(DismissBehavior::Close);
    let explicit_outside_behavior = *interact_outside_behavior.read();
    let outside_behavior = explicit_outside_behavior.unwrap_or_else(|| {
        if is_alert || disable_pointer_dismissal {
            DismissBehavior::Ignore
        } else if outside_policy.pointer_down_outside().dismisses() {
            DismissBehavior::Close
        } else {
            DismissBehavior::Ignore
        }
    });
    let focus_outside_behavior = if !is_alert
        && !disable_pointer_dismissal
        && outside_behavior.dismisses()
        && outside_policy.focus_outside().dismisses()
    {
        outside_behavior
    } else {
        DismissBehavior::Ignore
    };

    let focus_guards = dialog.lifecycle().focus_guards();
    let mut dismiss_boundaries = vec![
        effective_content_id.clone(),
        effective_trigger_id.clone(),
        focus_guards.before().to_string(),
        focus_guards.after().to_string(),
    ];
    for b in dialog.lifecycle().dismiss_layer().branches() {
        if !dismiss_boundaries.contains(b) {
            dismiss_boundaries.push(b.clone());
        }
    }
    for b in branches.read().iter() {
        if !dismiss_boundaries.contains(b) {
            dismiss_boundaries.push(b.clone());
        }
    }

    let dismiss_config = OverlayDismissConfig::new(effective_content_id.clone())
        .with_overlay_id(Some(effective_overlay_id))
        .with_trigger_id(Some(effective_trigger_id.clone()))
        .with_boundaries(dismiss_boundaries)
        .with_modal(dialog.lifecycle().mode().is_modal())
        .with_disable_outside_pointer_events(false)
        .with_escape_behavior(escape_behavior)
        .with_pointer_down_outside_behavior(outside_behavior)
        .with_focus_outside_behavior(focus_outside_behavior);

    let on_escape_bridge = use_hook(move || {
        EventHandler::new(move |evt: EscapeKeyDownEvent| {
            if let Some(handler) = on_escape_key_down.try_read().ok().and_then(|g| *g) {
                handler.call(evt);
            }
        })
    });
    let on_pointer_down_outside_bridge = use_hook(move || {
        EventHandler::new(move |evt: PointerDownOutsideEvent| {
            if let Some(handler) = on_pointer_down_outside.try_read().ok().and_then(|g| *g) {
                handler.call(evt);
            }
        })
    });
    let on_interact_outside_bridge = use_hook(move || {
        EventHandler::new(move |evt: InteractOutsideEvent| {
            if let Some(handler) = on_interact_outside.try_read().ok().and_then(|g| *g) {
                handler.call(evt);
            }
        })
    });
    let on_dismiss = use_hook(move || {
        EventHandler::new(move |evt: DismissEvent| {
            let was_pointer = matches!(evt, DismissEvent::PointerDownOutside);
            if let Some(handler) = on_dismiss_request.try_read().ok().and_then(|g| *g) {
                handler.call(was_pointer);
            }
        })
    });
    let on_dismiss_details = use_hook(move || {
        EventHandler::new(
            move |(evt, change_evt): (DismissEvent, ChangeEvent<bool>)| {
                if let Some(handler) = on_dismiss_details_request.try_read().ok().and_then(|g| *g)
                {
                    handler.call((evt, change_evt));
                } else if let Some(handler) = on_dismiss_request.try_read().ok().and_then(|g| *g) {
                    let was_pointer = matches!(evt, DismissEvent::PointerDownOutside);
                    handler.call(was_pointer);
                }
            },
        )
    });
    let dismiss_layer = use_overlay_dismiss_layer_with_host(
        host,
        is_open && adapter.register_root_dismiss_layer(),
        dismiss_config,
        DismissCallbacks {
            on_escape_key_down: Some(on_escape_bridge),
            on_pointer_down_outside: Some(on_pointer_down_outside_bridge),
            on_focus_outside: None,
            on_interact_outside: Some(on_interact_outside_bridge),
            on_dismiss: Some(on_dismiss),
        },
        Some(on_dismiss_details),
    );

    if is_open && !effective_content_id.is_empty() {
        let mut layer_spec = OverlayLayerSpec::new(effective_content_id.clone())
            .with_modal(dialog.lifecycle().mode().is_modal())
            .with_escape_behavior(escape_behavior)
            .with_outside_press_behavior(outside_behavior);
        if (is_alert || disable_pointer_dismissal) && explicit_outside_behavior.is_none() {
            layer_spec = layer_spec.with_disable_pointer_dismissal(true);
        }
        adapter.sync_overlay_layer_spec(layer_spec);
    }

    let effective_open_policy = if let Some(target) = open_focus_target_sig.read().clone() {
        DialogOpenFocusPolicy::Target(target)
    } else if let Some(policy) = open_focus_override.read().clone() {
        policy
    } else {
        dialog.lifecycle().open_focus_policy().clone()
    };
    let (auto_focus_on_open, open_focus_target_id) =
        if !adapter.auto_focus_on_open_in_scope() || !dialog.lifecycle().focus_scope().autofocus_enabled() {
            (false, None)
        } else {
            match effective_open_policy {
                DialogOpenFocusPolicy::FirstFocusable => (true, None),
                DialogOpenFocusPolicy::Popup => (true, Some(effective_content_id.clone())),
                DialogOpenFocusPolicy::Target(target) => (true, Some(target)),
                DialogOpenFocusPolicy::Suppress => (false, None),
            }
        };
    let effective_close_policy = close_focus_override
        .read()
        .clone()
        .unwrap_or_else(|| dialog.lifecycle().close_focus_policy().clone());
    let mounted_trigger_id = if adapter.auto_focus_on_open_in_scope() {
        Some(effective_trigger_id)
    } else {
        trigger_id_sig.read().clone().filter(|id| !id.is_empty())
    };
    let (restore_focus_on_close, restore_target_id, explicit_restore_target) =
        match effective_close_policy {
            DialogCloseFocusPolicy::Trigger => (true, mounted_trigger_id, false),
            DialogCloseFocusPolicy::Target(target) => (true, Some(target), true),
            DialogCloseFocusPolicy::None => (false, None, false),
        };
    let on_open_focus_bridge = use_hook(move || {
        EventHandler::new(move |evt: OpenAutoFocusEvent| {
            if let Some(handler) = on_open_auto_focus.try_read().ok().and_then(|s| *s) {
                handler.call(evt);
            }
        })
    });
    let on_close_focus_bridge = use_hook(move || {
        EventHandler::new(move |evt: CloseAutoFocusEvent| {
            if let Some(handler) = on_close_auto_focus.try_read().ok().and_then(|s| *s) {
                handler.call(evt);
            }
        })
    });
    let mut focus_cfg = OverlayFocusScopeConfig::new(effective_content_id);
    focus_cfg.restore_target_id = restore_target_id;
    focus_cfg.explicit_restore_target = explicit_restore_target;
    focus_cfg.open_focus_target_id = open_focus_target_id;
    focus_cfg.focusable_selector = if adapter.auto_focus_on_open_in_scope() {
        Some(DIALOG_FOCUSABLE_SELECTOR.to_string())
    } else {
        None
    };
    focus_cfg.trap_focus = dialog.lifecycle().focus_scope().traps_focus();
    focus_cfg.loop_focus = dialog.lifecycle().focus_scope().loops_focus();
    focus_cfg.auto_focus_on_open = auto_focus_on_open;
    focus_cfg.restore_focus_on_close = restore_focus_on_close;
    let focus_scope = use_overlay_focus_scope_with_host(
        host,
        is_open,
        focus_cfg,
        if adapter.auto_focus_on_open_in_scope() {
            Some(on_open_focus_bridge)
        } else {
            None
        },
        Some(on_close_focus_bridge),
    );

    if adapter.auto_focus_on_open_in_scope() {
        let custom_open_target = open_focus_target_sig.read().clone();
        let mut last_custom_open_target = use_hook(|| CopyValue::new(Option::<String>::None));
        use_effect(use_reactive(
            (&is_open, &custom_open_target),
            move |(open_now, target_opt)| {
                let prev = last_custom_open_target
                    .try_read()
                    .ok()
                    .and_then(|g| g.clone());
                if !open_now {
                    if prev.is_some()
                        && let Ok(mut w) = last_custom_open_target.try_write()
                    {
                        *w = None;
                    }
                    return;
                }
                if let Some(target) = target_opt
                    && prev.as_deref() != Some(target.as_str())
                {
                    if let Ok(mut w) = last_custom_open_target.try_write() {
                        *w = Some(target.clone());
                    }
                    if !adapter.is_element_focused_by_id(&target) {
                        focus_scope.apply_open_focus();
                    }
                }
            },
        ));
    }

    let state = DialogRuntimeState {
        trigger_handle,
        content_handle,
        focus_targets,
        disabled_focus_targets,
        overlay_presence,
        content_presence,
        dismiss_layer,
        focus_scope,
        open_focus_override,
        close_focus_override,
        scroll_lock_override,
        outside_interaction_override,
        prevent_body_pointer_events_override,
        escape_key_down_behavior,
        interact_outside_behavior,
        content_keep_mounted,
        overlay_keep_mounted,
        portal_keep_mounted,
        last_dismiss_was_pointer,
        last_dismiss_was_outside,
        overlay_id: overlay_id_sig,
        viewport_id: viewport_id_sig,
        content_id: content_id_sig,
        trigger_id: trigger_id_sig,
        branches,
        child_branch_count,
        attached_handle,
        open_focus_target: open_focus_target_sig,
        is_alert_override,
        is_nested,
        nested_open_count,
        pending_open_focus,
        opened_via_keyboard,
        press_gesture,
        pointer_down_was_topmost,
        on_dismiss_request,
        on_dismiss_details_request,
        on_open_change: on_open_change_slot,
        has_on_open_change_slot,
        on_open_change_complete,
        on_open_auto_focus,
        on_close_auto_focus,
        on_escape_key_down,
        on_pointer_down_outside,
        on_interact_outside,
    };

    let runtime = DialogRuntime {
        dialog,
        state,
        adapter,
    };

    // Mark pending open focus synchronously during render on `false -> true` transitions
    // (CopyValue writes are non-reactive) so child `DialogContent` effects always observe
    // `pending_open_focus == true` regardless of parent/child effect flush order.
    if is_open && !last_open.try_read().map(|v| *v).unwrap_or(false) {
        let mut pf = pending_open_focus;
        let _ = pf.try_write().map(|mut w| *w = true);
        let mut pd = last_dismiss_was_pointer;
        let _ = pd.try_write().map(|mut w| *w = false);
        let mut od = last_dismiss_was_outside;
        let _ = od.try_write().map(|mut w| *w = false);
    }

    let mut last_open_eff = last_open;
    let mut pending_open_eff = pending_open_focus;
    let mut opened_via_kb_eff = opened_via_keyboard;
    let mut ptr_dismiss_eff = last_dismiss_was_pointer;
    let mut outside_dismiss_eff = last_dismiss_was_outside;
    let mut press_gesture_eff = press_gesture;
    let mut topmost_eff = pointer_down_was_topmost;
    let close_rt = runtime.clone();
    use_effect(use_reactive((&is_open,), move |(open_now,)| {
        let was_open = last_open_eff.try_read().map(|v| *v).unwrap_or(false);
        if open_now && !was_open {
            let _ = pending_open_eff.try_write().map(|mut w| *w = true);
            let _ = ptr_dismiss_eff.try_write().map(|mut w| *w = false);
            let _ = outside_dismiss_eff.try_write().map(|mut w| *w = false);
            let _ = press_gesture_eff
                .try_write()
                .map(|mut w| *w = PressGestureState::default());
            let _ = topmost_eff.try_write().map(|mut w| *w = false);
        } else if !open_now && was_open {
            let _ = pending_open_eff.try_write().map(|mut w| *w = false);
            let _ = opened_via_kb_eff.try_write().map(|mut w| *w = None);
            pointer_down_guard.clear();
            let _ = press_gesture_eff
                .try_write()
                .map(|mut w| *w = PressGestureState::default());
            let _ = topmost_eff.try_write().map(|mut w| *w = false);
            if adapter.restore_close_focus_via_simple_apply() {
                let was_pointer = ptr_dismiss_eff.try_read().map(|g| *g).unwrap_or(false);
                focus_scope.apply_close_focus(was_pointer);
            } else {
                close_rt.restore_close_focus_with_fallback(None);
            }
        }
        if was_open != open_now {
            let _ = last_open_eff.try_write().map(|mut w| *w = open_now);
        }

        if open_now {
            if !pointer_down_guard.is_armed() {
                let pg_slot = press_gesture;
                let tm_slot = pointer_down_was_topmost;
                let nested_sig = nested_open_count;
                let child_cnt_slot = child_branch_count;
                if let Some(guard) = adapter.subscribe_pointer_down(Rc::new(move || {
                    let topmost = nested_sig.try_peek().is_ok_and(|c| *c == 0)
                        && child_cnt_slot.try_read().is_ok_and(|c| *c == 0);
                    let mut pg_slot = pg_slot;
                    if let Ok(mut pg) = pg_slot.try_write() {
                        pg.saw_press_while_open = true;
                        pg.press_started_inside = false;
                        pg.suppress_next_outside_click = false;
                        pg.handled_pointer_down_outside = false;
                    }
                    let mut tm_slot = tm_slot;
                    if let Ok(mut tm) = tm_slot.try_write() {
                        *tm = topmost;
                    }
                })) {
                    pointer_down_guard.replace(guard);
                }
            }
        } else {
            pointer_down_guard.clear();
        }
    }));

    runtime
}

impl DialogRuntime {
    pub fn dialog(&self) -> &Dialog {
        &self.dialog
    }

    pub fn with_dialog_definition(mut self, dialog: Dialog) -> Self {
        self.dialog = dialog;
        self
    }

    pub const fn is_open(&self) -> bool {
        self.dialog.is_open()
    }

    pub fn data_state(&self) -> DataState {
        self.dialog.data_state()
    }

    pub const fn relationships(&self) -> &DialogRelationships {
        self.dialog.relationships()
    }

    pub const fn lifecycle(&self) -> &DialogLifecycle {
        self.dialog.lifecycle()
    }

    pub fn root(&self) -> DialogRootAttributes {
        self.dialog.root()
    }

    pub fn trigger(&self) -> DialogTriggerAttributes {
        let mut attrs = self.dialog.trigger();
        let content_id = self.content_element_id();
        attrs.set_target_content_id(content_id.clone());
        attrs.set_aria_controls(
            (self.is_open() || self.should_render_content()).then_some(content_id),
        );
        attrs
    }

    pub fn portal(&self) -> DialogPortalAttributes {
        self.dialog.portal()
    }

    pub fn overlay(&self) -> DialogOverlayAttributes {
        self.dialog.overlay()
    }

    pub fn viewport(&self) -> DialogViewportAttributes {
        self.dialog.viewport()
    }

    pub fn content(&self) -> DialogContentAttributes {
        self.dialog.content()
    }

    pub fn title(&self) -> DialogTitleAttributes {
        self.dialog.title()
    }

    pub fn description(&self) -> DialogDescriptionAttributes {
        self.dialog.description()
    }

    pub fn close(&self) -> DialogCloseAttributes {
        self.dialog.close()
    }

    pub fn should_render_portal(&self) -> bool {
        self.should_render_overlay() || self.should_render_content()
    }

    pub fn should_render_overlay(&self) -> bool {
        self.state.overlay_presence.should_render()
    }

    pub fn should_render_content(&self) -> bool {
        self.state.content_presence.should_render()
    }

    pub fn content_data_starting_style(&self) -> Option<&'static str> {
        self.state.content_presence.data_starting_style()
    }

    pub fn content_data_ending_style(&self) -> Option<&'static str> {
        self.state.content_presence.data_ending_style()
    }

    pub fn is_content_hidden(&self) -> bool {
        self.state.content_presence.is_hidden()
    }

    pub fn overlay_data_starting_style(&self) -> Option<&'static str> {
        self.state.overlay_presence.data_starting_style()
    }

    pub fn overlay_data_ending_style(&self) -> Option<&'static str> {
        self.state.overlay_presence.data_ending_style()
    }

    pub fn is_overlay_hidden(&self) -> bool {
        self.state.overlay_presence.is_hidden()
    }

    pub fn set_content_keep_mounted(&self, keep_mounted: bool) {
        let mut sig = self.state.content_keep_mounted;
        sync_signal(&mut sig, keep_mounted);
        let portal_keep = *self.state.portal_keep_mounted.peek();
        self.state
            .content_presence
            .sync_keep_mounted(keep_mounted || portal_keep);
    }

    pub fn set_overlay_keep_mounted(&self, keep_mounted: bool) {
        let mut sig = self.state.overlay_keep_mounted;
        sync_signal(&mut sig, keep_mounted);
        let portal_keep = *self.state.portal_keep_mounted.peek();
        self.state
            .overlay_presence
            .sync_keep_mounted(keep_mounted || portal_keep);
    }

    pub fn set_portal_keep_mounted(&self, keep_mounted: bool) {
        let mut sig = self.state.portal_keep_mounted;
        sync_signal(&mut sig, keep_mounted);
        let overlay_keep = *self.state.overlay_keep_mounted.peek();
        let content_keep = *self.state.content_keep_mounted.peek();
        self.state
            .overlay_presence
            .sync_keep_mounted(keep_mounted || overlay_keep);
        self.state
            .content_presence
            .sync_keep_mounted(keep_mounted || content_keep);
    }

    pub fn set_attached_handle(&self, attached: Option<(AnyDialogHandle, String)>) {
        let mut slot = self.state.attached_handle;
        let _ = slot.try_write().map(|mut w| *w = attached);
    }

    pub fn set_on_open_change_complete(&self, handler: Option<EventHandler<bool>>) {
        let mut slot = self.state.on_open_change_complete;
        let _ = slot.try_write().map(|mut w| *w = handler);
    }

    #[allow(clippy::too_many_arguments)]
    pub fn set_content_policy_overrides(
        &self,
        open_focus: Option<DialogOpenFocusPolicy>,
        close_focus: Option<DialogCloseFocusPolicy>,
        scroll_lock: Option<DialogScrollLockPolicy>,
        outside_interaction: Option<DialogOutsideInteractionPolicy>,
        prevent_body_pointer_events: Option<bool>,
        escape_key_down_behavior: Option<DismissBehavior>,
        interact_outside_behavior: Option<DismissBehavior>,
    ) {
        let mut of = self.state.open_focus_override;
        sync_signal(&mut of, open_focus);
        let mut cf = self.state.close_focus_override;
        sync_signal(&mut cf, close_focus);
        let mut sl = self.state.scroll_lock_override;
        sync_signal(&mut sl, scroll_lock);
        let mut oi = self.state.outside_interaction_override;
        sync_signal(&mut oi, outside_interaction);
        let mut pbpe = self.state.prevent_body_pointer_events_override;
        sync_signal(&mut pbpe, prevent_body_pointer_events);
        let mut eb = self.state.escape_key_down_behavior;
        sync_signal(&mut eb, escape_key_down_behavior);
        let mut ob = self.state.interact_outside_behavior;
        sync_signal(&mut ob, interact_outside_behavior);
    }

    pub fn set_content_event_handlers(
        &self,
        on_open_auto_focus: Option<EventHandler<OpenAutoFocusEvent>>,
        on_close_auto_focus: Option<EventHandler<CloseAutoFocusEvent>>,
        on_escape_key_down: Option<EventHandler<EscapeKeyDownEvent>>,
        on_pointer_down_outside: Option<EventHandler<PointerDownOutsideEvent>>,
        on_interact_outside: Option<EventHandler<InteractOutsideEvent>>,
    ) {
        let mut oa = self.state.on_open_auto_focus;
        let _ = oa.try_write().map(|mut w| *w = on_open_auto_focus);
        let mut ca = self.state.on_close_auto_focus;
        let _ = ca.try_write().map(|mut w| *w = on_close_auto_focus);
        let mut ek = self.state.on_escape_key_down;
        let _ = ek.try_write().map(|mut w| *w = on_escape_key_down);
        let mut pd = self.state.on_pointer_down_outside;
        let _ = pd.try_write().map(|mut w| *w = on_pointer_down_outside);
        let mut io = self.state.on_interact_outside;
        let _ = io.try_write().map(|mut w| *w = on_interact_outside);
    }

    pub fn set_is_alert_override(&self, is_alert: bool) {
        let mut sig = self.state.is_alert_override;
        sync_signal(&mut sig, is_alert);
    }

    pub fn effective_escape_behavior(&self) -> DismissBehavior {
        self.state
            .escape_key_down_behavior
            .try_peek()
            .ok()
            .and_then(|b| *b)
            .unwrap_or(DismissBehavior::Close)
    }

    pub fn effective_outside_policy(&self) -> DialogOutsideInteractionPolicy {
        self.state
            .outside_interaction_override
            .try_peek()
            .ok()
            .and_then(|p| *p)
            .unwrap_or_else(|| *self.dialog.lifecycle().outside_interaction_policy())
    }

    pub fn effective_pointer_down_outside_behavior(&self, is_alert_dialog: bool) -> DismissBehavior {
        if let Some(behavior) = self
            .state
            .interact_outside_behavior
            .try_peek()
            .ok()
            .and_then(|b| *b)
        {
            return behavior;
        }
        if is_alert_dialog || self.dialog.lifecycle().disable_pointer_dismissal() {
            return DismissBehavior::Ignore;
        }
        if self
            .effective_outside_policy()
            .pointer_down_outside()
            .dismisses()
        {
            DismissBehavior::Close
        } else {
            DismissBehavior::Ignore
        }
    }

    pub fn effective_focus_outside_behavior(&self, is_alert_dialog: bool) -> DismissBehavior {
        if is_alert_dialog || self.dialog.lifecycle().disable_pointer_dismissal() {
            return DismissBehavior::Ignore;
        }
        if !self.effective_outside_policy().focus_outside().dismisses() {
            return DismissBehavior::Ignore;
        }
        self.state
            .interact_outside_behavior
            .try_peek()
            .ok()
            .and_then(|b| *b)
            .unwrap_or(DismissBehavior::Close)
    }

    pub fn should_dismiss_on_outside_pointer(&self, is_alert_dialog: bool) -> bool {
        self.effective_pointer_down_outside_behavior(is_alert_dialog)
            .dismisses()
    }

    pub fn trigger_handle(&self) -> Option<DialogMountedHandle> {
        self.state.trigger_handle.cloned()
    }

    pub fn content_handle(&self) -> Option<DialogMountedHandle> {
        self.state.content_handle.cloned()
    }

    pub fn mounted_focus_target(&self, id: &str) -> Option<DialogMountedHandle> {
        self.state
            .focus_targets
            .with_peek(|targets| targets.get(id).cloned())
    }

    pub fn capture_trigger(&self, mounted: DialogMountedHandle) {
        let mut trigger_handle = self.state.trigger_handle;
        trigger_handle.set(Some(mounted.clone()));
        self.capture_focus_target(self.trigger_element_id(), mounted);
    }

    pub fn capture_content(&self, mounted: DialogMountedHandle) {
        let mut content_handle = self.state.content_handle;
        content_handle.set(Some(mounted.clone()));
        self.capture_focus_target(self.content_element_id(), mounted);
    }

    pub fn capture_close(&self, mounted: DialogMountedHandle) {
        self.capture_focus_target(self.relationships().close_id().to_owned(), mounted);
    }

    pub fn capture_focus_target(&self, id: impl Into<String>, mounted: DialogMountedHandle) {
        let id = id.into();
        let mut focus_targets = self.state.focus_targets;
        if let Ok(mut targets) = focus_targets.try_write() {
            targets.insert(id, mounted);
        }
    }

    pub fn unregister_focus_target(&self, id: &str) {
        let mut targets = self.state.focus_targets;
        if let Ok(mut guard) = targets.try_write() {
            guard.remove(id);
        }
        let mut disabled = self.state.disabled_focus_targets;
        if let Ok(mut guard) = disabled.try_write() {
            guard.remove(id);
        }
    }

    pub fn set_focus_target_enabled(&self, id: impl Into<String>, enabled: bool) {
        let id = id.into();
        let currently_disabled = self
            .state
            .disabled_focus_targets
            .try_peek()
            .is_ok_and(|set| set.contains(&id));
        let desired_disabled = !enabled;
        if currently_disabled == desired_disabled {
            return;
        }
        let mut disabled = self.state.disabled_focus_targets;
        if let Ok(mut guard) = disabled.try_write() {
            if enabled {
                guard.remove(&id);
            } else {
                guard.insert(id);
            }
        }
    }

    pub fn is_focus_target_disabled(&self, id: &str) -> bool {
        self.state
            .disabled_focus_targets
            .try_peek()
            .is_ok_and(|set| set.contains(id))
    }

    pub fn register_overlay_id(&self, id: impl Into<String>) {
        let mut overlay_id = self.state.overlay_id;
        let id = id.into();
        let desired = (id != self.dialog.relationships().overlay_id()).then_some(id);
        if *overlay_id.peek() != desired {
            overlay_id.set(desired);
        }
    }

    pub fn register_viewport_id(&self, id: impl Into<String>) {
        let mut viewport_id = self.state.viewport_id;
        let id = id.into();
        let desired = (id != self.dialog.relationships().viewport_id()).then_some(id);
        if *viewport_id.peek() != desired {
            viewport_id.set(desired);
        }
    }

    pub fn register_content_id(&self, id: impl Into<String>) {
        let mut content_id = self.state.content_id;
        let id = id.into();
        let desired = (id != self.dialog.relationships().content_id()).then(|| id.clone());
        if *content_id.peek() != desired {
            content_id.set(desired);
        }
        self.state.dismiss_layer.rename(&id);
        self.state.focus_scope.rename_container_id(&id);
        if let Ok(guard) = self.state.attached_handle.try_read()
            && let Some((ref handle, ref root_id)) = *guard
        {
            handle.set_root_popup_id(root_id, Some(id));
        }
    }

    pub fn unregister_content_id(&self, id: &str) {
        let mut content_id = self.state.content_id;
        if content_id
            .try_peek()
            .is_ok_and(|cur| cur.as_deref() == Some(id))
            && let Ok(mut current) = content_id.try_write()
            && current.as_deref() == Some(id)
        {
            *current = None;
            if let Ok(guard) = self.state.attached_handle.try_read()
                && let Some((ref handle, ref root_id)) = *guard
            {
                handle.set_root_popup_id(
                    root_id,
                    Some(self.dialog.relationships().content_id().to_string()),
                );
            }
        }
    }

    pub fn register_trigger_id(&self, id: impl Into<String>) {
        let mut trigger_id = self.state.trigger_id;
        let id = id.into();
        let desired = (id != self.dialog.relationships().trigger_id()).then_some(id);
        if *trigger_id.peek() != desired {
            trigger_id.set(desired);
        }
    }

    pub fn set_open_focus_target(&self, target: impl Into<String>) {
        let target = target.into();
        let mut oft = self.state.open_focus_target;
        if oft.peek().as_deref() != Some(target.as_str()) {
            oft.set(Some(target.clone()));
        }
        self.state
            .focus_scope
            .set_open_focus_target_id(Some(target));
    }

    pub fn register_branch(&self, id: impl Into<String>) {
        let id = id.into();
        if id.is_empty() {
            return;
        }
        let mut changed = false;
        let mut branches = self.state.branches;
        if !branches.try_peek().is_ok_and(|list| list.contains(&id))
            && let Ok(mut guard) = branches.try_write()
        {
            guard.push(id);
            changed = true;
        }
        if changed && let Ok(snapshot) = branches.try_peek() {
            self.state.dismiss_layer.update_boundaries(&snapshot);
        }
    }

    pub fn unregister_branch(&self, id: &str) {
        let mut changed = false;
        let mut branches = self.state.branches;
        if let Ok(mut guard) = branches.try_write() {
            let before = guard.len();
            guard.retain(|branch| branch != id);
            changed = guard.len() != before;
        }
        if changed && let Ok(snapshot) = branches.try_peek() {
            self.state.dismiss_layer.update_boundaries(&snapshot);
        }
    }

    pub fn branches(&self) -> Vec<String> {
        self.state.branches.read().clone()
    }

    pub fn branches_signal(&self) -> Signal<Vec<String>> {
        self.state.branches
    }

    pub fn set_child_branch_count(&self, count: usize) {
        let mut slot = self.state.child_branch_count;
        if let Ok(mut guard) = slot.try_write() {
            *guard = count;
        }
    }

    pub fn set_prevent_body_pointer_events_override(&self, override_value: Option<bool>) {
        let mut sig = self.state.prevent_body_pointer_events_override;
        sync_signal(&mut sig, override_value);
    }

    pub fn effective_prevent_body_pointer_events(&self) -> bool {
        self.state
            .prevent_body_pointer_events_override
            .try_peek()
            .ok()
            .and_then(|v| *v)
            .unwrap_or_else(|| {
                self.state
                    .scroll_lock_override
                    .try_peek()
                    .ok()
                    .and_then(|sl| sl.as_ref().map(|s| s.prevent_body_pointer_events()))
                    .unwrap_or_else(|| {
                        self.dialog
                            .lifecycle()
                            .scroll_lock_policy()
                            .prevent_body_pointer_events()
                    })
            })
    }

    pub fn should_force_pointer_events_auto(&self) -> bool {
        if self.adapter.is_body_pointer_events_locked() {
            return true;
        }
        let scroll_enabled = self
            .state
            .scroll_lock_override
            .try_peek()
            .ok()
            .and_then(|sl| sl.as_ref().map(|s| s.is_enabled()))
            .unwrap_or_else(|| self.lifecycle().scroll_lock_policy().is_enabled());
        self.lifecycle().mode().is_modal()
            && scroll_enabled
            && self.effective_prevent_body_pointer_events()
    }

    pub fn is_nested(&self) -> bool {
        self.state
            .is_nested
            .try_peek()
            .map(|v| *v)
            .unwrap_or_else(|_| self.dialog.nested_state().is_nested())
    }

    pub fn is_nested_reactive(&self) -> bool {
        *self.state.is_nested.read()
    }

    pub fn nested_open_count(&self) -> usize {
        self.state
            .nested_open_count
            .try_peek()
            .map(|v| *v)
            .unwrap_or_else(|_| self.dialog.nested_state().nested_open_dialog_count())
    }

    pub fn nested_open_count_reactive(&self) -> usize {
        *self.state.nested_open_count.read()
    }

    pub fn is_topmost_dismiss_layer(&self) -> bool {
        self.state.dismiss_layer.is_topmost()
    }

    pub fn is_topmost_dialog(&self) -> bool {
        if self.adapter.register_root_dismiss_layer() {
            self.nested_open_count() == 0 && self.state.dismiss_layer.is_topmost()
        } else {
            self.nested_open_count() == 0
                && self
                    .state
                    .child_branch_count
                    .try_read()
                    .map(|c| *c == 0)
                    .unwrap_or(true)
        }
    }

    pub fn set_restore_focus_target(&self, target_id: Option<String>) {
        self.state.focus_scope.set_restore_target(target_id);
    }

    pub fn set_dismiss_callback(
        &self,
        is_alert_dialog: bool,
        callback: Option<EventHandler<bool>>,
    ) {
        let mut alert_sig = self.state.is_alert_override;
        sync_signal(&mut alert_sig, is_alert_dialog);
        let mut cb_slot = self.state.on_dismiss_request;
        if let Ok(mut w) = cb_slot.try_write() {
            *w = callback;
        }
    }

    pub fn set_dismiss_details_callback(
        &self,
        is_alert_dialog: bool,
        callback: Option<EventHandler<(DismissEvent, ChangeEvent<bool>)>>,
    ) {
        let mut alert_sig = self.state.is_alert_override;
        sync_signal(&mut alert_sig, is_alert_dialog);
        let mut cb_slot = self.state.on_dismiss_details_request;
        if let Ok(mut w) = cb_slot.try_write() {
            *w = callback;
        }
    }

    pub fn apply_open_focus_for_content(&self, _content_id: &str) {
        self.state.focus_scope.apply_open_focus();
    }

    pub fn restore_close_focus_with_fallback(&self, fallback: Option<&str>) {
        let policy = self
            .state
            .close_focus_override
            .try_peek()
            .ok()
            .and_then(|o| o.clone())
            .unwrap_or_else(|| self.lifecycle().close_focus_policy().clone());
        if matches!(policy, DialogCloseFocusPolicy::None) {
            return;
        }

        let was_pointer = self.last_dismiss_was_pointer();
        let mode = if self.last_dismiss_was_outside()
            && !self.lifecycle().mode().is_modal()
            && was_pointer
        {
            FocusReturnMode::Later
        } else {
            FocusReturnMode::Immediate
        };
        let fallback_target = fallback
            .filter(|id| !id.is_empty())
            .map(|id| HostFocusTarget::Id(id.to_owned()));
        self.state.focus_scope.apply_close_focus_with_options(
            was_pointer,
            mode,
            None,
            fallback_target,
        );
    }

    pub fn overlay_element_id(&self) -> String {
        self.state
            .overlay_id
            .try_peek()
            .ok()
            .and_then(|g| g.clone())
            .unwrap_or_else(|| self.dialog.relationships().overlay_id().to_string())
    }

    pub fn overlay_element_id_reactive(&self) -> String {
        self.state
            .overlay_id
            .read()
            .clone()
            .unwrap_or_else(|| self.dialog.relationships().overlay_id().to_string())
    }

    pub fn viewport_element_id(&self) -> String {
        self.state
            .viewport_id
            .try_peek()
            .ok()
            .and_then(|g| g.clone())
            .unwrap_or_else(|| self.dialog.relationships().viewport_id().to_string())
    }

    pub fn viewport_element_id_reactive(&self) -> String {
        self.state
            .viewport_id
            .read()
            .clone()
            .unwrap_or_else(|| self.dialog.relationships().viewport_id().to_string())
    }

    pub fn content_element_id(&self) -> String {
        self.state
            .content_id
            .try_peek()
            .ok()
            .and_then(|g| g.clone())
            .unwrap_or_else(|| self.dialog.relationships().content_id().to_string())
    }

    pub fn trigger_element_id(&self) -> String {
        self.state
            .trigger_id
            .try_peek()
            .ok()
            .and_then(|g| g.clone())
            .unwrap_or_else(|| self.dialog.relationships().trigger_id().to_string())
    }

    pub fn mount_trigger(&self) -> impl FnMut(MountedEvent) + 'static {
        let runtime = self.clone();
        move |event| runtime.capture_trigger(event.data())
    }

    pub fn mount_overlay(&self) -> impl FnMut(MountedEvent) + 'static {
        let runtime = self.clone();
        move |event| {
            runtime.capture_focus_target(runtime.overlay_element_id(), event.data());
        }
    }

    pub fn mount_content(&self) -> impl FnMut(MountedEvent) + 'static {
        let runtime = self.clone();
        move |event| runtime.capture_content(event.data())
    }

    pub fn mount_close(&self) -> impl FnMut(MountedEvent) + 'static {
        let runtime = self.clone();
        move |event| runtime.capture_close(event.data())
    }

    pub fn mount_focus_target(&self, id: impl Into<String>) -> impl FnMut(MountedEvent) + 'static {
        let runtime = self.clone();
        let id = id.into();
        move |event| runtime.capture_focus_target(id.clone(), event.data())
    }

    pub fn mark_pointer_dismiss(&self) {
        let mut ptr = self.state.last_dismiss_was_pointer;
        let mut outside = self.state.last_dismiss_was_outside;
        if let Ok(mut w) = ptr.try_write() {
            *w = true;
        }
        if let Ok(mut w) = outside.try_write() {
            *w = false;
        }
    }

    pub fn clear_pointer_dismiss(&self) {
        let mut ptr = self.state.last_dismiss_was_pointer;
        let mut outside = self.state.last_dismiss_was_outside;
        if let Ok(mut w) = ptr.try_write() {
            *w = false;
        }
        if let Ok(mut w) = outside.try_write() {
            *w = false;
        }
    }

    pub fn mark_opened_via_keyboard(&self) {
        let mut kb = self.state.opened_via_keyboard;
        let _ = kb.try_write().map(|mut w| *w = Some(true));
    }

    pub fn mark_opened_via_pointer(&self) {
        let mut kb = self.state.opened_via_keyboard;
        let _ = kb.try_write().map(|mut w| *w = Some(false));
    }

    pub fn opened_via_keyboard(&self) -> bool {
        self.state
            .opened_via_keyboard
            .try_read()
            .ok()
            .and_then(|v| *v)
            .unwrap_or_else(|| self.adapter.had_keyboard_event())
    }

    pub fn mark_outside_dismiss(&self, pointer: bool) {
        let mut ptr = self.state.last_dismiss_was_pointer;
        let mut outside = self.state.last_dismiss_was_outside;
        let _ = ptr.try_write().map(|mut w| *w = pointer);
        let _ = outside.try_write().map(|mut w| *w = true);
    }

    pub fn mark_trigger_open(&self) {
        self.state.focus_scope.mark_trigger_open();
    }

    pub fn last_dismiss_was_pointer(&self) -> bool {
        self.state
            .last_dismiss_was_pointer
            .try_read()
            .map(|g| *g)
            .unwrap_or(false)
    }

    pub fn last_dismiss_was_outside(&self) -> bool {
        self.state
            .last_dismiss_was_outside
            .try_read()
            .map(|v| *v)
            .unwrap_or(false)
    }

    pub fn mark_press_started_inside(&self) {
        let mut pg = self.state.press_gesture;
        if let Ok(mut guard) = pg.try_write() {
            guard.saw_press_while_open = true;
            guard.press_started_inside = true;
        }
    }

    pub fn on_overlay_pointer_down(&self, overlay_id: &str, is_alert_dialog: bool) {
        let saw_press = self
            .state
            .press_gesture
            .try_read()
            .map(|g| g.saw_press_while_open)
            .unwrap_or(false);
        if !saw_press {
            let topmost = self.is_topmost_dialog();
            let mut pg = self.state.press_gesture;
            let _ = pg.try_write().map(|mut w| {
                w.saw_press_while_open = true;
                w.press_started_inside = false;
                w.suppress_next_outside_click = false;
                w.handled_pointer_down_outside = false;
            });
            let mut tm = self.state.pointer_down_was_topmost;
            let _ = tm.try_write().map(|mut w| *w = topmost);
        }

        let was_topmost = self
            .state
            .pointer_down_was_topmost
            .try_read()
            .map(|v| *v)
            .unwrap_or(false);
        if !was_topmost || !self.should_dismiss_on_outside_pointer(is_alert_dialog) {
            return;
        }

        let prevented = self.fire_outside_pointer_handlers(Some(overlay_id.to_owned()));
        if prevented {
            let mut pg = self.state.press_gesture;
            let _ = pg.try_write().map(|mut w| {
                w.handled_pointer_down_outside = true;
                w.suppress_next_outside_click = true;
            });
        } else {
            self.mark_pointer_dismiss();
        }
    }

    pub fn can_dismiss_on_overlay_click(&self, overlay_id: &str, is_alert_dialog: bool) -> bool {
        if !self.is_topmost_dialog() || !self.should_dismiss_on_outside_pointer(is_alert_dialog) {
            return false;
        }
        let pg = self
            .state
            .press_gesture
            .try_read()
            .map(|g| *g)
            .unwrap_or_default();
        let was_topmost = self
            .state
            .pointer_down_was_topmost
            .try_read()
            .map(|v| *v)
            .unwrap_or(false);
        if pg.suppress_next_outside_click {
            let mut slot = self.state.press_gesture;
            let _ = slot.try_write().map(|mut w| {
                w.suppress_next_outside_click = false;
            });
            return false;
        }
        if pg.saw_press_while_open {
            return was_topmost && !pg.press_started_inside;
        }
        // No pointerdown observed while open: deny on live canvas (prevents trailing pre-open
        // clicks), allow direct synthetic onclick in standalone VirtualDom unit tests.
        if self.adapter.has_live_host_bridge() {
            return false;
        }
        !self.fire_outside_pointer_handlers(Some(overlay_id.to_owned()))
    }

    fn fire_outside_pointer_handlers(&self, target_id: Option<String>) -> bool {
        let out_evt: PointerDownOutsideEvent = PreventableEvent::new(target_id);
        if let Some(handler) = self
            .state
            .on_pointer_down_outside
            .try_read()
            .ok()
            .and_then(|s| *s)
        {
            handler.call(out_evt.clone());
        }
        if let Some(handler) = self
            .state
            .on_interact_outside
            .try_read()
            .ok()
            .and_then(|s| *s)
        {
            handler.call(out_evt.clone());
        }
        out_evt.is_default_prevented()
    }

    pub fn set_on_open_change(&self, callback: Option<EventHandler<bool>>) {
        let mut slot = self.state.on_open_change;
        if let Ok(mut w) = slot.try_write() {
            *w = callback;
        }
        let mut has_slot = self.state.has_on_open_change_slot;
        if let Ok(mut w) = has_slot.try_write() {
            *w = true;
        }
    }

    pub fn notify_open_change(&self, next: bool, fallback: Option<EventHandler<bool>>) {
        let use_slot = self
            .state
            .has_on_open_change_slot
            .try_read()
            .map(|g| *g)
            .unwrap_or(false);
        let handler = if use_slot {
            self.state.on_open_change.try_read().ok().and_then(|g| *g)
        } else {
            fallback
        };
        if let Some(h) = handler {
            h.call(next);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::host::NOOP_HOST;
    use dioxus::core::NoOpMutations;
    use ui_sdk::foundation::shared::ScopeHandle;

    #[test]
    fn dialog_runtime_portal_keep_mounted_syncs_overlay_and_content_presence() {
        let mut vdom = VirtualDom::new(|| {
            let scope = ScopeHandle::root("dialog").child("core-test");
            let dialog = Dialog::new(scope, false);
            let rt = use_dialog_runtime_with_host(dialog, NOOP_HOST, &NOOP_DIALOG_HOST);
            assert!(!rt.should_render_portal());
            assert!(!rt.should_render_overlay());
            assert!(!rt.should_render_content());

            rt.set_portal_keep_mounted(true);
            assert!(rt.should_render_portal());
            assert!(rt.should_render_overlay());
            assert!(rt.should_render_content());
            assert!(rt.is_overlay_hidden());
            assert!(rt.is_content_hidden());

            rt.set_portal_keep_mounted(false);
            assert!(!rt.should_render_portal());
            rsx! {}
        });
        vdom.rebuild(&mut NoOpMutations);
    }
}
