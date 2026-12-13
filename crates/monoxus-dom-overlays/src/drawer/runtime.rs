use std::rc::Rc;

use dioxus::prelude::*;
use ui_sdk::drawer::{
    AXIS_LOCK_BIAS, AXIS_LOCK_SLOP, DrawerBackdropAttributes, DrawerCloseAttributes,
    DrawerCloseFocusPolicy, DrawerContentAttributes, DrawerDescriptionAttributes, DrawerDirection,
    DrawerHandleAction, DrawerHandleAttributes, DrawerHandleKeyIntent, DrawerMode,
    DrawerOpenChangeReason, DrawerOpenFocusPolicy, DrawerOutletAttributes, DrawerOverlayAttributes,
    DrawerPopupAttributes, DrawerPortalAttributes, DrawerRelationships, DrawerReleaseDecision,
    DrawerRootAttributes, DrawerSnapContext, DrawerSnapPoint, DrawerSnapPointChangeReason,
    DrawerState, DrawerSwipeDirection, DrawerSwipeHandleAttributes, DrawerTitleAttributes,
    DrawerTriggerAttributes, DrawerVelocityTracker, DrawerViewportAttributes, FAST_SWIPE_VELOCITY,
    MAX_SNAP_VELOCITY, MIN_SWIPE_THRESHOLD, REVERSE_CANCEL_THRESHOLD, ResolvedSnapPoint,
    SNAP_VELOCITY_MULTIPLIER, SNAP_VELOCITY_THRESHOLD, SwipeOpenFrame, compute_snap_swipe_progress,
    compute_swipe_progress, compute_swipe_release_strength, get_snap_point_swipe_movement,
    should_yield_cross_axis_for_direction,
};
use ui_sdk::kernel::ChangeEvent;

use monoxus_dom_foundation::foundation::{
    browser::{get_element_client_rect, get_viewport_size, is_body_pointer_events_locked},
    overlay::{
        AnyDrawerHandle, DismissBehavior, DismissCallbacks, DismissConfig, DismissEvent,
        DismissLayerHandle, FocusScopeConfig, FocusScopeHandle, ModalLayerConfig, ModalLayerHandle,
        ModalShieldPolicy, OverlayLayerSpec, PresenceHandle, sync_overlay_layer_spec,
        use_dismissable_layer_with_details, use_focus_scope, use_modal_layer,
        use_presence_with_keep_mounted,
    },
    state::{DataState, sync_signal},
};

/// Mounted element handle captured by drawer parts.
pub type DrawerMountedHandle = Rc<MountedData>;

/// Pointer movement slop (in CSS px) before a mouse/pen gesture enters the `dragging` phase.
pub const DRAWER_MOUSE_SLOP_PX: f64 = 4.0;
/// Pointer movement slop (in CSS px) before a touch gesture enters the `dragging` phase.
pub const DRAWER_TOUCH_SLOP_PX: f64 = 8.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum DragPhase {
    Pending,
    Dragging,
}

#[derive(Clone, Copy, Debug)]
struct DragSession {
    phase: DragPhase,
    pointer_id: Option<i32>,
    is_touch: bool,
    start_x: f64,
    start_y: f64,
    slop_px: f64,
    /// Un-dampened pointer travel along the dismiss axis (`> 0` toward dismissal, `< 0` toward expansion).
    raw_dismiss_offset: f64,
    /// Peak positive travel along the dismiss axis reached during this gesture (for reverse-cancel).
    peak_dismiss_offset: f64,
    velocity_tracker: DrawerVelocityTracker,
}

/// Outcome returned by [`DrawerRuntime::advance_drag`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum DrawerDragMoveOutcome {
    /// No active drag session or event belongs to a different pointer ID.
    Ignored,
    /// Pointer is still within the slop threshold; drag has not started yet.
    Pending,
    /// Off-axis movement exceeded slop; pending session was aborted back to idle.
    Aborted,
    /// Movement crossed slop along the drawer axis and transitioned `pending -> dragging`.
    Started {
        offset_px: f64,
        progress: f64,
        pointer_id: Option<i32>,
    },
    /// Active drag moved to a new effective offset.
    Moved { offset_px: f64, progress: f64 },
}

/// Detailed release result returned by [`DrawerRuntime::finish_drag_with_details`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DrawerSwipeReleaseResult {
    pub decision: DrawerReleaseDecision,
    pub release_strength: Option<f64>,
    pub dismiss_delta_px: f64,
    pub velocity_px_per_ms: f64,
    pub is_touch: bool,
}

/// State machine guarding against trailing physical release clicks immediately
/// following a `DrawerSwipeArea` gesture (`W2-GAP-1`, `FM-W2-DR-4`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum SwipeReleaseGuardState {
    /// Normal operation: outside presses may dismiss the drawer as configured.
    #[default]
    Idle,
    /// A `DrawerSwipeArea` gesture is actively in progress; outside-press dismissal is suppressed.
    Swiping,
    /// The swipe gesture ended (release or mid-gesture disable); waiting for a fresh
    /// `PointerDown` or virtual/keyboard click (`detail == 0 || !is_trusted`) to disarm,
    /// while ignoring the trailing physical release click (`detail != 0 && is_trusted`).
    AwaitingFreshPress,
}

/// Computed CSS projection metrics for a drawer surface, backdrop, and outlet.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DrawerVisualMetrics {
    pub snap_offset_px: f64,
    pub drag_offset_px: f64,
    pub progress: f64,
    pub swipe_progress: f64,
    pub expand: f64,
    pub dim: f64,
}

#[derive(Clone, Copy)]
struct DrawerRuntimeState {
    trigger_handle: Signal<Option<DrawerMountedHandle>>,
    popup_handle: Signal<Option<DrawerMountedHandle>>,
    backdrop_presence: PresenceHandle,
    popup_presence: PresenceHandle,
    dismiss_layer: DismissLayerHandle,
    modal_layer: ModalLayerHandle,
    focus_scope: FocusScopeHandle,
    popup_keep_mounted: Signal<bool>,
    backdrop_keep_mounted: Signal<bool>,
    portal_keep_mounted: Signal<bool>,
    prevent_unmount_on_close: Signal<bool>,
    last_dismiss_was_pointer: CopyValue<bool>,
    backdrop_id: Signal<Option<String>>,
    viewport_id: Signal<Option<String>>,
    popup_id: Signal<Option<String>>,
    trigger_id: Signal<Option<String>>,
    open_focus_override: Signal<Option<DrawerOpenFocusPolicy>>,
    close_focus_override: Signal<Option<DrawerCloseFocusPolicy>>,
    is_nested: Signal<bool>,
    nested_open_count: Signal<usize>,
    dragging: Signal<bool>,
    drag_offset_px: Signal<f64>,
    swipe_progress: Signal<f64>,
    swipe_dismiss: Signal<bool>,
    swipe_ending_style: Signal<bool>,
    swipe_strength: Signal<Option<f64>>,
    measured_extent_px: Signal<Option<f64>>,
    measured_viewport_extent_px: Signal<Option<f64>>,
    resolved_snap_points: Signal<Vec<ResolvedSnapPoint>>,
    drag_session: CopyValue<Option<DragSession>>,
    attached_handle: CopyValue<Option<(AnyDrawerHandle, String)>>,
    suppress_trigger_restore: Signal<bool>,
    swipe_area_active: Signal<bool>,
    swipe_open_frame: Signal<Option<SwipeOpenFrame>>,
    swipe_release_guard: CopyValue<SwipeReleaseGuardState>,
    swipe_open_reapply: CopyValue<Option<Rc<dyn Fn()>>>,
    #[allow(clippy::type_complexity)]
    on_dismiss_details_request: CopyValue<Option<EventHandler<(DismissEvent, ChangeEvent<bool>)>>>,
    on_open_change_complete: CopyValue<Option<EventHandler<bool>>>,
}

#[derive(Clone)]
pub struct DrawerRuntime {
    drawer: DrawerState,
    state: DrawerRuntimeState,
}

