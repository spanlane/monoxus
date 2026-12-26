//! Host-neutral shared [`PopoverRuntime`] orchestration over [`HostHandle`],
//! [`OverlayHoverBridge`], and [`FloatingHandle`].

use std::{cell::RefCell, collections::HashMap, rc::Rc};

use dioxus::prelude::*;
use ui_sdk::foundation::overlay::coordinator::OverlayLayerSpec;
use ui_sdk::foundation::overlay::floating::{
    FloatingCollisionAvoidance, FloatingPlacement, FloatingPositionMethod, FloatingReadiness,
    GeometryVars, PlacementAlign, PlacementSide, Rect, Size, StickyStrategy,
    serialize_css_custom_properties,
};
use ui_sdk::foundation::overlay::grace::Point2D;
use ui_sdk::foundation::overlay::presence::PresenceState;
use ui_sdk::foundation::overlay::viewport::compute_activation_direction_from_centers;
use ui_sdk::kernel::{ChangeContext, ChangeEvent, ChangeReason, ChangeSource};
use ui_sdk::popover::{
    POPOVER_GEOMETRY_NAMESPACE, POPOVER_PATIENT_CLICK_THRESHOLD_MS, Popover,
    PopoverAnchorAttributes, PopoverArrowAttributes, PopoverBackdropAttributes,
    PopoverCloseAttributes, PopoverCloseFocusPolicy, PopoverContentAttributes,
    PopoverDescriptionAttributes, PopoverInstantType, PopoverLifecycle, PopoverOpenFocusPolicy,
    PopoverOutsideInteractionPolicy, PopoverPopupAttributes, PopoverPortalAttributes,
    PopoverPositionerAttributes, PopoverRelationships, PopoverRootAttributes,
    PopoverScrollLockPolicy, PopoverStateRequest, PopoverTitleAttributes,
    PopoverTriggerAttributes, PopoverTriggerOwnership, PopoverViewportAttributes,
};

use crate::{
    foundation::{
        compose::MountedHandle,
        overlay::{
            AnyPopoverHandle, CancellableDelay, DEFAULT_GRACE_PADDING, DismissBehavior,
            DismissCallbacks, DismissEvent, FloatingHandle, FloatingMonitorSpec, FocusReturnMode,
            GuardSlot, HoverCorridorOptions, OverlayDismissConfig, OverlayDismissLayerHandle,
            OverlayEscapeGuardFn, OverlayEscapeGuardRegistry, OverlayFocusScopeConfig,
            OverlayFocusScopeHandle, OverlayHoverBridge, PresenceHandle,
            use_cancellable_delay_with_host, use_floating_layer_with_host, use_guard_slot,
            use_overlay_dismiss_layer_with_host, use_overlay_focus_scope_with_host,
            use_overlay_hover_bridge_with_host, use_presence_with_keep_mounted_and_host,
        },
        shared::{
            CloseAutoFocusEvent, EscapeKeyDownEvent, InteractOutsideEvent, OpenAutoFocusEvent,
            PointerDownOutsideEvent, PreventableEvent,
        },
        state::{ControllableSignal, DataState, sync_signal},
    },
    host::{FloatingUpdateMode, HostHandle},
};

/// Mounted element handle captured by popover parts.
pub type PopoverMountedHandle = MountedHandle;

/// Callback invoked when popover open state changes without a [`ControllableSignal`].
pub type PopoverOpenChangeHandler = Rc<dyn Fn(bool)>;

pub const POPOVER_RADIX_COMPATIBILITY_PREFIX: &str = "radix-popover";
pub const POPOVER_RADIX_ANCHOR_LABEL: &str = "trigger";
pub const POPOVER_HOVER_GRACE_STALL_TIMEOUT_MS: u64 = 300;

thread_local! {
    static DETACHED_ROOT_RUNTIMES: RefCell<Vec<(u64, AnyPopoverHandle, String, PopoverRuntime)>> =
        const { RefCell::new(Vec::new()) };
}

/// Registers a detached [`PopoverRuntime`] scoped to `(lane_id, handle, root_id)` for FM-A2
/// dual-lane isolation.
pub fn register_detached_popover_runtime(
    lane_id: u64,
    handle: AnyPopoverHandle,
    root_id: String,
    runtime: PopoverRuntime,
) {
    DETACHED_ROOT_RUNTIMES.with(|cell| {
        let mut entries = cell.borrow_mut();
        entries.retain(|(_, _, _, rt)| rt.is_alive());
        if let Some(entry) = entries
            .iter_mut()
            .find(|(lid, h, rid, _)| *lid == lane_id && h == &handle && rid == &root_id)
        {
            entry.3 = runtime;
        } else {
            entries.push((lane_id, handle, root_id, runtime));
        }
    });
}

/// Unregisters a detached [`PopoverRuntime`] for `(lane_id, handle, root_id)`.
pub fn unregister_detached_popover_runtime(
    lane_id: u64,
    handle: &AnyPopoverHandle,
    root_id: &str,
) {
    DETACHED_ROOT_RUNTIMES.with(|cell| {
        let mut entries = cell.borrow_mut();
        entries.retain(|(lid, h, rid, rt)| {
            !(*lid == lane_id && h == handle && rid == root_id) && rt.is_alive()
        });
    });
}

/// Looks up the most recently registered live detached [`PopoverRuntime`] for `(lane_id, handle)`.
pub fn lookup_detached_popover_runtime(
    lane_id: u64,
    handle: &AnyPopoverHandle,
) -> Option<PopoverRuntime> {
    DETACHED_ROOT_RUNTIMES.with(|cell| {
        let entries = cell.borrow();
        entries
            .iter()
            .rev()
            .find(|(lid, h, _, rt)| *lid == lane_id && h == handle && rt.is_alive())
            .map(|(_, _, _, rt)| rt.clone())
    })
}

