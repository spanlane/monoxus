//! Host-neutral shared [`PreviewCardRuntime`] orchestration over [`HostHandle`],
//! [`OverlayHoverBridge`], [`FloatingHandle`], [`PresenceHandle`], [`OverlayDismissLayerHandle`],
//! and [`GuardSlot`].

use std::{cell::RefCell, collections::HashMap, rc::Rc};

use dioxus::prelude::*;
use ui_sdk::foundation::overlay::coordinator::OverlayLayerSpec;
use ui_sdk::foundation::overlay::floating::{
    FloatingCollisionAvoidance, FloatingLayer, FloatingPlacement, FloatingPositionMethod,
    FloatingReadiness, GeometryVars, PlacementAlign, PlacementSide, Rect, Size, StickyStrategy,
    serialize_css_custom_properties,
};
use ui_sdk::foundation::overlay::grace::{GraceTransit, GraceTransitStatus, Point2D};
use ui_sdk::foundation::overlay::presence::PresenceState;
use ui_sdk::foundation::overlay::viewport::compute_activation_direction_from_centers;
use ui_sdk::foundation::shared::Direction;
use ui_sdk::kernel::{ChangeContext, ChangeEvent, ChangeReason, ChangeSource};
use ui_sdk::preview_card::{
    PREVIEW_CARD_GEOMETRY_NAMESPACE, PreviewCard, PreviewCardArrowAttributes,
    PreviewCardBackdropAttributes, PreviewCardContentAttributes,
    PreviewCardContentStaticAttributes, PreviewCardInstantTransition, PreviewCardInteractionState,
    PreviewCardLifecycle, PreviewCardPopupAttributes, PreviewCardPortalAttributes,
    PreviewCardPositionerAttributes, PreviewCardRelationships, PreviewCardRootAttributes,
    PreviewCardTriggerAttributes, PreviewCardViewportAttributes, resolve_preview_card_instant_type,
};

use crate::{
    foundation::{
        compose::MountedHandle,
        keyboard::{is_escape_key, is_ime_composing_key},
        overlay::{
            AnyPreviewCardHandle, CancellableDelay, DismissBehavior, DismissCallbacks,
            DismissEvent, FloatingHandle, FloatingMonitorSpec, GraceCorridorOutcome, GuardSlot,
            HoverCorridorOptions, OverlayDismissConfig, OverlayDismissLayerHandle,
            OverlayFocusScopeConfig, OverlayFocusScopeHandle, OverlayHoverBridge, PresenceHandle,
            use_cancellable_delay_with_host, use_floating_layer_with_host, use_guard_slot,
            use_overlay_dismiss_layer_with_host, use_overlay_focus_scope_with_host,
            use_overlay_hover_bridge_with_host, use_presence_with_keep_mounted_and_host,
        },
        shared::{
            EscapeKeyDownEvent, InteractOutsideEvent, PointerDownOutsideEvent, PreventableEvent,
        },
        state::{ControllableSignal, DataState, sync_signal},
    },
    host::{FloatingUpdateMode, HostGuard, HostHandle, OverlayDismissReason},
};

/// Mounted element handle captured by preview card parts.
pub type PreviewCardMountedHandle = MountedHandle;

/// Callback invoked when preview card open state changes without a [`ControllableSignal`].
pub type PreviewCardOpenChangeHandler = Rc<dyn Fn(bool)>;

/// Default hover grace corridor stall timeout in milliseconds.
pub const PREVIEW_CARD_GRACE_STALL_TIMEOUT_MS: u64 = 300;

thread_local! {
    static DETACHED_ROOT_RUNTIMES: RefCell<Vec<(u64, AnyPreviewCardHandle, String, PreviewCardRuntime)>> =
        const { RefCell::new(Vec::new()) };
}

/// Registers a detached [`PreviewCardRuntime`] scoped to `(lane_id, handle, root_id)` for FM-A2
/// dual-lane isolation.
pub fn register_detached_preview_card_runtime(
    lane_id: u64,
    handle: AnyPreviewCardHandle,
    root_id: String,
    runtime: PreviewCardRuntime,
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

/// Unregisters a detached [`PreviewCardRuntime`] for `(lane_id, handle, root_id)`.
pub fn unregister_detached_preview_card_runtime(
    lane_id: u64,
    handle: &AnyPreviewCardHandle,
    root_id: &str,
) {
    DETACHED_ROOT_RUNTIMES.with(|cell| {
        let mut entries = cell.borrow_mut();
        entries.retain(|(lid, h, rid, rt)| {
            !(*lid == lane_id && h == handle && rid == root_id) && rt.is_alive()
        });
    });
}

/// Looks up the most recently registered live detached [`PreviewCardRuntime`] for
/// `(lane_id, handle)`.
pub fn lookup_detached_preview_card_runtime(
    lane_id: u64,
    handle: &AnyPreviewCardHandle,
) -> Option<PreviewCardRuntime> {
    DETACHED_ROOT_RUNTIMES.with(|cell| {
        let entries = cell.borrow();
        entries
            .iter()
            .rev()
            .find(|(lid, h, _, rt)| *lid == lane_id && h == handle && rt.is_alive())
            .map(|(_, _, _, rt)| rt.clone())
    })
}

/// Phase-1 handle returned by [`use_preview_card_handle_attachment`] for completing Phase-2
/// runtime registration and trigger synchronization after `use_preview_card_runtime_with_host`.
#[derive(Clone)]
pub struct PreviewCardHandleAttachment {
    lane_id: u64,
    handle: Option<AnyPreviewCardHandle>,
    root_id: String,
    applied_default_trigger: CopyValue<bool>,
}

impl PreviewCardHandleAttachment {
    /// Phase 2 (after creating [`PreviewCardRuntime`]): registers `runtime` in the detached
    /// runtime table and synchronizes controlled `trigger_id` / once-only `default_trigger_id`.
    pub fn sync_runtime(
        &self,
        runtime: &PreviewCardRuntime,
        trigger_id: Option<&str>,
        default_trigger_id: Option<&str>,
    ) {
        if let Some(ref any_handle) = self.handle {
            register_detached_preview_card_runtime(
                self.lane_id,
                any_handle.clone(),
                self.root_id.clone(),
                runtime.clone(),
            );
        }

        if let Some(tid) = trigger_id
            && !tid.is_empty()
        {
            if let Some(ref any_handle) = self.handle
                && any_handle.active_trigger_id().as_deref() != Some(tid)
            {
                any_handle.activate_trigger(tid, false);
            }
            runtime.activate_inline_trigger(tid);
        } else if !self
            .applied_default_trigger
            .try_read()
            .map(|g| *g)
            .unwrap_or(false)
        {
            let mut applied = self.applied_default_trigger;
            if let Ok(mut w) = applied.try_write() {
                *w = true;
            }
            if let Some(tid) = default_trigger_id
                && !tid.is_empty()
            {
                if let Some(ref any_handle) = self.handle
                    && any_handle.active_trigger_id().is_none()
                    && !any_handle.opened_without_trigger()
                {
                    any_handle.activate_trigger(tid, false);
                }
                runtime.activate_inline_trigger(tid);
            }
        }
    }
}

/// Phase-1 host-neutral detached [`AnyPreviewCardHandle`] root attachment, open-state
/// synchronization, and `use_drop` unregister/detach cleanup shared across DOM and GPU
/// `PreviewCard` roots.
pub fn use_preview_card_handle_attachment(
    lane_id: u64,
    handle: Option<AnyPreviewCardHandle>,
    root_id: String,
    is_open: bool,
    open_ctl: ControllableSignal<bool>,
) -> PreviewCardHandleAttachment {
    let attached_handle: Rc<RefCell<Option<(AnyPreviewCardHandle, String)>>> =
        use_hook(|| Rc::new(RefCell::new(None)));
    let applied_default_trigger: CopyValue<bool> = use_hook(|| CopyValue::new(false));

    {
        let mut slot = attached_handle.borrow_mut();
        let needs_rebind = match (&*slot, handle.as_ref()) {
            (Some((prev, prev_rid)), Some(next)) => prev != next || prev_rid != &root_id,
            (Some(_), None) | (None, Some(_)) => true,
            (None, None) => false,
        };
        if needs_rebind {
            if let Some((prev, prev_rid)) = slot.take() {
                unregister_detached_preview_card_runtime(lane_id, &prev, &prev_rid);
                prev.detach_root(&prev_rid);
            }
            if let Some(ref next) = handle {
                let reader_ctl = open_ctl;
                let reader_ctl_for_setter = open_ctl;
                let setter_ctl = open_ctl;
                next.attach_root(
                    root_id.clone(),
                    Rc::new(move || reader_ctl.try_peek_cloned().unwrap_or(false)),
                    Rc::new(move |next_open| {
                        let already_open =
                            reader_ctl_for_setter.try_peek_cloned().unwrap_or(false);
                        let ctx = ChangeContext::new(
                            ChangeReason::Programmatic,
                            ChangeSource::Programmatic,
                        );
                        if next_open && already_open {
                            setter_ctl.set_by_with_context(next_open, ctx, |_, _| false);
                        } else {
                            setter_ctl.set_with_context(next_open, ctx);
                        }
                    }),
                );
                *slot = Some((next.clone(), root_id.clone()));
            }
        }
    }

    let attached_for_drop = Rc::clone(&attached_handle);
    use_drop(move || {
        if let Some((prev, prev_rid)) = attached_for_drop.borrow_mut().take() {
            unregister_detached_preview_card_runtime(lane_id, &prev, &prev_rid);
            prev.detach_root(&prev_rid);
        }
    });

    if let Some(ref any_handle) = handle {
        any_handle.sync_open_state_for_root(&root_id, is_open);
    }

    PreviewCardHandleAttachment {
        lane_id,
        handle,
        root_id,
        applied_default_trigger,
    }
}

/// Floating placement overrides supplied by `PreviewCardPositioner`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PreviewCardFloatingOverrides {
    pub side: Option<PlacementSide>,
    pub side_offset: Option<f32>,
    pub align: Option<PlacementAlign>,
    pub align_offset: Option<f32>,
    pub avoid_collisions: Option<bool>,
    pub collision_boundary: Option<String>,
    pub collision_padding: Option<f32>,
    pub collision_avoidance: Option<FloatingCollisionAvoidance>,
    pub arrow_padding: Option<f32>,
    pub sticky: Option<StickyStrategy>,
    pub hide_when_detached: Option<bool>,
    pub custom_anchor: Option<String>,
    pub position_method: Option<FloatingPositionMethod>,
    pub dir: Option<Direction>,
    pub positioner_id: Option<String>,
    pub adaptive_origin: bool,
    pub include_arrow_height_in_offset: Option<bool>,
    pub disable_anchor_tracking: bool,
}

/// Outside-interaction and Escape dismissal configuration supplied by `PreviewCardPopup`.
#[derive(Clone, Copy, Default, PartialEq)]
pub struct PreviewCardOutsideConfig {
    pub escape_key_down_behavior: DismissBehavior,
    pub interact_outside_behavior: DismissBehavior,
    pub on_escape_key_down: Option<EventHandler<EscapeKeyDownEvent>>,
    pub on_pointer_down_outside: Option<EventHandler<PointerDownOutsideEvent>>,
    pub on_interact_outside: Option<EventHandler<InteractOutsideEvent>>,
}

/// Narrow substrate adapter for host-specific preview card operations.
pub trait PreviewCardHostAdapter {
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

    /// Whether `use_preview_card_runtime_with_host` registers a root-level
    /// [`OverlayDismissLayerHandle`] (`true` on DOM; `false` on Canvas where `PreviewCardPopup`
    /// registers its own dismiss layer).
    fn register_root_dismiss_layer(&self) -> bool {
        true
    }

    /// Whether `use_preview_card_runtime_with_host` registers a root-level
    /// [`OverlayFocusScopeHandle`] with `suppress_tab_order = true` (`true` on DOM; `false` on
    /// Canvas).
    fn register_root_focus_scope(&self) -> bool {
        true
    }

    /// Whether `is_open()` reads reactive `open_ctl` / `desired_open` + `is_disabled()` (`true`
    /// on Canvas; `false` on DOM where `preview_card.is_open()` is the snapshot).
    fn uses_reactive_open(&self) -> bool {
        false
    }

    /// Whether keyboard focus on the trigger opens immediately without waiting for `open_delay`
    /// (`false` on DOM; `true` on Canvas).
    fn focus_opens_immediately(&self) -> bool {
        false
    }