pub fn use_drawer_runtime(mut drawer: DrawerState) -> DrawerRuntime {
    let trigger_handle = use_signal(|| None::<DrawerMountedHandle>);
    let popup_handle = use_signal(|| None::<DrawerMountedHandle>);
    let popup_keep_mounted = use_signal(|| false);
    let backdrop_keep_mounted = use_signal(|| false);
    let portal_keep_mounted = use_signal(|| false);
    let prevent_unmount_on_close = use_signal(|| false);
    let last_dismiss_was_pointer = use_hook(|| CopyValue::new(false));
    let backdrop_id_sig = use_signal(|| None::<String>);
    let viewport_id_sig = use_signal(|| None::<String>);
    let popup_id_sig = use_signal(|| None::<String>);
    let trigger_id_sig = use_signal(|| None::<String>);
    let open_focus_override = use_signal(|| None::<DrawerOpenFocusPolicy>);
    let close_focus_override = use_signal(|| None::<DrawerCloseFocusPolicy>);
    let mut is_nested = use_signal(|| drawer.is_nested());
    sync_signal(&mut is_nested, drawer.is_nested());
    let mut nested_open_count = use_signal(|| drawer.nested_open_count());
    sync_signal(&mut nested_open_count, drawer.nested_open_count());
    let dragging = use_signal(|| false);
    let drag_offset_px = use_signal(|| 0.0_f64);
    let swipe_progress = use_signal(|| 0.0_f64);
    let swipe_dismiss = use_signal(|| false);
    let swipe_ending_style = use_signal(|| false);
    let swipe_strength = use_signal(|| None::<f64>);
    let measured_extent_px = use_signal(|| None::<f64>);
    let measured_viewport_extent_px = use_signal(|| None::<f64>);
    let mut resolved_snap_points = use_signal(Vec::<ResolvedSnapPoint>::new);
    let drag_session = use_hook(|| CopyValue::new(Option::<DragSession>::None));
    let attached_handle = use_hook(|| CopyValue::new(Option::<(AnyDrawerHandle, String)>::None));
    let suppress_trigger_restore = use_signal(|| false);
    let swipe_area_active = use_signal(|| false);
    let swipe_open_frame = use_signal(|| Option::<SwipeOpenFrame>::None);
    let swipe_release_guard = use_hook(|| CopyValue::new(SwipeReleaseGuardState::Idle));
    let swipe_open_reapply = use_hook(|| CopyValue::new(Option::<Rc<dyn Fn()>>::None));
    let on_dismiss_details_request = use_hook(|| {
        CopyValue::new(Option::<EventHandler<(DismissEvent, ChangeEvent<bool>)>>::None)
    });
    let on_open_change_complete = use_hook(|| CopyValue::new(Option::<EventHandler<bool>>::None));

    // Resolve snap points persistently from real measured viewport & popup extents.
    let current_content_extent = *measured_extent_px.read();
    let current_viewport_extent = *measured_viewport_extent_px.read();
    if drawer.has_snap_points()
        && let Some(content) = current_content_extent
        && content.is_finite()
        && content > 0.0
    {
        let container = current_viewport_extent
            .filter(|v| v.is_finite() && *v > 0.0)
            .unwrap_or(content);
        let resolved = drawer
            .resolve_snaps(DrawerSnapContext::new(container, content))
            .to_vec();
        sync_signal(&mut resolved_snap_points, resolved);
    } else if !resolved_snap_points.peek().is_empty() {
        sync_signal(&mut resolved_snap_points, Vec::new());
    }

    let is_open = drawer.is_open();
    let effective_mode = drawer.effective_mode();
    let is_modal_layer = effective_mode.is_modal();
    let traps_focus = effective_mode.traps_focus();
    let dismissible = drawer.is_dismissible();
    let disable_pointer_dismissal = drawer.is_pointer_dismissal_disabled();
    let direction = drawer.direction();

    let effective_backdrop_id = backdrop_id_sig
        .read()
        .clone()
        .unwrap_or_else(|| drawer.relationships().backdrop_id().to_string());
    let effective_viewport_id = viewport_id_sig
        .read()
        .clone()
        .unwrap_or_else(|| drawer.relationships().viewport_id().to_string());
    let effective_popup_id = popup_id_sig
        .read()
        .clone()
        .unwrap_or_else(|| drawer.relationships().popup_id().to_string());
    let effective_trigger_id = trigger_id_sig
        .read()
        .clone()
        .unwrap_or_else(|| drawer.relationships().trigger_id().to_string());

    let effective_keep_portal = *portal_keep_mounted.read();
    let effective_prevent_unmount = *prevent_unmount_on_close.read();
    let effective_backdrop_keep =
        *backdrop_keep_mounted.read() || effective_keep_portal || effective_prevent_unmount;
    let effective_popup_keep =
        *popup_keep_mounted.read() || effective_keep_portal || effective_prevent_unmount;

    let on_presence_complete = use_hook(move || {
        EventHandler::new(move |open: bool| {
            if let Some(cb) = on_open_change_complete.try_read().ok().and_then(|s| *s) {
                cb.call(open);
            }
        })
    });

    let backdrop_presence = use_presence_with_keep_mounted(
        is_open && is_modal_layer,
        &effective_backdrop_id,
        true,
        effective_backdrop_keep,
        None,
    );
    let popup_presence = use_presence_with_keep_mounted(
        is_open,
        &effective_popup_id,
        true,
        effective_popup_keep,
        Some(on_presence_complete),
    );

    let escape_behavior = if dismissible {
        DismissBehavior::Close
    } else {
        DismissBehavior::Ignore
    };
    let pointer_dismiss_allowed = dismissible && !disable_pointer_dismissal;
    let outside_press_behavior = if pointer_dismiss_allowed {
        DismissBehavior::Close
    } else {
        DismissBehavior::Ignore
    };
    let listen_focus_outside =
        effective_mode == DrawerMode::NonModal && pointer_dismiss_allowed;

    let mut dismiss_boundaries = vec![
        effective_popup_id.clone(),
        effective_trigger_id.clone(),
        drawer.relationships().focus_guard_before_id().to_string(),
        drawer.relationships().focus_guard_after_id().to_string(),
    ];
    for branch in drawer.dismiss_layer().branches() {
        if !dismiss_boundaries.contains(branch) {
            dismiss_boundaries.push(branch.clone());
        }
    }

    let dismiss_config = DismissConfig {
        layer_id: effective_popup_id.clone(),
        boundaries: dismiss_boundaries,
        modal: is_modal_layer,
        disable_outside_pointer_events: false,
        listen_escape: dismissible,
        listen_pointer_down_outside: pointer_dismiss_allowed,
        listen_focus_outside,
    };

    let on_dismiss_details = use_hook(move || {
        EventHandler::new(
            move |(evt, change_evt): (DismissEvent, ChangeEvent<bool>)| {
                if let Some(handler) = on_dismiss_details_request.try_read().ok().and_then(|g| *g) {
                    handler.call((evt, change_evt));
                }
            },
        )
    });

    let dismiss_layer = use_dismissable_layer_with_details(
        is_open,
        dismiss_config,
        DismissCallbacks::default(),
        Some(on_dismiss_details),
    );

    if is_open && !effective_popup_id.is_empty() {
        let mut layer_spec = OverlayLayerSpec::new(effective_popup_id.clone())
            .with_modal(is_modal_layer)
            .with_escape_behavior(escape_behavior)
            .with_outside_press_behavior(outside_press_behavior);
        if !pointer_dismiss_allowed {
            layer_spec = layer_spec.with_disable_pointer_dismissal(true);
        }
        sync_overlay_layer_spec(layer_spec);
    }

    let portal_id = drawer.relationships().scope().qualify("portal");
    let mut keep_ids = vec![
        effective_popup_id.clone(),
        effective_viewport_id,
        effective_backdrop_id,
        portal_id,
    ];
    for branch in drawer.dismiss_layer().branches() {
        if !keep_ids.contains(branch) {
            keep_ids.push(branch.clone());
        }
    }
    for branch in dismiss_layer.branches_signal().read().iter() {
        if !keep_ids.contains(branch) {
            keep_ids.push(branch.clone());
        }
    }

    // Modal shielding, scroll lock, and body pointer lock engage strictly on `DrawerMode::Modal`.
    // `DrawerMode::TrapFocus` traps Tab without rendering a backdrop or locking outside scroll.
    let modal_layer = use_modal_layer(
        is_open && is_modal_layer,
        ModalLayerConfig {
            lock_id: drawer.relationships().root_id().to_string(),
            keep_ids,
            shield_policy: ModalShieldPolicy::InertAndAriaHidden,
            prevent_scroll: true,
            prevent_body_pointer_events: true,
            restore_delay: None,
        },
    );

    let effective_open_focus = open_focus_override
        .read()
        .clone()
        .unwrap_or_else(|| drawer.open_focus().clone());
    let (auto_focus_on_open, open_focus_target_id) = match effective_open_focus {
        DrawerOpenFocusPolicy::Popup => (true, Some(effective_popup_id.clone())),
        DrawerOpenFocusPolicy::FirstFocusable => (true, None),
        DrawerOpenFocusPolicy::Target(target) => (true, Some(target)),
        DrawerOpenFocusPolicy::Suppress => (false, None),
    };

    let effective_close_focus = close_focus_override
        .read()
        .clone()
        .unwrap_or_else(|| drawer.close_focus().clone());
    let (restore_focus_on_close, restore_target_id, explicit_restore_target) =
        match effective_close_focus {
            DrawerCloseFocusPolicy::Trigger => {
                if *suppress_trigger_restore.read() {
                    (true, None, false)
                } else {
                    (true, Some(effective_trigger_id), false)
                }
            }
            DrawerCloseFocusPolicy::Target(target) => (true, Some(target), true),
            DrawerCloseFocusPolicy::None => (false, None, false),
        };

    let focus_scope = use_focus_scope(
        is_open,
        FocusScopeConfig {
            container_id: effective_popup_id,
            restore_target_id,
            explicit_restore_target,
            open_focus_target_id,
            focusable_selector: None,
            trap_focus: traps_focus,
            loop_focus: traps_focus,
            auto_focus_on_open,
            restore_focus_on_close,
            suppress_tab_order: false,
        },
        None,
        None,
    );

    let mut vp_sig_for_effect = measured_viewport_extent_px;
    use_effect(use_reactive((&is_open, &direction), move |(open_now, dir)| {
        if !open_now {
            return;
        }
        spawn(async move {
            if let Ok([width, height]) = get_viewport_size().await {
                let extent = if dir.is_vertical() { height } else { width };
                if extent.is_finite() && extent > 0.0 {
                    sync_signal(&mut vp_sig_for_effect, Some(extent));
                }
            }
        });
    }));

    let mut was_open = use_hook(|| CopyValue::new(is_open));
    let mut ptr_dismiss_for_effect = last_dismiss_was_pointer;
    let mut dragging_for_effect = dragging;
    let mut offset_for_effect = drag_offset_px;
    let mut progress_for_effect = swipe_progress;
    let mut swipe_dismiss_for_effect = swipe_dismiss;
    let mut swipe_ending_for_effect = swipe_ending_style;
    let mut swipe_strength_for_effect = swipe_strength;
    let mut prevent_unmount_for_effect = prevent_unmount_on_close;
    let mut session_for_effect = drag_session;
    let mut swipe_area_for_effect = swipe_area_active;
    let mut swipe_open_frame_for_effect = swipe_open_frame;
    use_effect(use_reactive((&is_open,), move |(open_now,)| {
        let prev = was_open.try_read().map(|g| *g).unwrap_or(false);
        if open_now && !prev {
            if let Ok(mut w) = ptr_dismiss_for_effect.try_write() {
                *w = false;
            }
            sync_signal(&mut prevent_unmount_for_effect, false);
            sync_signal(&mut swipe_dismiss_for_effect, false);
            sync_signal(&mut swipe_ending_for_effect, false);
            sync_signal(&mut swipe_strength_for_effect, None);
            sync_signal(&mut offset_for_effect, 0.0);
            sync_signal(&mut progress_for_effect, 0.0);
        } else if !open_now && prev {
            let was_pointer = ptr_dismiss_for_effect
                .try_read()
                .map(|g| *g)
                .unwrap_or(false);
            focus_scope.apply_close_focus(was_pointer);
            sync_signal(&mut dragging_for_effect, false);
            sync_signal(&mut offset_for_effect, 0.0);
            sync_signal(&mut progress_for_effect, 0.0);
            sync_signal(&mut swipe_area_for_effect, false);
            sync_signal(&mut swipe_open_frame_for_effect, None);
            if let Ok(mut slot) = session_for_effect.try_write() {
                *slot = None;
            }
        }
        if prev != open_now
            && let Ok(mut w) = was_open.try_write()
        {
            *w = open_now;
        }
    }));

    let state = DrawerRuntimeState {
        trigger_handle,
        popup_handle,
        backdrop_presence,
        popup_presence,
        dismiss_layer,
        modal_layer,
        focus_scope,
        popup_keep_mounted,
        backdrop_keep_mounted,
        portal_keep_mounted,
        prevent_unmount_on_close,
        last_dismiss_was_pointer,
        backdrop_id: backdrop_id_sig,
        viewport_id: viewport_id_sig,
        popup_id: popup_id_sig,
        trigger_id: trigger_id_sig,
        open_focus_override,
        close_focus_override,
        is_nested,
        nested_open_count,
        dragging,
        drag_offset_px,
        swipe_progress,
        swipe_dismiss,
        swipe_ending_style,
        swipe_strength,
        measured_extent_px,
        measured_viewport_extent_px,
        resolved_snap_points,
        drag_session,
        attached_handle,
        suppress_trigger_restore,
        swipe_area_active,
        swipe_open_frame,
        swipe_release_guard,
        swipe_open_reapply,
        on_dismiss_details_request,
        on_open_change_complete,
    };

    DrawerRuntime { drawer, state }
}

