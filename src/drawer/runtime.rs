use std::rc::Rc;

use dioxus::prelude::*;
use ui_sdk::drawer::{
    DrawerCloseAttributes, DrawerContentAttributes, DrawerDescriptionAttributes, DrawerDirection,
    DrawerHandleAction, DrawerHandleAttributes, DrawerHandleKeyIntent, DrawerOpenChangeReason,
    DrawerOutletAttributes, DrawerOverlayAttributes, DrawerPortalAttributes, DrawerRelationships,
    DrawerReleaseDecision, DrawerRootAttributes, DrawerSnapContext, DrawerSnapPoint,
    DrawerSnapPointChangeReason, DrawerState, DrawerTitleAttributes, DrawerTriggerAttributes,
    DrawerVelocityTracker, ResolvedSnapPoint,
};
use ui_sdk::kernel::ChangeEvent;

use crate::foundation::{
    browser::{get_element_client_rect, get_viewport_size, is_body_pointer_events_locked},
    overlay::{
        DismissBehavior, DismissCallbacks, DismissConfig, DismissEvent, DismissLayerHandle,
        FocusScopeConfig, FocusScopeHandle, ModalLayerConfig, ModalLayerHandle, ModalShieldPolicy,
        OverlayLayerSpec, PresenceHandle, sync_overlay_layer_spec,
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
    start_x: f64,
    start_y: f64,
    slop_px: f64,
    /// Un-dampened pointer travel along the dismiss axis (`> 0` toward dismissal, `< 0` toward expansion).
    raw_dismiss_offset: f64,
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
        pointer_id: Option<i32>,
    },
    /// Active drag moved to a new effective offset.
    Moved { offset_px: f64 },
}

/// Computed CSS projection metrics for a drawer surface, overlay, and outlet.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DrawerVisualMetrics {
    pub snap_offset_px: f64,
    pub drag_offset_px: f64,
    pub progress: f64,
    pub expand: f64,
    pub dim: f64,
}

#[derive(Clone, Copy)]
struct DrawerRuntimeState {
    trigger_handle: Signal<Option<DrawerMountedHandle>>,
    content_handle: Signal<Option<DrawerMountedHandle>>,
    overlay_presence: PresenceHandle,
    content_presence: PresenceHandle,
    dismiss_layer: DismissLayerHandle,
    modal_layer: ModalLayerHandle,
    focus_scope: FocusScopeHandle,
    content_keep_mounted: Signal<bool>,
    overlay_keep_mounted: Signal<bool>,
    last_dismiss_was_pointer: CopyValue<bool>,
    overlay_id: Signal<Option<String>>,
    content_id: Signal<Option<String>>,
    trigger_id: Signal<Option<String>>,
    is_nested: Signal<bool>,
    nested_open_count: Signal<usize>,
    dragging: Signal<bool>,
    drag_offset_px: Signal<f64>,
    measured_extent_px: Signal<Option<f64>>,
    measured_viewport_extent_px: Signal<Option<f64>>,
    resolved_snap_points: Signal<Vec<ResolvedSnapPoint>>,
    drag_session: CopyValue<Option<DragSession>>,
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
    let content_handle = use_signal(|| None::<DrawerMountedHandle>);
    let content_keep_mounted = use_signal(|| false);
    let overlay_keep_mounted = use_signal(|| false);
    let last_dismiss_was_pointer = use_hook(|| CopyValue::new(false));
    let overlay_id_sig = use_signal(|| None::<String>);
    let content_id_sig = use_signal(|| None::<String>);
    let trigger_id_sig = use_signal(|| None::<String>);
    let mut is_nested = use_signal(|| drawer.is_nested());
    sync_signal(&mut is_nested, drawer.is_nested());
    let mut nested_open_count = use_signal(|| drawer.nested_open_count());
    sync_signal(&mut nested_open_count, drawer.nested_open_count());
    let dragging = use_signal(|| false);
    let drag_offset_px = use_signal(|| 0.0_f64);
    let measured_extent_px = use_signal(|| None::<f64>);
    let measured_viewport_extent_px = use_signal(|| None::<f64>);
    let mut resolved_snap_points = use_signal(Vec::<ResolvedSnapPoint>::new);
    let drag_session = use_hook(|| CopyValue::new(Option::<DragSession>::None));
    let on_dismiss_details_request = use_hook(|| {
        CopyValue::new(Option::<EventHandler<(DismissEvent, ChangeEvent<bool>)>>::None)
    });
    let on_open_change_complete = use_hook(|| CopyValue::new(Option::<EventHandler<bool>>::None));