/// Host-neutral detached [`AnyPopoverHandle`] root attachment, trigger-ID synchronization,
/// open-state sync, and unmount cleanup shared across DOM and GPU `Popover` roots.
#[allow(clippy::too_many_arguments)]
pub fn use_popover_handle_attachment(
    handle: Option<AnyPopoverHandle>,
    root_id: String,
    is_open: bool,
    trigger_id: Option<String>,
    default_trigger_id: Option<String>,
    open_ctl: ControllableSignal<bool>,
    runtime: &PopoverRuntime,
) {
    let mut latest_rt: CopyValue<PopoverRuntime> = use_hook(|| CopyValue::new(runtime.clone()));
    if latest_rt
        .try_read()
        .is_ok_and(|cur| cur.popover() != runtime.popover())
    {
        latest_rt.set(runtime.clone());
    }
    let mut attached: CopyValue<Option<(AnyPopoverHandle, String)>> =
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
            let reader_ctl = open_ctl;
            let reader_ctl_for_setter = open_ctl;
            let setter_ctl = open_ctl;
            let rt_slot_cb = latest_rt;
            let handle_for_setter = next_h.clone();
            next_h.attach_root(
                root_id.clone(),
                Rc::new(move || reader_ctl.try_peek_cloned().unwrap_or(false)),
                Rc::new(move |next_open| {
                    let already_open = reader_ctl_for_setter.try_peek_cloned().unwrap_or(false);
                    if next_open
                        && handle_for_setter.take_pending_trigger_open()
                        && let Ok(rt) = rt_slot_cb.try_read()
                    {
                        rt.mark_trigger_open();
                    }
                    let ctx =
                        ChangeContext::new(ChangeReason::Programmatic, ChangeSource::Programmatic);
                    if next_open && already_open {
                        setter_ctl.set_by_with_context(next_open, ctx, |_, _| false);
                    } else {
                        setter_ctl.set_with_context(next_open, ctx);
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
        runtime.activate_inline_trigger(tid);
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
            runtime.activate_inline_trigger(tid);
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

/// Narrow substrate adapter for host-specific popover operations.
pub trait PopoverHostAdapter {
    /// Floating auto-update dispatch mode (`Pull` on DOM, `HostPush` on Canvas).
    fn floating_update_mode(&self) -> FloatingUpdateMode {
        FloatingUpdateMode::Pull
    }

    /// Whether `FloatingMonitorSpec::content_id` targets the positioner element when registered
    /// (`true` on DOM; `false` on Canvas where `wrapper_id` is the positioner and `content_id`
    /// is the popup).
    fn use_positioner_as_floating_content_id(&self) -> bool {
        true
    }

    /// Whether floating stays active whenever `presence.should_render()` is true (Canvas keeps
    /// floating registration live during exit animations).
    fn keep_floating_active_while_rendered(&self) -> bool {
        false
    }

    /// Whether `use_popover_runtime_with_host` registers a root-level
    /// [`OverlayDismissLayerHandle`] (`true` on DOM; `false` on Canvas where `PopoverPopup`
    /// registers its own dismiss layer).
    fn register_root_dismiss_layer(&self) -> bool {
        true
    }

    /// Whether `OverlayFocusScopeHandle` performs open autofocus (`true` on DOM; `false` on
    /// Canvas where `PopoverPopup` / host triggers `apply_open_focus_for_content`).
    fn auto_focus_on_open_in_scope(&self) -> bool {
        true
    }

    /// Whether close focus restoration runs via `apply_close_focus` (`true` on DOM) or
    /// `apply_close_focus_with_options` (`false` on Canvas).
    fn restore_close_focus_via_simple_apply(&self) -> bool {
        true
    }

    /// Synchronizes the DOM overlay coordinator layer spec (no-op on Canvas).
    fn sync_overlay_layer_spec(&self, _spec: OverlayLayerSpec) {}

    /// Returns `true` when another overlay already consumed the current Escape press.
    fn is_overlay_escape_consumed(&self) -> bool {
        false
    }

    /// Marks the current Escape press as consumed.
    fn mark_overlay_escape_consumed(&self) {}

    /// Returns `true` when `id` is the topmost overlay layer.
    fn is_topmost_overlay_layer(&self, _id: &str) -> bool {
        true
    }

    /// Returns the snapshot of active overlay layer IDs.
    fn active_overlay_layers_snapshot(&self) -> Vec<String> {
        Vec::new()
    }

    /// Marks outside-press propagation for `id`.
    fn mark_outside_press_propagating(&self, _id: &str) {}

    /// Computes trigger-switch activation direction between `prev_id` and `next_id`.
    fn compute_activation_direction(
        &self,
        host: HostHandle,
        prev_id: &str,
        next_id: &str,
    ) -> Option<String> {
        if prev_id.is_empty() || next_id.is_empty() || prev_id == next_id {
            return None;
        }
        let prev = host.overlay_pointer().element_rect(prev_id)?;
        let next = host.overlay_pointer().element_rect(next_id)?;
        compute_activation_direction_from_centers(
            (prev.x + prev.width / 2.0) as f32,
            (prev.y + prev.height / 2.0) as f32,
            (next.x + next.width / 2.0) as f32,
            (next.y + next.height / 2.0) as f32,
        )
    }

    /// Returns `true` when the latest user input modality was keyboard.
    fn had_keyboard_event(&self) -> bool {
        true
    }

    /// Focuses a mounted handle directly when available (DOM fallback).
    fn focus_mounted_handle(&self, _handle: Option<PopoverMountedHandle>) -> bool {
        false
    }

    /// Returns `true` when the host document body currently has pointer events locked.
    fn is_body_pointer_events_locked(&self) -> bool {
        false
    }
}

/// Default no-op [`PopoverHostAdapter`] for headless tests and SSR.
#[derive(Clone, Copy, Debug, Default)]
pub struct NoopPopoverHost;

impl PopoverHostAdapter for NoopPopoverHost {}

/// Shared static [`NoopPopoverHost`] instance.
pub static NOOP_POPOVER_HOST: NoopPopoverHost = NoopPopoverHost;

/// Shared reactive and non-reactive state bag for [`PopoverRuntime`].
#[derive(Clone, Copy)]
pub struct PopoverRuntimeState {
    pub open_ctl: Option<ControllableSignal<bool>>,
    pub attached_handle: CopyValue<Option<(AnyPopoverHandle, String)>>,
    pub trigger_handle: Signal<Option<PopoverMountedHandle>>,
    pub anchor_handle: Signal<Option<PopoverMountedHandle>>,
    pub content_handle: Signal<Option<PopoverMountedHandle>>,
    pub focus_targets: Signal<HashMap<String, PopoverMountedHandle>>,
    pub inline_trigger_handles: Signal<HashMap<String, PopoverMountedHandle>>,
    pub registered_trigger_ids: Signal<Vec<String>>,
    pub active_inline_trigger_id: Signal<Option<String>>,
    pub previous_trigger_id: Signal<Option<String>>,
    pub presence: PresenceHandle,
    pub floating: FloatingHandle,
    pub host_push_guard: GuardSlot,
    pub last_host_push_spec: CopyValue<Option<FloatingMonitorSpec>>,
    pub anchor_locked_once: CopyValue<bool>,
    pub dismiss: OverlayDismissLayerHandle,
    pub focus_scope: OverlayFocusScopeHandle,
    pub hover: OverlayHoverBridge,
    pub opened_via_hover: Signal<bool>,
    pub last_open: CopyValue<bool>,
    pub pending_open_focus: CopyValue<bool>,
    pub opened_via_keyboard: CopyValue<Option<bool>>,
    pub last_dismiss_was_pointer: CopyValue<bool>,
    pub last_dismiss_was_outside_pointer: CopyValue<bool>,
    pub ignore_close_auto_focus: CopyValue<bool>,
    pub handle_trigger_id: Signal<Option<String>>,
    pub trigger_id: Signal<Option<String>>,
    pub anchor_id: Signal<Option<String>>,
    pub virtual_anchor: Signal<Option<Rect>>,
    pub content_id: Signal<Option<String>>,
    pub positioner_id: Signal<Option<String>>,
    pub close_id: Signal<Option<String>>,
    pub title_id: Signal<Option<String>>,
    pub description_id: Signal<Option<String>>,
    pub branches: Signal<Vec<String>>,
    pub wrapper_id_override: Signal<Option<String>>,
    pub escape_guards: CopyValue<OverlayEscapeGuardRegistry>,
    pub keep_mounted: Signal<bool>,
    pub side_override: Signal<Option<PlacementSide>>,
    pub align_override: Signal<Option<PlacementAlign>>,
    pub side_offset_override: Signal<Option<f32>>,
    pub align_offset_override: Signal<Option<f32>>,
    pub avoid_collisions_override: Signal<Option<bool>>,
    pub collision_boundary_override: Signal<Option<String>>,
    pub collision_padding_override: Signal<Option<f32>>,
    pub collision_avoidance_override: Signal<Option<FloatingCollisionAvoidance>>,
    pub arrow_padding_override: Signal<Option<f32>>,
    pub arrow_dimensions: Signal<(f32, f32)>,
    pub sticky_override: Signal<Option<StickyStrategy>>,
    pub hide_when_detached_override: Signal<Option<bool>>,
    pub custom_anchor_override: Signal<Option<String>>,
    pub position_method_override: Signal<Option<FloatingPositionMethod>>,
    pub disable_anchor_tracking_override: Signal<bool>,
    pub include_arrow_height_override: Signal<Option<bool>>,
    pub adaptive_origin_override: Signal<bool>,
    pub trigger_ownership: CopyValue<PopoverTriggerOwnership>,
    pub alive: CopyValue<bool>,
    pub instant_type: Signal<Option<PopoverInstantType>>,
    pub activation_direction: Signal<Option<String>>,
    pub popup_size: Signal<Option<(f32, f32)>>,
    pub previous_popup_size: Signal<Option<(f32, f32)>>,
    pub viewport_transitioning: Signal<bool>,
    pub viewport_transition_delay: CancellableDelay,
    pub viewport_ids: Signal<Option<(String, String)>>,
    pub content_key: Signal<String>,
    pub open_focus_override: Signal<Option<PopoverOpenFocusPolicy>>,
    #[allow(clippy::type_complexity)]
    pub open_focus_resolver: CopyValue<Option<Rc<dyn Fn() -> Option<String>>>>,
    pub close_focus_override: Signal<Option<PopoverCloseFocusPolicy>>,
    pub scroll_lock_override: Signal<Option<PopoverScrollLockPolicy>>,
    pub outside_interaction_override: Signal<Option<PopoverOutsideInteractionPolicy>>,
    pub prevent_body_pointer_events_override: Signal<Option<bool>>,
    pub escape_key_down_behavior: Signal<Option<DismissBehavior>>,
    pub interact_outside_behavior: Signal<Option<DismissBehavior>>,
    pub on_open_auto_focus: CopyValue<Option<EventHandler<OpenAutoFocusEvent>>>,
    pub on_close_auto_focus: CopyValue<Option<EventHandler<CloseAutoFocusEvent>>>,
    pub on_escape_key_down: CopyValue<Option<EventHandler<EscapeKeyDownEvent>>>,
    pub on_pointer_down_outside: CopyValue<Option<EventHandler<PointerDownOutsideEvent>>>,
    pub on_interact_outside: CopyValue<Option<EventHandler<InteractOutsideEvent>>>,
    pub on_open_change_complete: CopyValue<Option<EventHandler<bool>>>,
}

/// Host-neutral popover runtime managing presence, floating placement, hover intent,
/// dismiss layering, focus scope, detached handles, and attribute projection.
#[derive(Clone)]
pub struct PopoverRuntime {
    popover: Popover,
    on_open_change: CopyValue<PopoverOpenChangeHandler>,
    host: HostHandle,
    adapter: &'static dyn PopoverHostAdapter,
    pub state: PopoverRuntimeState,
}

impl PartialEq for PopoverRuntime {
    fn eq(&self, other: &Self) -> bool {
        self.popover == other.popover && self.host == other.host
    }
}

fn propose_popover_open(
    open_ctl: Option<ControllableSignal<bool>>,
    on_open_change: CopyValue<PopoverOpenChangeHandler>,
    next_open: bool,
    event: &ChangeEvent<bool>,
) -> bool {
    if let Some(ctl) = open_ctl {
        ctl.set_with_event(next_open, event).is_accepted()
    } else {
        if let Ok(cb) = on_open_change.try_read().map(|g| Rc::clone(&*g)) {
            cb(next_open);
        }
        true
    }
}

/// Initializes a host-neutral [`PopoverRuntime`] over `host` and `adapter`.
#[allow(clippy::too_many_arguments)]
pub fn use_popover_runtime_with_host(
    popover: Popover,
    open_ctl: Option<ControllableSignal<bool>>,
    synced_open_change: PopoverOpenChangeHandler,
    handle_active_trigger_id: Option<String>,
    handle_active_trigger_mounted: Option<PopoverMountedHandle>,
    host: HostHandle,
    adapter: &'static dyn PopoverHostAdapter,
) -> PopoverRuntime {
    let mut on_open_change_slot = use_hook(|| CopyValue::new(Rc::clone(&synced_open_change)));
    on_open_change_slot.set(synced_open_change);

    let attached_handle =
        use_hook(|| CopyValue::new(Option::<(AnyPopoverHandle, String)>::None));
    let trigger_handle = use_signal(|| None::<PopoverMountedHandle>);
    let anchor_handle = use_signal(|| None::<PopoverMountedHandle>);
    let content_handle = use_signal(|| None::<PopoverMountedHandle>);
    let focus_targets = use_signal(HashMap::new);
    let inline_trigger_handles = use_signal(HashMap::<String, PopoverMountedHandle>::new);
    let registered_trigger_ids = use_signal(Vec::<String>::new);
    let active_inline_trigger_id = use_signal(|| None::<String>);
    let mut previous_trigger_id = use_signal(|| None::<String>);
    let last_open = use_hook(|| CopyValue::new(popover.is_open()));
    let pending_open_focus = use_hook(|| CopyValue::new(popover.is_open()));
    let opened_via_keyboard = use_hook(|| CopyValue::new(Option::<bool>::None));
    let last_dismiss_was_pointer = use_hook(|| CopyValue::new(false));
    let last_dismiss_was_outside_pointer = use_hook(|| CopyValue::new(false));
    let ignore_close_auto_focus = use_hook(|| CopyValue::new(false));
    let mut handle_trigger_id = use_signal(|| handle_active_trigger_id.clone());
    sync_signal(&mut handle_trigger_id, handle_active_trigger_id.clone());
    let trigger_id = use_signal(|| None::<String>);
    let anchor_id = use_signal(|| None::<String>);
    let virtual_anchor = use_signal(|| None::<Rect>);
    let content_id = use_signal(|| None::<String>);
    let positioner_id = use_signal(|| None::<String>);
    let close_id = use_signal(|| None::<String>);
    let title_id = use_signal(|| None::<String>);
    let description_id = use_signal(|| None::<String>);
    let branches = use_signal(Vec::<String>::new);
    let wrapper_id_override = use_signal(|| None::<String>);
    let escape_guards = use_hook(|| CopyValue::new(OverlayEscapeGuardRegistry::new()));
    let keep_mounted = use_signal(|| false);

    let side_override = use_signal(|| None::<PlacementSide>);
    let align_override = use_signal(|| None::<PlacementAlign>);
    let side_offset_override = use_signal(|| None::<f32>);
    let align_offset_override = use_signal(|| None::<f32>);
    let avoid_collisions_override = use_signal(|| None::<bool>);
    let collision_boundary_override = use_signal(|| None::<String>);
    let collision_padding_override = use_signal(|| None::<f32>);
    let collision_avoidance_override = use_signal(|| None::<FloatingCollisionAvoidance>);
    let arrow_padding_override = use_signal(|| None::<f32>);
    let arrow_dimensions = use_signal(|| (10.0_f32, 5.0_f32));
    let sticky_override = use_signal(|| None::<StickyStrategy>);
    let hide_when_detached_override = use_signal(|| None::<bool>);
    let custom_anchor_override = use_signal(|| None::<String>);
    let position_method_override = use_signal(|| None::<FloatingPositionMethod>);
    let disable_anchor_tracking_override = use_signal(|| false);
    let include_arrow_height_override = use_signal(|| None::<bool>);
    let adaptive_origin_override = use_signal(|| false);
    let mut anchor_locked_once = use_hook(|| CopyValue::new(false));

    let hover = use_overlay_hover_bridge_with_host(host, None);
    let opened_via_hover = use_signal(|| false);
    let trigger_ownership = use_hook(|| CopyValue::new(PopoverTriggerOwnership::new()));
    let mut alive = use_hook(|| CopyValue::new(true));
    let attached_for_drop = attached_handle;
    let lane_id = host.lane_id();
    use_drop(move || {
        if let Ok(mut flag) = alive.try_write() {
            *flag = false;
        }
        hover.cancel_all();
        if let Ok(guard) = attached_for_drop.try_read()
            && let Some((ref h, ref rid)) = *guard
        {
            unregister_detached_popover_runtime(lane_id, h, rid);
        }
    });

    let instant_type = use_signal(|| None::<PopoverInstantType>);
    let mut activation_direction = use_signal(|| None::<String>);
    let popup_size = use_signal(|| None::<(f32, f32)>);
    let previous_popup_size = use_signal(|| None::<(f32, f32)>);
    let viewport_transitioning = use_signal(|| false);
    let viewport_transition_delay = use_cancellable_delay_with_host(host);
    let viewport_ids = use_signal(|| Option::<(String, String)>::None);
    let mut content_key_sig = use_signal(String::new);

    let open_focus_override = use_signal(|| None::<PopoverOpenFocusPolicy>);
    let open_focus_resolver =
        use_hook(|| CopyValue::new(Option::<Rc<dyn Fn() -> Option<String>>>::None));
    let close_focus_override = use_signal(|| None::<PopoverCloseFocusPolicy>);
    let scroll_lock_override = use_signal(|| None::<PopoverScrollLockPolicy>);
    let outside_interaction_override = use_signal(|| None::<PopoverOutsideInteractionPolicy>);
    let prevent_body_pointer_events_override = use_signal(|| None::<bool>);
    let escape_key_down_behavior = use_signal(|| None::<DismissBehavior>);
    let interact_outside_behavior = use_signal(|| None::<DismissBehavior>);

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
    let on_open_change_complete = use_hook(|| CopyValue::new(Option::<EventHandler<bool>>::None));

    let effective_content_id = content_id
        .read()
        .clone()
        .unwrap_or_else(|| popover.relationships().content_id().to_owned());
    let effective_trigger_id = handle_active_trigger_id
        .clone()
        .filter(|id| !id.is_empty())
        .or_else(|| active_inline_trigger_id.read().clone().filter(|id| !id.is_empty()))
        .or_else(|| trigger_id.read().clone())
        .unwrap_or_else(|| popover.relationships().trigger_id().to_owned());

    // Detect trigger switches while open (covers both detached-handle and inline multi-trigger).
    {
        let prev = previous_trigger_id.peek().clone();
        if popover.is_open() {
            if let Some(ref prev_id) = prev
                && prev_id != &effective_trigger_id
            {
                let dir =
                    adapter.compute_activation_direction(host, prev_id, &effective_trigger_id);
                sync_signal(&mut activation_direction, dir);
                sync_signal(&mut previous_trigger_id, Some(effective_trigger_id.clone()));
            } else if prev.is_none() {
                sync_signal(&mut previous_trigger_id, Some(effective_trigger_id.clone()));
            }
        }
    }
    let payload_nonce = attached_handle
        .try_read()
        .ok()
        .and_then(|g| g.as_ref().and_then(|(h, _)| h.raw_payload().map(|p| p.id())))
        .unwrap_or(0);
    let current_content_key = format!("{effective_trigger_id}:{payload_nonce}");
    sync_signal(&mut content_key_sig, current_content_key);

    let custom_anchor = custom_anchor_override
        .read()
        .clone()
        .filter(|id| !id.is_empty());
    let effective_anchor_id = if let Some(custom_id) = custom_anchor {
        custom_id
    } else if let Some(registered_anchor_id) = anchor_id.read().clone().filter(|id| !id.is_empty())
    {
        registered_anchor_id
    } else if anchor_handle.read().is_some() {
        popover.relationships().anchor_id().to_owned()
    } else {
        effective_trigger_id.clone()
    };
    let registered_positioner_id = positioner_id.read().clone().filter(|id| !id.is_empty());
    let effective_wrapper_id = registered_positioner_id
        .clone()
        .or_else(|| wrapper_id_override.read().clone())
        .unwrap_or_else(|| format!("{effective_content_id}-wrapper"));
    let floating_content_target_id = if adapter.use_positioner_as_floating_content_id() {
        registered_positioner_id
            .clone()
            .unwrap_or_else(|| effective_content_id.clone())
    } else {
        effective_content_id.clone()
    };

    let on_presence_complete = use_hook(move || {
        EventHandler::new(move |open: bool| {
            if let Some(cb) = on_open_change_complete.try_read().ok().and_then(|s| *s) {
                cb.call(open);
            }
        })
    });

    let presence = use_presence_with_keep_mounted_and_host(
        host,
        popover.is_open(),
        &effective_content_id,
        popover.lifecycle().presence().retain_mount(),
        *keep_mounted.read(),
        Some(on_presence_complete),
    );

    let effective_position_method = host
        .overlay_floating()
        .resolve_effective_position_method(*position_method_override.read());

    let floating_cfg = popover.lifecycle().floating();
    let mut floating_spec =
        FloatingMonitorSpec::new_with_host(host, effective_anchor_id.clone(), &floating_content_target_id);
    floating_spec.wrapper_id = Some(effective_wrapper_id);
    floating_spec.position_method = effective_position_method;
    floating_spec.arrow_id = Some(popover.relationships().arrow_id().to_owned());
    floating_spec.boundary_id = collision_boundary_override.read().clone();
    floating_spec.side = (*side_override.read()).unwrap_or_else(|| floating_cfg.side());
    floating_spec.align = (*align_override.read()).unwrap_or_else(|| floating_cfg.align());
    floating_spec.direction = floating_cfg.direction();
    floating_spec.side_offset =
        (*side_offset_override.read()).unwrap_or_else(|| floating_cfg.side_offset());
    floating_spec.align_offset =
        (*align_offset_override.read()).unwrap_or_else(|| floating_cfg.align_offset());
    floating_spec.avoid_collisions =
        (*avoid_collisions_override.read()).unwrap_or_else(|| floating_cfg.avoid_collisions());
    floating_spec.collision_padding =
        (*collision_padding_override.read()).unwrap_or_else(|| floating_cfg.collision_padding());
    floating_spec.collision_avoidance = *collision_avoidance_override.read();
    floating_spec.arrow_padding =
        (*arrow_padding_override.read()).unwrap_or_else(|| floating_cfg.arrow_padding());
    floating_spec.hide_when_detached =
        (*hide_when_detached_override.read()).unwrap_or_else(|| floating_cfg.hide_when_detached());
    floating_spec.sticky = (*sticky_override.read()).unwrap_or_else(|| floating_cfg.sticky())
        == StickyStrategy::Always;
    floating_spec.namespace = Some(POPOVER_GEOMETRY_NAMESPACE.to_owned());
    floating_spec.emit_unprefixed_vars = true;
    floating_spec.adaptive_origin = *adaptive_origin_override.read();
    floating_spec.include_arrow_height_in_offset =
        (*include_arrow_height_override.read()).unwrap_or(true);
    floating_spec.update_mode = adapter.floating_update_mode();
    floating_spec.arrow_dimensions = Some(*arrow_dimensions.read());
    if let Some(rect) = *virtual_anchor.read() {
        floating_spec.virtual_anchor =
            Some((rect.x(), rect.y(), rect.width(), rect.height(), None));
    }

    let disable_tracking = *disable_anchor_tracking_override.read();
    let active_floating = if adapter.floating_update_mode() == FloatingUpdateMode::HostPush {
        false
    } else if adapter.keep_floating_active_while_rendered() {
        presence.should_render()
            && (!disable_tracking || !anchor_locked_once.try_read().is_ok_and(|v| *v))
    } else {
        popover.is_open()
            && presence.should_render()
            && (!disable_tracking || !anchor_locked_once.try_read().is_ok_and(|v| *v))
    };
    let floating = use_floating_layer_with_host(host, active_floating, floating_spec, None);
    let host_push_guard = use_guard_slot();
    let last_host_push_spec = use_hook(|| CopyValue::new(Option::<FloatingMonitorSpec>::None));
    if floating.readiness() == FloatingReadiness::Ready {
        let _ = anchor_locked_once.try_write().map(|mut w| *w = true);
    } else if !presence.should_render() {
        let _ = anchor_locked_once.try_write().map(|mut w| *w = false);
    }
    if let Some(mounted) = handle_active_trigger_mounted
        && anchor_handle.try_peek().is_ok_and(|a| a.is_none())
    {
        floating.capture_anchor(mounted);
    }

    let is_modal = popover.lifecycle().is_modal();
    let mut dismiss_boundaries = vec![
        effective_content_id.clone(),
        effective_trigger_id.clone(),
        popover.relationships().anchor_id().to_owned(),
        popover.lifecycle().focus_guards().before().to_owned(),
        popover.lifecycle().focus_guards().after().to_owned(),
    ];
    if let Some(ref pid) = registered_positioner_id
        && !dismiss_boundaries.contains(pid)
    {
        dismiss_boundaries.push(pid.clone());
    }
    if !dismiss_boundaries.contains(&effective_anchor_id) {
        dismiss_boundaries.push(effective_anchor_id);
    }
    if !is_modal {
        for tid in registered_trigger_ids.read().iter() {
            if !dismiss_boundaries.contains(tid) {
                dismiss_boundaries.push(tid.clone());
            }
        }
        if let Ok(guard) = attached_handle.try_read()
            && let Some((ref handle, _)) = *guard
        {
            for tid in handle.registered_trigger_ids() {
                if !dismiss_boundaries.contains(&tid) {
                    dismiss_boundaries.push(tid);
                }
            }
        }
    }
    for b in popover.lifecycle().dismiss_layer().branches() {
        if !dismiss_boundaries.contains(b) {
            dismiss_boundaries.push(b.clone());
        }
    }
    for b in branches.read().iter() {
        if !dismiss_boundaries.contains(b) {
            dismiss_boundaries.push(b.clone());
        }
    }

    let effective_scroll_lock = (*scroll_lock_override.read())
        .unwrap_or_else(|| *popover.lifecycle().scroll_lock_policy());
    let effective_pbpe = prevent_body_pointer_events_override.read().unwrap_or(true);
    let outside_policy = outside_interaction_override
        .read()
        .unwrap_or_else(|| *popover.lifecycle().outside_interaction_policy());
    let escape_behavior = escape_key_down_behavior
        .read()
        .unwrap_or(DismissBehavior::Close);
    let outside_behavior = interact_outside_behavior.read().unwrap_or_else(|| {
        if outside_policy.pointer_down_outside().dismisses() {
            DismissBehavior::Close
        } else {
            DismissBehavior::Ignore
        }
    });

    let dismiss_config = OverlayDismissConfig::new(effective_content_id.clone())
        .with_boundaries(dismiss_boundaries)
        .with_modal(is_modal)
        .with_disable_outside_pointer_events(
            is_modal && effective_scroll_lock.is_enabled() && effective_pbpe,
        )
        .with_escape_behavior(escape_behavior)
        .with_pointer_down_outside_behavior(outside_behavior)
        .with_focus_outside_behavior(if outside_policy.focus_outside().dismisses() {
            outside_behavior
        } else {
            DismissBehavior::Ignore
        });

    let on_escape_bridge = use_hook(move || {
        EventHandler::new(move |evt: EscapeKeyDownEvent| {
            if run_popover_escape_guards(escape_guards) {
                evt.prevent_default();
                return;
            }
            if let Some(handler) = on_escape_key_down.try_read().ok().and_then(|s| *s) {
                handler.call(evt);
            }
        })
    });
    let on_pointer_down_outside_bridge = use_hook(move || {
        EventHandler::new(move |evt: PointerDownOutsideEvent| {
            if let Some(handler) = on_pointer_down_outside.try_read().ok().and_then(|s| *s) {
                handler.call(evt);
            }
        })
    });
    let on_interact_bridge = use_hook(move || {
        EventHandler::new(move |evt: InteractOutsideEvent| {
            if let Some(handler) = on_interact_outside.try_read().ok().and_then(|s| *s) {
                handler.call(evt);
            }
        })
    });
    let on_dismiss_details_bridge = use_hook(move || {
        EventHandler::new(
            move |(event, change_event): (DismissEvent, ChangeEvent<bool>)| {
                let accepted =
                    propose_popover_open(open_ctl, on_open_change_slot, false, &change_event);
                if accepted {
                    let is_pointer = matches!(event, DismissEvent::PointerDownOutside);
                    let mut ptr = last_dismiss_was_pointer;
                    let _ = ptr.try_write().map(|mut w| *w = is_pointer);
                    let mut out_ptr = last_dismiss_was_outside_pointer;
                    let _ = out_ptr.try_write().map(|mut w| *w = is_pointer);
                }
            },
        )
    });

    let dismiss = use_overlay_dismiss_layer_with_host(
        host,
        popover.is_open() && adapter.register_root_dismiss_layer(),
        dismiss_config,
        DismissCallbacks {
            on_escape_key_down: Some(on_escape_bridge),
            on_pointer_down_outside: Some(on_pointer_down_outside_bridge),
            on_focus_outside: None,
            on_interact_outside: Some(on_interact_bridge),
            on_dismiss: None,
        },
        Some(on_dismiss_details_bridge),
    );

    if popover.is_open() && !effective_content_id.is_empty() {
        adapter.sync_overlay_layer_spec(
            OverlayLayerSpec::new(effective_content_id.clone())
                .with_modal(is_modal)
                .with_escape_behavior(escape_behavior)
                .with_outside_press_behavior(outside_behavior),
        );
    }

    let open_focus_policy = open_focus_override
        .read()
        .clone()
        .unwrap_or_else(|| popover.lifecycle().open_focus_policy().clone());
    let close_focus_policy = close_focus_override
        .read()
        .clone()
        .unwrap_or_else(|| popover.lifecycle().close_focus_policy().clone());
    let mut focus_config = OverlayFocusScopeConfig::new(effective_content_id.clone());
    focus_config.trap_focus = popover.lifecycle().focus_scope().traps_focus();
    focus_config.loop_focus = popover.lifecycle().focus_scope().loops_focus();
    focus_config.auto_focus_on_open = adapter.auto_focus_on_open_in_scope()
        && popover.lifecycle().focus_scope().autofocus_enabled()
        && !matches!(open_focus_policy, PopoverOpenFocusPolicy::Suppress)
        && !*opened_via_hover.read();
    focus_config.restore_focus_on_close =
        !matches!(close_focus_policy, PopoverCloseFocusPolicy::None);
    focus_config.open_focus_target_id = match &open_focus_policy {
        PopoverOpenFocusPolicy::Target(target) => Some(target.clone()),
        _ => None,
    };
    focus_config.focusable_selector = match &open_focus_policy {
        PopoverOpenFocusPolicy::Selector(selector) => Some(selector.clone()),
        _ => None,
    };
    focus_config.restore_target_id = match &close_focus_policy {
        PopoverCloseFocusPolicy::Trigger => Some(effective_trigger_id),
        PopoverCloseFocusPolicy::Target(target) => Some(target.clone()),
        PopoverCloseFocusPolicy::None => None,
    };
    focus_config.explicit_restore_target =
        matches!(close_focus_policy, PopoverCloseFocusPolicy::Target(_));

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

    let focus_scope = use_overlay_focus_scope_with_host(
        host,
        popover.is_open(),
        focus_config,
        Some(on_open_focus_bridge),
        Some(on_close_focus_bridge),
    );
    if matches!(close_focus_policy, PopoverCloseFocusPolicy::Trigger)
        && let Some(ref active_tid) = handle_active_trigger_id
        && !active_tid.is_empty()
    {
        focus_scope.set_restore_target(Some(active_tid.clone()));
    }

    let state = PopoverRuntimeState {
        open_ctl,
        attached_handle,
        trigger_handle,
        anchor_handle,
        content_handle,
        focus_targets,
        inline_trigger_handles,
        registered_trigger_ids,
        active_inline_trigger_id,
        previous_trigger_id,
        presence,
        floating,
        host_push_guard,
        last_host_push_spec,
        anchor_locked_once,
        dismiss,
        focus_scope,
        hover,
        opened_via_hover,
        last_open,
        pending_open_focus,
        opened_via_keyboard,
        last_dismiss_was_pointer,
        last_dismiss_was_outside_pointer,
        ignore_close_auto_focus,
        handle_trigger_id,
        trigger_id,
        anchor_id,
        virtual_anchor,
        content_id,
        positioner_id,
        close_id,
        title_id,
        description_id,
        branches,
        wrapper_id_override,
        escape_guards,
        keep_mounted,
        side_override,
        align_override,
        side_offset_override,
        align_offset_override,
        avoid_collisions_override,
        collision_boundary_override,
        collision_padding_override,
        collision_avoidance_override,
        arrow_padding_override,
        arrow_dimensions,
        sticky_override,
        hide_when_detached_override,
        custom_anchor_override,
        position_method_override,
        disable_anchor_tracking_override,
        include_arrow_height_override,
        adaptive_origin_override,
        trigger_ownership,
        alive,
        instant_type,
        activation_direction,
        popup_size,
        previous_popup_size,
        viewport_transitioning,
        viewport_transition_delay,
        viewport_ids,
        content_key: content_key_sig,
        open_focus_override,
        open_focus_resolver,
        close_focus_override,
        scroll_lock_override,
        outside_interaction_override,
        prevent_body_pointer_events_override,
        escape_key_down_behavior,
        interact_outside_behavior,
        on_open_auto_focus,
        on_close_auto_focus,
        on_escape_key_down,
        on_pointer_down_outside,
        on_interact_outside,
        on_open_change_complete,
    };

    // Mark pending open focus synchronously on `false -> true` so child PopoverContent/Popup
    // effects always observe it regardless of effect flush order.
    let is_open_now = popover.is_open();
    if is_open_now && !last_open.try_read().map(|v| *v).unwrap_or(false) {
        let mut pf = pending_open_focus;
        let _ = pf.try_write().map(|mut w| *w = true);
        let mut ptr = last_dismiss_was_pointer;
        let _ = ptr.try_write().map(|mut w| *w = false);
        let mut out_ptr = last_dismiss_was_outside_pointer;
        let _ = out_ptr.try_write().map(|mut w| *w = false);
        let mut ig = ignore_close_auto_focus;
        let _ = ig.try_write().map(|mut w| *w = false);
    }

    // Coordinate open->closed focus restoration and post-exit floating/hover cleanup.
    let should_render_now = presence.should_render();
    let is_modal_now = is_modal;
    let default_close_policy = popover.lifecycle().close_focus_policy().clone();
    let simple_close_apply = adapter.restore_close_focus_via_simple_apply();
    use_effect(use_reactive(
        (&is_open_now, &should_render_now),
        move |(open_now, render_now)| {
            let was_open = state.last_open.try_read().map(|g| *g).unwrap_or(false);
            if open_now && !was_open {
                let mut pf = state.pending_open_focus;
                let _ = pf.try_write().map(|mut w| *w = true);
                let mut ptr = state.last_dismiss_was_pointer;
                let _ = ptr.try_write().map(|mut w| *w = false);
                let mut out_ptr = state.last_dismiss_was_outside_pointer;
                let _ = out_ptr.try_write().map(|mut w| *w = false);
                let mut ig = state.ignore_close_auto_focus;
                let _ = ig.try_write().map(|mut w| *w = false);
            } else if !open_now && was_open {
                let mut pf = state.pending_open_focus;
                let _ = pf.try_write().map(|mut w| *w = false);
                let mut kb = state.opened_via_keyboard;
                let _ = kb.try_write().map(|mut w| *w = None);
                let was_pointer = state
                    .last_dismiss_was_pointer
                    .try_read()
                    .map(|g| *g)
                    .unwrap_or(false);
                let was_outside = state
                    .last_dismiss_was_outside_pointer
                    .try_read()
                    .map(|g| *g)
                    .unwrap_or(false);
                let ignore_close = state
                    .ignore_close_auto_focus
                    .try_read()
                    .map(|g| *g)
                    .unwrap_or(false);
                let mut ptr = state.last_dismiss_was_pointer;
                let _ = ptr.try_write().map(|mut w| *w = false);
                let mut out_ptr = state.last_dismiss_was_outside_pointer;
                let _ = out_ptr.try_write().map(|mut w| *w = false);
                let mut ig = state.ignore_close_auto_focus;
                let _ = ig.try_write().map(|mut w| *w = false);

                if !ignore_close {
                    if simple_close_apply {
                        state.focus_scope.apply_close_focus(was_pointer);
                    } else {
                        let policy = state
                            .close_focus_override
                            .try_peek()
                            .ok()
                            .and_then(|o| o.clone())
                            .unwrap_or_else(|| default_close_policy.clone());
                        if !matches!(policy, PopoverCloseFocusPolicy::None) {
                            let mode = if was_outside && !is_modal_now && was_pointer {
                                FocusReturnMode::Later
                            } else {
                                FocusReturnMode::Immediate
                            };
                            state.focus_scope.apply_close_focus_with_options(
                                was_pointer,
                                mode,
                                None,
                                None,
                            );
                        }
                    }
                }
            }

            if was_open != open_now {
                let mut lo = state.last_open;
                let _ = lo.try_write().map(|mut w| *w = open_now);
            }

            if !open_now && !render_now {
                if was_open || state.hover.opened_via_hover() {
                    state.hover.record_close();
                }
                let mut own = state.trigger_ownership;
                let _ = own.try_write().map(|mut w| w.reset_on_unmount());
                state.viewport_transition_delay.cancel();
                let mut ovh = state.opened_via_hover;
                if ovh.try_peek().is_ok_and(|v| *v)
                    && let Ok(mut w) = ovh.try_write()
                {
                    *w = false;
                }
                let mut ps = state.popup_size;
                if ps.try_peek().is_ok_and(|v| v.is_some())
                    && let Ok(mut w) = ps.try_write()
                {
                    *w = None;
                }
                let mut pps = state.previous_popup_size;
                if pps.try_peek().is_ok_and(|v| v.is_some())
                    && let Ok(mut w) = pps.try_write()
                {
                    *w = None;
                }
                let mut vt = state.viewport_transitioning;
                if vt.try_peek().is_ok_and(|v| *v)
                    && let Ok(mut w) = vt.try_write()
                {
                    *w = false;
                }
                let mut ad = state.activation_direction;
                if ad.try_peek().is_ok_and(|v| v.is_some())
                    && let Ok(mut w) = ad.try_write()
                {
                    *w = None;
                }
                let mut pt = state.previous_trigger_id;
                if pt.try_peek().is_ok_and(|v| v.is_some())
                    && let Ok(mut w) = pt.try_write()
                {
                    *w = None;
                }
                let mut it = state.instant_type;
                if it.try_peek().is_ok_and(|v| v.is_some())
                    && let Ok(mut w) = it.try_write()
                {
                    *w = None;
                }
                let mut ch = state.content_handle;
                if ch.try_peek().is_ok_and(|h| h.is_some())
                    && let Ok(mut w) = ch.try_write()
                {
                    *w = None;
                }
                state.floating.clear();
                state.host_push_guard.clear();
                let mut lhps = state.last_host_push_spec;
                let _ = lhps.try_write().map(|mut w| *w = None);
                let mut alo = state.anchor_locked_once;
                let _ = alo.try_write().map(|mut w| *w = false);
            } else if !open_now && was_open {
                state.hover.record_close();
                state.viewport_transition_delay.cancel();
                let mut ovh = state.opened_via_hover;
                if ovh.try_peek().is_ok_and(|v| *v)
                    && let Ok(mut w) = ovh.try_write()
                {
                    *w = false;
                }
            }
        },
    ));

    let runtime = PopoverRuntime {
        popover,
        on_open_change: on_open_change_slot,
        host,
        adapter,
        state,
    };
    runtime.sync_host_push_floating();
    runtime
}

impl PopoverRuntime {
    pub const fn host(&self) -> HostHandle {
        self.host
    }

    pub fn popover(&self) -> &Popover {
        &self.popover
    }

    pub const fn is_open(&self) -> bool {
        self.popover.is_open()
    }

    pub fn data_state(&self) -> DataState {
        self.popover.data_state()
    }

    pub fn relationships(&self) -> &PopoverRelationships {
        self.popover.relationships()
    }

    pub fn lifecycle(&self) -> &PopoverLifecycle {
        self.popover.lifecycle()
    }

    pub fn root(&self) -> PopoverRootAttributes {
        self.popover.root()
    }

    pub fn trigger(&self) -> PopoverTriggerAttributes {
        let mut attrs = self.popover.trigger();
        let content_id = self
            .state
            .content_id
            .read()
            .clone()
            .unwrap_or_else(|| self.relationships().content_id().to_string());
        attrs.target_content_id = content_id.clone();
        attrs.aria_controls = if self.is_open() || self.should_render_content() {
            Some(content_id)
        } else {
            None
        };
        attrs
    }

    pub fn anchor(&self) -> PopoverAnchorAttributes {
        self.popover.anchor()
    }

    pub fn portal(&self) -> PopoverPortalAttributes {
        self.popover.portal()
    }

    pub fn backdrop(&self) -> PopoverBackdropAttributes {
        self.popover.backdrop()
    }

    pub fn positioner(&self) -> PopoverPositionerAttributes {
        let mut attrs = self.popover.positioner();
        if let Some(placement) = self.placement() {
            attrs.data_side = placement.side().as_str();
            attrs.data_align = placement.align().as_str();
            attrs.anchor_hidden = placement.reference_hidden();
        } else {
            if let Some(side) = *self.state.side_override.read() {
                attrs.data_side = side.as_str();
            }
            if let Some(align) = *self.state.align_override.read() {
                attrs.data_align = align.as_str();
            }
        }
        attrs
    }

    pub fn popup(&self) -> PopoverPopupAttributes {
        let mut attrs = self.popover.popup();
        if let Some(placement) = self.placement() {
            attrs.data_side = placement.side().as_str();
            attrs.data_align = placement.align().as_str();
        } else {
            if let Some(side) = *self.state.side_override.read() {
                attrs.data_side = side.as_str();
            }
            if let Some(align) = *self.state.align_override.read() {
                attrs.data_align = align.as_str();
            }
        }
        attrs
    }

    pub fn viewport(&self) -> PopoverViewportAttributes {
        self.popover.viewport()
    }

    pub fn content(&self) -> PopoverContentAttributes {
        let mut content = self.popover.content();
        if let Some(placement) = self.placement() {
            content.data_side = placement.side().as_str();
            content.data_align = placement.align().as_str();
        } else {
            if let Some(side) = *self.state.side_override.read() {
                content.data_side = side.as_str();
            }
            if let Some(align) = *self.state.align_override.read() {
                content.data_align = align.as_str();
            }
        }
        content
    }

    pub fn arrow(&self) -> PopoverArrowAttributes {
        let mut arrow = self.popover.arrow();
        if let Some(placement) = self.placement() {
            arrow.data_side = placement.side().as_str();
            arrow.data_align = placement.align().as_str();
            arrow.uncentered = placement.arrow().uncentered();
        } else {
            if let Some(side) = *self.state.side_override.read() {
                arrow.data_side = side.as_str();
            }
            if let Some(align) = *self.state.align_override.read() {
                arrow.data_align = align.as_str();
            }
        }
        arrow
    }

    pub fn close(&self) -> PopoverCloseAttributes {
        self.popover.close()
    }

    pub fn title(&self) -> PopoverTitleAttributes {
        self.popover.title()
    }

    pub fn description(&self) -> PopoverDescriptionAttributes {
        self.popover.description()
    }

    pub fn content_element_id(&self) -> String {
        effective_content_id(&self.popover, self.state)
    }

    pub fn effective_trigger_id(&self) -> String {
        effective_trigger_id(&self.popover, self.state)
    }

    pub fn trigger_id(&self) -> String {
        self.effective_trigger_id()
    }

    pub fn anchor_id(&self) -> Option<String> {
        self.state.anchor_id.cloned()
    }

    pub fn content_id(&self) -> String {
        self.content_element_id()
    }

    pub fn arrow_id(&self) -> String {
        self.state
            .floating
            .arrow_id()
            .unwrap_or_else(|| self.relationships().arrow_id().to_owned())
    }

    pub fn close_id(&self) -> String {
        self.state
            .close_id
            .try_peek()
            .ok()
            .and_then(|g| g.clone())
            .unwrap_or_else(|| self.relationships().close_id().to_owned())
    }

    pub fn title_id(&self) -> Option<String> {
        self.state.title_id.cloned()
    }

    pub fn description_id(&self) -> Option<String> {
        self.state.description_id.cloned()
    }

    pub fn effective_wrapper_id(&self) -> String {
        self.state
            .positioner_id
            .try_peek()
            .ok()
            .and_then(|g| g.clone())
            .filter(|id| !id.is_empty())
            .or_else(|| {
                self.state
                    .wrapper_id_override
                    .try_peek()
                    .ok()
                    .and_then(|g| g.clone())
            })
            .unwrap_or_else(|| format!("{}-wrapper", self.content_element_id()))
    }

    pub fn is_alive(&self) -> bool {
        self.state.alive.try_read().is_ok_and(|g| *g)
    }

    pub fn is_live_open(&self) -> bool {
        self.state
            .open_ctl
            .and_then(|ctl| ctl.try_peek_cloned())
            .unwrap_or_else(|| {
                self.state
                    .last_open
                    .try_read()
                    .map(|g| *g)
                    .unwrap_or_else(|_| self.popover.is_open())
            })
    }

    pub fn set_attached_handle(&self, handle: Option<(AnyPopoverHandle, String)>) {
        let lane_id = self.host.lane_id();
        let mut slot = self.state.attached_handle;
        let prev = slot.try_read().ok().and_then(|g| g.clone());
        if let Some((ref prev_h, ref prev_id)) = prev {
            unregister_detached_popover_runtime(lane_id, prev_h, prev_id);
        }
        let _ = slot.try_write().map(|mut w| *w = handle.clone());
        if let Some((next_h, next_id)) = handle {
            register_detached_popover_runtime(lane_id, next_h, next_id, self.clone());
        }
    }

    pub fn set_restore_focus_target(&self, target: Option<String>) {
        self.state.focus_scope.set_restore_target(target);
    }

    pub fn floating_handle(&self) -> FloatingHandle {
        self.state.floating
    }

    pub fn unprefixed_css_custom_properties(&self) -> String {
        self.state.floating.unprefixed_css_custom_properties()
    }

    pub fn unprefixed_positioner_size_css_properties(&self) -> String {
        self.state
            .floating
            .unprefixed_positioner_size_css_properties()
    }

    pub fn is_opened_via_hover(&self) -> bool {
        *self.state.opened_via_hover.read()
    }

    pub fn set_opened_via_hover(&self, via_hover: bool) {
        self.state.hover.set_opened_via_hover(via_hover);
        let mut sig = self.state.opened_via_hover;
        sync_signal(&mut sig, via_hover);
    }

    pub fn cancel_hover_timers(&self) {
        self.state.hover.cancel_all();
    }

    pub fn clear_stick_if_open(&self) {
        let mut own = self.state.trigger_ownership;
        if let Ok(mut w) = own.try_write() {
            w.clear_stick_if_open();
        }
    }

    pub fn record_hover_open(&self, trigger_id: Option<&str>) {
        let mut own = self.state.trigger_ownership;
        if let Ok(mut w) = own.try_write() {
            w.record_open_change(true, trigger_id, true);
        }
        self.state
            .hover
            .record_hover_open(POPOVER_PATIENT_CLICK_THRESHOLD_MS);
        let mut sig = self.state.opened_via_hover;
        sync_signal(&mut sig, true);
    }

    pub fn record_click_open(&self, trigger_id: Option<&str>) {
        let mut own = self.state.trigger_ownership;
        if let Ok(mut w) = own.try_write() {
            w.record_open_change(true, trigger_id, false);
            w.clear_stick_if_open();
        }
        self.state.hover.record_click_open();
        let mut sig = self.state.opened_via_hover;
        sync_signal(&mut sig, false);
    }

    pub fn should_stick_and_promote_on_trigger_press(&self, trigger_id: &str) -> bool {
        if !self.is_live_open() || !self.is_opened_via_hover() {
            return false;
        }
        let inline_count = self
            .state
            .registered_trigger_ids
            .try_peek()
            .map(|list| list.len())
            .unwrap_or(0);
        let handle_count = self
            .state
            .attached_handle
            .try_read()
            .ok()
            .and_then(|h| {
                h.as_ref()
                    .map(|(handle, _)| handle.registered_trigger_ids().len())
            })
            .unwrap_or(0);
        let trigger_count = inline_count.max(handle_count).max(1);
        let mut own = self.state.trigger_ownership;
        let can_promote = own
            .try_write()
            .map(|mut w| {
                w.set_trigger_count(trigger_count);
                let owns = w.trigger_owns_open_popup_or_is_only_trigger(true, Some(trigger_id));
                owns && w.stick_if_open && w.next_open_on_trigger_press(true, trigger_id, true, false)
            })
            .unwrap_or(false);
        if !can_promote {
            return false;
        }
        let promoted = self
            .state
            .hover
            .check_patient_click_promotion(POPOVER_PATIENT_CLICK_THRESHOLD_MS);
        self.clear_stick_if_open();
        if promoted {
            let mut sig = self.state.opened_via_hover;
            sync_signal(&mut sig, false);
        }
        promoted
    }

    pub fn schedule_hover_open(
        &self,
        delay_ms: u64,
        close_delay_ms: u64,
        on_open: impl FnOnce() + 'static,
    ) {
        self.schedule_hover_open_for_trigger(None, delay_ms, close_delay_ms, on_open);
    }

    pub fn schedule_hover_open_for_trigger(
        &self,
        trigger_id: Option<String>,
        delay_ms: u64,
        close_delay_ms: u64,
        on_open: impl FnOnce() + 'static,
    ) {
        self.state.hover.set_close_delay_ms(close_delay_ms);
        if self.is_live_open() {
            let same_trigger = trigger_id.as_deref().is_none_or(|tid| {
                self.is_opened_by_inline_trigger(tid)
                    || self
                        .state
                        .attached_handle
                        .try_read()
                        .ok()
                        .and_then(|h| {
                            h.as_ref()
                                .map(|(handle, _)| handle.is_opened_by_trigger(tid))
                        })
                        .unwrap_or(false)
            });
            if same_trigger || !self.is_opened_via_hover() {
                self.state.hover.on_popup_enter();
                return;
            }
        }
        let rt = self.clone();
        self.state
            .hover
            .schedule_open(delay_ms, close_delay_ms, false, move || {
                if rt.is_live_open() && !rt.is_opened_via_hover() {
                    return;
                }
                rt.record_hover_open(trigger_id.as_deref());
                on_open();
            });
    }

    pub fn schedule_hover_close(&self, close_delay_ms: u64, on_close: impl FnOnce() + 'static) {
        if !self.is_opened_via_hover() {
            self.state.hover.set_close_delay_ms(close_delay_ms);
            return;
        }
        let rt_veto = self.clone();
        self.state.hover.on_trigger_leave(
            "",
            "",
            Point2D::new(0.0, 0.0),
            &[],
            HoverCorridorOptions::default(),
            close_delay_ms,
            move || !rt_veto.is_opened_via_hover(),
            on_close,
        );
    }

    pub fn on_trigger_hover_leave(
        &self,
        trigger_id: &str,
        exit_point: Point2D,
        close_delay_ms: u64,
        on_close: impl FnOnce() + 'static,
    ) {
        if !self.is_live_open() || !self.is_opened_via_hover() {
            self.state.hover.cancel_all();
            self.state.hover.set_close_delay_ms(close_delay_ms);
            return;
        }
        let popup_id = effective_content_id(&self.popover, self.state);
        let rt_veto = self.clone();
        self.state.hover.on_trigger_leave(
            trigger_id,
            &popup_id,
            exit_point,
            &[],
            HoverCorridorOptions {
                padding: Some(DEFAULT_GRACE_PADDING),
                require_intent: true,
                stall_timeout_ms: Some(POPOVER_HOVER_GRACE_STALL_TIMEOUT_MS),
            },
            close_delay_ms,
            move || !rt_veto.is_live_open() || !rt_veto.is_opened_via_hover(),
            on_close,
        );
    }

    pub fn on_popup_hover_enter(&self) {
        self.state.hover.on_popup_enter();
    }

    pub fn set_ignore_close_auto_focus(&self, ignore: bool) {
        let mut ig = self.state.ignore_close_auto_focus;
        let _ = ig.try_write().map(|mut w| *w = ignore);
    }

    pub fn on_popup_hover_leave(&self, exit_point: Point2D) {
        if !self.is_live_open() || !self.is_opened_via_hover() {
            return;
        }
        let close_delay_ms = self.state.hover.close_delay_ms();
        let trigger_id = effective_trigger_id(&self.popover, self.state);
        let popup_id = effective_content_id(&self.popover, self.state);
        let rt_veto = self.clone();
        let rt_close = self.clone();
        self.state.hover.on_popup_leave(
            &trigger_id,
            &popup_id,
            exit_point,
            HoverCorridorOptions {
                padding: Some(DEFAULT_GRACE_PADDING),
                require_intent: true,
                stall_timeout_ms: Some(POPOVER_HOVER_GRACE_STALL_TIMEOUT_MS),
            },
            close_delay_ms,
            move || !rt_veto.is_live_open() || !rt_veto.is_opened_via_hover(),
            move || {
                if !rt_close.is_live_open() || !rt_close.is_opened_via_hover() {
                    return;
                }
                rt_close.set_ignore_close_auto_focus(true);
                rt_close.request_state_with_context(
                    PopoverStateRequest::Close,
                    ChangeContext::new(ChangeReason::Close, ChangeSource::Mouse),
                );
            },
        );
    }

    pub fn data_instant(&self) -> Option<&'static str> {
        let raw = *self.state.instant_type.read();
        raw.and_then(|t| t.resolve_for_open(self.is_open()))
            .map(PopoverInstantType::as_str)
    }

    pub fn set_instant_type(&self, instant: Option<PopoverInstantType>) {
        let mut sig = self.state.instant_type;
        sync_signal(&mut sig, instant);
    }

    pub fn popup_size(&self) -> Option<(f32, f32)> {
        *self.state.popup_size.read()
    }

    pub fn previous_popup_size(&self) -> Option<(f32, f32)> {
        *self.state.previous_popup_size.read()
    }

    pub fn clear_popup_size(&self) {
        let mut sig = self.state.popup_size;
        sync_signal(&mut sig, None);
    }

    pub fn content_key(&self) -> String {
        self.state.content_key.read().clone()
    }

    pub fn floating_readiness(&self) -> FloatingReadiness {
        self.state.floating.readiness()
    }

    pub fn register_viewport_ids(&self, current_id: String, previous_id: String) {
        let mut sig = self.state.viewport_ids;
        sync_signal(&mut sig, Some((current_id, previous_id)));
    }

    pub fn unregister_viewport_ids(&self) {
        let mut sig = self.state.viewport_ids;
        sync_signal(&mut sig, None);
    }

    pub fn set_viewport_transitioning(&self, transitioning: bool) {
        let mut sig = self.state.viewport_transitioning;
        sync_signal(&mut sig, transitioning);
    }

    pub fn activation_direction(&self) -> Option<String> {
        self.state.activation_direction.read().clone()
    }

    pub fn is_viewport_transitioning(&self) -> bool {
        *self.state.viewport_transitioning.read()
    }

    pub fn register_positioner_id(&self, id: impl Into<String>) {
        let id = id.into();
        if id.is_empty() {
            return;
        }
        let mut sig = self.state.positioner_id;
        sync_signal(&mut sig, Some(id));
        self.sync_host_push_floating();
    }

    pub fn unregister_positioner_id(&self, id: &str) {
        let mut sig = self.state.positioner_id;
        if sig.try_peek().is_ok_and(|c| c.as_deref() == Some(id))
            && let Ok(mut w) = sig.try_write()
        {
            *w = None;
        }
        if self.adapter.floating_update_mode() == FloatingUpdateMode::HostPush {
            self.state.host_push_guard.clear();
            let mut lhps = self.state.last_host_push_spec;
            let _ = lhps.try_write().map(|mut w| *w = None);
        }
    }

    pub fn sync_host_push_floating(&self) {
        if self.adapter.floating_update_mode() != FloatingUpdateMode::HostPush {
            return;
        }
        let open_now = self
            .state
            .open_ctl
            .and_then(|ctl| ctl.try_peek_cloned())
            .unwrap_or_else(|| self.popover.is_open());
        if !open_now && !self.is_exiting() {
            self.state.host_push_guard.clear();
            let mut lhps = self.state.last_host_push_spec;
            let _ = lhps.try_write().map(|mut w| *w = None);
            let mut alo = self.state.anchor_locked_once;
            let _ = alo.try_write().map(|mut w| *w = false);
            return;
        }
        let disable_tracking = self
            .state
            .disable_anchor_tracking_override
            .try_peek()
            .is_ok_and(|v| *v);
        if disable_tracking
            && self
                .state
                .anchor_locked_once
                .try_read()
                .is_ok_and(|v| *v)
        {
            self.state.host_push_guard.clear();
            return;
        }
        let registered_positioner_id = self
            .state
            .positioner_id
            .try_peek()
            .ok()
            .and_then(|g| g.clone())
            .filter(|id| !id.is_empty());
        let wrapper_id = registered_positioner_id.clone().or_else(|| {
            self.state
                .wrapper_id_override
                .try_peek()
                .ok()
                .and_then(|g| g.clone())
                .filter(|id| !id.is_empty())
        });
        let Some(wrapper_id) = wrapper_id else {
            return;
        };

        let effective_content = effective_content_id(&self.popover, self.state);
        let effective_trigger = effective_trigger_id(&self.popover, self.state);
        let custom_anchor = self
            .state
            .custom_anchor_override
            .try_peek()
            .ok()
            .and_then(|g| g.clone())
            .filter(|id| !id.is_empty());
        let effective_anchor_id = if let Some(custom_id) = custom_anchor {
            custom_id
        } else if let Some(registered_anchor_id) = self
            .state
            .anchor_id
            .try_peek()
            .ok()
            .and_then(|g| g.clone())
            .filter(|id| !id.is_empty())
        {
            registered_anchor_id
        } else if self
            .state
            .anchor_handle
            .try_peek()
            .is_ok_and(|h| h.is_some())
        {
            self.popover.relationships().anchor_id().to_owned()
        } else {
            effective_trigger
        };
        let floating_content_target_id = if self.adapter.use_positioner_as_floating_content_id() {
            registered_positioner_id.unwrap_or_else(|| effective_content.clone())
        } else {
            effective_content
        };
        let arrow_id = self.arrow_id();
        let arrow_dims = self
            .state
            .arrow_dimensions
            .try_peek()
            .map(|d| *d)
            .unwrap_or((10.0, 5.0));

        let floating_cfg = self.popover.lifecycle().floating();
        let mut spec = FloatingMonitorSpec::new_with_host(
            self.host,
            effective_anchor_id,
            &floating_content_target_id,
        );
        spec.wrapper_id = Some(wrapper_id);
        spec.position_method = self
            .host
            .overlay_floating()
            .resolve_effective_position_method(
                self.state
                    .position_method_override
                    .try_peek()
                    .ok()
                    .and_then(|v| *v),
            );
        spec.arrow_id = Some(arrow_id.clone());
        spec.boundary_id = self
            .state
            .collision_boundary_override
            .try_peek()
            .ok()
            .and_then(|v| v.clone());
        spec.side = self
            .state
            .side_override
            .try_peek()
            .ok()
            .and_then(|v| *v)
            .unwrap_or_else(|| floating_cfg.side());
        spec.align = self
            .state
            .align_override
            .try_peek()
            .ok()
            .and_then(|v| *v)
            .unwrap_or_else(|| floating_cfg.align());
        spec.direction = floating_cfg.direction();
        spec.side_offset = self
            .state
            .side_offset_override
            .try_peek()
            .ok()
            .and_then(|v| *v)
            .unwrap_or_else(|| floating_cfg.side_offset());
        spec.align_offset = self
            .state
            .align_offset_override
            .try_peek()
            .ok()
            .and_then(|v| *v)
            .unwrap_or_else(|| floating_cfg.align_offset());
        spec.avoid_collisions = self
            .state
            .avoid_collisions_override
            .try_peek()
            .ok()
            .and_then(|v| *v)
            .unwrap_or_else(|| floating_cfg.avoid_collisions());
        spec.collision_padding = self
            .state
            .collision_padding_override
            .try_peek()
            .ok()
            .and_then(|v| *v)
            .unwrap_or_else(|| floating_cfg.collision_padding());
        spec.collision_avoidance = self
            .state
            .collision_avoidance_override
            .try_peek()
            .ok()
            .and_then(|v| *v);
        spec.arrow_padding = self
            .state
            .arrow_padding_override
            .try_peek()
            .ok()
            .and_then(|v| *v)
            .unwrap_or_else(|| floating_cfg.arrow_padding());
        spec.hide_when_detached = self
            .state
            .hide_when_detached_override
            .try_peek()
            .ok()
            .and_then(|v| *v)
            .unwrap_or_else(|| floating_cfg.hide_when_detached());
        spec.sticky = self
            .state
            .sticky_override
            .try_peek()
            .ok()
            .and_then(|v| *v)
            .unwrap_or_else(|| floating_cfg.sticky())
            == StickyStrategy::Always;
        spec.namespace = Some(POPOVER_GEOMETRY_NAMESPACE.to_owned());
        spec.emit_unprefixed_vars = true;
        spec.adaptive_origin = self
            .state
            .adaptive_origin_override
            .try_peek()
            .is_ok_and(|v| *v);
        spec.include_arrow_height_in_offset = self
            .state
            .include_arrow_height_override
            .try_peek()
            .ok()
            .and_then(|v| *v)
            .unwrap_or(true);
        spec.update_mode = FloatingUpdateMode::HostPush;
        spec.arrow_dimensions = Some(arrow_dims);
        if let Some(rect) = self.state.virtual_anchor.try_peek().ok().and_then(|v| *v) {
            spec.virtual_anchor = Some((rect.x(), rect.y(), rect.width(), rect.height(), None));
        }

        if self
            .state
            .last_host_push_spec
            .try_read()
            .is_ok_and(|prev| prev.as_ref() == Some(&spec))
            && self.state.host_push_guard.is_armed()
        {
            return;
        }
        let mut lhps = self.state.last_host_push_spec;
        let _ = lhps.try_write().map(|mut w| *w = Some(spec.clone()));

        let host = self.host;
        let floating = self.state.floating;
        let alive = self.state.alive;
        let guard_slot = self.state.host_push_guard;
        let disable_tracking_sig = self.state.disable_anchor_tracking_override;
        let anchor_locked_once = self.state.anchor_locked_once;
        let runtime = dioxus::core::Runtime::try_current();
        guard_slot.arm_with(move |expected_gen| {
            let rt_resolved = runtime.clone();
            host.overlay_floating().start_auto_update(
                &spec,
                (!arrow_id.is_empty()).then_some(arrow_id.as_str()),
                Rc::new(|_| {}),
                Rc::new(move |placement| {
                    let _rt_guard = rt_resolved
                        .as_ref()
                        .map(|rt| dioxus::core::RuntimeGuard::new(rt.clone()));
                    if !alive.try_read().is_ok_and(|a| *a)
                        || guard_slot.generation() != expected_gen
                    {
                        return;
                    }
                    let is_ready = floating.apply_placement(placement);
                    if is_ready && disable_tracking_sig.try_peek().is_ok_and(|v| *v) {
                        let mut alo = anchor_locked_once;
                        let _ = alo.try_write().map(|mut w| *w = true);
                    }
                }),
            )
        });
    }

    pub fn capture_positioner(&self, mounted: PopoverMountedHandle) {
        self.state.floating.capture_content(mounted);
    }

    #[allow(clippy::too_many_arguments)]
    pub fn set_positioner_overrides(
        &self,
        side: Option<PlacementSide>,
        align: Option<PlacementAlign>,
        side_offset: Option<f32>,
        align_offset: Option<f32>,
        avoid_collisions: Option<bool>,
        collision_boundary: Option<String>,
        collision_padding: Option<f32>,
        collision_avoidance: Option<FloatingCollisionAvoidance>,
        arrow_padding: Option<f32>,
        sticky: Option<StickyStrategy>,
        hide_when_detached: Option<bool>,
        custom_anchor: Option<String>,
        position_method: Option<FloatingPositionMethod>,
        disable_anchor_tracking: bool,
        adaptive_origin: bool,
        include_arrow_height_in_offset: Option<bool>,
    ) {
        self.set_content_placement_overrides(
            side,
            align,
            side_offset,
            align_offset,
            avoid_collisions,
            collision_boundary,
            collision_padding,
            arrow_padding,
            sticky,
            hide_when_detached,
            custom_anchor,
        );
        self.set_position_method_override(position_method);
        let mut ca = self.state.collision_avoidance_override;
        sync_signal(&mut ca, collision_avoidance);
        let mut dat = self.state.disable_anchor_tracking_override;
        sync_signal(&mut dat, disable_anchor_tracking);
        let mut ao = self.state.adaptive_origin_override;
        sync_signal(&mut ao, adaptive_origin);
        let mut iah = self.state.include_arrow_height_override;
        sync_signal(&mut iah, include_arrow_height_in_offset);
        self.sync_host_push_floating();
    }

    pub fn clear_positioner_overrides(&self) {
        self.set_positioner_overrides(
            None, None, None, None, None, None, None, None, None, None, None, None, None, false,
            false, None,
        );
    }

    pub fn register_inline_trigger(&self, id: impl Into<String>) {
        let id = id.into();
        if id.is_empty() {
            return;
        }
        let mut list = self.state.registered_trigger_ids;
        let already = list
            .try_peek()
            .is_ok_and(|items| items.iter().any(|existing| existing == &id));
        if !already
            && let Ok(mut w) = list.try_write()
        {
            w.push(id.clone());
        }
        let mut tid = self.state.trigger_id;
        if tid.try_peek().is_ok_and(|cur| cur.is_none()) {
            sync_signal(&mut tid, Some(id));
        }
        self.sync_host_push_floating();
    }

    pub fn unregister_inline_trigger(&self, id: &str) {
        let mut list = self.state.registered_trigger_ids;
        if list
            .try_peek()
            .is_ok_and(|items| items.iter().any(|existing| existing == id))
            && let Ok(mut w) = list.try_write()
        {
            w.retain(|existing| existing != id);
        }
        let mut handles = self.state.inline_trigger_handles;
        if handles.try_peek().is_ok_and(|map| map.contains_key(id))
            && let Ok(mut w) = handles.try_write()
        {
            w.remove(id);
        }
        let mut active = self.state.active_inline_trigger_id;
        if active.try_peek().is_ok_and(|cur| cur.as_deref() == Some(id))
            && let Ok(mut w) = active.try_write()
        {
            *w = None;
        }
        self.unregister_trigger_id(id);
    }

    pub fn capture_inline_trigger(&self, id: &str, mounted: PopoverMountedHandle) {
        let mut handles = self.state.inline_trigger_handles;
        if let Ok(mut map) = handles.try_write() {
            map.insert(id.to_owned(), mounted.clone());
        }
        self.capture_focus_target(id.to_owned(), mounted.clone());
        let active_id = effective_trigger_id(&self.popover, self.state);
        let is_first_or_active = active_id == id
            || self
                .state
                .trigger_handle
                .try_peek()
                .is_ok_and(|h| h.is_none());
        if is_first_or_active {
            let mut trigger_handle = self.state.trigger_handle;
            let _ = trigger_handle
                .try_write()
                .map(|mut w| *w = Some(mounted.clone()));
            if self
                .state
                .anchor_handle
                .try_peek()
                .is_ok_and(|a| a.is_none())
            {
                self.state.floating.capture_anchor(mounted);
            }
        }
    }

    pub fn activate_inline_trigger(&self, id: &str) {
        let mut active = self.state.active_inline_trigger_id;
        sync_signal(&mut active, Some(id.to_owned()));
        let mut tid = self.state.trigger_id;
        sync_signal(&mut tid, Some(id.to_owned()));
        if let Some(mounted) = self
            .state
            .inline_trigger_handles
            .try_peek()
            .ok()
            .and_then(|map| map.get(id).cloned())
        {
            let mut trigger_handle = self.state.trigger_handle;
            let _ = trigger_handle
                .try_write()
                .map(|mut w| *w = Some(mounted.clone()));
            if self
                .state
                .anchor_handle
                .try_peek()
                .is_ok_and(|a| a.is_none())
            {
                self.state.floating.capture_anchor(mounted);
            }
        }
        self.sync_host_push_floating();
    }

    pub fn is_opened_by_inline_trigger(&self, id: &str) -> bool {
        if !self.is_open() {
            return false;
        }
        let active = self.state.active_inline_trigger_id.read();
        if let Some(ref active_id) = *active {
            active_id == id
        } else {
            let count = self.state.registered_trigger_ids.read().len();
            count <= 1 || self.state.trigger_id.read().as_deref() == Some(id)
        }
    }

    pub fn inline_trigger_count(&self) -> usize {
        self.state.registered_trigger_ids.read().len()
    }

    pub fn should_render_portal(&self) -> bool {
        self.state.presence.should_render()
    }

    pub fn should_render_content(&self) -> bool {
        self.state.presence.should_render()
    }

    pub fn presence_state(&self) -> PresenceState {
        self.state.presence.state()
    }

    pub fn is_exiting(&self) -> bool {
        matches!(self.state.presence.state(), PresenceState::Suspended)
    }

    pub fn data_starting_style(&self) -> Option<&'static str> {
        self.state.presence.data_starting_style()
    }

    pub fn data_ending_style(&self) -> Option<&'static str> {
        self.state.presence.data_ending_style()
    }

    pub fn is_hidden(&self) -> bool {
        self.state.presence.is_hidden()
    }

    pub fn set_keep_mounted(&self, keep_mounted: bool) {
        let mut sig = self.state.keep_mounted;
        sync_signal(&mut sig, keep_mounted);
    }

    pub fn set_custom_anchor(&self, custom_anchor: Option<String>) {
        let mut sig = self.state.custom_anchor_override;
        sync_signal(&mut sig, custom_anchor);
        self.sync_host_push_floating();
    }

    pub fn set_virtual_anchor(&self, rect: Option<Rect>) {
        let mut sig = self.state.virtual_anchor;
        sync_signal(&mut sig, rect);
        self.sync_host_push_floating();
    }

    pub fn set_arrow_padding_override(&self, arrow_padding: Option<f32>) {
        let mut sig = self.state.arrow_padding_override;
        sync_signal(&mut sig, arrow_padding);
        self.sync_host_push_floating();
    }

    pub fn set_arrow_dimensions(&self, width: f32, height: f32) {
        let mut dimensions = self.state.arrow_dimensions;
        sync_signal(&mut dimensions, (width, height));
        self.sync_host_push_floating();
    }

    pub fn effective_arrow_padding(&self) -> f32 {
        (*self.state.arrow_padding_override.read())
            .unwrap_or_else(|| self.popover.lifecycle().floating().arrow_padding())
    }

    pub fn geometry_vars(&self, anchor: Rect, content: Size) -> GeometryVars {
        self.popover.geometry_vars(anchor, content)
    }

    pub fn content_readiness(&self) -> FloatingReadiness {
        self.state.floating.readiness()
    }

    pub fn content_positioning_state(&self) -> &'static str {
        self.content_readiness().positioning_state()
    }

    pub fn content_css_variables(&self) -> Vec<(String, String)> {
        self.placement()
            .map(|placement| popover_content_css_variables(placement.geometry()))
            .unwrap_or_default()
    }

    pub fn content_css_custom_properties(&self) -> String {
        let vars = self.content_css_variables();
        let prefixed = if vars.is_empty() {
            String::new()
        } else {
            serialize_css_custom_properties(&vars)
        };
        let unprefixed = self.unprefixed_css_custom_properties();
        if prefixed.is_empty() {
            unprefixed
        } else if unprefixed.is_empty() {
            prefixed
        } else {
            format!("{prefixed} {unprefixed}")
        }
    }

    pub fn wrapper_style(&self) -> String {
        self.state.floating.wrapper_style()
    }

    pub fn clear_content_z_index(&self) {
        self.state.floating.clear_z_index();
    }

    pub fn trigger_handle(&self) -> Option<PopoverMountedHandle> {
        self.state.trigger_handle.cloned()
    }

    pub fn anchor_handle(&self) -> Option<PopoverMountedHandle> {
        self.state.anchor_handle.cloned()
    }

    pub fn content_handle(&self) -> Option<PopoverMountedHandle> {
        self.state.content_handle.cloned()
    }

    pub fn placement(&self) -> Option<FloatingPlacement> {
        self.state.floating.placement()
    }

    pub fn mounted_focus_target(&self, id: &str) -> Option<PopoverMountedHandle> {
        self.state
            .focus_targets
            .with_peek(|targets| targets.get(id).cloned())
    }

    pub fn request_state(&self, request: impl Into<PopoverStateRequest>) -> bool {
        self.request_state_with_context(
            request.into(),
            ChangeContext::new(ChangeReason::Programmatic, ChangeSource::Programmatic),
        )
    }

    pub fn request_state_with_context(
        &self,
        request: PopoverStateRequest,
        ctx: ChangeContext,
    ) -> bool {
        let next_open = request.next_open(self.is_open());
        if next_open != self.is_open() {
            let change_event = ChangeEvent::new(next_open, ctx);
            if propose_popover_open(
                self.state.open_ctl,
                self.on_open_change,
                next_open,
                &change_event,
            ) {
                return next_open;
            }
            return self.is_open();
        }
        next_open
    }

    pub fn set_open(&self, open: bool) {
        let ctx = ChangeContext::new(
            if open {
                ChangeReason::Open
            } else {
                ChangeReason::Close
            },
            ChangeSource::Programmatic,
        );
        self.set_open_with_context(open, ctx);
    }

    pub fn set_open_with_context(&self, open: bool, ctx: ChangeContext) {
        let request = if open {
            PopoverStateRequest::Open
        } else {
            PopoverStateRequest::Close
        };
        let _ = self.request_state_with_context(request, ctx);
    }

    pub fn notify_open_trigger_switch_with_context(&self, ctx: ChangeContext) -> bool {
        let change_event = ChangeEvent::new(true, ctx);
        if let Some(ctl) = self.state.open_ctl {
            ctl.set_by_with_event(true, &change_event, |_, _| false)
                .is_accepted()
        } else {
            if let Ok(cb) = self.on_open_change.try_read().map(|g| Rc::clone(&*g)) {
                cb(true);
            }
            true
        }
    }

    pub fn open(&self) {
        self.request_state(PopoverStateRequest::Open);
    }

    pub fn close_now(&self) {
        self.request_state(PopoverStateRequest::Close);
    }

    pub fn toggle(&self) {
        self.request_state(PopoverStateRequest::Toggle);
    }

    pub fn set_trigger_id(&self, id: impl Into<String>) {
        self.register_trigger_id(id);
    }

    pub fn register_trigger_id(&self, id: impl Into<String>) {
        let mut trigger_id = self.state.trigger_id;
        sync_signal(&mut trigger_id, Some(id.into()));
        self.sync_host_push_floating();
    }

    pub fn unregister_trigger_id(&self, id: &str) {
        let mut trigger_id = self.state.trigger_id;
        if trigger_id
            .try_peek()
            .is_ok_and(|c| c.as_deref() == Some(id))
            && let Ok(mut current) = trigger_id.try_write()
        {
            *current = None;
        }
    }

    pub fn register_anchor(&self, id: impl Into<String>) {
        self.register_anchor_id(id);
    }

    pub fn register_anchor_id(&self, id: impl Into<String>) {
        let id = id.into();
        if id.is_empty() {
            return;
        }
        let mut anchor_id = self.state.anchor_id;
        sync_signal(&mut anchor_id, Some(id));
        self.sync_host_push_floating();
    }

    pub fn unregister_anchor(&self, id: &str) {
        self.unregister_anchor_id(id);
    }

    pub fn unregister_anchor_id(&self, id: &str) {
        let mut anchor_id = self.state.anchor_id;
        if anchor_id
            .try_peek()
            .is_ok_and(|a| a.as_deref() == Some(id))
            && let Ok(mut current) = anchor_id.try_write()
        {
            *current = None;
        }
        self.sync_host_push_floating();
    }

    pub fn clear_anchor_handle(&self) {
        let mut anchor_handle = self.state.anchor_handle;
        if anchor_handle.try_peek().is_ok_and(|a| a.is_some())
            && let Ok(mut w) = anchor_handle.try_write()
        {
            *w = None;
        }
        if let Some(trigger) = self
            .state
            .trigger_handle
            .try_peek()
            .ok()
            .and_then(|t| t.clone())
        {
            self.state.floating.capture_anchor(trigger);
        }
    }

    pub fn register_content_id(&self, id: impl Into<String>) {
        let id = id.into();
        let mut content_id = self.state.content_id;
        sync_signal(&mut content_id, Some(id.clone()));
        self.state.dismiss.rename(&id);
        self.state.focus_scope.rename_container_id(&id);
        if let Ok(guard) = self.state.attached_handle.try_read()
            && let Some((ref handle, ref root_id)) = *guard
        {
            handle.set_root_popup_id(root_id, Some(id));
        }
        self.sync_host_push_floating();
    }

    pub fn unregister_content_id(&self, id: &str) {
        let mut content_id = self.state.content_id;
        if content_id
            .try_peek()
            .is_ok_and(|c| c.as_deref() == Some(id))
            && let Ok(mut current) = content_id.try_write()
        {
            *current = None;
            if let Ok(guard) = self.state.attached_handle.try_read()
                && let Some((ref handle, ref root_id)) = *guard
            {
                handle.set_root_popup_id(root_id, None);
            }
        }
    }

    pub fn register_arrow_id(&self, id: impl Into<String>) {
        self.state.floating.register_arrow_id(id);
        self.sync_host_push_floating();
    }

    pub fn unregister_arrow_id(&self, id: &str) {
        self.state.floating.unregister_arrow_id(id);
        self.sync_host_push_floating();
    }

    pub fn register_close_id(&self, id: impl Into<String>) {
        let mut sig = self.state.close_id;
        sync_signal(&mut sig, Some(id.into()));
    }

    pub fn unregister_close_id(&self, id: &str) {
        let mut sig = self.state.close_id;
        if sig.try_peek().is_ok_and(|c| c.as_deref() == Some(id))
            && let Ok(mut w) = sig.try_write()
        {
            *w = None;
        }
    }

    pub fn register_title_id(&self, id: impl Into<String>) {
        let mut sig = self.state.title_id;
        sync_signal(&mut sig, Some(id.into()));
    }

    pub fn unregister_title_id(&self, id: &str) {
        let mut sig = self.state.title_id;
        if sig.try_peek().is_ok_and(|c| c.as_deref() == Some(id))
            && let Ok(mut w) = sig.try_write()
        {
            *w = None;
        }
    }

    pub fn register_description_id(&self, id: impl Into<String>) {
        let mut sig = self.state.description_id;
        sync_signal(&mut sig, Some(id.into()));
    }

    pub fn unregister_description_id(&self, id: &str) {
        let mut sig = self.state.description_id;
        if sig.try_peek().is_ok_and(|c| c.as_deref() == Some(id))
            && let Ok(mut w) = sig.try_write()
        {
            *w = None;
        }
    }

    pub fn register_branch(&self, id: impl Into<String>) {
        let id = id.into();
        if id.is_empty() {
            return;
        }
        let mut sig = self.state.branches;
        let changed = if !sig.try_peek().is_ok_and(|list| list.contains(&id))
            && let Ok(mut w) = sig.try_write()
        {
            w.push(id);
            true
        } else {
            false
        };
        if changed && let Ok(list) = sig.try_peek() {
            self.state.dismiss.update_boundaries(&list);
        }
    }

    pub fn unregister_branch(&self, id: &str) {
        let mut sig = self.state.branches;
        let changed = if sig.try_peek().is_ok_and(|list| list.iter().any(|b| b == id))
            && let Ok(mut w) = sig.try_write()
        {
            w.retain(|candidate| candidate != id);
            true
        } else {
            false
        };
        if changed && let Ok(list) = sig.try_peek() {
            self.state.dismiss.update_boundaries(&list);
        }
    }

    pub fn branches(&self) -> Vec<String> {
        self.state.branches.read().clone()
    }

    pub fn branches_signal(&self) -> Signal<Vec<String>> {
        self.state.branches
    }

    pub fn register_escape_guard(&self, id: impl Into<String>, guard: OverlayEscapeGuardFn) {
        if let Ok(reg) = self.state.escape_guards.try_read() {
            reg.register(id, guard);
        }
    }

    pub fn unregister_escape_guard(&self, id: &str) {
        if let Ok(reg) = self.state.escape_guards.try_read() {
            reg.unregister(id);
        }
    }

    pub fn run_escape_guards(&self) -> bool {
        run_popover_escape_guards(self.state.escape_guards)
    }

    pub fn should_force_pointer_events_auto(&self) -> bool {
        self.adapter.is_body_pointer_events_locked()
    }

    #[doc(hidden)]
    pub fn sync_modal_shield_with_wrapper(&self, wrapper_id: Option<&str>) {
        let mut sig = self.state.wrapper_id_override;
        sync_signal(&mut sig, wrapper_id.map(str::to_owned));
        self.sync_host_push_floating();
    }

    pub fn set_position_method_override(&self, position_method: Option<FloatingPositionMethod>) {
        let mut sig = self.state.position_method_override;
        sync_signal(&mut sig, position_method);
        self.sync_host_push_floating();
    }

    #[allow(clippy::too_many_arguments)]
    pub fn set_content_placement_overrides(
        &self,
        side: Option<PlacementSide>,
        align: Option<PlacementAlign>,
        side_offset: Option<f32>,
        align_offset: Option<f32>,
        avoid_collisions: Option<bool>,
        collision_boundary: Option<String>,
        collision_padding: Option<f32>,
        arrow_padding: Option<f32>,
        sticky: Option<StickyStrategy>,
        hide_when_detached: Option<bool>,
        custom_anchor: Option<String>,
    ) {
        let mut s = self.state.side_override;
        sync_signal(&mut s, side);
        let mut a = self.state.align_override;
        sync_signal(&mut a, align);
        let mut so = self.state.side_offset_override;
        sync_signal(&mut so, side_offset);
        let mut ao = self.state.align_offset_override;
        sync_signal(&mut ao, align_offset);
        let mut ac = self.state.avoid_collisions_override;
        sync_signal(&mut ac, avoid_collisions);
        let mut cb = self.state.collision_boundary_override;
        sync_signal(&mut cb, collision_boundary);
        let mut cp = self.state.collision_padding_override;
        sync_signal(&mut cp, collision_padding);
        let mut ap = self.state.arrow_padding_override;
        sync_signal(&mut ap, arrow_padding);
        let mut st = self.state.sticky_override;
        sync_signal(&mut st, sticky);
        let mut hwd = self.state.hide_when_detached_override;
        sync_signal(&mut hwd, hide_when_detached);
        let mut ca = self.state.custom_anchor_override;
        sync_signal(&mut ca, custom_anchor);
        self.sync_host_push_floating();
    }

    #[allow(clippy::too_many_arguments)]
    pub fn set_content_policy_overrides(
        &self,
        open_focus: Option<PopoverOpenFocusPolicy>,
        close_focus: Option<PopoverCloseFocusPolicy>,
        scroll_lock: Option<PopoverScrollLockPolicy>,
        outside_interaction: Option<PopoverOutsideInteractionPolicy>,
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

    pub fn set_open_focus_resolver(&self, resolver: Option<Rc<dyn Fn() -> Option<String>>>) {
        let mut slot = self.state.open_focus_resolver;
        let _ = slot.try_write().map(|mut w| *w = resolver);
    }

    pub fn has_open_focus_resolver(&self) -> bool {
        self.state
            .open_focus_resolver
            .try_peek()
            .ok()
            .is_some_and(|r| r.is_some())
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

    pub fn set_on_open_change_complete(&self, handler: Option<EventHandler<bool>>) {
        let mut slot = self.state.on_open_change_complete;
        let _ = slot.try_write().map(|mut w| *w = handler);
    }

    pub fn capture_trigger(&self, mounted: PopoverMountedHandle) {
        let mut trigger_handle = self.state.trigger_handle;
        let _ = trigger_handle
            .try_write()
            .map(|mut w| *w = Some(mounted.clone()));
        self.capture_focus_target(
            effective_trigger_id(&self.popover, self.state),
            mounted.clone(),
        );
        if self
            .state
            .anchor_handle
            .try_peek()
            .is_ok_and(|a| a.is_none())
        {
            self.state.floating.capture_anchor(mounted);
        }
    }

    pub fn capture_anchor(&self, mounted: PopoverMountedHandle) {
        let mut anchor_handle = self.state.anchor_handle;
        let _ = anchor_handle
            .try_write()
            .map(|mut w| *w = Some(mounted.clone()));
        self.state.floating.capture_anchor(mounted);
    }

    pub fn capture_content(&self, mounted: PopoverMountedHandle) {
        let mut content_handle = self.state.content_handle;
        let _ = content_handle
            .try_write()
            .map(|mut w| *w = Some(mounted.clone()));
        self.capture_focus_target(
            effective_content_id(&self.popover, self.state),
            mounted.clone(),
        );
        self.state.floating.capture_content(mounted);
    }

    pub fn capture_close(&self, mounted: PopoverMountedHandle) {
        self.capture_focus_target(self.close_id(), mounted);
    }

    pub fn capture_focus_target(&self, id: impl Into<String>, mounted: PopoverMountedHandle) {
        let id = id.into();
        let mut focus_targets = self.state.focus_targets;
        if let Ok(mut targets) = focus_targets.try_write() {
            targets.insert(id, mounted);
        }
    }

    pub fn mount_trigger(&self) -> impl FnMut(MountedEvent) + 'static {
        let runtime = self.clone();
        move |event| runtime.capture_trigger(event.data())
    }

    pub fn mount_anchor(&self) -> impl FnMut(MountedEvent) + 'static {
        let runtime = self.clone();
        move |event| runtime.capture_anchor(event.data())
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

    pub fn inside_pointer_down(&self) -> impl FnMut(Event<PointerData>) + 'static {
        move |event| event.stop_propagation()
    }

    pub fn inside_focus_in(&self) -> impl FnMut(Event<FocusData>) + 'static {
        move |event| event.stop_propagation()
    }

    pub fn outside_pointer_down(&self) -> impl FnMut(Event<PointerData>) + 'static {
        let runtime = self.clone();
        move |event| {
            if runtime.dismiss_outside_pointer(None) {
                event.stop_propagation();
            }
        }
    }

    pub fn outside_focus_in(&self) -> impl FnMut(Event<FocusData>) + 'static {
        let runtime = self.clone();
        move |event| {
            if runtime.dismiss_outside_focus(None) {
                event.stop_propagation();
            }
        }
    }

    pub fn dismiss_escape(&self) -> bool {
        if self.adapter.is_overlay_escape_consumed() {
            return false;
        }
        let escape_behavior = self
            .state
            .escape_key_down_behavior
            .try_peek()
            .ok()
            .and_then(|b| *b)
            .unwrap_or(DismissBehavior::Close);
        if !escape_behavior.dismisses() {
            return false;
        }
        let content_id = effective_content_id(&self.popover, self.state);
        if !self.adapter.is_topmost_overlay_layer(content_id.as_str()) {
            return false;
        }
        let stack = self.dismiss_stack();
        let dismiss_layer = effective_dismiss_layer(&self.popover, self.state);
        if !dismiss_layer.should_dismiss_escape(&stack) {
            return false;
        }
        if self.run_escape_guards() {
            return false;
        }
        if let Some(handler) = self
            .state
            .on_escape_key_down
            .try_read()
            .ok()
            .and_then(|h| *h)
        {
            let evt: EscapeKeyDownEvent = PreventableEvent::empty();
            handler.call(evt.clone());
            if evt.is_default_prevented() {
                self.adapter.mark_overlay_escape_consumed();
                return false;
            }
        }

        let change_event = ChangeEvent::new(
            false,
            ChangeContext::new(ChangeReason::EscapeKey, ChangeSource::Keyboard),
        );
        if !propose_popover_open(
            self.state.open_ctl,
            self.on_open_change,
            false,
            &change_event,
        ) {
            return false;
        }
        if !escape_behavior.bubbles() && !change_event.is_propagation_allowed() {
            self.adapter.mark_overlay_escape_consumed();
        }
        self.clear_pointer_dismiss();
        true
    }

    pub fn dismiss_outside_pointer(&self, target: Option<&str>) -> bool {
        let outside_behavior = self
            .state
            .interact_outside_behavior
            .try_peek()
            .ok()
            .and_then(|b| *b);
        if let Some(b) = outside_behavior
            && !b.dismisses()
        {
            return false;
        }
        let target_owned = target.map(str::to_owned);
        let stack = self.dismiss_stack();
        let dismiss_layer = effective_dismiss_layer(&self.popover, self.state);
        if dismiss_layer.should_dismiss_outside_pointer(target_owned.as_ref(), &stack) {
            let evt: PointerDownOutsideEvent = PreventableEvent::new(target_owned);
            if let Some(handler) = self
                .state
                .on_pointer_down_outside
                .try_read()
                .ok()
                .and_then(|h| *h)
            {
                handler.call(evt.clone());
            }
            if let Some(handler) = self
                .state
                .on_interact_outside
                .try_read()
                .ok()
                .and_then(|h| *h)
            {
                handler.call(evt.clone());
            }
            if evt.is_default_prevented() {
                return false;
            }
            let change_event = ChangeEvent::new(
                false,
                ChangeContext::new(ChangeReason::OutsidePress, ChangeSource::Mouse),
            );
            if !propose_popover_open(
                self.state.open_ctl,
                self.on_open_change,
                false,
                &change_event,
            ) {
                return false;
            }
            if change_event.is_propagation_allowed() {
                let cid = effective_content_id(&self.popover, self.state);
                self.adapter.mark_outside_press_propagating(&cid);
            }
            self.mark_outside_dismiss(true);
            return true;
        }
        false
    }

    pub fn dismiss_outside_focus(&self, target: Option<&str>) -> bool {
        let outside_behavior = self
            .state
            .interact_outside_behavior
            .try_peek()
            .ok()
            .and_then(|b| *b);
        if let Some(b) = outside_behavior
            && !b.dismisses()
        {
            return false;
        }
        let target_owned = target.map(str::to_owned);
        let stack = self.dismiss_stack();
        let dismiss_layer = effective_dismiss_layer(&self.popover, self.state);
        if dismiss_layer.should_dismiss_outside_focus(target_owned.as_ref(), &stack) {
            if let Some(handler) = self
                .state
                .on_interact_outside
                .try_read()
                .ok()
                .and_then(|h| *h)
            {
                let evt: InteractOutsideEvent = PreventableEvent::new(target_owned);
                handler.call(evt.clone());
                if evt.is_default_prevented() {
                    return false;
                }
            }
            let change_event = ChangeEvent::new(
                false,
                ChangeContext::new(ChangeReason::FocusOut, ChangeSource::Programmatic),
            );
            if !propose_popover_open(
                self.state.open_ctl,
                self.on_open_change,
                false,
                &change_event,
            ) {
                return false;
            }
            if change_event.is_propagation_allowed() {
                let cid = effective_content_id(&self.popover, self.state);
                self.adapter.mark_outside_press_propagating(&cid);
            }
            self.clear_pointer_dismiss();
            return true;
        }
        false
    }

    pub fn trigger_pointer_down(&self) -> impl FnMut(Event<PointerData>) + 'static {
        let runtime = self.clone();
        move |event| {
            if event.default_action_enabled() {
                runtime.mark_opened_via_pointer();
                if runtime.is_open() {
                    runtime.mark_pointer_dismiss();
                }
            }
        }
    }

    pub fn close_pointer_down(&self) -> impl FnMut(Event<PointerData>) + 'static {
        let runtime = self.clone();
        move |event| {
            if event.default_action_enabled() {
                runtime.mark_pointer_dismiss();
            }
        }
    }

    pub fn mark_trigger_open(&self) {
        self.state.focus_scope.mark_trigger_open();
    }

    pub fn trigger_click(&self) -> impl FnMut(Event<MouseData>) + 'static {
        let runtime = self.clone();
        move |event| {
            if event.default_action_enabled() {
                if !runtime.is_open() {
                    runtime.mark_trigger_open();
                }
                runtime.request_state_with_context(
                    PopoverStateRequest::Toggle,
                    ChangeContext::new(ChangeReason::Activation, ChangeSource::Mouse),
                );
            }
        }
    }

    pub fn close_click(&self) -> impl FnMut(Event<MouseData>) + 'static {
        let runtime = self.clone();
        move |event| {
            if event.default_action_enabled() {
                runtime.request_state_with_context(
                    PopoverStateRequest::Close,
                    ChangeContext::new(ChangeReason::Close, ChangeSource::Mouse),
                );
            }
        }
    }

    pub fn mark_opened_via_keyboard(&self) {
        let mut slot = self.state.opened_via_keyboard;
        let _ = slot.try_write().map(|mut w| *w = Some(true));
    }

    pub fn mark_opened_via_pointer(&self) {
        let mut slot = self.state.opened_via_keyboard;
        let _ = slot.try_write().map(|mut w| *w = Some(false));
    }

    pub fn opened_via_keyboard(&self) -> bool {
        self.state
            .opened_via_keyboard
            .try_read()
            .ok()
            .and_then(|v| *v)
            .unwrap_or_else(|| self.adapter.had_keyboard_event())
    }

    pub fn mark_pointer_dismiss(&self) {
        let mut ptr = self.state.last_dismiss_was_pointer;
        let mut outside = self.state.last_dismiss_was_outside_pointer;
        let _ = ptr.try_write().map(|mut w| *w = true);
        let _ = outside.try_write().map(|mut w| *w = false);
    }

    pub fn mark_outside_dismiss(&self, pointer: bool) {
        let mut ptr = self.state.last_dismiss_was_pointer;
        let mut outside = self.state.last_dismiss_was_outside_pointer;
        let _ = ptr.try_write().map(|mut w| *w = pointer);
        let _ = outside.try_write().map(|mut w| *w = true);
    }

    pub fn clear_pointer_dismiss(&self) {
        let mut ptr = self.state.last_dismiss_was_pointer;
        let mut outside = self.state.last_dismiss_was_outside_pointer;
        let _ = ptr.try_write().map(|mut w| *w = false);
        let _ = outside.try_write().map(|mut w| *w = false);
    }

    pub fn last_dismiss_was_pointer(&self) -> bool {
        self.state
            .last_dismiss_was_pointer
            .try_read()
            .map(|v| *v)
            .unwrap_or(false)
    }

    pub fn last_dismiss_was_outside(&self) -> bool {
        self.state
            .last_dismiss_was_outside_pointer
            .try_read()
            .map(|v| *v)
            .unwrap_or(false)
    }

    pub fn focus_registered_target(&self, target: &str) -> bool {
        self.adapter
            .focus_mounted_handle(self.mounted_focus_target(target))
    }

    fn dismiss_stack(&self) -> Vec<String> {
        let active = self.adapter.active_overlay_layers_snapshot();
        if active.is_empty() {
            vec![effective_content_id(&self.popover, self.state)]
        } else {
            active
        }
    }
}