impl DrawerRuntime {
    pub fn drawer(&self) -> &DrawerState {
        &self.drawer
    }

    pub const fn is_open(&self) -> bool {
        self.drawer.is_open()
    }

    pub const fn direction(&self) -> DrawerDirection {
        self.drawer.direction()
    }

    pub const fn swipe_direction(&self) -> DrawerSwipeDirection {
        self.drawer.swipe_direction()
    }

    pub const fn is_dismissible(&self) -> bool {
        self.drawer.is_dismissible()
    }

    pub const fn is_pointer_dismissal_disabled(&self) -> bool {
        self.drawer.is_pointer_dismissal_disabled()
    }

    pub fn effective_mode(&self) -> DrawerMode {
        self.drawer.effective_mode()
    }

    pub fn is_modal(&self) -> bool {
        self.drawer.is_modal()
    }

    pub fn is_interactive(&self) -> bool {
        self.drawer.is_interactive()
    }

    pub const fn should_scale_background(&self) -> bool {
        self.drawer.should_scale_background()
    }

    pub fn has_snap_points(&self) -> bool {
        self.drawer.has_snap_points()
    }

    pub const fn snap_to_sequential_points(&self) -> bool {
        self.drawer.snap_to_sequential_points()
    }

    pub const fn active_snap_point(&self) -> Option<DrawerSnapPoint> {
        self.drawer.active_snap_point()
    }

    pub fn resolved_snap_points_reactive(&self) -> Vec<ResolvedSnapPoint> {
        let resolved = self.state.resolved_snap_points.read();
        if !resolved.is_empty() {
            resolved.clone()
        } else {
            self.drawer.resolved_snap_points().to_vec()
        }
    }

    pub fn resolved_snap_points_peek(&self) -> Vec<ResolvedSnapPoint> {
        if let Ok(resolved) = self.state.resolved_snap_points.try_peek()
            && !resolved.is_empty()
        {
            return resolved.clone();
        }
        self.drawer.resolved_snap_points().to_vec()
    }

    pub fn first_snap_point(&self) -> Option<DrawerSnapPoint> {
        if !self.drawer.has_snap_points() {
            return None;
        }
        let resolved = self.state.resolved_snap_points.try_peek().ok();
        if let Some(snaps) = resolved
            && let Some(first) = snaps.first()
        {
            return Some(first.value);
        }
        self.drawer
            .resolved_snap_points()
            .first()
            .map(|entry| entry.value)
            .or_else(|| self.drawer.effective_snap_points().first().copied())
    }

    pub fn data_state(&self) -> DataState {
        self.drawer.data_state()
    }

    pub fn relationships(&self) -> &DrawerRelationships {
        self.drawer.relationships()
    }

    pub fn root(&self) -> DrawerRootAttributes {
        self.drawer.root()
    }

    pub fn trigger(&self) -> DrawerTriggerAttributes {
        let popup_id = self.popup_element_id();
        let mut attrs = self.drawer.trigger();
        if self.drawer.is_open() {
            attrs = DrawerTriggerAttributes::new(
                attrs.id().to_string(),
                popup_id.clone(),
                Some(popup_id),
                true,
                attrs.is_disabled(),
                attrs.data_state().clone(),
                attrs.open_request(),
            );
        }
        attrs
    }

    pub fn portal(&self) -> DrawerPortalAttributes {
        self.drawer.portal()
    }

    pub fn backdrop(&self) -> DrawerBackdropAttributes {
        let mut state = self.drawer.clone();
        if self.is_dragging_reactive() {
            let _ = state.start_drag();
        }
        state
            .backdrop()
            .with_starting_style(self.backdrop_data_starting_style().is_some())
            .with_ending_style(self.backdrop_data_ending_style().is_some())
            .with_swipe_dismiss(self.is_swipe_dismiss_reactive())
            .with_swipe_progress(self.swipe_progress_reactive())
            .with_swipe_strength(Some(self.swipe_strength_reactive().unwrap_or(1.0)))
    }

    pub fn overlay(&self) -> DrawerOverlayAttributes {
        let mut state = self.drawer.clone();
        if self.is_dragging_reactive() {
            let _ = state.start_drag();
        }
        state.overlay()
    }

    pub fn viewport(&self) -> DrawerViewportAttributes {
        self.drawer
            .viewport()
            .with_starting_style(self.popup_data_starting_style().is_some())
            .with_ending_style(self.popup_data_ending_style().is_some())
            .with_nested(self.is_nested_reactive())
            .with_modal(self.is_modal())
    }

    pub fn popup(&self) -> DrawerPopupAttributes {
        let mut state = self.drawer.clone();
        if self.is_dragging_reactive() {
            let _ = state.start_drag();
        }
        state
            .popup()
            .with_starting_style(self.popup_data_starting_style().is_some())
            .with_ending_style(self.popup_data_ending_style().is_some())
            .with_swipe_dismiss(self.is_swipe_dismiss_reactive())
            .with_swipe_strength(Some(self.swipe_strength_reactive().unwrap_or(1.0)))
            .with_nested(self.is_nested_reactive())
            .with_nested_drawers(self.nested_open_count_reactive())
            .with_nested_drawer_open(self.nested_open_count_reactive() > 0)
    }