    /// Whether text selection inspection after `pointerup` is deferred to the next animation frame
    /// (`true` on DOM; `false` on Canvas).
    fn defer_selection_check_on_pointer_up(&self) -> bool {
        true
    }

    /// Returns `true` when the trigger element currently holds focus.
    fn is_trigger_focused(
        &self,
        _trigger_id: &str,
        _trigger_handle: Option<PreviewCardMountedHandle>,
    ) -> bool {
        false
    }

    /// Returns whether the trigger element matches `:focus-visible` (`None` when indeterminate).
    fn is_trigger_focus_visible(
        &self,
        _trigger_id: &str,
        _trigger_handle: Option<PreviewCardMountedHandle>,
    ) -> Option<bool> {
        None
    }

    /// Sets `user-select: none` on the host document body while dragging inside preview content.
    fn set_body_user_select_none(&self) {}

    /// Restores the host document body `user-select` style.
    fn clear_body_user_select(&self) {}

    /// Arms a document/canvas-level `pointerup` listener and returns an RAII [`HostGuard`].
    fn arm_pointer_up_listener(&self, _on_up: Rc<dyn Fn()>) -> Option<HostGuard> {
        None
    }

    /// Removes `content_id` descendants from the tab order (`tabindex = -1`).
    fn remove_from_tab_order(&self, _content_id: &str) {}

    /// Restores tab order for `content_id` descendants.
    fn restore_tab_order(&self, _content_id: &str) {}

    /// Queries live text selection state synchronously when supported by the host (`Some(bool)`
    /// on Canvas; `None` on DOM where selection is sampled after `pointerup`).
    fn live_text_selection(&self, _content_id: &str) -> Option<bool> {
        None
    }

    /// Queries whether the document or subtree currently has an active text selection after
    /// `pointerup`.
    fn has_text_selection_after_pointer_up(&self, content_id: &str) -> bool {
        self.live_text_selection(content_id).unwrap_or(false)
    }