fn effective_dismiss_layer(
    popover: &Popover,
    state: PopoverRuntimeState,
) -> ui_sdk::foundation::overlay::dismiss::DismissLayer<String> {
    let mut layer = popover.lifecycle().dismiss_layer().clone();
    layer.set_id(effective_content_id(popover, state));
    layer
}

fn effective_trigger_id(popover: &Popover, state: PopoverRuntimeState) -> String {
    state
        .handle_trigger_id
        .try_peek()
        .ok()
        .and_then(|id| id.clone())
        .filter(|id| !id.is_empty())
        .or_else(|| {
            state
                .active_inline_trigger_id
                .try_peek()
                .ok()
                .and_then(|id| id.clone())
                .filter(|id| !id.is_empty())
        })
        .or_else(|| state.trigger_id.try_peek().ok().and_then(|id| id.clone()))
        .unwrap_or_else(|| popover.relationships().trigger_id().to_owned())
}

fn effective_content_id(popover: &Popover, state: PopoverRuntimeState) -> String {
    state
        .content_id
        .try_peek()
        .ok()
        .and_then(|id| id.clone())
        .unwrap_or_else(|| popover.relationships().content_id().to_owned())
}

fn run_popover_escape_guards(escape_guards: CopyValue<OverlayEscapeGuardRegistry>) -> bool {
    escape_guards
        .try_read()
        .is_ok_and(|reg| reg.try_consume_escape())
}