    pub fn content(&self) -> DrawerContentAttributes {
        let mut state = self.drawer.clone();
        if self.is_dragging_reactive() {
            let _ = state.start_drag();
        }
        state.content()
    }

    pub fn swipe_handle(&self, interactive: bool) -> DrawerSwipeHandleAttributes {
        let mut state = self.drawer.clone();
        if self.is_dragging_reactive() {
            let _ = state.start_drag();
        }
        state.swipe_handle(interactive)
    }

    pub fn handle(&self) -> DrawerHandleAttributes {
        let mut state = self.drawer.clone();
        if self.is_dragging_reactive() {
            let _ = state.start_drag();
        }
        state.handle()
    }

    pub fn title(&self) -> DrawerTitleAttributes {
        self.drawer.title()
    }

    pub fn description(&self) -> DrawerDescriptionAttributes {
        self.drawer.description()
    }

    pub fn close(&self) -> DrawerCloseAttributes {
        self.drawer.close()
    }

    pub fn outlet_attrs(&self) -> DrawerOutletAttributes {
        let mut state = self.state_with_resolved_snaps();
        if self.is_dragging_reactive() {
            let _ = state.start_drag();
            let raw_offset = self
                .state
                .drag_session
                .try_read()
                .ok()
                .and_then(|g| g.as_ref().map(|s| s.raw_dismiss_offset))
                .unwrap_or_else(|| self.drag_offset_px_reactive());
            let _ = state.update_drag(raw_offset);
        }
        state.outlet(state.relationships())
    }

    pub fn should_render_portal(&self) -> bool {
        self.should_render_backdrop() || self.should_render_popup()
    }

    pub fn should_render_backdrop(&self) -> bool {
        self.drawer.effective_mode().is_modal() && self.state.backdrop_presence.should_render()
    }

    pub fn should_render_overlay(&self) -> bool {
        self.should_render_backdrop()
    }

    pub fn should_render_popup(&self) -> bool {
        self.state.popup_presence.should_render()
    }

    pub fn should_render_content(&self) -> bool {
        self.should_render_popup()
    }