    /// Returns `true` when the host's latest observed pointer modality was touch.
    fn host_pointer_is_touch(&self) -> bool {
        false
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
}

/// Default no-op [`PreviewCardHostAdapter`] for headless tests and SSR.
#[derive(Clone, Copy, Debug, Default)]
pub struct NoopPreviewCardHost;

impl PreviewCardHostAdapter for NoopPreviewCardHost {}

/// Shared static [`NoopPreviewCardHost`] instance.
pub static NOOP_PREVIEW_CARD_HOST: NoopPreviewCardHost = NoopPreviewCardHost;

/// Shared reactive and non-reactive state bag for [`PreviewCardRuntime`].
#[derive(Clone, Copy)]
pub struct PreviewCardRuntimeState {
    pub open_ctl: Option<ControllableSignal<bool>>,
    pub attached_handle: CopyValue<Option<(AnyPreviewCardHandle, String)>>,
    pub live_preview_card: Signal<PreviewCard>,
    pub desired_open: Signal<bool>,
    pub last_controlled_open: Signal<bool>,
    pub last_open: CopyValue<bool>,
    pub trigger_handle: Signal<Option<PreviewCardMountedHandle>>,
    pub content_handle: Signal<Option<PreviewCardMountedHandle>>,
    pub presence: PresenceHandle,
    pub floating: FloatingHandle,
    pub host_push_guard: GuardSlot,
    pub last_host_push_spec: CopyValue<Option<FloatingMonitorSpec>>,
    pub dismiss: OverlayDismissLayerHandle,
    pub focus_scope: OverlayFocusScopeHandle,
    pub hover: OverlayHoverBridge,
    pub pointer_up_guard: GuardSlot,
    pub tab_order_delay: CancellableDelay,
    pub selection_check_delay: CancellableDelay,
    pub pointer_down_inside_trigger: CopyValue<bool>,
    pub trigger_hovered: CopyValue<bool>,
    pub content_hovered: CopyValue<bool>,
    pub opened_via_focus: CopyValue<bool>,
    pub last_pointer_type: CopyValue<Option<String>>,
    pub is_pointer_down_on_content: CopyValue<bool>,
    pub has_selection: CopyValue<bool>,
    pub contain_selection: Signal<bool>,
    pub trigger_disabled: Signal<bool>,
    pub handle_trigger_id: Signal<Option<String>>,
    pub registered_trigger_id: Signal<Option<String>>,
    pub registered_trigger_ids: Signal<Vec<String>>,
    pub inline_trigger_handles: Signal<HashMap<String, PreviewCardMountedHandle>>,
    pub active_inline_trigger_id: Signal<Option<String>>,
    pub previous_trigger_id: Signal<Option<String>>,
    pub activation_direction: Signal<Option<String>>,
    pub popup_size: Signal<Option<(f32, f32)>>,
    pub previous_popup_size: Signal<Option<(f32, f32)>>,
    pub viewport_transitioning: Signal<bool>,
    pub viewport_transition_delay: CancellableDelay,
    pub viewport_ids: Signal<Option<(String, String)>>,
    pub content_key: Signal<String>,
    pub instant_type: Signal<Option<PreviewCardInstantTransition>>,
    pub active_close_delay_override: CopyValue<Option<u64>>,
    pub anchor_locked_once: CopyValue<bool>,
    pub positioner_id: Signal<Option<String>>,
    pub content_id: Signal<Option<String>>,
    pub arrow_id: Signal<Option<String>>,
    pub branches: Signal<Vec<String>>,
    pub arrow_dimensions: Signal<(f32, f32)>,
    pub floating_overrides: Signal<PreviewCardFloatingOverrides>,
    pub outside_config: CopyValue<PreviewCardOutsideConfig>,
    pub keep_mounted: Signal<bool>,
    pub alive: CopyValue<bool>,
}

/// Host-neutral preview card runtime managing presence, floating placement, hover intent,
/// grace corridor, dismiss layering, focus suppression, selection containment, and detached
/// handles.
#[derive(Clone)]
pub struct PreviewCardRuntime {
    preview_card: PreviewCard,
    on_open_change: CopyValue<PreviewCardOpenChangeHandler>,
    host: HostHandle,
    adapter: &'static dyn PreviewCardHostAdapter,
    pub state: PreviewCardRuntimeState,
}

impl PartialEq for PreviewCardRuntime {
    fn eq(&self, other: &Self) -> bool {
        self.preview_card == other.preview_card && self.host == other.host
    }
}

fn propose_preview_card_open(
    open_ctl: Option<ControllableSignal<bool>>,
    on_open_change: CopyValue<PreviewCardOpenChangeHandler>,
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

fn propose_preview_card_open_force_notify(
    open_ctl: Option<ControllableSignal<bool>>,
    on_open_change: CopyValue<PreviewCardOpenChangeHandler>,
    next_open: bool,
    event: &ChangeEvent<bool>,
) -> bool {
    if let Some(ctl) = open_ctl {
        ctl.set_by_with_event(next_open, event, |_, _| false)
            .is_accepted()
    } else {
        if let Ok(cb) = on_open_change.try_read().map(|g| Rc::clone(&*g)) {
            cb(next_open);
        }
        true
    }
}

/// Initializes a host-neutral [`PreviewCardRuntime`] over `host` and `adapter`.
#[allow(clippy::too_many_arguments)]
pub fn use_preview_card_runtime_with_host(
    preview_card: PreviewCard,
    open_ctl: Option<ControllableSignal<bool>>,
    synced_open_change: PreviewCardOpenChangeHandler,
    on_open_change_complete: Option<PreviewCardOpenChangeHandler>,
    handle_active_trigger_id: Option<String>,
    handle_active_trigger_mounted: Option<PreviewCardMountedHandle>,
    host: HostHandle,
    adapter: &'static dyn PreviewCardHostAdapter,
) -> PreviewCardRuntime {
    let mut on_open_change_slot = use_hook(|| CopyValue::new(Rc::clone(&synced_open_change)));
    on_open_change_slot.set(synced_open_change);

    let mut on_open_change_complete_slot =
        use_hook(|| CopyValue::new(on_open_change_complete.clone()));
    on_open_change_complete_slot.set(on_open_change_complete);

    let attached_handle =
        use_hook(|| CopyValue::new(Option::<(AnyPreviewCardHandle, String)>::None));
    let mut live_preview_card = use_signal(|| preview_card.clone());
    let mut desired_open = use_signal(|| preview_card.is_open());
    let mut last_controlled_open = use_signal(|| preview_card.is_open());
    sync_signal(&mut live_preview_card, preview_card.clone());
    if adapter.uses_reactive_open() {
        let was_controlled_open = *last_controlled_open.peek();
        if preview_card.is_open() != was_controlled_open {
            sync_signal(&mut desired_open, preview_card.is_open());
            sync_signal(&mut last_controlled_open, preview_card.is_open());
        }
    } else {
        sync_signal(&mut desired_open, preview_card.is_open());
    }

    let trigger_handle = use_signal(|| None::<PreviewCardMountedHandle>);
    let content_handle = use_signal(|| None::<PreviewCardMountedHandle>);
    let pointer_down_inside_trigger = use_hook(|| CopyValue::new(false));
    let trigger_hovered = use_hook(|| CopyValue::new(false));
    let content_hovered = use_hook(|| CopyValue::new(false));
    let opened_via_focus = use_hook(|| CopyValue::new(false));
    let last_pointer_type = use_hook(|| CopyValue::new(Option::<String>::None));
    let is_pointer_down_on_content = use_hook(|| CopyValue::new(false));
    let has_selection = use_hook(|| CopyValue::new(false));
    let contain_selection = use_signal(|| false);
    let trigger_disabled = use_signal(|| false);
    let mut handle_trigger_id = use_signal(|| handle_active_trigger_id.clone());
    sync_signal(&mut handle_trigger_id, handle_active_trigger_id.clone());
    let registered_trigger_id = use_signal(|| None::<String>);
    let registered_trigger_ids = use_signal(Vec::<String>::new);
    let inline_trigger_handles = use_signal(HashMap::<String, PreviewCardMountedHandle>::new);
    let active_inline_trigger_id = use_signal(|| None::<String>);
    let mut previous_trigger_id = use_signal(|| None::<String>);
    let mut activation_direction = use_signal(|| None::<String>);
    let popup_size = use_signal(|| None::<(f32, f32)>);
    let previous_popup_size = use_signal(|| None::<(f32, f32)>);
    let viewport_transitioning = use_signal(|| false);
    let viewport_transition_delay = use_cancellable_delay_with_host(host);
    let viewport_ids = use_signal(|| Option::<(String, String)>::None);
    let mut content_key_sig = use_signal(String::new);
    let mut instant_type = use_signal(|| None::<PreviewCardInstantTransition>);
    let active_close_delay_override = use_hook(|| CopyValue::new(Option::<u64>::None));
    let mut anchor_locked_once = use_hook(|| CopyValue::new(false));
    let positioner_id = use_signal(|| None::<String>);
    let content_id = use_signal(|| None::<String>);
    let arrow_id = use_signal(|| None::<String>);
    let branches = use_signal(Vec::<String>::new);
    let arrow_dimensions = use_signal(|| (10.0_f32, 5.0_f32));
    let floating_overrides = use_signal(PreviewCardFloatingOverrides::default);
    let outside_config = use_hook(|| CopyValue::new(PreviewCardOutsideConfig::default()));
    let keep_mounted = use_signal(|| false);
    let mut alive = use_hook(|| CopyValue::new(true));

    let is_open_now = if adapter.uses_reactive_open() {
        if preview_card.is_disabled() || *trigger_disabled.read() {
            false
        } else if let Some(ctl) = open_ctl {
            ctl.get()
        } else {
            *desired_open.read()
        }
    } else {
        preview_card.is_open()
    };
    let last_open = use_hook(|| CopyValue::new(is_open_now));

    let effective_trigger_id = handle_active_trigger_id
        .clone()
        .filter(|id| !id.is_empty())
        .or_else(|| {
            active_inline_trigger_id
                .read()
                .clone()
                .filter(|id| !id.is_empty())
        })
        .or_else(|| registered_trigger_id.read().clone())
        .unwrap_or_else(|| preview_card.relationships().trigger_id().to_owned());

    // Detect trigger switches while open (covers both detached-handle and inline multi-trigger).
    {
        let prev = previous_trigger_id.peek().clone();
        if is_open_now {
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
    let current_content_key = effective_trigger_id.clone();
    sync_signal(&mut content_key_sig, current_content_key);

    let overrides_now = floating_overrides.read().clone();
    let effective_anchor_id = overrides_now
        .custom_anchor
        .clone()
        .filter(|id| !id.is_empty())
        .unwrap_or_else(|| effective_trigger_id.clone());
    let effective_content_id = content_id
        .read()
        .clone()
        .unwrap_or_else(|| preview_card.relationships().content_id().to_owned());
    let effective_arrow_id = arrow_id
        .read()
        .clone()
        .unwrap_or_else(|| preview_card.relationships().arrow_id().to_owned());
    let registered_positioner_id = positioner_id
        .read()
        .clone()
        .filter(|id| !id.is_empty())
        .or_else(|| {
            overrides_now
                .positioner_id
                .clone()
                .filter(|id| !id.is_empty())
        });
    let effective_wrapper_id = registered_positioner_id
        .clone()
        .unwrap_or_else(|| preview_card.content().wrapper_id().to_owned());
    let floating_content_target_id = if adapter.use_positioner_as_floating_content_id() {
        registered_positioner_id
            .clone()
            .unwrap_or_else(|| effective_content_id.clone())
    } else {
        effective_content_id.clone()
    };

    let on_presence_complete = use_hook(move || {
        EventHandler::new(move |open: bool| {
            if let Ok(Some(cb)) = on_open_change_complete_slot
                .try_read()
                .map(|g| g.as_ref().map(Rc::clone))
            {
                cb(open);
            }
        })
    });

    let presence = use_presence_with_keep_mounted_and_host(
        host,
        is_open_now,
        &effective_content_id,
        preview_card.lifecycle().presence().retain_mount(),
        *keep_mounted.read(),
        Some(on_presence_complete),
    );

    let effective_floating = compute_effective_floating_layer(&preview_card, &overrides_now);
    let effective_position_method = host
        .overlay_floating()
        .resolve_effective_position_method(overrides_now.position_method);

    let mut floating_spec = FloatingMonitorSpec::new_with_host(
        host,
        effective_anchor_id,
        &floating_content_target_id,
    );
    floating_spec.wrapper_id = Some(effective_wrapper_id);
    floating_spec.position_method = effective_position_method;
    floating_spec.arrow_id = Some(effective_arrow_id);
    floating_spec.boundary_id = overrides_now.collision_boundary.clone();
    floating_spec.side = effective_floating.side();
    floating_spec.align = effective_floating.align();
    floating_spec.direction = effective_floating.direction();
    floating_spec.side_offset = effective_floating.side_offset();
    floating_spec.align_offset = effective_floating.align_offset();
    floating_spec.avoid_collisions = effective_floating.avoid_collisions();
    floating_spec.collision_padding = effective_floating.collision_padding();
    floating_spec.collision_avoidance = overrides_now.collision_avoidance;
    floating_spec.arrow_padding = effective_floating.arrow_padding();
    floating_spec.hide_when_detached = effective_floating.hide_when_detached();
    floating_spec.sticky = effective_floating.sticky() == StickyStrategy::Always;
    floating_spec.namespace = Some(PREVIEW_CARD_GEOMETRY_NAMESPACE.to_owned());
    floating_spec.emit_unprefixed_vars = true;
    floating_spec.adaptive_origin = overrides_now.adaptive_origin;
    floating_spec.include_arrow_height_in_offset =
        overrides_now.include_arrow_height_in_offset.unwrap_or(true);
    floating_spec.update_mode = adapter.floating_update_mode();
    floating_spec.arrow_dimensions = Some(*arrow_dimensions.read());

    let disable_tracking = overrides_now.disable_anchor_tracking;
    let active_floating = if adapter.floating_update_mode() == FloatingUpdateMode::HostPush {
        false
    } else if adapter.keep_floating_active_while_rendered() {
        presence.should_render()
            && (!disable_tracking || !anchor_locked_once.try_read().is_ok_and(|v| *v))
    } else {
        is_open_now
            && presence.should_render()
            && (!disable_tracking || !anchor_locked_once.try_read().is_ok_and(|v| *v))
    };
    let floating = use_floating_layer_with_host(host, active_floating, floating_spec, None);
    let host_push_guard = use_guard_slot();
    let last_host_push_spec = use_hook(|| CopyValue::new(Option::<FloatingMonitorSpec>::None));
    if floating.readiness() == FloatingReadiness::Ready {
        let _ = anchor_locked_once.try_write().map(|mut w| *w = true);
    } else if !is_open_now || !presence.should_render() {
        let _ = anchor_locked_once.try_write().map(|mut w| *w = false);
    }
    if let Some(mounted) = handle_active_trigger_mounted {
        floating.capture_anchor(mounted);
    }

    let hover = use_overlay_hover_bridge_with_host(host, None);
    let pointer_up_guard = use_guard_slot();
    let tab_order_delay = use_cancellable_delay_with_host(host);
    let selection_check_delay = use_cancellable_delay_with_host(host);

    let mut focus_cfg = OverlayFocusScopeConfig::new(effective_content_id.clone());
    focus_cfg.auto_focus_on_open = false;
    focus_cfg.restore_focus_on_close = false;
    focus_cfg.suppress_tab_order = true;
    let focus_scope = use_overlay_focus_scope_with_host(
        host,
        is_open_now && adapter.register_root_focus_scope(),
        focus_cfg,
        None,
        None,
    );

    let mut dismiss_boundaries = vec![effective_content_id.clone()];
    if !effective_trigger_id.is_empty() && !dismiss_boundaries.contains(&effective_trigger_id) {
        dismiss_boundaries.push(effective_trigger_id.clone());
    }
    for tid in registered_trigger_ids.read().iter() {
        if !tid.is_empty() && !dismiss_boundaries.contains(tid) {
            dismiss_boundaries.push(tid.clone());
        }
    }
    for branch in preview_card.lifecycle().dismiss_layer().branches() {
        if !dismiss_boundaries.contains(branch) {
            dismiss_boundaries.push(branch.clone());
        }
    }
    for branch in branches.read().iter() {
        if !dismiss_boundaries.contains(branch) {
            dismiss_boundaries.push(branch.clone());
        }
    }
    let dismiss_config = OverlayDismissConfig::new(effective_content_id.clone())
        .with_boundaries(dismiss_boundaries)
        .with_modal(false)
        .with_escape_behavior(DismissBehavior::Close)
        .with_pointer_down_outside_behavior(DismissBehavior::Close)
        .with_focus_outside_behavior(DismissBehavior::Ignore);

    let on_escape_bridge = use_hook(move || {
        EventHandler::new(move |evt: EscapeKeyDownEvent| {
            let cfg = outside_config.try_read().map(|g| *g).unwrap_or_default();
            if let Some(handler) = cfg.on_escape_key_down {
                handler.call(evt.clone());
            }
            if !cfg.escape_key_down_behavior.dismisses() {
                evt.prevent_default();
            }
        })
    });
    let on_ptr_down_bridge = use_hook(move || {
        EventHandler::new(move |evt: PointerDownOutsideEvent| {
            let cfg = outside_config.try_read().map(|g| *g).unwrap_or_default();
            if let Some(handler) = cfg.on_pointer_down_outside {
                handler.call(evt.clone());
            }
            if !cfg.interact_outside_behavior.dismisses() {
                evt.prevent_default();
            }
        })
    });
    let on_interact_bridge = use_hook(move || {
        EventHandler::new(move |evt: InteractOutsideEvent| {
            let cfg = outside_config.try_read().map(|g| *g).unwrap_or_default();
            if let Some(handler) = cfg.on_interact_outside {
                handler.call(evt.clone());
            }
            if !cfg.interact_outside_behavior.dismisses() {
                evt.prevent_default();
            }
        })
    });

    let force_close_from_dismiss_details = use_hook(move || {
        EventHandler::new(
            move |(_event, change_event): (DismissEvent, ChangeEvent<bool>)| {
                if !alive.try_read().is_ok_and(|a| *a) {
                    return;
                }
                if matches!(change_event.reason(), ChangeReason::EscapeKey) {
                    sync_signal(
                        &mut instant_type,
                        resolve_preview_card_instant_type(false, false, true),
                    );
                }
                let mut desired = desired_open;
                if desired.try_peek().is_ok_and(|d| *d) {
                    if !propose_preview_card_open(
                        open_ctl,
                        on_open_change_slot,
                        false,
                        &change_event,
                    ) {
                        return;
                    }
                    let _ = desired.try_write().map(|mut w| *w = false);
                }
                reset_hover_and_selection_slots(
                    adapter,
                    content_hovered,
                    opened_via_focus,
                    is_pointer_down_on_content,
                    has_selection,
                    contain_selection,
                );
                hover.record_close();
            },
        )
    });

    let dismiss = use_overlay_dismiss_layer_with_host(
        host,
        is_open_now && adapter.register_root_dismiss_layer(),
        dismiss_config,
        DismissCallbacks {
            on_escape_key_down: Some(on_escape_bridge),
            on_pointer_down_outside: Some(on_ptr_down_bridge),
            on_focus_outside: None,
            on_interact_outside: Some(on_interact_bridge),
            on_dismiss: None,
        },
        Some(force_close_from_dismiss_details),
    );

    if is_open_now && !effective_content_id.is_empty() {
        let cfg = outside_config.try_read().map(|g| *g).unwrap_or_default();
        adapter.sync_overlay_layer_spec(
            OverlayLayerSpec::new(&effective_content_id)
                .with_modal(false)
                .with_escape_behavior(cfg.escape_key_down_behavior)
                .with_outside_press_behavior(cfg.interact_outside_behavior),
        );
    }

    let state = PreviewCardRuntimeState {
        open_ctl,
        attached_handle,
        live_preview_card,
        desired_open,
        last_controlled_open,
        last_open,
        trigger_handle,
        content_handle,
        presence,
        floating,
        host_push_guard,
        last_host_push_spec,
        dismiss,
        focus_scope,
        hover,
        pointer_up_guard,
        tab_order_delay,
        selection_check_delay,
        pointer_down_inside_trigger,
        trigger_hovered,
        content_hovered,
        opened_via_focus,
        last_pointer_type,
        is_pointer_down_on_content,
        has_selection,
        contain_selection,
        trigger_disabled,
        handle_trigger_id,
        registered_trigger_id,
        registered_trigger_ids,
        inline_trigger_handles,
        active_inline_trigger_id,
        previous_trigger_id,
        activation_direction,
        popup_size,
        previous_popup_size,
        viewport_transitioning,
        viewport_transition_delay,
        viewport_ids,
        content_key: content_key_sig,
        instant_type,
        active_close_delay_override,
        anchor_locked_once,
        positioner_id,
        content_id,
        arrow_id,
        branches,
        arrow_dimensions,
        floating_overrides,
        outside_config,
        keep_mounted,
        alive,
    };

    let runtime = PreviewCardRuntime {
        preview_card,
        on_open_change: on_open_change_slot,
        host,
        adapter,
        state,
    };

    let should_render_now = presence.should_render();
    let presence_hidden_now = presence.is_hidden();
    let rt_for_effect = runtime.clone();
    use_effect(use_reactive(
        (&is_open_now, &should_render_now, &presence_hidden_now),
        move |(open_now, render_now, presence_hidden)| {
            let was_open = state.last_open.try_read().map(|g| *g).unwrap_or(false);
            if was_open != open_now {
                let mut lo = state.last_open;
                let _ = lo.try_write().map(|mut w| *w = open_now);
            }
            if !open_now {
                reset_hover_and_selection_slots(
                    adapter,
                    state.content_hovered,
                    state.opened_via_focus,
                    state.is_pointer_down_on_content,
                    state.has_selection,
                    state.contain_selection,
                );
                // Do NOT cancel an in-flight `hover.open_delay` on initial closed flush when
                // `!was_open && !state.hover.opened_via_hover()`.
                if was_open || state.hover.opened_via_hover() {
                    state.hover.record_close();
                } else {
                    state.hover.grace().clear();
                }
                state.pointer_up_guard.clear();
                state.viewport_transition_delay.cancel();
                let mut acd = state.active_close_delay_override;
                let _ = acd.try_write().map(|mut w| *w = None);
                let mut alo = state.anchor_locked_once;
                let _ = alo.try_write().map(|mut w| *w = false);
                if !render_now || presence_hidden {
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
                }
            } else {
                arm_preview_card_pointer_up_observer(&rt_for_effect);
            }
        },
    ));

    let attached_for_drop = attached_handle;
    let lane_id = host.lane_id();
    use_drop(move || {
        if let Ok(mut flag) = alive.try_write() {
            *flag = false;
        }
        if contain_selection.try_peek().is_ok_and(|c| *c) {
            adapter.clear_body_user_select();
        }
        pointer_up_guard.clear();
        host_push_guard.clear();
        hover.cancel_all();
        tab_order_delay.cancel();
        selection_check_delay.cancel();
        viewport_transition_delay.cancel();
        if let Ok(guard) = attached_for_drop.try_read()
            && let Some((ref h, ref rid)) = *guard
        {
            unregister_detached_preview_card_runtime(lane_id, h, rid);
        }
    });

    runtime
}

impl PreviewCardRuntime {
    pub const fn host(&self) -> HostHandle {
        self.host
    }

    pub fn is_alive(&self) -> bool {
        self.state.alive.try_read().is_ok_and(|a| *a)
    }

    pub fn set_attached_handle(&self, attached: Option<(AnyPreviewCardHandle, String)>) {
        let lane_id = self.host.lane_id();
        if let Ok(prev) = self.state.attached_handle.try_read().map(|g| g.clone())
            && let Some((ref prev_h, ref prev_rid)) = prev
        {
            let changed = attached
                .as_ref()
                .is_none_or(|(h, rid)| h != prev_h || rid != prev_rid);
            if changed {
                unregister_detached_preview_card_runtime(lane_id, prev_h, prev_rid);
            }
        }
        let mut slot = self.state.attached_handle;
        if let Ok(mut w) = slot.try_write() {
            *w = attached.clone();
        }
        if let Some((handle, root_id)) = attached {
            register_detached_preview_card_runtime(lane_id, handle, root_id, self.clone());
        }
    }

    pub fn preview_card(&self) -> &PreviewCard {
        &self.preview_card
    }

    pub fn is_open(&self) -> bool {
        if self.adapter.uses_reactive_open() {
            if self.is_disabled() {
                return false;
            }
            if let Some(ctl) = self.state.open_ctl {
                return ctl.get();
            }
            self.state
                .desired_open
                .try_read()
                .map(|v| *v)
                .unwrap_or_else(|_| self.preview_card.is_open())
        } else {
            self.preview_card.is_open()
        }
    }

    pub fn is_live_open(&self) -> bool {
        if self.adapter.uses_reactive_open() {
            if self.is_disabled_peek() {
                return false;
            }
            if let Some(ctl) = self.state.open_ctl {
                return ctl.try_peek_cloned().unwrap_or(false);
            }
        }
        self.state
            .desired_open
            .try_peek()
            .map(|o| *o)
            .unwrap_or_else(|_| self.preview_card.is_open())
    }

    pub fn is_disabled(&self) -> bool {
        self.state
            .live_preview_card
            .try_peek()
            .map(|c| c.is_disabled())
            .unwrap_or_else(|_| self.preview_card.is_disabled())
            || self
                .state
                .trigger_disabled
                .try_peek()
                .map(|d| *d)
                .unwrap_or(false)
    }

    fn is_disabled_peek(&self) -> bool {
        self.is_disabled()
    }

    pub fn set_trigger_disabled(&self, disabled: bool) {
        let mut sig = self.state.trigger_disabled;
        if sig.try_peek().is_ok_and(|d| *d != disabled) {
            let _ = sig.try_write().map(|mut w| *w = disabled);
            if disabled {
                self.force_close();
            }
        }
    }

    pub fn is_exiting(&self) -> bool {
        matches!(self.state.presence.state(), PresenceState::Suspended)
    }

    pub fn presence_state(&self) -> PresenceState {
        self.state.presence.state()
    }

    pub fn is_hidden(&self) -> bool {
        self.state.presence.is_hidden()
    }

    pub fn data_state(&self) -> DataState {
        if self.adapter.uses_reactive_open() {
            if self.is_open() {
                DataState::Open
            } else {
                DataState::Closed
            }
        } else {
            self.preview_card.data_state()
        }
    }

    pub fn relationships(&self) -> &PreviewCardRelationships {
        self.preview_card.relationships()
    }

    pub fn lifecycle(&self) -> &PreviewCardLifecycle {
        self.preview_card.lifecycle()
    }

    pub fn root(&self) -> PreviewCardRootAttributes {
        let mut attrs = self.preview_card.root();
        attrs.data_state = self.data_state();
        attrs
    }

    pub fn trigger(
        &self,
        href: Option<String>,
        target: Option<String>,
        rel: Option<String>,
        disabled: bool,
    ) -> PreviewCardTriggerAttributes {
        let mut attrs = self.preview_card.trigger(href, target, rel, disabled);
        attrs.data_state = self.data_state();
        attrs
    }

    pub fn portal(&self) -> PreviewCardPortalAttributes {
        self.preview_card.portal()
    }

    pub fn should_render_portal(&self) -> bool {
        self.state.presence.should_render()
    }

    pub fn should_render_content(&self) -> bool {
        self.state.presence.should_render()
    }

    pub fn data_starting_style(&self) -> Option<&'static str> {
        self.state.presence.data_starting_style()
    }

    pub fn data_ending_style(&self) -> Option<&'static str> {
        self.state.presence.data_ending_style()
    }

    pub fn is_presence_hidden(&self) -> bool {
        self.state.presence.is_hidden()
    }

    pub fn set_keep_mounted(&self, keep_mounted: bool) {
        let mut sig = self.state.keep_mounted;
        sync_signal(&mut sig, keep_mounted);
    }

    pub fn set_custom_anchor(&self, custom_anchor: Option<String>) {
        let mut sig = self.state.floating_overrides;
        if sig.try_peek().is_ok_and(|o| o.custom_anchor != custom_anchor)
            && let Ok(mut w) = sig.try_write()
        {
            w.custom_anchor = custom_anchor;
        }
    }

    pub fn set_collision_boundary(&self, boundary: Option<String>) {
        let mut sig = self.state.floating_overrides;
        if sig
            .try_peek()
            .is_ok_and(|o| o.collision_boundary != boundary)
            && let Ok(mut w) = sig.try_write()
        {
            w.collision_boundary = boundary;
        }
    }

    pub fn set_collision_padding(&self, padding: Option<f32>) {
        let mut sig = self.state.floating_overrides;
        if sig.try_peek().is_ok_and(|o| o.collision_padding != padding)
            && let Ok(mut w) = sig.try_write()
        {
            w.collision_padding = padding;
        }
    }

    pub fn set_arrow_dimensions(&self, width: f32, height: f32) {
        let mut sig = self.state.arrow_dimensions;
        sync_signal(&mut sig, (width, height));
    }

    pub fn backdrop(&self) -> PreviewCardBackdropAttributes {
        let mut attrs = self.preview_card.backdrop();
        attrs.data_state = self.data_state();
        attrs
    }

    pub fn positioner(&self) -> PreviewCardPositionerAttributes {
        let mut positioner = self.preview_card.positioner();
        positioner.data_state = self.data_state();
        if let Some(placement) = self.placement() {
            positioner.data_side = placement.side().as_str();
            positioner.data_align = placement.align().as_str();
            positioner.anchor_hidden = placement.reference_hidden();
        } else {
            let effective = self.effective_floating_layer();
            positioner.data_side = effective.data_side();
            positioner.data_align = effective.data_align();
        }
        positioner
    }

    pub fn popup(&self) -> PreviewCardPopupAttributes {
        let mut popup = self.preview_card.popup();
        popup.data_state = self.data_state();
        if let Some(placement) = self.placement() {
            popup.data_side = placement.side().as_str();
            popup.data_align = placement.align().as_str();
        } else {
            let effective = self.effective_floating_layer();
            popup.data_side = effective.data_side();
            popup.data_align = effective.data_align();
        }
        popup.instant = *self.state.instant_type.read();
        popup
    }

    pub fn viewport(&self) -> PreviewCardViewportAttributes {
        let mut viewport = self.preview_card.viewport();
        viewport.data_state = self.data_state();
        viewport.transitioning = *self.state.viewport_transitioning.read();
        viewport.instant = *self.state.instant_type.read();
        viewport
    }

    pub fn data_instant(&self) -> Option<&'static str> {
        (*self.state.instant_type.read()).map(PreviewCardInstantTransition::as_str)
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

    pub fn floating_handle(&self) -> FloatingHandle {
        self.state.floating
    }

    pub fn capture_positioner(&self, mounted: PreviewCardMountedHandle) {
        self.state.floating.capture_content(mounted);
    }

    pub fn capture_trigger(&self, mounted: PreviewCardMountedHandle) {
        let mut trigger_handle = self.state.trigger_handle;
        let _ = trigger_handle
            .try_write()
            .map(|mut w| *w = Some(mounted.clone()));
        self.state.floating.capture_anchor(mounted);
    }

    pub fn capture_content(&self, mounted: PreviewCardMountedHandle) {
        let mut content_handle = self.state.content_handle;
        let _ = content_handle
            .try_write()
            .map(|mut w| *w = Some(mounted.clone()));
        self.state.floating.capture_content(mounted);
    }

    pub fn register_positioner_id(&self, id: impl Into<String>) {
        let id = id.into();
        if id.is_empty() {
            return;
        }
        let mut sig = self.state.positioner_id;
        sync_signal(&mut sig, Some(id));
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

    pub fn content(&self) -> PreviewCardContentAttributes {
        let mut content = self.preview_card.content();
        content.data_state = self.data_state();
        if let Some(placement) = self.placement() {
            content.data_side = placement.side().as_str();
            content.data_align = placement.align().as_str();
        } else {
            let effective = self.effective_floating_layer();
            content.data_side = effective.data_side();
            content.data_align = effective.data_align();
        }
        content
    }

    pub fn content_static(&self) -> PreviewCardContentStaticAttributes {
        let mut attrs = self.preview_card.content_static();
        attrs.data_state = self.data_state();
        attrs
    }

    pub fn arrow(&self) -> PreviewCardArrowAttributes {
        let mut arrow = self.preview_card.arrow();
        arrow.data_state = self.data_state();
        if let Some(placement) = self.placement() {
            arrow.data_side = placement.side().as_str();
            arrow.data_align = placement.align().as_str();
            arrow.uncentered = placement.arrow().uncentered();
        } else {
            let effective = self.effective_floating_layer();
            arrow.data_side = effective.data_side();
            arrow.data_align = effective.data_align();
        }
        arrow
    }

    pub fn effective_arrow_padding(&self) -> f32 {
        self.state
            .floating_overrides
            .read()
            .arrow_padding
            .unwrap_or_else(|| self.preview_card.lifecycle().floating().arrow_padding())
    }

    pub fn geometry_vars(&self, anchor: Rect, content: Size) -> GeometryVars {
        self.effective_floating_layer()
            .geometry_vars(anchor, content)
    }

    pub fn content_readiness(&self) -> FloatingReadiness {
        self.state.floating.readiness()
    }

    pub fn content_positioning_state(&self) -> &'static str {
        self.content_readiness().positioning_state()
    }

    pub fn content_css_variables(&self) -> Vec<(String, String)> {
        self.placement()
            .map(|placement| PreviewCard::content_css_variables(placement.geometry()))
            .unwrap_or_default()
    }

    pub fn content_css_custom_properties(&self) -> String {
        if self.adapter.floating_update_mode() == FloatingUpdateMode::HostPush {
            serialize_css_custom_properties(&self.content_css_variables())
        } else {
            self.state.floating.css_custom_properties(None)
        }
    }

    pub fn wrapper_style(&self) -> String {
        self.state.floating.wrapper_style()
    }

    pub fn clear_content_z_index(&self) {
        self.state.floating.clear_z_index();
    }

    pub fn placement(&self) -> Option<FloatingPlacement> {
        self.state.floating.placement()
    }

    pub fn is_contain_selection(&self) -> bool {
        *self.state.contain_selection.read()
    }

    pub fn has_selection(&self) -> bool {
        self.reconcile_selection_state()
    }

    fn reconcile_selection_state(&self) -> bool {
        if let Some(live) = self.adapter.live_text_selection(&self.effective_content_id()) {
            let mut hs = self.state.has_selection;
            let _ = hs.try_write().map(|mut w| *w = live);
            live
        } else {
            self.state
                .has_selection
                .try_read()
                .map(|s| *s)
                .unwrap_or(false)
        }
    }

    pub fn is_pointer_down_on_content(&self) -> bool {
        self.state
            .is_pointer_down_on_content
            .try_read()
            .map(|p| *p)
            .unwrap_or(false)
    }

    pub fn register_content_id(&self, id: impl Into<String>) {
        let id = id.into();
        let mut sig = self.state.content_id;
        sync_signal(&mut sig, Some(id.clone()));
        self.state.dismiss.rename(&id);
        self.state.focus_scope.rename_container_id(&id);
        self.sync_host_push_floating();
    }

    pub fn unregister_content_id(&self, id: &str) {
        let mut sig = self.state.content_id;
        if sig.try_peek().is_ok_and(|c| c.as_deref() == Some(id))
            && let Ok(mut w) = sig.try_write()
        {
            *w = None;
        }
    }

    pub fn register_trigger_id(&self, id: impl Into<String>) {
        let mut sig = self.state.registered_trigger_id;
        sync_signal(&mut sig, Some(id.into()));
    }

    pub fn set_trigger_id(&self, id: impl Into<String>) {
        self.register_trigger_id(id);
    }

    pub fn unregister_trigger_id(&self, id: &str) {
        let mut sig = self.state.registered_trigger_id;
        if sig.try_peek().is_ok_and(|c| c.as_deref() == Some(id))
            && let Ok(mut w) = sig.try_write()
        {
            *w = None;
        }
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
        let mut tid = self.state.registered_trigger_id;
        if tid.try_peek().is_ok_and(|cur| cur.is_none()) {
            sync_signal(&mut tid, Some(id));
        }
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

    pub fn capture_inline_trigger(&self, id: &str, mounted: PreviewCardMountedHandle) {
        let mut handles = self.state.inline_trigger_handles;
        if let Ok(mut map) = handles.try_write() {
            map.insert(id.to_owned(), mounted.clone());
        }
        let active_id = self.effective_trigger_id();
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
            self.state.floating.capture_anchor(mounted);
        }
    }

    pub fn activate_inline_trigger(&self, id: &str) {
        let mut active = self.state.active_inline_trigger_id;
        sync_signal(&mut active, Some(id.to_owned()));
        let mut tid = self.state.registered_trigger_id;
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
            self.state.floating.capture_anchor(mounted);
        }
    }

    pub fn is_trigger_active(&self, id: &str) -> bool {
        self.is_open() && self.effective_trigger_id() == id
    }

    pub fn register_arrow_id(&self, id: impl Into<String>) {
        let id = id.into();
        let mut sig = self.state.arrow_id;
        sync_signal(&mut sig, Some(id.clone()));
        self.state.floating.register_arrow_id(id);
    }

    pub fn unregister_arrow_id(&self, id: &str) {
        let mut sig = self.state.arrow_id;
        if sig.try_peek().is_ok_and(|c| c.as_deref() == Some(id))
            && let Ok(mut w) = sig.try_write()
        {
            *w = None;
        }
        self.state.floating.unregister_arrow_id(id);
    }

    pub fn register_branch(&self, branch: String) {
        if branch.is_empty() {
            return;
        }
        let mut sig = self.state.branches;
        let already = sig
            .try_peek()
            .is_ok_and(|items| items.iter().any(|existing| existing == &branch));
        if !already
            && let Ok(mut w) = sig.try_write()
        {
            w.push(branch);
        }
        if let Ok(list) = sig.try_peek() {
            self.state.dismiss.update_boundaries(&list);
        }
    }

    pub fn unregister_branch(&self, branch: &str) {
        let mut sig = self.state.branches;
        if sig
            .try_peek()
            .is_ok_and(|items| items.iter().any(|existing| existing == branch))
            && let Ok(mut w) = sig.try_write()
        {
            w.retain(|existing| existing != branch);
        }
        if let Ok(list) = sig.try_peek() {
            self.state.dismiss.update_boundaries(&list);
        }
    }

    pub fn branches_signal(&self) -> Signal<Vec<String>> {
        self.state.branches
    }

    pub fn effective_trigger_id(&self) -> String {
        self.state
            .handle_trigger_id
            .try_peek()
            .ok()
            .and_then(|id| id.clone())
            .filter(|id| !id.is_empty())
            .or_else(|| {
                self.state
                    .active_inline_trigger_id
                    .try_peek()
                    .ok()
                    .and_then(|id| id.clone())
                    .filter(|id| !id.is_empty())
            })
            .or_else(|| {
                self.state
                    .registered_trigger_id
                    .try_peek()
                    .ok()
                    .and_then(|id| id.clone())
            })
            .unwrap_or_else(|| self.preview_card.relationships().trigger_id().to_owned())
    }

    pub fn trigger_id(&self) -> String {
        self.effective_trigger_id()
    }

    pub fn anchor_id(&self, custom_anchor: Option<&str>) -> String {
        if let Some(custom) = custom_anchor.filter(|s| !s.is_empty()) {
            return custom.to_owned();
        }
        if let Ok(overrides) = self.state.floating_overrides.try_peek()
            && let Some(ref custom) = overrides.custom_anchor
            && !custom.is_empty()
        {
            return custom.clone();
        }
        self.effective_trigger_id()
    }

    pub fn effective_content_id(&self) -> String {
        self.state
            .content_id
            .try_peek()
            .ok()
            .and_then(|id| id.clone())
            .unwrap_or_else(|| self.preview_card.relationships().content_id().to_owned())
    }

    pub fn content_id(&self) -> String {
        self.effective_content_id()
    }

    pub fn arrow_id(&self) -> String {
        self.state
            .arrow_id
            .try_peek()
            .ok()
            .and_then(|id| id.clone())
            .unwrap_or_else(|| self.preview_card.relationships().arrow_id().to_owned())
    }

    pub fn set_floating_overrides(&self, overrides: PreviewCardFloatingOverrides) {
        let mut sig = self.state.floating_overrides;
        sync_signal(&mut sig, overrides);
        self.sync_host_push_floating();
    }

    pub fn sync_host_push_floating(&self) {
        if self.adapter.floating_update_mode() != FloatingUpdateMode::HostPush {
            return;
        }
        if !self.is_live_open() && !self.is_exiting() {
            self.state.host_push_guard.clear();
            let mut lhps = self.state.last_host_push_spec;
            let _ = lhps.try_write().map(|mut w| *w = None);
            let mut alo = self.state.anchor_locked_once;
            let _ = alo.try_write().map(|mut w| *w = false);
            return;
        }
        let overrides = self
            .state
            .floating_overrides
            .try_peek()
            .map(|o| o.clone())
            .unwrap_or_default();
        let disable_tracking = overrides.disable_anchor_tracking;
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
        let wrapper_id = self
            .state
            .positioner_id
            .try_peek()
            .ok()
            .and_then(|g| g.clone())
            .filter(|id| !id.is_empty())
            .or_else(|| overrides.positioner_id.clone().filter(|id| !id.is_empty()));
        let Some(wrapper_id) = wrapper_id else {
            return;
        };
        let effective_floating = compute_effective_floating_layer(&self.preview_card, &overrides);
        let anchor_id = self.anchor_id(None);
        let content_id = self.effective_content_id();
        let arrow_id = self.arrow_id();
        let arrow_dims = self
            .state
            .arrow_dimensions
            .try_peek()
            .map(|d| *d)
            .unwrap_or((10.0, 5.0));

        let mut spec = FloatingMonitorSpec::new_with_host(self.host, anchor_id, &content_id);
        spec.wrapper_id = Some(wrapper_id);
        spec.position_method = self
            .host
            .overlay_floating()
            .resolve_effective_position_method(overrides.position_method);
        spec.arrow_id = Some(arrow_id.clone());
        spec.boundary_id = overrides.collision_boundary.clone();
        spec.side = effective_floating.side();
        spec.align = effective_floating.align();
        spec.direction = effective_floating.direction();
        spec.side_offset = effective_floating.side_offset();
        spec.align_offset = effective_floating.align_offset();
        spec.avoid_collisions = effective_floating.avoid_collisions();
        spec.collision_padding = effective_floating.collision_padding();
        spec.collision_avoidance = overrides.collision_avoidance;
        spec.arrow_padding = effective_floating.arrow_padding();
        spec.hide_when_detached = effective_floating.hide_when_detached();
        spec.sticky = effective_floating.sticky() == StickyStrategy::Always;
        spec.namespace = Some(PREVIEW_CARD_GEOMETRY_NAMESPACE.to_owned());
        spec.emit_unprefixed_vars = true;
        spec.adaptive_origin = overrides.adaptive_origin;
        spec.include_arrow_height_in_offset =
            overrides.include_arrow_height_in_offset.unwrap_or(true);
        spec.update_mode = FloatingUpdateMode::HostPush;
        spec.arrow_dimensions = Some(arrow_dims);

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
                    if is_ready && disable_tracking {
                        let mut alo = anchor_locked_once;
                        let _ = alo.try_write().map(|mut w| *w = true);
                        guard_slot.clear();
                    }
                }),
            )
        });
    }

    pub fn set_outside_config(&self, config: PreviewCardOutsideConfig) {
        let mut slot = self.state.outside_config;
        let _ = slot.try_write().map(|mut w| *w = config);
    }

    pub fn resync_positioning_if_open(&self) {
        if self.is_live_open() {
            self.state.floating.refresh();
        }
    }

    pub fn trigger_has_focus(&self) -> bool {
        let handle = self
            .state
            .trigger_handle
            .try_peek()
            .ok()
            .and_then(|h| h.clone());
        let trigger_id = self.effective_trigger_id();
        self.adapter.is_trigger_focused(&trigger_id, handle)
    }

    pub fn host_pointer_is_touch(&self) -> bool {
        self.adapter.host_pointer_is_touch()
    }

    pub fn has_active_grace_monitor(&self) -> bool {
        self.state.hover.grace().is_active()
    }

    pub fn stop_grace_monitor(&self) {
        self.state.hover.grace().clear();
    }

    fn hover_leave_vetoed(&self) -> bool {
        self.state.opened_via_focus.try_read().is_ok_and(|f| *f)
            || self.has_selection()
            || self.is_pointer_down_on_content()
    }

    pub fn start_hover_grace_corridor(&self, exit_point: Point2D, from_trigger: bool) -> bool {
        if !self.is_live_open() {
            return false;
        }

        let trigger_id = self.anchor_id(None);
        let content_id = self.effective_content_id();
        let pointer_host = self.host.overlay_pointer();

        let (Some(trigger_rect), Some(content_rect)) = (
            pointer_host.element_rect(&trigger_id),
            pointer_host.element_rect(&content_id),
        ) else {
            return false;
        };

        let transit = GraceTransit::new(exit_point, trigger_rect, content_rect, Some(5.0), true)
            .with_has_landed(!from_trigger);

        let rt_veto = self.clone();
        let runtime = self.clone();
        let status = self.state.hover.grace().start_with_exit_point_and_veto(
            exit_point,
            transit,
            Some(PREVIEW_CARD_GRACE_STALL_TIMEOUT_MS),
            move || rt_veto.hover_leave_vetoed(),
            move |outcome| match outcome {
                GraceCorridorOutcome::InTransit(_) => {}
                GraceCorridorOutcome::ReachedTarget(_) => {
                    runtime.cancel_close();
                }
                GraceCorridorOutcome::ExitedCorridor(_) | GraceCorridorOutcome::Stalled => {
                    runtime.schedule_close();
                }
            },
        );
        !matches!(status, GraceTransitStatus::ExitedCorridor)
    }

    pub fn mount_trigger(&self) -> impl FnMut(MountedEvent) + 'static {
        let runtime = self.clone();
        move |event| {
            runtime.capture_trigger(event.data());
        }
    }

    pub fn mount_content(&self) -> impl FnMut(MountedEvent) + 'static {
        let runtime = self.clone();
        move |event| {
            runtime.capture_content(event.data());
            let content_id = runtime.effective_content_id();
            runtime.adapter.remove_from_tab_order(&content_id);

            let rt_next = runtime.clone();
            runtime.state.tab_order_delay.schedule_next_frame(move || {
                if rt_next.is_alive() && rt_next.is_live_open() {
                    rt_next
                        .adapter
                        .remove_from_tab_order(&rt_next.effective_content_id());
                }
            });
        }
    }

    pub fn mount_content_static(&self) -> impl FnMut(MountedEvent) + 'static {
        let runtime = self.clone();
        move |event| {
            let mut content_handle = runtime.state.content_handle;
            let _ = content_handle
                .try_write()
                .map(|mut w| *w = Some(event.data()));
            let content_id = runtime.effective_content_id();
            runtime.adapter.remove_from_tab_order(&content_id);

            let rt_next = runtime.clone();
            runtime.state.tab_order_delay.schedule_next_frame(move || {
                if rt_next.is_alive() && rt_next.is_live_open() {
                    rt_next
                        .adapter
                        .remove_from_tab_order(&rt_next.effective_content_id());
                }
            });
        }
    }

    pub fn trigger_touch_start(&self) -> impl FnMut(Event<TouchData>) + 'static {
        move |event| {
            event.prevent_default();
        }
    }

    pub fn handle_trigger_pointer_down_raw(&self, pointer_type: &str) {
        if self.is_disabled() {
            return;
        }
        self.cancel_pending_open();
        let mut pdi = self.state.pointer_down_inside_trigger;
        let _ = pdi.try_write().map(|mut w| *w = true);
        let mut lpt = self.state.last_pointer_type;
        let _ = lpt.try_write().map(|mut w| *w = Some(pointer_type.to_owned()));
    }

    pub fn handle_trigger_pointer_down(&self, event: &Event<PointerData>) {
        self.handle_trigger_pointer_down_raw(&event.pointer_type());
    }

    pub fn trigger_pointer_down(&self) -> impl FnMut(Event<PointerData>) + 'static {
        let runtime = self.clone();
        move |event| {
            runtime.handle_trigger_pointer_down(&event);
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub fn handle_trigger_pointer_enter_raw(
        &self,
        trigger_id: Option<&str>,
        handle: Option<&AnyPreviewCardHandle>,
        item_disabled: bool,
        delay: Option<u64>,
        close_delay: Option<u64>,
        pointer_type: &str,
    ) {
        if item_disabled
            || self.is_disabled()
            || PreviewCardInteractionState::is_touch_pointer(pointer_type)
        {
            return;
        }
        let was_open = self.is_live_open();
        let prev_tid = self.effective_trigger_id();
        let switched_trigger = trigger_id.is_some_and(|tid| was_open && prev_tid != tid);

        if let Some(tid) = trigger_id {
            if let Some(h) = handle {
                h.activate_trigger(tid, false);
            } else {
                self.activate_inline_trigger(tid);
            }
        }
        let mut acd = self.state.active_close_delay_override;
        let _ = acd.try_write().map(|mut w| *w = close_delay);
        let mut th = self.state.trigger_hovered;
        let _ = th.try_write().map(|mut w| *w = true);
        let mut lpt = self.state.last_pointer_type;
        if lpt.try_read().ok().and_then(|p| p.clone()).as_deref() != Some("touch") {
            let _ = lpt.try_write().map(|mut w| *w = None);
        }
        self.cancel_close();
        self.stop_grace_monitor();
        let ctx = ChangeContext::new(ChangeReason::Hover, ChangeSource::Mouse);
        if switched_trigger {
            let mut it = self.state.instant_type;
            sync_signal(&mut it, None);
            let change_event = ChangeEvent::new(true, ctx);
            let _ = propose_preview_card_open_force_notify(
                self.state.open_ctl,
                self.on_open_change,
                true,
                &change_event,
            );
            return;
        }
        self.schedule_open_with_context_and_delay(false, delay, ctx);
    }

    pub fn handle_trigger_pointer_enter(
        &self,
        trigger_id: Option<&str>,
        handle: Option<&AnyPreviewCardHandle>,
        item_disabled: bool,
        delay: Option<u64>,
        close_delay: Option<u64>,
        event: &Event<PointerData>,
    ) {
        self.handle_trigger_pointer_enter_raw(
            trigger_id,
            handle,
            item_disabled,
            delay,
            close_delay,
            &event.pointer_type(),
        );
    }

    pub fn trigger_pointer_enter(
        &self,
        item_disabled: bool,
    ) -> impl FnMut(Event<PointerData>) + 'static {
        let runtime = self.clone();
        move |event| {
            runtime.handle_trigger_pointer_enter(None, None, item_disabled, None, None, &event);
        }
    }

    pub fn handle_trigger_pointer_leave_raw(
        &self,
        item_disabled: bool,
        close_delay: Option<u64>,
        pointer_type: &str,
        exit_point: Option<Point2D>,
    ) {
        if item_disabled || PreviewCardInteractionState::is_touch_pointer(pointer_type) {
            return;
        }
        let mut th = self.state.trigger_hovered;
        let _ = th.try_write().map(|mut w| *w = false);

        self.cancel_pending_open();

        if !self.is_live_open() {
            return;
        }

        if self.hover_leave_vetoed() {
            return;
        }

        if let Some(point) = exit_point
            && self.start_hover_grace_corridor(point, true)
        {
            return;
        }
        if !self.has_active_grace_monitor() {
            self.schedule_close_with_context_and_delay(
                close_delay,
                ChangeContext::new(ChangeReason::Hover, ChangeSource::Mouse),
            );
        }
    }

    pub fn handle_trigger_pointer_leave(
        &self,
        item_disabled: bool,
        close_delay: Option<u64>,
        event: &Event<PointerData>,
    ) {
        let coords = event.client_coordinates();
        self.handle_trigger_pointer_leave_raw(
            item_disabled,
            close_delay,
            &event.pointer_type(),
            Some(Point2D::new(coords.x, coords.y)),
        );
    }

    pub fn trigger_pointer_leave(
        &self,
        item_disabled: bool,
    ) -> impl FnMut(Event<PointerData>) + 'static {
        let runtime = self.clone();
        move |event| {
            runtime.handle_trigger_pointer_leave(item_disabled, None, &event);
        }
    }

    pub fn handle_trigger_focus(
        &self,
        trigger_id: Option<&str>,
        handle: Option<&AnyPreviewCardHandle>,
        item_disabled: bool,
        delay: Option<u64>,
        close_delay: Option<u64>,
    ) {
        if item_disabled || self.is_disabled() {
            return;
        }
        let opened_from_pointer = self
            .state
            .pointer_down_inside_trigger
            .try_read()
            .is_ok_and(|p| *p);
        let mut pdi = self.state.pointer_down_inside_trigger;
        let _ = pdi.try_write().map(|mut w| *w = false);

        let is_touch = self
            .state
            .last_pointer_type
            .try_read()
            .ok()
            .and_then(|p| p.clone())
            .as_deref()
            .is_some_and(PreviewCardInteractionState::is_touch_pointer);
        if is_touch || self.host_pointer_is_touch() {
            return;
        }

        if self.ignore_non_keyboard_focus() {
            if opened_from_pointer {
                return;
            }
            let effective_tid = trigger_id
                .map(str::to_owned)
                .unwrap_or_else(|| self.effective_trigger_id());
            let trigger_handle = if trigger_id.is_some() {
                None
            } else {
                self.state
                    .trigger_handle
                    .try_peek()
                    .ok()
                    .and_then(|h| h.clone())
            };
            let focus_visible = self
                .adapter
                .is_trigger_focus_visible(&effective_tid, trigger_handle);
            if focus_visible == Some(false) {
                return;
            }
        }

        let was_open = self.is_live_open();
        let prev_tid = self.effective_trigger_id();
        let switched_trigger = trigger_id.is_some_and(|tid| was_open && prev_tid != tid);

        if let Some(tid) = trigger_id {
            if let Some(h) = handle {
                h.activate_trigger(tid, false);
            } else {
                self.activate_inline_trigger(tid);
            }
        }
        let mut acd = self.state.active_close_delay_override;
        let _ = acd.try_write().map(|mut w| *w = close_delay);
        let mut ovf = self.state.opened_via_focus;
        let _ = ovf.try_write().map(|mut w| *w = true);
        self.cancel_close();
        self.stop_grace_monitor();
        let ctx = ChangeContext::new(ChangeReason::Focus, ChangeSource::Keyboard);
        if switched_trigger {
            let change_event = ChangeEvent::new(true, ctx);
            let _ = propose_preview_card_open_force_notify(
                self.state.open_ctl,
                self.on_open_change,
                true,
                &change_event,
            );
            return;
        }
        self.schedule_open_with_context_and_delay(
            self.adapter.focus_opens_immediately(),
            delay,
            ctx,
        );
    }

    pub fn trigger_focus(&self, item_disabled: bool) -> impl FnMut(Event<FocusData>) + 'static {
        let runtime = self.clone();
        move |_| {
            runtime.handle_trigger_focus(None, None, item_disabled, None, None);
        }
    }

    pub fn handle_trigger_blur(&self, close_delay: Option<u64>) {
        let mut pdi = self.state.pointer_down_inside_trigger;
        let _ = pdi.try_write().map(|mut w| *w = false);
        let mut lpt = self.state.last_pointer_type;
        let _ = lpt.try_write().map(|mut w| *w = None);
        let mut ovf = self.state.opened_via_focus;
        let _ = ovf.try_write().map(|mut w| *w = false);

        let trigger_hovered = self.state.trigger_hovered.try_read().is_ok_and(|h| *h);
        let content_hovered = self.state.content_hovered.try_read().is_ok_and(|h| *h);
        if !trigger_hovered
            && !content_hovered
            && !self.has_selection()
            && !self.is_pointer_down_on_content()
        {
            self.schedule_close_with_context_and_delay(
                close_delay,
                ChangeContext::new(ChangeReason::FocusOut, ChangeSource::Keyboard),
            );
        }
    }

    pub fn trigger_blur(&self) -> impl FnMut(Event<FocusData>) + 'static {
        let runtime = self.clone();
        move |_| {
            runtime.handle_trigger_blur(None);
        }
    }

    pub fn handle_content_pointer_down(&self) {
        let mut contain = self.state.contain_selection;
        sync_signal(&mut contain, true);
        let mut hs = self.state.has_selection;
        let _ = hs.try_write().map(|mut w| *w = false);
        let mut down = self.state.is_pointer_down_on_content;
        let _ = down.try_write().map(|mut w| *w = true);
        self.cancel_close();
        self.adapter.set_body_user_select_none();
    }

    pub fn content_pointer_down(&self) -> impl FnMut(Event<PointerData>) + 'static {
        let runtime = self.clone();
        move |event| {
            event.stop_propagation();
            runtime.handle_content_pointer_down();
        }
    }

    pub fn handle_content_pointer_enter_raw(&self, pointer_type: &str) {
        if self.is_disabled() || PreviewCardInteractionState::is_touch_pointer(pointer_type) {
            return;
        }
        let mut ch = self.state.content_hovered;
        let _ = ch.try_write().map(|mut w| *w = true);
        self.state.hover.on_popup_enter();
    }

    pub fn content_pointer_enter(&self) -> impl FnMut(Event<PointerData>) + 'static {
        let runtime = self.clone();
        move |event| {
            runtime.handle_content_pointer_enter_raw(&event.pointer_type());
        }
    }

    pub fn handle_content_pointer_leave_raw(
        &self,
        pointer_type: &str,
        exit_point: Option<Point2D>,
    ) {
        if PreviewCardInteractionState::is_touch_pointer(pointer_type) {
            return;
        }
        let mut ch = self.state.content_hovered;
        let _ = ch.try_write().map(|mut w| *w = false);

        if !self.is_live_open() || self.hover_leave_vetoed() {
            return;
        }

        if let Some(point) = exit_point
            && self.start_hover_grace_corridor(point, false)
        {
            return;
        }
        if !self.has_active_grace_monitor()
            && !self.state.trigger_hovered.try_read().is_ok_and(|h| *h)
        {
            self.schedule_close();
        }
    }

    pub fn content_pointer_leave(&self) -> impl FnMut(Event<PointerData>) + 'static {
        let runtime = self.clone();
        move |event| {
            let coords = event.client_coordinates();
            runtime.handle_content_pointer_leave_raw(
                &event.pointer_type(),
                Some(Point2D::new(coords.x, coords.y)),
            );
        }
    }

    pub fn handle_escape_keydown(&self, event: &Event<KeyboardData>) {
        if !self.state.dismiss.is_alive()
            || is_ime_composing_key(event)
            || !is_escape_key(&event.key())
        {
            return;
        }
        let cfg = self
            .state
            .outside_config
            .try_read()
            .map(|c| *c)
            .unwrap_or_default();
        if !cfg.escape_key_down_behavior.dismisses()
            || self.adapter.is_overlay_escape_consumed()
            || !self.state.dismiss.is_topmost()
        {
            return;
        }
        let decision = self
            .state
            .dismiss
            .dispatch_reason(OverlayDismissReason::Escape);
        if !decision.consumed {
            return;
        }
        if !decision.canceled {
            event.prevent_default();
        }
        if !cfg.escape_key_down_behavior.bubbles() && !decision.allow_propagation {
            event.stop_propagation();
            self.adapter.mark_overlay_escape_consumed();
        }
    }

    pub fn escape_keydown(&self) -> impl FnMut(Event<KeyboardData>) + 'static {
        let runtime = self.clone();
        move |event| {
            runtime.handle_escape_keydown(&event);
        }
    }

    pub fn dismiss_escape(&self) -> bool {
        if !self.is_live_open() || self.adapter.is_overlay_escape_consumed() {
            return false;
        }
        let effective_content_id = self.effective_content_id();
        if !self.adapter.is_topmost_overlay_layer(&effective_content_id) {
            return false;
        }
        let stack = self.dismiss_stack();
        let should_dismiss_layer = self.state.live_preview_card.with_peek(|c| {
            let mut layer = c.lifecycle().dismiss_layer().clone();
            layer.set_id(effective_content_id.clone());
            layer.should_dismiss_escape(&stack)
        });
        if !should_dismiss_layer {
            return false;
        }

        let cfg = self
            .state
            .outside_config
            .try_read()
            .map(|c| *c)
            .unwrap_or_default();
        let evt: EscapeKeyDownEvent = PreventableEvent::empty();
        if let Some(handler) = cfg.on_escape_key_down {
            handler.call(evt.clone());
        }
        if cfg.escape_key_down_behavior.dismisses() && !evt.is_default_prevented() {
            let mut it = self.state.instant_type;
            sync_signal(&mut it, resolve_preview_card_instant_type(false, false, true));
            let change_event = ChangeEvent::new(
                false,
                ChangeContext::new(ChangeReason::EscapeKey, ChangeSource::Keyboard),
            );
            if !self.force_close_with_event(&change_event) {
                return false;
            }
            if !cfg.escape_key_down_behavior.bubbles() && !change_event.is_propagation_allowed() {
                self.adapter.mark_overlay_escape_consumed();
            }
            return true;
        }
        false
    }

    pub fn dismiss_outside_pointer(&self, target: Option<&str>) -> bool {
        if !self.is_live_open() {
            return false;
        }
        let target_owned = target.map(str::to_owned);
        let stack = self.dismiss_stack();
        let effective_content_id = self.effective_content_id();
        let branches_sig = self.state.branches;
        let should_dismiss_layer = self.state.live_preview_card.with_peek(|c| {
            let mut layer = c.lifecycle().dismiss_layer().clone();
            layer.set_id(effective_content_id.clone());
            if let Ok(branches) = branches_sig.try_peek() {
                for branch in branches.iter() {
                    layer.register_branch(branch.clone());
                }
            }
            layer.should_dismiss_outside_pointer(target_owned.as_ref(), &stack)
        });
        if !should_dismiss_layer {
            return false;
        }

        let cfg = self
            .state
            .outside_config
            .try_read()
            .map(|c| *c)
            .unwrap_or_default();
        let out_evt: PointerDownOutsideEvent = PreventableEvent::new(target_owned);
        if let Some(handler) = cfg.on_pointer_down_outside {
            handler.call(out_evt.clone());
        }
        if let Some(handler) = cfg.on_interact_outside {
            handler.call(out_evt.clone());
        }
        if cfg.interact_outside_behavior.dismisses() && !out_evt.is_default_prevented() {
            let change_event = ChangeEvent::new(
                false,
                ChangeContext::new(ChangeReason::OutsidePress, ChangeSource::Mouse),
            );
            if !self.force_close_with_event(&change_event) {
                return false;
            }
            if change_event.is_propagation_allowed() {
                self.adapter
                    .mark_outside_press_propagating(&effective_content_id);
            }
            return true;
        }
        false
    }

    pub fn schedule_open(&self, immediate: bool) {
        self.schedule_open_with_context_and_delay(
            immediate,
            None,
            ChangeContext::new(ChangeReason::Hover, ChangeSource::Mouse),
        );
    }

    fn schedule_open_with_context_and_delay(
        &self,
        immediate: bool,
        delay_override: Option<u64>,
        ctx: ChangeContext,
    ) {
        if !self.is_alive() || self.is_disabled() {
            return;
        }
        self.cancel_close();
        if self.is_live_open() {
            return;
        }

        let open_delay_ms = delay_override.unwrap_or_else(|| self.open_delay_ms());
        let close_delay_ms = self.effective_close_delay_ms(None);
        let runtime = self.clone();
        self.state.hover.schedule_open(
            open_delay_ms,
            close_delay_ms,
            immediate,
            move || {
                if runtime.is_alive() && !runtime.is_disabled() {
                    runtime.commit_open_with_context(true, ctx);
                }
            },
        );
    }

    pub fn cancel_pending_open(&self) {
        self.state.hover.cancel_all();
    }

    pub fn cancel_close(&self) {
        self.state.hover.on_popup_enter();
    }

    pub fn cancel_pending_close(&self) {
        self.cancel_close();
    }

    pub fn schedule_close(&self) {
        self.schedule_close_with_context_and_delay(
            None,
            ChangeContext::new(ChangeReason::Hover, ChangeSource::Mouse),
        );
    }

    fn effective_close_delay_ms(&self, delay_override: Option<u64>) -> u64 {
        delay_override
            .or_else(|| {
                self.state
                    .active_close_delay_override
                    .try_read()
                    .ok()
                    .and_then(|v| *v)
            })
            .unwrap_or_else(|| self.close_delay_ms())
    }

    fn schedule_close_with_context_and_delay(
        &self,
        delay_override: Option<u64>,
        ctx: ChangeContext,
    ) {
        if !self.is_alive() {
            return;
        }
        self.cancel_pending_open();

        if self.has_selection() || self.is_pointer_down_on_content() {
            return;
        }

        let close_delay_ms = self.effective_close_delay_ms(delay_override);
        if close_delay_ms == 0 {
            self.cancel_close();
            self.try_commit_close_with_context(ctx);
            return;
        }

        let rt_veto = self.clone();
        let runtime = self.clone();
        self.state.hover.on_trigger_leave(
            "",
            "",
            Point2D::new(0.0, 0.0),
            &[],
            HoverCorridorOptions::default(),
            close_delay_ms,
            move || rt_veto.hover_leave_vetoed(),
            move || {
                if runtime.is_alive() {
                    runtime.try_commit_close_with_context(ctx);
                }
            },
        );
    }

    pub fn force_close(&self) {
        let change_event = ChangeEvent::new(
            false,
            ChangeContext::new(ChangeReason::Programmatic, ChangeSource::Programmatic),
        );
        let _ = self.force_close_with_event(&change_event);
    }

    pub fn force_close_with_event(&self, change_event: &ChangeEvent<bool>) -> bool {
        if !self.is_alive() {
            return false;
        }
        if self.is_live_open() && !self.commit_open_with_event(false, change_event) {
            return false;
        }
        reset_hover_and_selection_slots(
            self.adapter,
            self.state.content_hovered,
            self.state.opened_via_focus,
            self.state.is_pointer_down_on_content,
            self.state.has_selection,
            self.state.contain_selection,
        );
        self.state.hover.record_close();
        let cid = self.effective_content_id();
        self.adapter.restore_tab_order(&cid);
        true
    }

    fn try_commit_close_with_context(&self, ctx: ChangeContext) {
        let trigger_hovered = self.state.trigger_hovered.try_read().is_ok_and(|h| *h);
        let content_hovered = self.state.content_hovered.try_read().is_ok_and(|h| *h);
        let opened_via_focus = self.state.opened_via_focus.try_read().is_ok_and(|f| *f);

        if !trigger_hovered
            && !content_hovered
            && !opened_via_focus
            && !self.has_selection()
            && !self.is_pointer_down_on_content()
            && self.is_live_open()
        {
            self.commit_open_with_context(false, ctx);
        }
    }

    fn commit_open_with_context(&self, next_open: bool, ctx: ChangeContext) -> bool {
        let change_event = ChangeEvent::new(next_open, ctx);
        self.commit_open_with_event(next_open, &change_event)
    }

    fn commit_open_with_event(&self, next_open: bool, change_event: &ChangeEvent<bool>) -> bool {
        let mut desired = self.state.desired_open;
        if desired.try_peek().is_ok_and(|d| *d == next_open) {
            return true;
        }
        if next_open {
            let via_focus = self.state.opened_via_focus.try_read().is_ok_and(|f| *f);
            let mut it = self.state.instant_type;
            sync_signal(
                &mut it,
                resolve_preview_card_instant_type(true, via_focus, false),
            );
        } else {
            let is_escape = matches!(change_event.reason(), ChangeReason::EscapeKey);
            let mut it = self.state.instant_type;
            sync_signal(
                &mut it,
                resolve_preview_card_instant_type(false, false, is_escape),
            );
        }
        if !propose_preview_card_open(
            self.state.open_ctl,
            self.on_open_change,
            next_open,
            change_event,
        ) {
            return false;
        }
        let _ = desired.try_write().map(|mut w| *w = next_open);
        true
    }

    fn open_delay_ms(&self) -> u64 {
        self.state
            .live_preview_card
            .try_peek()
            .map(|c| c.open_delay_ms())
            .unwrap_or_else(|_| self.preview_card.open_delay_ms())
    }

    fn close_delay_ms(&self) -> u64 {
        self.state
            .live_preview_card
            .try_peek()
            .map(|c| c.close_delay_ms())
            .unwrap_or_else(|_| self.preview_card.close_delay_ms())
    }

    fn ignore_non_keyboard_focus(&self) -> bool {
        self.state
            .live_preview_card
            .try_peek()
            .map(|c| c.ignore_non_keyboard_focus())
            .unwrap_or_else(|_| self.preview_card.ignore_non_keyboard_focus())
    }

    fn effective_floating_layer(&self) -> FloatingLayer {
        let overrides = self
            .state
            .floating_overrides
            .try_peek()
            .map(|o| o.clone())
            .unwrap_or_default();
        compute_effective_floating_layer(&self.preview_card, &overrides)
    }

    fn dismiss_stack(&self) -> Vec<String> {
        let active = self.adapter.active_overlay_layers_snapshot();
        if active.is_empty() {
            vec![self.effective_content_id()]
        } else {
            active
        }
    }

    pub fn focus_scope(&self) -> OverlayFocusScopeHandle {
        self.state.focus_scope
    }
}