/// Builds `--monoxus-popover-*` and Radix compatibility CSS custom properties for popover content.
pub fn popover_content_css_variables(geometry: &GeometryVars) -> Vec<(String, String)> {
    let mut vars: Vec<(String, String)> = geometry
        .css_iter()
        .chain(geometry.compatibility_alias_iter(
            POPOVER_RADIX_COMPATIBILITY_PREFIX,
            POPOVER_RADIX_ANCHOR_LABEL,
        ))
        .collect();
    let avail_w = geometry
        .css_get("--monoxus-popover-available-width")
        .unwrap_or_else(|| format!("{}px", geometry.available_width()));
    let avail_h = geometry
        .css_get("--monoxus-popover-available-height")
        .unwrap_or_else(|| format!("{}px", geometry.available_height()));
    vars.push((
        "--monoxus-popover-content-transform-origin".to_string(),
        geometry.transform_origin_css_value(),
    ));
    vars.push((
        "--monoxus-popover-content-available-width".to_string(),
        avail_w,
    ));
    vars.push((
        "--monoxus-popover-content-available-height".to_string(),
        avail_h,
    ));
    vars
}

#[cfg(test)]
mod tests {
    use std::cell::{Cell, RefCell};
    use std::rc::Rc;

    use dioxus::prelude::*;
    use ui_sdk::foundation::overlay::floating::{GeometryVars, serialize_css_custom_properties};
    use ui_sdk::foundation::shared::ScopeHandle;
    use ui_sdk::popover::{POPOVER_PATIENT_CLICK_THRESHOLD_MS, Popover};