    pub fn popup_data_starting_style(&self) -> Option<&'static str> {
        self.state.popup_presence.data_starting_style()
    }

    pub fn popup_data_ending_style(&self) -> Option<&'static str> {
        self.state
            .popup_presence
            .data_ending_style()
            .or_else(|| (*self.state.swipe_ending_style.read()).then_some(""))
    }

    pub fn is_popup_ending(&self) -> bool {
        self.state.popup_presence.transition_status().is_ending()
            || *self.state.swipe_ending_style.read()
    }

    pub fn is_popup_hidden(&self) -> bool {
        self.state.popup_presence.is_hidden()
    }

    pub fn backdrop_data_starting_style(&self) -> Option<&'static str> {
        self.state.backdrop_presence.data_starting_style()
    }

    pub fn backdrop_data_ending_style(&self) -> Option<&'static str> {
        self.state
            .backdrop_presence
            .data_ending_style()
            .or_else(|| (*self.state.swipe_ending_style.read()).then_some(""))
    }

    pub fn is_backdrop_hidden(&self) -> bool {
        self.state.backdrop_presence.is_hidden()
    }

    pub fn content_data_starting_style(&self) -> Option<&'static str> {
        self.popup_data_starting_style()
    }

    pub fn content_data_ending_style(&self) -> Option<&'static str> {
        self.popup_data_ending_style()
    }

    pub fn is_content_hidden(&self) -> bool {
        self.is_popup_hidden()
    }

    pub fn overlay_data_starting_style(&self) -> Option<&'static str> {
        self.backdrop_data_starting_style()
    }

    pub fn overlay_data_ending_style(&self) -> Option<&'static str> {
        self.backdrop_data_ending_style()
    }

    pub fn is_overlay_hidden(&self) -> bool {
        self.is_backdrop_hidden()
    }

    pub fn set_popup_keep_mounted(&self, keep_mounted: bool) {
        let mut sig = self.state.popup_keep_mounted;
        sync_signal(&mut sig, keep_mounted);
    }

    pub fn set_content_keep_mounted(&self, keep_mounted: bool) {
        self.set_popup_keep_mounted(keep_mounted);
    }

    pub fn set_backdrop_keep_mounted(&self, keep_mounted: bool) {
        let mut sig = self.state.backdrop_keep_mounted;
        sync_signal(&mut sig, keep_mounted);
    }

    pub fn set_overlay_keep_mounted(&self, keep_mounted: bool) {
        self.set_backdrop_keep_mounted(keep_mounted);
    }

    pub fn set_portal_keep_mounted(&self, keep_mounted: bool) {
        let mut sig = self.state.portal_keep_mounted;
        sync_signal(&mut sig, keep_mounted);
    }

    pub fn prevent_unmount_on_close(&self) {
        let mut sig = self.state.prevent_unmount_on_close;
        sync_signal(&mut sig, true);
    }

    pub fn set_open_focus_override(&self, policy: Option<DrawerOpenFocusPolicy>) {
        let mut sig = self.state.open_focus_override;
        sync_signal(&mut sig, policy.clone());
        let effective = policy.unwrap_or_else(|| self.drawer.open_focus().clone());
        let popup_id = self.popup_element_id();
        match effective {
            DrawerOpenFocusPolicy::Popup => {
                self.state
                    .focus_scope
                    .set_open_focus_target_id(Some(popup_id));
            }
            DrawerOpenFocusPolicy::Target(target) => {
                self.state.focus_scope.set_open_focus_target_id(Some(target));
            }
            DrawerOpenFocusPolicy::FirstFocusable | DrawerOpenFocusPolicy::Suppress => {
                self.state.focus_scope.set_open_focus_target_id(None);
            }
        }
    }

    pub fn set_close_focus_override(&self, policy: Option<DrawerCloseFocusPolicy>) {
        let mut sig = self.state.close_focus_override;
        sync_signal(&mut sig, policy.clone());
        let effective = policy.unwrap_or_else(|| self.drawer.close_focus().clone());
        match effective {
            DrawerCloseFocusPolicy::Target(target) => {
                self.state
                    .focus_scope
                    .set_explicit_restore_target(Some(target));
            }
            DrawerCloseFocusPolicy::Trigger => {
                self.state.focus_scope.set_explicit_restore_target(None);
                if self
                    .state
                    .suppress_trigger_restore
                    .try_peek()
                    .map(|v| *v)
                    .unwrap_or(false)
                {
                    self.state.focus_scope.set_restore_target(None);
                } else {
                    self.state
                        .focus_scope
                        .set_restore_target(Some(self.trigger_element_id()));
                }
            }
            DrawerCloseFocusPolicy::None => {
                self.state.focus_scope.set_explicit_restore_target(None);
                self.state.focus_scope.set_restore_target(None);
            }
        }
    }

    /// Updates the focus-restoration target ID on the underlying [`FocusScopeHandle`].
    /// Passing `None` suppresses restoring focus to an unrelated trigger when opened imperatively.
    pub fn set_restore_focus_target(&self, target_id: Option<String>) {
        let has_target = target_id.as_deref().is_some_and(|id| !id.is_empty());
        let mut suppress = self.state.suppress_trigger_restore;
        sync_signal(&mut suppress, !has_target);
        self.state.focus_scope.set_restore_target(target_id);
    }

    pub(crate) fn set_attached_handle(&self, entry: Option<(AnyDrawerHandle, String)>) {
        let mut slot = self.state.attached_handle;
        if let Ok(mut w) = slot.try_write() {
            *w = entry;
        }
    }

    pub(crate) fn registered_popup_id_peek(&self) -> Option<String> {
        self.state.popup_id.try_peek().ok().and_then(|v| v.clone())
    }

    pub fn set_on_open_change_complete(&self, handler: Option<EventHandler<bool>>) {
        let mut slot = self.state.on_open_change_complete;
        let _ = slot.try_write().map(|mut w| *w = handler);
    }

    pub fn capture_trigger(&self, mounted: DrawerMountedHandle) {
        let mut trigger_handle = self.state.trigger_handle;
        trigger_handle.set(Some(mounted));
    }

    pub fn capture_popup(&self, mounted: DrawerMountedHandle) {
        let mut popup_handle = self.state.popup_handle;
        popup_handle.set(Some(mounted));
    }

    pub fn capture_content(&self, mounted: DrawerMountedHandle) {
        self.capture_popup(mounted);
    }

    pub fn trigger_handle(&self) -> Option<DrawerMountedHandle> {
        self.state.trigger_handle.cloned()
    }

    pub fn popup_handle(&self) -> Option<DrawerMountedHandle> {
        self.state.popup_handle.cloned()
    }

    pub fn content_handle(&self) -> Option<DrawerMountedHandle> {
        self.popup_handle()
    }

    pub fn set_measured_extent_px(&self, extent_px: f64) {
        if extent_px.is_finite() && extent_px > 0.0 {
            let mut sig = self.state.measured_extent_px;
            sync_signal(&mut sig, Some(extent_px));
        }
    }

    pub fn measured_extent_px(&self) -> Option<f64> {
        self.state.measured_extent_px.try_peek().ok().and_then(|v| *v)
    }

    pub fn set_measured_viewport_extent_px(&self, extent_px: f64) {
        if extent_px.is_finite() && extent_px > 0.0 {
            let mut sig = self.state.measured_viewport_extent_px;
            sync_signal(&mut sig, Some(extent_px));
        }
    }

    pub fn measured_viewport_extent_px(&self) -> Option<f64> {
        self.state
            .measured_viewport_extent_px
            .try_peek()
            .ok()
            .and_then(|v| *v)
    }

    pub fn register_trigger_id(&self, id: impl Into<String>) {
        let mut trigger_id = self.state.trigger_id;
        let id = id.into();
        if trigger_id.peek().as_deref() != Some(id.as_str()) {
            trigger_id.set(Some(id));
        }
    }

    pub fn trigger_element_id(&self) -> String {
        self.state
            .trigger_id
            .peek()
            .clone()
            .unwrap_or_else(|| self.drawer.relationships().trigger_id().to_string())
    }

    pub fn register_backdrop_id(&self, id: impl Into<String>) {
        let mut backdrop_id = self.state.backdrop_id;
        let id = id.into();
        if backdrop_id.peek().as_deref() != Some(id.as_str()) {
            backdrop_id.set(Some(id));
        }
    }

    pub fn register_overlay_id(&self, id: impl Into<String>) {
        self.register_backdrop_id(id);
    }

    pub fn register_viewport_id(&self, id: impl Into<String>) {
        let mut viewport_id = self.state.viewport_id;
        let id = id.into();
        if viewport_id.peek().as_deref() != Some(id.as_str()) {
            viewport_id.set(Some(id));
        }
    }

    pub fn unregister_viewport_id(&self, id: &str) {
        let mut viewport_id = self.state.viewport_id;
        if let Ok(mut current) = viewport_id.try_write()
            && current.as_deref() == Some(id)
        {
            *current = None;
        }
    }

    pub fn register_popup_id(&self, id: impl Into<String>) {
        let mut popup_id = self.state.popup_id;
        let id = id.into();
        if popup_id.peek().as_deref() != Some(id.as_str()) {
            popup_id.set(Some(id.clone()));
        }
        if let Ok(guard) = self.state.attached_handle.try_read()
            && let Some((ref handle, ref root_id)) = *guard
        {
            handle.set_root_popup_id(root_id, Some(id.clone()));
        }
        self.state.dismiss_layer.rename_layer_id(&id);
        self.state.focus_scope.rename_container_id(&id);
        let effective_open_focus = self
            .state
            .open_focus_override
            .try_peek()
            .ok()
            .and_then(|v| v.clone())
            .unwrap_or_else(|| self.drawer.open_focus().clone());
        if matches!(effective_open_focus, DrawerOpenFocusPolicy::Popup) {
            self.state.focus_scope.set_open_focus_target_id(Some(id));
        }
    }

    pub fn unregister_popup_id(&self, id: &str) {
        let mut popup_id = self.state.popup_id;
        let mut cleared = false;
        if let Ok(mut current) = popup_id.try_write()
            && current.as_deref() == Some(id)
        {
            *current = None;
            cleared = true;
        }
        if cleared
            && let Ok(guard) = self.state.attached_handle.try_read()
            && let Some((ref handle, ref root_id)) = *guard
        {
            handle.set_root_popup_id(root_id, None);
        }
    }

    pub fn register_content_id(&self, id: impl Into<String>) {
        self.register_popup_id(id);
    }

    pub fn unregister_content_id(&self, id: &str) {
        self.unregister_popup_id(id);
    }

    pub fn backdrop_element_id_reactive(&self) -> String {
        self.state
            .backdrop_id
            .read()
            .clone()
            .unwrap_or_else(|| self.drawer.relationships().backdrop_id().to_string())
    }

    pub fn backdrop_element_id(&self) -> String {
        self.state
            .backdrop_id
            .peek()
            .clone()
            .unwrap_or_else(|| self.drawer.relationships().backdrop_id().to_string())
    }

    pub fn overlay_element_id_reactive(&self) -> String {
        self.backdrop_element_id_reactive()
    }

    pub fn viewport_element_id(&self) -> String {
        self.state
            .viewport_id
            .peek()
            .clone()
            .unwrap_or_else(|| self.drawer.relationships().viewport_id().to_string())
    }

    pub fn popup_element_id(&self) -> String {
        self.state
            .popup_id
            .peek()
            .clone()
            .unwrap_or_else(|| self.drawer.relationships().popup_id().to_string())
    }

    pub fn content_element_id(&self) -> String {
        self.popup_element_id()
    }

    pub fn register_branch(&self, id: impl Into<String>) {
        self.state.dismiss_layer.register_branch(id);
    }

    pub fn unregister_branch(&self, id: &str) {
        self.state.dismiss_layer.unregister_branch(id);
    }

    pub fn should_force_pointer_events_auto(&self) -> bool {
        self.state.modal_layer.should_force_pointer_events_auto() || is_body_pointer_events_locked()
    }

    pub fn is_nested_reactive(&self) -> bool {
        *self.state.is_nested.read()
    }

    pub fn is_nested_peek(&self) -> bool {
        self.state.is_nested.try_peek().map(|v| *v).unwrap_or(false)
    }

    pub fn nested_open_count_reactive(&self) -> usize {
        *self.state.nested_open_count.read()
    }

    pub fn nested_open_count_peek(&self) -> usize {
        self.state
            .nested_open_count
            .try_peek()
            .map(|v| *v)
            .unwrap_or(0)
    }

    pub fn is_topmost_drawer(&self) -> bool {
        self.nested_open_count_peek() == 0 && self.state.dismiss_layer.is_topmost()
    }

    pub fn has_drag_session(&self) -> bool {
        self.state
            .drag_session
            .try_read()
            .ok()
            .is_some_and(|g| g.is_some())
    }

    pub fn active_drag_pointer_id(&self) -> Option<i32> {
        self.state
            .drag_session
            .try_read()
            .ok()
            .and_then(|g| g.as_ref().and_then(|s| s.pointer_id))
    }

    pub fn is_dragging(&self) -> bool {
        self.state.dragging.try_peek().map(|v| *v).unwrap_or(false)
    }

    pub fn is_dragging_reactive(&self) -> bool {
        *self.state.dragging.read()
    }

    pub fn is_swipe_dismiss_reactive(&self) -> bool {
        *self.state.swipe_dismiss.read()
    }

    pub fn swipe_strength_reactive(&self) -> Option<f64> {
        *self.state.swipe_strength.read()
    }

    pub fn swipe_progress_reactive(&self) -> f64 {
        *self.state.swipe_progress.read()
    }

    pub fn drag_offset_px(&self) -> f64 {
        self.state
            .drag_offset_px
            .try_peek()
            .map(|v| *v)
            .unwrap_or(0.0)
    }

    pub fn drag_offset_px_reactive(&self) -> f64 {
        *self.state.drag_offset_px.read()
    }

    /// Returns the measured popup size along the active swipe axis (preferring `offsetHeight`/`offsetWidth`).
    pub fn popup_axis_size_px(&self) -> f64 {
        if let Some(measured) = self.measured_extent_px()
            && measured.is_finite()
            && measured > 0.0
        {
            return measured;
        }
        let pid = self.popup_element_id();
        if let Some(doc) = oxidase::dom::Document::current()
            && let Some(el) = doc.element_by_id(&pid)
            && let Some(rect) = el.offset_rect()
        {
            let size = if self.drawer.direction().is_vertical() {
                rect.height
            } else {
                rect.width
            };
            if size.is_finite() && size > 0.0 {
                return size;
            }
        }
        if let Some(rect) = get_element_client_rect(&pid) {
            let size = if self.drawer.direction().is_vertical() {
                rect.height
            } else {
                rect.width
            };
            if size.is_finite() && size > 0.0 {
                return size;
            }
        }
        self.resolved_snap_points_peek()
            .last()
            .map(|entry| entry.extent)
            .unwrap_or(0.0)
    }

    /// Computes snap offset, drag offset, progress, swipe progress, expand, and dim metrics.
    pub fn visual_metrics(&self) -> DrawerVisualMetrics {
        let resolved = self.resolved_snap_points_reactive();
        let dragging = self.is_dragging_reactive();
        let drag_offset = if dragging {
            let offset = self.drag_offset_px_reactive();
            if offset.is_finite() { offset } else { 0.0 }
        } else {
            0.0
        };

        let popup_size = self.popup_axis_size_px();
        let max_extent = resolved
            .last()
            .map(|entry| entry.extent)
            .unwrap_or(popup_size);
        let min_extent = resolved
            .first()
            .map(|entry| entry.extent)
            .unwrap_or(max_extent);
        let active_extent = self
            .drawer
            .active_snap_index()
            .and_then(|idx| resolved.get(idx))
            .map(|entry| entry.extent)
            .unwrap_or(max_extent);

        let snap_offset_px = if self.drawer.has_snap_points()
            && max_extent.is_finite()
            && active_extent.is_finite()
        {
            (popup_size.max(max_extent) - active_extent).max(0.0)
        } else {
            0.0
        };

        let (progress, expand) = if !self.drawer.is_open() {
            (0.0, 0.0)
        } else if max_extent.is_finite() && max_extent > 0.0 {
            let current_extent = (active_extent - drag_offset).max(0.0);
            let progress = (current_extent / max_extent).clamp(0.0, 1.0);
            let expand = if max_extent > min_extent {
                ((current_extent - min_extent) / (max_extent - min_extent)).clamp(0.0, 1.0)
            } else {
                progress
            };
            (progress, expand)
        } else {
            (1.0, 1.0)
        };

        let swipe_progress = if !self.drawer.is_open() {
            0.0
        } else if dragging {
            self.swipe_progress_reactive()
        } else {
            compute_snap_swipe_progress(&resolved, popup_size.max(max_extent), snap_offset_px, 0.0)
                .unwrap_or(0.0)
        };

        let dim = if !self.drawer.is_open() || self.is_interactive() {
            0.0
        } else {
            progress
        };

        DrawerVisualMetrics {
            snap_offset_px,
            drag_offset_px: drag_offset,
            progress,
            swipe_progress,
            expand,
            dim,
        }
    }

    /// Returns the signed `(x_px, y_px)` swipe movement delta along the active drawer axis.
    ///
    /// Positive values move right/down; negative values move left/up.
    /// For vertical snap-point drawers, applies `get_snap_point_swipe_movement` `sqrt` damping
    /// past the fully-open edge.
    pub fn swipe_movement_px(&self) -> (f64, f64) {
        if !self.is_dragging_reactive() {
            return (0.0, 0.0);
        }
        let offset = self.drag_offset_px_reactive();
        if !offset.is_finite() || offset == 0.0 {
            return (0.0, 0.0);
        }
        let dir = self.drawer.direction();
        if dir.is_vertical() && self.drawer.has_snap_points() {
            let base_offset = self.visual_metrics().snap_offset_px;
            let raw_dismiss = self
                .state
                .drag_session
                .try_read()
                .ok()
                .and_then(|g| g.as_ref().map(|s| s.raw_dismiss_offset))
                .unwrap_or(offset);
            let damped = get_snap_point_swipe_movement(base_offset, raw_dismiss);
            let signed = damped * dir.dismiss_sign();
            return (0.0, if signed == 0.0 { 0.0 } else { signed });
        }
        let signed = offset * dir.dismiss_sign();
        let signed = if signed == 0.0 { 0.0 } else { signed };
        if dir.is_vertical() {
            (0.0, signed)
        } else {
            (signed, 0.0)
        }
    }

    /// Returns the signed snap-point pixel offset along the active drawer axis.
    pub fn signed_snap_point_offset_px(&self) -> f64 {
        if !self.drawer.has_snap_points() {
            return 0.0;
        }
        let offset = self.visual_metrics().snap_offset_px;
        if !offset.is_finite() || offset == 0.0 {
            0.0
        } else {
            offset * self.drawer.direction().dismiss_sign()
        }
    }

    fn snap_context(&self) -> Option<DrawerSnapContext> {
        let content_extent = self.measured_extent_px().or_else(|| {
            let size = self.popup_axis_size_px();
            (size.is_finite() && size > 0.0).then_some(size)
        })?;
        let container_extent = self
            .measured_viewport_extent_px()
            .filter(|v| v.is_finite() && *v > 0.0)
            .unwrap_or(content_extent);
        Some(DrawerSnapContext::new(container_extent, content_extent))
    }

    fn state_with_resolved_snaps(&self) -> DrawerState {
        let mut state = self.drawer.clone();
        if state.has_snap_points()
            && state.resolved_snap_points().is_empty()
            && let Some(ctx) = self.snap_context()
        {
            state.resolve_snaps(ctx);
        }
        state
    }

    fn compute_live_swipe_progress(&self, raw_dismiss_offset: f64) -> f64 {
        let popup_size = self.popup_axis_size_px();
        let resolved = self.resolved_snap_points_peek();
        if self.drawer.has_snap_points() && resolved.len() >= 2 && popup_size > 0.0 {
            let max_extent = resolved
                .last()
                .map(|entry| entry.extent)
                .unwrap_or(popup_size);
            let active_extent = self
                .drawer
                .active_snap_index()
                .and_then(|idx| resolved.get(idx))
                .map(|entry| entry.extent)
                .unwrap_or(max_extent);
            let active_offset = (popup_size.max(max_extent) - active_extent).max(0.0);
            if let Some(p) = compute_snap_swipe_progress(
                &resolved,
                popup_size.max(max_extent),
                active_offset,
                raw_dismiss_offset,
            ) {
                return p;
            }
        }
        compute_swipe_progress(raw_dismiss_offset, popup_size)
    }

    /// Begins a `pending` pointer gesture at `(client_x, client_y)`.
    ///
    /// Blocked when the drawer is closed or has an open nested drawer (`nested_open_count > 0`).
    pub fn begin_pending_drag(
        &self,
        client_x: f64,
        client_y: f64,
        pointer_id: Option<i32>,
        is_touch: bool,
    ) -> bool {
        if !self.drawer.is_open() || self.nested_open_count_peek() > 0 {
            return false;
        }
        let now_ms = oxidase::time::monotonic_now_ms();
        let mut velocity_tracker = DrawerVelocityTracker::new();
        velocity_tracker.push(0.0, now_ms);

        let mut session = self.state.drag_session;
        let _ = session.try_write().map(|mut slot| {
            *slot = Some(DragSession {
                phase: DragPhase::Pending,
                pointer_id,
                is_touch,
                start_x: client_x,
                start_y: client_y,
                slop_px: if is_touch {
                    DRAWER_TOUCH_SLOP_PX
                } else {
                    DRAWER_MOUSE_SLOP_PX
                },
                raw_dismiss_offset: 0.0,
                peak_dismiss_offset: 0.0,
                velocity_tracker,
            });
        });
        true
    }

    /// Starts an active pointer drag session immediately at `(client_x, client_y)`.
    pub fn begin_drag(&self, client_x: f64, client_y: f64, pointer_id: Option<i32>) -> bool {
        if !self.drawer.is_open() || self.nested_open_count_peek() > 0 {
            return false;
        }
        let now_ms = oxidase::time::monotonic_now_ms();
        let mut velocity_tracker = DrawerVelocityTracker::new();
        velocity_tracker.push(0.0, now_ms);

        let mut session = self.state.drag_session;
        let _ = session.try_write().map(|mut slot| {
            *slot = Some(DragSession {
                phase: DragPhase::Dragging,
                pointer_id,
                is_touch: false,
                start_x: client_x,
                start_y: client_y,
                slop_px: DRAWER_MOUSE_SLOP_PX,
                raw_dismiss_offset: 0.0,
                peak_dismiss_offset: 0.0,
                velocity_tracker,
            });
        });
        let mut dragging = self.state.dragging;
        sync_signal(&mut dragging, true);
        let mut offset = self.state.drag_offset_px;
        sync_signal(&mut offset, 0.0);
        let mut progress = self.state.swipe_progress;
        sync_signal(&mut progress, 0.0);
        true
    }

    /// Advances the `pending -> dragging` state machine from pointer coordinates `(client_x, client_y)`.
    pub fn advance_drag(
        &self,
        client_x: f64,
        client_y: f64,
        pointer_id: Option<i32>,
    ) -> DrawerDragMoveOutcome {
        if self.nested_open_count_peek() > 0 {
            self.cancel_drag();
            return DrawerDragMoveOutcome::Aborted;
        }
        let Some(mut current) = self.state.drag_session.try_read().ok().and_then(|g| *g) else {
            return DrawerDragMoveOutcome::Ignored;
        };
        if let (Some(expected), Some(actual)) = (current.pointer_id, pointer_id)
            && expected != actual
        {
            return DrawerDragMoveOutcome::Ignored;
        }

        let swipe_dir = self.drawer.swipe_direction();
        let dx = client_x - current.start_x;
        let dy = client_y - current.start_y;
        let axis_delta = if swipe_dir.is_vertical() { dy } else { dx };

        let mut just_started = false;
        if current.phase == DragPhase::Pending {
            if should_yield_cross_axis_for_direction(
                dx,
                dy,
                swipe_dir,
                AXIS_LOCK_SLOP.min(current.slop_px),
                AXIS_LOCK_BIAS,
            ) {
                let mut session = self.state.drag_session;
                let _ = session.try_write().map(|mut slot| *slot = None);
                return DrawerDragMoveOutcome::Aborted;
            }
            if axis_delta.abs() < current.slop_px {
                return DrawerDragMoveOutcome::Pending;
            }
            let cross_delta = if swipe_dir.is_vertical() { dx } else { dy };
            if cross_delta.abs() > axis_delta.abs() {
                let mut session = self.state.drag_session;
                let _ = session.try_write().map(|mut slot| *slot = None);
                return DrawerDragMoveOutcome::Aborted;
            }
            current.phase = DragPhase::Dragging;
            just_started = true;
            let mut dragging = self.state.dragging;
            sync_signal(&mut dragging, true);
        }

        let raw_dismiss_offset = axis_delta * swipe_dir.dismiss_sign();
        if raw_dismiss_offset > current.peak_dismiss_offset {
            current.peak_dismiss_offset = raw_dismiss_offset;
        }

        let mut state = self.state_with_resolved_snaps();
        let _ = state.start_drag();
        let effective_offset = state.update_drag(raw_dismiss_offset);
        let progress = self.compute_live_swipe_progress(raw_dismiss_offset);

        let now_ms = oxidase::time::monotonic_now_ms();
        current.raw_dismiss_offset = raw_dismiss_offset;
        current.velocity_tracker.push(raw_dismiss_offset, now_ms);

        let mut session = self.state.drag_session;
        let _ = session.try_write().map(|mut slot| *slot = Some(current));

        let mut offset = self.state.drag_offset_px;
        sync_signal(&mut offset, effective_offset);
        let mut progress_sig = self.state.swipe_progress;
        sync_signal(&mut progress_sig, progress);

        if just_started {
            DrawerDragMoveOutcome::Started {
                offset_px: effective_offset,
                progress,
                pointer_id: current.pointer_id,
            }
        } else {
            DrawerDragMoveOutcome::Moved {
                offset_px: effective_offset,
                progress,
            }
        }
    }

    /// Updates the active drag session from pointer coordinates `(client_x, client_y)`.
    pub fn move_drag(&self, client_x: f64, client_y: f64, pointer_id: Option<i32>) -> Option<f64> {
        match self.advance_drag(client_x, client_y, pointer_id) {
            DrawerDragMoveOutcome::Started { offset_px, .. }
            | DrawerDragMoveOutcome::Moved { offset_px, .. } => Some(offset_px),
            DrawerDragMoveOutcome::Ignored
            | DrawerDragMoveOutcome::Pending
            | DrawerDragMoveOutcome::Aborted => None,
        }
    }

    /// Finishes the active drag session and evaluates Base UI snap-point & swipe release physics.
    pub fn finish_drag_with_details(
        &self,
        pointer_id: Option<i32>,
    ) -> Option<DrawerSwipeReleaseResult> {
        let current = self.state.drag_session.try_read().ok().and_then(|g| *g)?;
        if let (Some(expected), Some(actual)) = (current.pointer_id, pointer_id)
            && expected != actual
        {
            return None;
        }

        let mut session = self.state.drag_session;
        let _ = session.try_write().map(|mut slot| *slot = None);

        if current.phase == DragPhase::Pending {
            return None;
        }

        let now_ms = oxidase::time::monotonic_now_ms();
        let velocity = current.velocity_tracker.velocity_at(now_ms);
        let dismiss_delta = current.raw_dismiss_offset;
        let reversed = dismiss_delta > 0.0
            && (current.peak_dismiss_offset - dismiss_delta) >= REVERSE_CANCEL_THRESHOLD;
        let popup_size = self.popup_axis_size_px();
        let dismissible = self.drawer.is_dismissible();
        let fast_velocity_threshold = self
            .drawer
            .physics()
            .velocity_threshold
            .max(FAST_SWIPE_VELOCITY);

        let state = self.state_with_resolved_snaps();
        let resolved = state.resolved_snap_points().to_vec();

        let (decision, release_strength) = if !state.has_snap_points() || resolved.is_empty() {
            if dismiss_delta <= 0.0 || reversed {
                (DrawerReleaseDecision::SpringBack, None)
            } else {
                let base_threshold = (popup_size * 0.5).max(MIN_SWIPE_THRESHOLD);
                let wants_dismiss =
                    velocity >= fast_velocity_threshold || dismiss_delta > base_threshold;
                if wants_dismiss {
                    if dismissible {
                        let remaining = (popup_size - dismiss_delta).max(0.0);
                        let strength = compute_swipe_release_strength(remaining, velocity);
                        (DrawerReleaseDecision::Dismiss, Some(strength))
                    } else {
                        (DrawerReleaseDecision::AttemptDismiss, None)
                    }
                } else {
                    (DrawerReleaseDecision::SpringBack, None)
                }
            }
        } else {
            let max_extent = resolved
                .last()
                .map(|entry| entry.extent)
                .unwrap_or(popup_size);
            let popup_height = popup_size.max(max_extent);
            let active_extent = state
                .active_snap_index()
                .and_then(|idx| resolved.get(idx))
                .map(|entry| entry.extent)
                .unwrap_or(max_extent);
            let current_offset = (popup_height - active_extent).max(0.0);
            let drag_target_offset = (current_offset + dismiss_delta).clamp(0.0, popup_height);

            // Order snaps ascending by offset (0 = fully expanded top, larger = more collapsed).
            let mut ordered: Vec<(usize, f64, DrawerSnapPoint)> = resolved
                .iter()
                .enumerate()
                .map(|(idx, sp)| (idx, (popup_height - sp.extent).max(0.0), sp.value))
                .collect();
            ordered.sort_by(|a, b| a.1.total_cmp(&b.1));

            let closest_ordered = |target: f64| -> usize {
                let mut best = 0;
                let mut best_dist = (ordered[0].1 - target).abs();
                for (i, entry) in ordered.iter().enumerate().skip(1) {
                    let dist = (entry.1 - target).abs();
                    if dist < best_dist {
                        best = i;
                        best_dist = dist;
                    }
                }
                best
            };

            let velocity_offset = if velocity.abs() >= SNAP_VELOCITY_THRESHOLD {
                velocity.clamp(-MAX_SNAP_VELOCITY, MAX_SNAP_VELOCITY) * SNAP_VELOCITY_MULTIPLIER
            } else {
                0.0
            };

            if state.snap_to_sequential_points() {
                let current_idx = closest_ordered(current_offset);
                let mut target_idx = closest_ordered(drag_target_offset);
                let mut effective_offset = drag_target_offset;
                let drag_sign = dismiss_delta.signum();
                let vel_sign = velocity.signum();
                let should_advance = dismiss_delta != 0.0
                    && velocity != 0.0
                    && drag_sign == vel_sign
                    && velocity.abs() >= SNAP_VELOCITY_THRESHOLD;

                let mut force_dismiss = false;
                if should_advance {
                    if drag_sign > 0.0 {
                        if current_idx + 1 < ordered.len() {
                            let adj = current_idx + 1;
                            if drag_target_offset < ordered[adj].1 {
                                target_idx = adj;
                                effective_offset = ordered[adj].1;
                            }
                        } else if !reversed {
                            force_dismiss = true;
                        }
                    } else if drag_sign < 0.0 && current_idx > 0 {
                        let adj = current_idx - 1;
                        if drag_target_offset > ordered[adj].1 {
                            target_idx = adj;
                            effective_offset = ordered[adj].1;
                        }
                    }
                }

                let close_dist = (effective_offset - popup_height).abs();
                let snap_dist = (effective_offset - ordered[target_idx].1).abs();
                let wants_dismiss = !reversed && (force_dismiss || close_dist < snap_dist);

                if wants_dismiss {
                    if dismissible {
                        let remaining = (popup_height - (current_offset + dismiss_delta)).max(0.0);
                        let strength = compute_swipe_release_strength(remaining, velocity);
                        (DrawerReleaseDecision::Dismiss, Some(strength))
                    } else {
                        (DrawerReleaseDecision::AttemptDismiss, None)
                    }
                } else {
                    let (orig_idx, _, point) = ordered[target_idx];
                    (
                        DrawerReleaseDecision::SnapTo {
                            index: orig_idx,
                            point,
                        },
                        None,
                    )
                }
            } else {
                let target_offset = (drag_target_offset + velocity_offset).clamp(0.0, popup_height);
                let closest_idx = closest_ordered(target_offset);
                let close_dist = (target_offset - popup_height).abs();
                let snap_dist = (target_offset - ordered[closest_idx].1).abs();
                let wants_dismiss = !reversed
                    && ((velocity >= fast_velocity_threshold && dismiss_delta > 0.0)
                        || close_dist < snap_dist);
                if wants_dismiss {
                    if dismissible {
                        let remaining = (popup_height - (current_offset + dismiss_delta)).max(0.0);
                        let strength = compute_swipe_release_strength(remaining, velocity);
                        (DrawerReleaseDecision::Dismiss, Some(strength))
                    } else {
                        (DrawerReleaseDecision::AttemptDismiss, None)
                    }
                } else {
                    let (orig_idx, _, point) = ordered[closest_idx];
                    (
                        DrawerReleaseDecision::SnapTo {
                            index: orig_idx,
                            point,
                        },
                        None,
                    )
                }
            }
        };

        let mut dragging = self.state.dragging;
        sync_signal(&mut dragging, false);
        let mut offset = self.state.drag_offset_px;
        sync_signal(&mut offset, 0.0);
        let mut progress = self.state.swipe_progress;
        sync_signal(&mut progress, 0.0);

        Some(DrawerSwipeReleaseResult {
            decision,
            release_strength,
            dismiss_delta_px: dismiss_delta,
            velocity_px_per_ms: velocity,
            is_touch: current.is_touch,
        })
    }

    /// Finishes the active drag session and returns only its [`DrawerReleaseDecision`].
    pub fn finish_drag(&self, pointer_id: Option<i32>) -> Option<DrawerReleaseDecision> {
        self.finish_drag_with_details(pointer_id)
            .map(|res| res.decision)
    }

    /// Synchronously marks the drawer as swipe-dismissing and applies `data-ending-style=""`
    /// and `data-swipe-dismiss=""` before `on_open_change(false)` commits.
    pub fn begin_swipe_dismiss(&self, strength: Option<f64>) {
        let clamped = strength.map(|s| if s.is_finite() { s.clamp(0.1, 1.0) } else { 1.0 });
        let mut dismiss_sig = self.state.swipe_dismiss;
        sync_signal(&mut dismiss_sig, true);
        let mut ending_sig = self.state.swipe_ending_style;
        sync_signal(&mut ending_sig, true);
        let mut strength_sig = self.state.swipe_strength;
        sync_signal(&mut strength_sig, clamped);

        if let Some(doc) = oxidase::dom::Document::current() {
            if let Some(popup_el) = doc.element_by_id(&self.popup_element_id()) {
                popup_el.set_attribute("data-swipe-dismiss", "");
                popup_el.set_attribute("data-ending-style", "");
            }
            if let Some(backdrop_el) = doc.element_by_id(&self.backdrop_element_id()) {
                backdrop_el.set_attribute("data-swipe-dismiss", "");
            }
        }
    }

    /// Reverts swipe-dismiss visual state after a canceled or controlled-rejected dismissal.
    pub fn revert_swipe_dismiss(&self) {
        self.cancel_drag();
        self.clear_swipe_release();
        if let Some(doc) = oxidase::dom::Document::current() {
            if let Some(popup_el) = doc.element_by_id(&self.popup_element_id()) {
                popup_el.remove_attribute("data-swipe-dismiss");
                popup_el.remove_attribute("data-ending-style");
            }
            if let Some(backdrop_el) = doc.element_by_id(&self.backdrop_element_id()) {
                backdrop_el.remove_attribute("data-swipe-dismiss");
                backdrop_el.remove_attribute("data-ending-style");
            }
        }
    }

    /// Clears swipe-release flags (`data-swipe-dismiss`, synchronous `data-ending-style`, strength).
    pub fn clear_swipe_release(&self) {
        let mut dismiss_sig = self.state.swipe_dismiss;
        sync_signal(&mut dismiss_sig, false);
        let mut ending_sig = self.state.swipe_ending_style;
        sync_signal(&mut ending_sig, false);
        let mut strength_sig = self.state.swipe_strength;
        sync_signal(&mut strength_sig, None);
    }

    /// Cancels an active or pending drag without changing open state or snap point.
    pub fn cancel_drag(&self) {
        let mut session = self.state.drag_session;
        let _ = session.try_write().map(|mut slot| *slot = None);
        let mut dragging = self.state.dragging;
        sync_signal(&mut dragging, false);
        let mut offset = self.state.drag_offset_px;
        sync_signal(&mut offset, 0.0);
        let mut progress = self.state.swipe_progress;
        sync_signal(&mut progress, 0.0);
    }

    /// Cancels an active or pending drag only if `pointer_id` matches the active session.
    pub fn cancel_drag_for_pointer(&self, pointer_id: Option<i32>) -> bool {
        let Some(current) = self.state.drag_session.try_read().ok().and_then(|g| *g) else {
            return false;
        };
        if let (Some(expected), Some(actual)) = (current.pointer_id, pointer_id)
            && expected != actual
        {
            return false;
        }
        self.cancel_drag();
        true
    }

    /// Computes the next snap point for a handle action (click or keyboard).
    pub fn step_handle_action(
        &self,
        action: DrawerHandleAction,
        reason: DrawerSnapPointChangeReason,
    ) -> Option<DrawerSnapPoint> {
        let mut state = self.state_with_resolved_snaps();
        state.step_handle(action, reason)
    }

    /// Computes the next snap point for a keyboard intent on the drawer handle.
    pub fn step_handle_key(&self, intent: DrawerHandleKeyIntent) -> Option<DrawerSnapPoint> {
        let mut state = self.state_with_resolved_snaps();
        state.handle_key(intent)
    }

    pub(crate) fn set_dismiss_details_callback(
        &self,
        callback: Option<EventHandler<(DismissEvent, ChangeEvent<bool>)>>,
    ) {
        let mut cb_slot = self.state.on_dismiss_details_request;
        if let Ok(mut w) = cb_slot.try_write() {
            *w = callback;
        }
    }

    pub(crate) fn handle_escape_keydown(&self, evt: &KeyboardEvent) -> bool {
        self.state.dismiss_layer.handle_keydown(evt)
    }

    pub(crate) fn handle_tab_keydown(&self, evt: &KeyboardEvent) -> bool {
        self.state.focus_scope.handle_tab_keydown(evt)
    }

    pub fn mark_pointer_dismiss(&self) {
        let mut ptr = self.state.last_dismiss_was_pointer;
        if let Ok(mut w) = ptr.try_write() {
            *w = true;
        }
    }

    pub fn clear_pointer_dismiss(&self) {
        let mut ptr = self.state.last_dismiss_was_pointer;
        if let Ok(mut w) = ptr.try_write() {
            *w = false;
        }
    }

    pub fn is_swipe_area_active(&self) -> bool {
        self.state
            .swipe_area_active
            .try_peek()
            .map(|v| *v)
            .unwrap_or(false)
    }

    pub fn is_swipe_area_active_reactive(&self) -> bool {
        *self.state.swipe_area_active.read()
    }

    pub fn set_swipe_area_active(&self, active: bool) {
        let mut sig = self.state.swipe_area_active;
        sync_signal(&mut sig, active);
    }

    pub fn swipe_open_frame_reactive(&self) -> Option<SwipeOpenFrame> {
        *self.state.swipe_open_frame.read()
    }

    pub fn set_swipe_open_frame(&self, frame: Option<SwipeOpenFrame>) {
        let mut sig = self.state.swipe_open_frame;
        sync_signal(&mut sig, frame);
    }

    pub fn swipe_release_guard_state(&self) -> SwipeReleaseGuardState {
        self.state
            .swipe_release_guard
            .try_read()
            .map(|g| *g)
            .unwrap_or(SwipeReleaseGuardState::Idle)
    }

    pub fn begin_swipe_release_guard(&self) {
        let mut slot = self.state.swipe_release_guard;
        if let Ok(mut w) = slot.try_write() {
            *w = SwipeReleaseGuardState::Swiping;
        }
    }

    pub fn arm_swipe_release_guard(&self) {
        let mut slot = self.state.swipe_release_guard;
        if let Ok(mut w) = slot.try_write() {
            *w = SwipeReleaseGuardState::AwaitingFreshPress;
        }
    }

    pub fn disarm_swipe_release_guard(&self) {
        let mut slot = self.state.swipe_release_guard;
        if let Ok(mut w) = slot.try_write() {
            *w = SwipeReleaseGuardState::Idle;
        }
    }

    pub fn is_outside_press_suppressed(&self) -> bool {
        self.swipe_release_guard_state() != SwipeReleaseGuardState::Idle
    }

    pub(crate) fn set_swipe_open_reapply(&self, callback: Option<Rc<dyn Fn()>>) {
        let mut slot = self.state.swipe_open_reapply;
        if let Ok(mut w) = slot.try_write() {
            *w = callback;
        }
    }

    pub(crate) fn trigger_swipe_open_reapply(&self) {
        if !self.is_swipe_area_active() {
            return;
        }
        let cb = self
            .state
            .swipe_open_reapply
            .try_read()
            .ok()
            .and_then(|g| g.clone());
        if let Some(cb) = cb {
            cb();
        }
    }

    pub fn can_dismiss_with(&self, reason: DrawerOpenChangeReason) -> bool {
        if matches!(reason, DrawerOpenChangeReason::OutsidePress)
            && self.is_outside_press_suppressed()
        {
            return false;
        }
        let mut state = self.drawer.clone();
        state.set_open(false, reason)
    }
}