    // Resolve snap points persistently from real measured viewport & content extents.
    let current_content_extent = *measured_extent_px.read();
    let current_viewport_extent = *measured_viewport_extent_px.read();
    if let Some(content) = current_content_extent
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
    let is_modal = drawer.is_modal();
    let dismissible = drawer.is_dismissible();
    let direction = drawer.direction();

    let effective_overlay_id = overlay_id_sig
        .read()
        .clone()
        .unwrap_or_else(|| drawer.relationships().overlay_id().to_string());
    let effective_content_id = content_id_sig
        .read()
        .clone()
        .unwrap_or_else(|| drawer.relationships().content_id().to_string());
    let effective_trigger_id = trigger_id_sig
        .read()
        .clone()
        .unwrap_or_else(|| drawer.relationships().trigger_id().to_string());

    let on_presence_complete = use_hook(move || {
        EventHandler::new(move |open: bool| {
            if let Some(cb) = on_open_change_complete.try_read().ok().and_then(|s| *s) {
                cb.call(open);
            }
        })
    });

    let overlay_presence = use_presence_with_keep_mounted(
        is_open && is_modal,
        &effective_overlay_id,
        true,
        *overlay_keep_mounted.read(),
        None,
    );
    let content_presence = use_presence_with_keep_mounted(
        is_open,
        &effective_content_id,
        true,
        *content_keep_mounted.read(),
        Some(on_presence_complete),
    );

    let dismiss_behavior = if dismissible {
        DismissBehavior::Close
    } else {
        DismissBehavior::Ignore
    };

    let dismiss_boundaries = vec![
        effective_content_id.clone(),
        effective_trigger_id.clone(),
        drawer.relationships().focus_guard_before_id().to_string(),
        drawer.relationships().focus_guard_after_id().to_string(),
    ];