    use crate::foundation::overlay::PopoverHandle;
    use crate::host::{ClockHost, HostHandle, HostTimerGuard, NOOP_HOST, next_host_lane_id};

    use super::{
        NOOP_POPOVER_HOST, PopoverRuntime, lookup_detached_popover_runtime,
        popover_content_css_variables, use_popover_runtime_with_host,
    };

    #[test]
    fn popover_content_css_variables_include_monoxus_and_radix_compatibility_names() {
        let geometry = GeometryVars::new(
            "popover", 24.0, 44.0, 26.0, 0.0, 120.0, 80.0, 40.0, 16.0, 30.0, 12.0,
        )
        .with_css_prefix("monoxus");
        let variables = popover_content_css_variables(&geometry);
        let serialized = serialize_css_custom_properties(&variables);

        assert!(serialized.contains("--monoxus-popover-floating-x: 24px;"));
        assert!(serialized.contains("--monoxus-popover-content-transform-origin: 26px 0px;"));
        assert!(serialized.contains("--monoxus-popover-content-available-width: 120px;"));
        assert!(serialized.contains("--monoxus-popover-content-available-height: 80px;"));
        assert!(serialized.contains("--radix-popover-content-transform-origin: 26px 0px;"));
        assert!(serialized.contains("--radix-popover-trigger-height: 16px;"));
    }