fn arm_preview_card_pointer_up_observer(runtime: &PreviewCardRuntime) {
    let rt = runtime.clone();
    runtime
        .state
        .pointer_up_guard
        .arm_with(move |expected_gen| {
            let rt_cb = rt.clone();
            rt.adapter.arm_pointer_up_listener(Rc::new(move || {
                if !rt_cb.is_alive() || rt_cb.state.pointer_up_guard.generation() != expected_gen {
                    return;
                }
                let was_containing = rt_cb.state.contain_selection.try_peek().is_ok_and(|c| *c);
                let was_pointer_down = rt_cb
                    .state
                    .is_pointer_down_on_content
                    .try_read()
                    .is_ok_and(|p| *p);

                if was_containing {
                    rt_cb.adapter.clear_body_user_select();
                    let mut contain = rt_cb.state.contain_selection;
                    sync_signal(&mut contain, false);
                }
                if was_pointer_down {
                    let mut down = rt_cb.state.is_pointer_down_on_content;
                    let _ = down.try_write().map(|mut w| *w = false);
                }

                let finish_selection_check = move |rt_frame: PreviewCardRuntime| {
                    if !rt_frame.is_alive() {
                        return;
                    }
                    let has_sel = rt_frame
                        .adapter
                        .has_text_selection_after_pointer_up(&rt_frame.effective_content_id());
                    let mut hs = rt_frame.state.has_selection;
                    let _ = hs.try_write().map(|mut w| *w = has_sel);
                    if !has_sel && (was_containing || was_pointer_down) && rt_frame.is_live_open() {
                        let trigger_hovered =
                            rt_frame.state.trigger_hovered.try_read().is_ok_and(|h| *h);
                        let content_hovered =
                            rt_frame.state.content_hovered.try_read().is_ok_and(|h| *h);
                        let opened_via_focus =
                            rt_frame.state.opened_via_focus.try_read().is_ok_and(|f| *f);
                        if !trigger_hovered && !content_hovered && !opened_via_focus {
                            rt_frame.schedule_close();
                        }
                    }
                };

                if rt_cb.adapter.defer_selection_check_on_pointer_up() {
                    if was_containing || was_pointer_down {
                        let rt_frame = rt_cb.clone();
                        rt_cb.state.selection_check_delay.schedule_next_frame(move || {
                            finish_selection_check(rt_frame);
                        });
                    }
                } else {
                    finish_selection_check(rt_cb.clone());
                }
            }))
        });
}