    let dismiss_config = DismissConfig {
        layer_id: effective_content_id.clone(),
        boundaries: dismiss_boundaries,
        modal: is_modal,
        disable_outside_pointer_events: false,
        listen_escape: dismissible,
        listen_pointer_down_outside: dismissible,
        listen_focus_outside: false,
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

    if is_open && !effective_content_id.is_empty() {
        let mut layer_spec = OverlayLayerSpec::new(effective_content_id.clone())
            .with_modal(is_modal)
            .with_escape_behavior(dismiss_behavior)
            .with_outside_press_behavior(dismiss_behavior);
        if !dismissible {
            layer_spec = layer_spec.with_disable_pointer_dismissal(true);
        }
        sync_overlay_layer_spec(layer_spec);
    }

    let portal_id = drawer.relationships().scope().qualify("portal");
    let mut keep_ids = vec![
        effective_content_id.clone(),
        effective_overlay_id.clone(),
        portal_id,
    ];
    for branch in dismiss_layer.branches_signal().read().iter() {
        if !keep_ids.contains(branch) {
            keep_ids.push(branch.clone());
        }
    }

    // Scroll lock & modal shielding only engage when the drawer is open, modal, and not interactive.
    let modal_layer = use_modal_layer(
        is_open && is_modal,
        ModalLayerConfig {
            lock_id: drawer.relationships().root_id().to_string(),
            keep_ids,
            shield_policy: ModalShieldPolicy::InertAndAriaHidden,
            prevent_scroll: true,
            prevent_body_pointer_events: true,
            restore_delay: None,
        },
    );

    let focus_scope = use_focus_scope(
        is_open,
        FocusScopeConfig {
            container_id: effective_content_id,
            restore_target_id: Some(effective_trigger_id),
            explicit_restore_target: false,
            open_focus_target_id: None,
            focusable_selector: None,
            trap_focus: is_modal,
            loop_focus: is_modal,
            auto_focus_on_open: true,
            restore_focus_on_close: true,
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
    let mut session_for_effect = drag_session;
    use_effect(use_reactive((&is_open,), move |(open_now,)| {
        let prev = was_open.try_read().map(|g| *g).unwrap_or(false);
        if open_now && !prev {
            if let Ok(mut w) = ptr_dismiss_for_effect.try_write() {
                *w = false;
            }
        } else if !open_now && prev {
            let was_pointer = ptr_dismiss_for_effect
                .try_read()
                .map(|g| *g)
                .unwrap_or(false);
            focus_scope.apply_close_focus(was_pointer);
            sync_signal(&mut dragging_for_effect, false);
            sync_signal(&mut offset_for_effect, 0.0);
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
        content_handle,
        overlay_presence,
        content_presence,
        dismiss_layer,
        modal_layer,
        focus_scope,
        content_keep_mounted,
        overlay_keep_mounted,
        last_dismiss_was_pointer,
        overlay_id: overlay_id_sig,
        content_id: content_id_sig,
        trigger_id: trigger_id_sig,
        is_nested,
        nested_open_count,
        dragging,
        drag_offset_px,
        measured_extent_px,
        measured_viewport_extent_px,
        resolved_snap_points,
        drag_session,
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

    pub const fn is_dismissible(&self) -> bool {
        self.drawer.is_dismissible()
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

    pub fn first_snap_point(&self) -> Option<DrawerSnapPoint> {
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
            .or_else(|| self.drawer.snap_points().first().copied())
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
        self.drawer.trigger()
    }

    pub fn portal(&self) -> DrawerPortalAttributes {
        self.drawer.portal()
    }

    pub fn overlay(&self) -> DrawerOverlayAttributes {
        let mut state = self.drawer.clone();
        if self.is_dragging_reactive() {
            let _ = state.start_drag();
        }
        state.overlay()
    }

    pub fn content(&self) -> DrawerContentAttributes {
        let mut state = self.drawer.clone();
        if self.is_dragging_reactive() {
            let _ = state.start_drag();
        }
        state.content()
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
        self.should_render_overlay() || self.should_render_content()
    }

    pub fn should_render_overlay(&self) -> bool {
        self.drawer.mode().is_modal() && self.state.overlay_presence.should_render()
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
    }

    pub fn set_overlay_keep_mounted(&self, keep_mounted: bool) {
        let mut sig = self.state.overlay_keep_mounted;
        sync_signal(&mut sig, keep_mounted);
    }

    pub fn set_on_open_change_complete(&self, handler: Option<EventHandler<bool>>) {
        let mut slot = self.state.on_open_change_complete;
        let _ = slot.try_write().map(|mut w| *w = handler);
    }

    pub fn capture_trigger(&self, mounted: DrawerMountedHandle) {
        let mut trigger_handle = self.state.trigger_handle;
        trigger_handle.set(Some(mounted));
    }

    pub fn capture_content(&self, mounted: DrawerMountedHandle) {
        let mut content_handle = self.state.content_handle;
        content_handle.set(Some(mounted));
    }

    pub fn trigger_handle(&self) -> Option<DrawerMountedHandle> {
        self.state.trigger_handle.cloned()
    }

    pub fn content_handle(&self) -> Option<DrawerMountedHandle> {
        self.state.content_handle.cloned()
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

    pub fn register_overlay_id(&self, id: impl Into<String>) {
        let mut overlay_id = self.state.overlay_id;
        let id = id.into();
        if overlay_id.peek().as_deref() != Some(id.as_str()) {
            overlay_id.set(Some(id));
        }
    }

    pub fn register_content_id(&self, id: impl Into<String>) {
        let mut content_id = self.state.content_id;
        let id = id.into();
        if content_id.peek().as_deref() != Some(id.as_str()) {
            content_id.set(Some(id.clone()));
        }
        self.state.dismiss_layer.rename_layer_id(&id);
        self.state.focus_scope.rename_container_id(&id);
    }

    pub fn unregister_content_id(&self, id: &str) {
        let mut content_id = self.state.content_id;
        if let Ok(mut current) = content_id.try_write()
            && current.as_deref() == Some(id)
        {
            *current = None;
        }
    }

    pub fn overlay_element_id_reactive(&self) -> String {
        self.state
            .overlay_id
            .read()
            .clone()
            .unwrap_or_else(|| self.drawer.relationships().overlay_id().to_string())
    }

    pub fn content_element_id(&self) -> String {
        self.state
            .content_id
            .peek()
            .clone()
            .unwrap_or_else(|| self.drawer.relationships().content_id().to_string())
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

    pub fn nested_open_count_reactive(&self) -> usize {
        *self.state.nested_open_count.read()
    }

    pub fn is_topmost_drawer(&self) -> bool {
        let nested_open = self
            .state
            .nested_open_count
            .try_peek()
            .map(|v| *v)
            .unwrap_or(0);
        nested_open == 0 && self.state.dismiss_layer.is_topmost()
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

    /// Computes snap offset, drag offset, progress, expand, and dim metrics from the
    /// persisted resolved snap points and live drag state.
    pub fn visual_metrics(&self) -> DrawerVisualMetrics {
        let resolved = self.resolved_snap_points_reactive();
        let dragging = self.is_dragging_reactive();
        let drag_offset = if dragging {
            let offset = self.drag_offset_px_reactive();
            if offset.is_finite() { offset } else { 0.0 }
        } else {
            0.0
        };

        let max_extent = resolved.last().map(|entry| entry.extent).unwrap_or(0.0);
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

        let snap_offset_px = if max_extent.is_finite() && active_extent.is_finite() {
            (max_extent - active_extent).max(0.0)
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

        let dim = if !self.drawer.is_open() || self.is_interactive() {
            0.0
        } else {
            progress
        };

        DrawerVisualMetrics {
            snap_offset_px,
            drag_offset_px: drag_offset,
            progress,
            expand,
            dim,
        }
    }

    /// Returns the signed `(x_px, y_px)` swipe movement delta along the active drawer axis.
    ///
    /// Returns `(0.0, 0.0)` when idle (not dragging) or when the drag offset is non-finite.
    /// Positive values move right/down; negative values move left/up.
    pub fn swipe_movement_px(&self) -> (f64, f64) {
        if !self.is_dragging_reactive() {
            return (0.0, 0.0);
        }
        let offset = self.drag_offset_px_reactive();
        if !offset.is_finite() || offset == 0.0 {
            return (0.0, 0.0);
        }
        let signed = offset * self.drawer.direction().dismiss_sign();
        let signed = if signed == 0.0 { 0.0 } else { signed };
        if self.drawer.direction().is_vertical() {
            (0.0, signed)
        } else {
            (signed, 0.0)
        }
    }

    /// Returns the signed snap-point pixel offset along the active drawer axis.
    ///
    /// Positive for `Bottom`/`Right`, negative for `Top`/`Left`, and `0.0` when settled at max extent.
    pub fn signed_snap_point_offset_px(&self) -> f64 {
        let offset = self.visual_metrics().snap_offset_px;
        if !offset.is_finite() || offset == 0.0 {
            0.0
        } else {
            offset * self.drawer.direction().dismiss_sign()
        }
    }

    /// Computes the combined `transform: translate3d(...)` style fragment (`snap_offset + drag_offset`)
    /// when the drawer is actively dragging or settled on a non-maximum snap point.
    pub fn content_transform_style(&self) -> Option<String> {
        let metrics = self.visual_metrics();
        let resolved = self.resolved_snap_points_reactive();
        let dragging = self.is_dragging_reactive();
        let is_multi_snap = resolved.len() > 1 || self.drawer.snap_points().len() > 1;
        let total_offset = metrics.snap_offset_px + metrics.drag_offset_px;

        if !total_offset.is_finite() {
            return None;
        }
        if !dragging && !(is_multi_snap && metrics.snap_offset_px > 0.0) {
            return None;
        }
        if !dragging && total_offset == 0.0 {
            return None;
        }
        let signed = total_offset * self.drawer.direction().dismiss_sign();
        if self.drawer.direction().is_vertical() {
            Some(format!("transform: translate3d(0, {signed:.2}px, 0);"))
        } else {
            Some(format!("transform: translate3d({signed:.2}px, 0, 0);"))
        }
    }

    pub fn drag_transform_style(&self) -> Option<String> {
        self.content_transform_style()
    }

    fn snap_context(&self) -> Option<DrawerSnapContext> {
        let content_extent = self.measured_extent_px().or_else(|| {
            let rect = get_element_client_rect(&self.content_element_id())?;
            let extent = if self.drawer.direction().is_vertical() {
                rect.height
            } else {
                rect.width
            };
            (extent.is_finite() && extent > 0.0).then_some(extent)
        })?;
        let container_extent = self
            .measured_viewport_extent_px()
            .filter(|v| v.is_finite() && *v > 0.0)
            .unwrap_or(content_extent);
        Some(DrawerSnapContext::new(container_extent, content_extent))
    }

    fn state_with_resolved_snaps(&self) -> DrawerState {
        let mut state = self.drawer.clone();
        if state.resolved_snap_points().is_empty()
            && let Some(ctx) = self.snap_context()
        {
            state.resolve_snaps(ctx);
        }
        state
    }

    /// Begins a `pending` pointer gesture at `(client_x, client_y)`.
    ///
    /// Does NOT set `dragging = true` until movement crosses `slop_px` along the drawer axis.
    pub fn begin_pending_drag(
        &self,
        client_x: f64,
        client_y: f64,
        pointer_id: Option<i32>,
        is_touch: bool,
    ) -> bool {
        if !self.drawer.is_open() {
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
                start_x: client_x,
                start_y: client_y,
                slop_px: if is_touch {
                    DRAWER_TOUCH_SLOP_PX
                } else {
                    DRAWER_MOUSE_SLOP_PX
                },
                raw_dismiss_offset: 0.0,
                velocity_tracker,
            });
        });
        true
    }

    /// Starts an active pointer drag session immediately at `(client_x, client_y)`.
    pub fn begin_drag(&self, client_x: f64, client_y: f64, pointer_id: Option<i32>) -> bool {
        if !self.drawer.is_open() {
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
                start_x: client_x,
                start_y: client_y,
                slop_px: DRAWER_MOUSE_SLOP_PX,
                raw_dismiss_offset: 0.0,
                velocity_tracker,
            });
        });
        let mut dragging = self.state.dragging;
        sync_signal(&mut dragging, true);
        let mut offset = self.state.drag_offset_px;
        sync_signal(&mut offset, 0.0);
        true
    }

    /// Advances the `pending -> dragging` state machine from pointer coordinates `(client_x, client_y)`.
    pub fn advance_drag(
        &self,
        client_x: f64,
        client_y: f64,
        pointer_id: Option<i32>,
    ) -> DrawerDragMoveOutcome {
        let Some(mut current) = self.state.drag_session.try_read().ok().and_then(|g| *g) else {
            return DrawerDragMoveOutcome::Ignored;
        };
        if let (Some(expected), Some(actual)) = (current.pointer_id, pointer_id)
            && expected != actual
        {
            return DrawerDragMoveOutcome::Ignored;
        }

        let dir = self.drawer.direction();
        let dx = client_x - current.start_x;
        let dy = client_y - current.start_y;
        let (axis_delta, cross_delta) = if dir.is_vertical() {
            (dy, dx)
        } else {
            (dx, dy)
        };

        let mut just_started = false;
        if current.phase == DragPhase::Pending {
            if cross_delta.abs() > axis_delta.abs() && cross_delta.abs() >= current.slop_px {
                let mut session = self.state.drag_session;
                let _ = session.try_write().map(|mut slot| *slot = None);
                return DrawerDragMoveOutcome::Aborted;
            }
            if axis_delta.abs() < current.slop_px {
                return DrawerDragMoveOutcome::Pending;
            }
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

        let raw_dismiss_offset = axis_delta * dir.dismiss_sign();
        let mut state = self.state_with_resolved_snaps();
        let _ = state.start_drag();
        let effective_offset = state.update_drag(raw_dismiss_offset);

        let now_ms = oxidase::time::monotonic_now_ms();
        current.raw_dismiss_offset = raw_dismiss_offset;
        current.velocity_tracker.push(raw_dismiss_offset, now_ms);

        let mut session = self.state.drag_session;
        let _ = session.try_write().map(|mut slot| *slot = Some(current));

        let mut offset = self.state.drag_offset_px;
        sync_signal(&mut offset, effective_offset);

        if just_started {
            DrawerDragMoveOutcome::Started {
                offset_px: effective_offset,
                pointer_id: current.pointer_id,
            }
        } else {
            DrawerDragMoveOutcome::Moved {
                offset_px: effective_offset,
            }
        }
    }

    /// Updates the active drag session from pointer coordinates `(client_x, client_y)`.
    pub fn move_drag(&self, client_x: f64, client_y: f64, pointer_id: Option<i32>) -> Option<f64> {
        match self.advance_drag(client_x, client_y, pointer_id) {
            DrawerDragMoveOutcome::Started { offset_px, .. }
            | DrawerDragMoveOutcome::Moved { offset_px } => Some(offset_px),
            DrawerDragMoveOutcome::Ignored
            | DrawerDragMoveOutcome::Pending
            | DrawerDragMoveOutcome::Aborted => None,
        }
    }

    /// Finishes the active drag session and evaluates release physics via `ui_sdk::drawer`.
    ///
    /// Returns `None` if no session exists, the pointer ID does not match, or the gesture
    /// never left the `pending` phase (e.g. a normal click/tap).
    pub fn finish_drag(&self, pointer_id: Option<i32>) -> Option<DrawerReleaseDecision> {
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
        let velocity_px_per_ms = current.velocity_tracker.velocity_at(now_ms);

        let mut state = self.state_with_resolved_snaps();
        let _ = state.start_drag();
        // Pass RAW dismiss offset so rubber-band dampening is applied exactly once.
        let _ = state.update_drag(current.raw_dismiss_offset);
        let decision = state.end_drag(velocity_px_per_ms);

        let mut dragging = self.state.dragging;
        sync_signal(&mut dragging, false);
        let mut offset = self.state.drag_offset_px;
        sync_signal(&mut offset, 0.0);

        Some(decision)
    }

    /// Cancels an active or pending drag without changing open state or snap point.
    pub fn cancel_drag(&self) {
        let mut session = self.state.drag_session;
        let _ = session.try_write().map(|mut slot| *slot = None);
        let mut dragging = self.state.dragging;
        sync_signal(&mut dragging, false);
        let mut offset = self.state.drag_offset_px;
        sync_signal(&mut offset, 0.0);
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

    pub fn can_dismiss_with(&self, reason: DrawerOpenChangeReason) -> bool {
        let mut state = self.drawer.clone();
        state.set_open(false, reason)
    }
}