    #[test]
    fn detached_popover_runtime_registry_isolates_lanes_fm_a2() {
        let handle = PopoverHandle::<()>::new().into_any();
        let lane_a = next_host_lane_id();
        let lane_b = next_host_lane_id();

        let host_a = HostHandle::new(
            lane_a,
            NOOP_HOST.focus(),
            NOOP_HOST.clock(),
            NOOP_HOST.announce(),
        );
        let host_b = HostHandle::new(
            lane_b,
            NOOP_HOST.focus(),
            NOOP_HOST.clock(),
            NOOP_HOST.announce(),
        );

        let rt_a_slot: Rc<RefCell<Option<PopoverRuntime>>> = Rc::new(RefCell::new(None));
        let rt_a_out = Rc::clone(&rt_a_slot);
        let handle_a = handle.clone();
        let mut dom_a = VirtualDom::new_with_props(
            move |()| {
                let popover = Popover::new(ScopeHandle::root("test").child("pop-a"), true);
                let rt = use_popover_runtime_with_host(
                    popover,
                    None,
                    Rc::new(|_| {}),
                    None,
                    None,
                    host_a,
                    &NOOP_POPOVER_HOST,
                );
                rt.set_attached_handle(Some((handle_a.clone(), "root-a".to_owned())));
                *rt_a_out.borrow_mut() = Some(rt);
                rsx! {}
            },
            (),
        );
        dom_a.rebuild_in_place();

        let rt_b_slot: Rc<RefCell<Option<PopoverRuntime>>> = Rc::new(RefCell::new(None));
        let rt_b_out = Rc::clone(&rt_b_slot);
        let handle_b = handle.clone();
        let mut dom_b = VirtualDom::new_with_props(
            move |()| {
                let popover = Popover::new(ScopeHandle::root("test").child("pop-b"), false);
                let rt = use_popover_runtime_with_host(
                    popover,
                    None,
                    Rc::new(|_| {}),
                    None,
                    None,
                    host_b,
                    &NOOP_POPOVER_HOST,
                );
                rt.set_attached_handle(Some((handle_b.clone(), "root-b".to_owned())));
                *rt_b_out.borrow_mut() = Some(rt);
                rsx! {}
            },
            (),
        );
        dom_b.rebuild_in_place();

        let found_a = lookup_detached_popover_runtime(lane_a, &handle).expect("lane A found");
        let found_b = lookup_detached_popover_runtime(lane_b, &handle).expect("lane B found");
        assert!(found_a.is_open());
        assert!(!found_b.is_open());
        assert_eq!(found_a.host().lane_id(), lane_a);
        assert_eq!(found_b.host().lane_id(), lane_b);

        drop(dom_a);
        assert!(lookup_detached_popover_runtime(lane_a, &handle).is_none());
        assert!(lookup_detached_popover_runtime(lane_b, &handle).is_some());
        drop(dom_b);
        assert!(lookup_detached_popover_runtime(lane_b, &handle).is_none());
    }