fn compute_effective_floating_layer(
    card: &PreviewCard,
    overrides: &PreviewCardFloatingOverrides,
) -> FloatingLayer {
    let base = card.lifecycle().floating().clone();
    let mut layer = if let Some(side) = overrides.side {
        FloatingLayer::new(side)
            .with_align(base.align())
            .with_direction(base.direction())
            .with_side_offset(base.side_offset())
            .with_align_offset(base.align_offset())
            .with_avoid_collisions(base.avoid_collisions())
            .with_collision_padding(base.collision_padding())
            .with_arrow_padding(base.arrow_padding())
            .with_sticky(base.sticky())
            .with_hide_when_detached(base.hide_when_detached())
            .with_namespace(PREVIEW_CARD_GEOMETRY_NAMESPACE)
    } else {
        base
    };

    if let Some(align) = overrides.align {
        layer = layer.with_align(align);
    }
    if let Some(side_offset) = overrides.side_offset {
        layer = layer.with_side_offset(side_offset);
    }
    if let Some(align_offset) = overrides.align_offset {
        layer = layer.with_align_offset(align_offset);
    }
    if let Some(avoid_collisions) = overrides.avoid_collisions {
        layer = layer.with_avoid_collisions(avoid_collisions);
    }
    if let Some(collision_padding) = overrides.collision_padding {
        layer = layer.with_collision_padding(collision_padding);
    }
    if let Some(arrow_padding) = overrides.arrow_padding {
        layer = layer.with_arrow_padding(arrow_padding);
    }
    if let Some(sticky) = overrides.sticky {
        layer = layer.with_sticky(sticky);
    }
    if let Some(hide_when_detached) = overrides.hide_when_detached {
        layer = layer.with_hide_when_detached(hide_when_detached);
    }
    if let Some(dir) = overrides.dir {
        layer = layer.with_direction(dir);
    }
    layer
}

fn reset_hover_and_selection_slots(
    adapter: &'static dyn PreviewCardHostAdapter,
    mut content_hovered: CopyValue<bool>,
    mut opened_via_focus: CopyValue<bool>,
    mut is_pointer_down_on_content: CopyValue<bool>,
    mut has_selection: CopyValue<bool>,
    mut contain_selection: Signal<bool>,
) {
    let _ = content_hovered.try_write().map(|mut w| *w = false);
    let _ = opened_via_focus.try_write().map(|mut w| *w = false);
    let _ = is_pointer_down_on_content
        .try_write()
        .map(|mut w| *w = false);
    let _ = has_selection.try_write().map(|mut w| *w = false);
    if contain_selection.try_peek().is_ok_and(|c| *c) {
        adapter.clear_body_user_select();
        sync_signal(&mut contain_selection, false);
    }
}

/// Merges child overlay branches, trigger ID, optional custom anchor, and handle-registered
/// trigger IDs into a deduplicated dismiss boundary list.
pub fn merge_preview_card_branches(
    branches: &[String],
    trigger_id: &str,
    custom_anchor: Option<&str>,
    handle: Option<&AnyPreviewCardHandle>,
) -> Vec<String> {
    let mut merged = Vec::with_capacity(branches.len() + 4);
    for id in branches {
        if !id.is_empty() && !merged.contains(id) {
            merged.push(id.clone());
        }
    }
    if !trigger_id.is_empty() && !merged.iter().any(|id| id == trigger_id) {
        merged.push(trigger_id.to_owned());
    }
    if let Some(custom) = custom_anchor.filter(|s| !s.is_empty())
        && !merged.iter().any(|id| id == custom)
    {
        merged.push(custom.to_owned());
    }
    if let Some(h) = handle {
        for tid in h.registered_trigger_ids() {
            if !tid.is_empty() && !merged.contains(&tid) {
                merged.push(tid);
            }
        }
    }
    merged
}