    #[test]
    fn hover_patient_click_promotion_uses_host_clock_deterministically() {
        thread_local! {
            static MOCK_NOW_MS: Cell<u64> = const { Cell::new(1_000) };
        }

        struct MockClock;
        impl ClockHost for MockClock {
            fn now_ms(&self) -> Option<u64> {
                Some(MOCK_NOW_MS.with(Cell::get))
            }

            fn set_timeout(&self, _ms: u64, _on_fire: Rc<dyn Fn()>) -> Option<HostTimerGuard> {
                Some(HostTimerGuard::new(()))
            }

            fn local_today_ymd(&self) -> (i32, u8, u8) {
                (2026, 1, 1)
            }
        }
        static MOCK_CLOCK: MockClock = MockClock;

        let host = HostHandle::new(
            next_host_lane_id(),
            NOOP_HOST.focus(),
            &MOCK_CLOCK,
            NOOP_HOST.announce(),
        );

        let rt_slot: Rc<RefCell<Option<PopoverRuntime>>> = Rc::new(RefCell::new(None));
        let rt_out = Rc::clone(&rt_slot);
        let mut dom = VirtualDom::new_with_props(
            move |()| {
                let popover = Popover::new(ScopeHandle::root("test").child("pop-hover"), true);
                let rt = use_popover_runtime_with_host(
                    popover,
                    None,
                    Rc::new(|_| {}),
                    None,
                    None,
                    host,
                    &NOOP_POPOVER_HOST,
                );
                rt.register_inline_trigger("trig-1");
                *rt_out.borrow_mut() = Some(rt);
                rsx! {}
            },
            (),
        );
        dom.rebuild_in_place();

        let rt = rt_slot.borrow().clone().expect("runtime");
        MOCK_NOW_MS.with(|c| c.set(1_000));
        rt.record_hover_open(Some("trig-1"));
        assert!(rt.is_opened_via_hover());

        // Within patient-click window -> promotes hover-open to click-open.
        MOCK_NOW_MS.with(|c| c.set(1_000 + POPOVER_PATIENT_CLICK_THRESHOLD_MS - 10));
        assert!(rt.should_stick_and_promote_on_trigger_press("trig-1"));
        assert!(!rt.is_opened_via_hover());

        // Past patient-click window -> does not promote.
        MOCK_NOW_MS.with(|c| c.set(2_000));
        rt.record_hover_open(Some("trig-1"));
        MOCK_NOW_MS.with(|c| c.set(2_000 + POPOVER_PATIENT_CLICK_THRESHOLD_MS + 10));
        assert!(!rt.should_stick_and_promote_on_trigger_press("trig-1"));
    }
}