#[cfg(test)]
mod tests {
    use std::cell::{Cell, RefCell};
    use std::rc::Rc;

    use dioxus::prelude::*;
    use ui_sdk::foundation::overlay::floating::{GeometryVars, serialize_css_custom_properties};
    use ui_sdk::foundation::shared::ScopeHandle;
    use ui_sdk::preview_card::{PREVIEW_CARD_GEOMETRY_NAMESPACE, PreviewCard};

    use crate::foundation::overlay::PreviewCardHandle;
    use crate::host::{ClockHost, HostGuard, HostHandle, NOOP_HOST, next_host_lane_id};

    use super::{
        NOOP_PREVIEW_CARD_HOST, PreviewCardRuntime, lookup_detached_preview_card_runtime,
        use_preview_card_runtime_with_host,
    };

    #[test]
    fn preview_card_css_custom_properties_serialize_monoxus_and_unprefixed() {
        let geometry = GeometryVars::new(
            PREVIEW_CARD_GEOMETRY_NAMESPACE,
            10.0,
            20.0,
            15.0,
            0.0,
            200.0,
            150.0,
            60.0,
            20.0,
            180.0,
            90.0,
        )
        .with_css_prefix("monoxus");
        let vars = PreviewCard::content_css_variables(&geometry);
        let serialized = serialize_css_custom_properties(&vars);

        assert!(serialized.contains("--monoxus-preview-card-floating-x: 10px;"));
        assert!(serialized.contains("--monoxus-preview-card-floating-y: 20px;"));
        assert!(serialized.contains("--monoxus-preview-card-anchor-width: 60px;"));
        assert!(serialized.contains("--monoxus-preview-card-available-height: 150px;"));
        assert!(!serialized.contains("--radix-"));
    }

    #[test]
    fn detached_preview_card_runtime_registry_isolates_lanes_fm_a2() {
        let handle = PreviewCardHandle::<()>::new().into_any();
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

        let rt_a_slot: Rc<RefCell<Option<PreviewCardRuntime>>> = Rc::new(RefCell::new(None));
        let rt_a_out = Rc::clone(&rt_a_slot);
        let handle_a = handle.clone();
        let mut dom_a = VirtualDom::new_with_props(
            move |()| {
                let card = PreviewCard::new(ScopeHandle::root("test").child("pc-a"), true);
                let rt = use_preview_card_runtime_with_host(
                    card,
                    None,
                    Rc::new(|_| {}),
                    None,
                    None,
                    None,
                    host_a,
                    &NOOP_PREVIEW_CARD_HOST,
                );
                rt.set_attached_handle(Some((handle_a.clone(), "root-a".to_owned())));
                *rt_a_out.borrow_mut() = Some(rt);
                rsx! {}
            },
            (),
        );
        dom_a.rebuild_in_place();

        let rt_b_slot: Rc<RefCell<Option<PreviewCardRuntime>>> = Rc::new(RefCell::new(None));
        let rt_b_out = Rc::clone(&rt_b_slot);
        let handle_b = handle.clone();
        let mut dom_b = VirtualDom::new_with_props(
            move |()| {
                let card = PreviewCard::new(ScopeHandle::root("test").child("pc-b"), false);
                let rt = use_preview_card_runtime_with_host(
                    card,
                    None,
                    Rc::new(|_| {}),
                    None,
                    None,
                    None,
                    host_b,
                    &NOOP_PREVIEW_CARD_HOST,
                );
                rt.set_attached_handle(Some((handle_b.clone(), "root-b".to_owned())));
                *rt_b_out.borrow_mut() = Some(rt);
                rsx! {}
            },
            (),
        );
        dom_b.rebuild_in_place();

        let found_a = lookup_detached_preview_card_runtime(lane_a, &handle).expect("lane A found");
        let found_b = lookup_detached_preview_card_runtime(lane_b, &handle).expect("lane B found");
        assert!(found_a.is_open());
        assert!(!found_b.is_open());
        assert_eq!(found_a.host().lane_id(), lane_a);
        assert_eq!(found_b.host().lane_id(), lane_b);

        drop(dom_a);
        assert!(lookup_detached_preview_card_runtime(lane_a, &handle).is_none());
        assert!(lookup_detached_preview_card_runtime(lane_b, &handle).is_some());
        drop(dom_b);
        assert!(lookup_detached_preview_card_runtime(lane_b, &handle).is_none());
    }

    #[test]
    fn hover_open_delay_survives_initial_closed_effect_and_focus_vetoes_pointer_leave() {
        struct TimerEntry {
            armed: Rc<Cell<bool>>,
            on_fire: Rc<dyn Fn()>,
        }
        struct MockGuard(Rc<Cell<bool>>);
        impl Drop for MockGuard {
            fn drop(&mut self) {
                self.0.set(false);
            }
        }

        thread_local! {
            static TIMERS: RefCell<Vec<TimerEntry>> = const { RefCell::new(Vec::new()) };
        }

        struct MockClock;
        impl ClockHost for MockClock {
            fn now_ms(&self) -> Option<u64> {
                Some(1_000)
            }
            fn local_today_ymd(&self) -> (i32, u8, u8) {
                (2026, 12, 21)
            }
            fn set_timeout(&self, _ms: u64, on_fire: Rc<dyn Fn()>) -> Option<HostGuard> {
                let armed = Rc::new(Cell::new(true));
                TIMERS.with(|q| {
                    q.borrow_mut().push(TimerEntry {
                        armed: Rc::clone(&armed),
                        on_fire,
                    });
                });
                Some(HostGuard::new(MockGuard(armed)))
            }
        }
        static CLOCK: MockClock = MockClock;

        TIMERS.with(|q| q.borrow_mut().clear());
        let host = HostHandle::new(
            next_host_lane_id(),
            NOOP_HOST.focus(),
            &CLOCK,
            NOOP_HOST.announce(),
        );

        let opened_count = Rc::new(Cell::new(0usize));
        let opened_cb = Rc::clone(&opened_count);
        let rt_slot: Rc<RefCell<Option<PreviewCardRuntime>>> = Rc::new(RefCell::new(None));
        let rt_out = Rc::clone(&rt_slot);

        let mut dom = VirtualDom::new_with_props(
            move |()| {
                let card = PreviewCard::new(ScopeHandle::root("test").child("pc-hover"), false)
                    .with_open_delay_ms(300)
                    .with_close_delay_ms(0);
                let cb = Rc::clone(&opened_cb);
                let rt = use_preview_card_runtime_with_host(
                    card,
                    None,
                    Rc::new(move |next| {
                        if next {
                            cb.set(cb.get() + 1);
                        }
                    }),
                    None,
                    None,
                    None,
                    host,
                    &NOOP_PREVIEW_CARD_HOST,
                );
                *rt_out.borrow_mut() = Some(rt);
                rsx! {}
            },
            (),
        );
        dom.rebuild_in_place();

        let rt = rt_slot.borrow().clone().expect("runtime");
        // Schedule hover open with 300ms delay -> timer must stay armed.
        rt.handle_trigger_pointer_enter_raw(None, None, false, None, None, "mouse");
        let armed_count = TIMERS.with(|q| q.borrow().iter().filter(|t| t.armed.get()).count());
        assert_eq!(armed_count, 1, "open_delay timer must be armed");

        // Firing the timer opens the preview card.
        let timers: Vec<Rc<dyn Fn()>> = TIMERS.with(|q| {
            q.borrow()
                .iter()
                .filter(|t| t.armed.get())
                .map(|t| Rc::clone(&t.on_fire))
                .collect()
        });
        for fire in timers {
            fire();
        }
        assert_eq!(opened_count.get(), 1);
        assert!(rt.is_live_open());

        // Focus-open vetoes pointer leave.
        rt.handle_trigger_focus(None, None, false, Some(0), None);
        rt.handle_trigger_pointer_leave_raw(false, Some(0), "mouse", None);
        assert!(
            rt.is_live_open(),
            "opened_via_focus must veto pointer leave close"
        );

        // Blur clears opened_via_focus and closes cleanly with 0ms delay.
        rt.handle_trigger_blur(Some(0));
        assert!(
            !rt.is_live_open(),
            "trigger blur without hover/selection must close preview card"
        );
    }
}
