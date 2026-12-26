use std::{borrow::Borrow, ops::Deref, rc::Rc};

use dioxus::prelude::*;
use monoxus_core::{
    host::{HostGuard, HostHandle},
    tooltip::{
        TooltipHostAdapter, TooltipMountedHandle, TooltipOpenChangeHandler,
        lookup_detached_tooltip_runtime as lookup_core_detached_tooltip_runtime,
        use_tooltip_provider_runtime_with_host, use_tooltip_runtime_with_host,
    },
};

pub use monoxus_core::tooltip::{
    FloatingTooltipRootContext, TooltipDismissConfig, TooltipFloatingOverrides,
    TooltipGraceTransit, TooltipProviderRuntime,
};
pub use monoxus_dom_foundation::foundation::compose::{
    compose_part_event_handlers, compose_part_refs, project_as_child,
};

use monoxus_dom_foundation::foundation::{
    browser::{
        is_element_focus_visible_by_id, is_element_focused_by_id,
        start_document_pointer_up_observer,
    },
    host::dom_host,
    overlay::{
        AnyTooltipHandle, FloatingPlacement, OverlayLayerSpec, PlacementSide,
        PopupAutoResizeHandle, active_overlay_layers_snapshot, compute_dom_activation_direction,
        is_overlay_escape_consumed, is_topmost_overlay_layer, mark_outside_press_propagating,
        mark_overlay_escape_consumed, sync_overlay_layer_spec, use_popup_auto_resize,
    },
    state::ControllableSignal,
};

use super::{
    state::{Tooltip, TooltipProvider},
    types::TooltipTrackCursorAxis,
};

struct DomTooltipHostAdapter;

impl TooltipHostAdapter for DomTooltipHostAdapter {
    fn is_trigger_focused(
        &self,
        trigger_id: &str,
        trigger_handle: Option<TooltipMountedHandle>,
    ) -> bool {
        let has_focus = trigger_handle
            .map(oxidase::Element::from_mounted)
            .filter(|el| el.tag_name().is_some())
            .map(|el| el.has_focus());

        if let Some(focus) = has_focus {
            return focus;
        }
        is_element_focused_by_id(trigger_id)
    }

    fn is_trigger_focus_visible(
        &self,
        trigger_id: &str,
        trigger_handle: Option<TooltipMountedHandle>,
    ) -> Option<bool> {
        trigger_handle
            .map(oxidase::Element::from_mounted)
            .filter(|el| el.tag_name().is_some())
            .map(|el| el.matches_focus_visible())
            .or_else(|| is_element_focus_visible_by_id(trigger_id))
    }

    fn arm_pointer_up_listener(&self, on_up: Rc<dyn Fn()>) -> Option<HostGuard> {
        Some(HostGuard::new(start_document_pointer_up_observer(
            move || {
                on_up();
            },
        )))
    }

    fn sync_overlay_layer_spec(&self, spec: OverlayLayerSpec) {
        sync_overlay_layer_spec(spec);
    }

    fn is_overlay_escape_consumed(&self) -> bool {
        is_overlay_escape_consumed()
    }

    fn mark_overlay_escape_consumed(&self) {
        mark_overlay_escape_consumed();
    }

    fn is_topmost_overlay_layer(&self, id: &str) -> bool {
        is_topmost_overlay_layer(id)
    }

    fn active_overlay_layers_snapshot(&self) -> Vec<String> {
        active_overlay_layers_snapshot()
    }

    fn mark_outside_press_propagating(&self, id: &str) {
        mark_outside_press_propagating(id);
    }

    fn compute_activation_direction(
        &self,
        _host: HostHandle,
        prev_id: &str,
        next_id: &str,
    ) -> Option<String> {
        compute_dom_activation_direction(prev_id, next_id)
    }
}

static DOM_TOOLTIP_HOST_ADAPTER: DomTooltipHostAdapter = DomTooltipHostAdapter;

pub fn use_tooltip_provider_runtime(provider: TooltipProvider) -> TooltipProviderRuntime {
    use_tooltip_provider_runtime_with_host(provider, dom_host())
}

pub(crate) fn lookup_detached_tooltip_runtime(
    handle: &AnyTooltipHandle,
) -> Option<TooltipRuntime> {
    lookup_core_detached_tooltip_runtime(dom_host().lane_id(), handle)
        .map(TooltipRuntime::from_core)
}

#[derive(Clone)]
pub struct TooltipRuntime {
    core: monoxus_core::tooltip::TooltipRuntime,
    auto_resize: Option<PopupAutoResizeHandle>,
}

impl PartialEq for TooltipRuntime {
    fn eq(&self, other: &Self) -> bool {
        self.core == other.core
    }
}

impl Deref for TooltipRuntime {
    type Target = monoxus_core::tooltip::TooltipRuntime;

    fn deref(&self) -> &Self::Target {
        &self.core
    }
}

impl Borrow<monoxus_core::tooltip::TooltipRuntime> for TooltipRuntime {
    fn borrow(&self) -> &monoxus_core::tooltip::TooltipRuntime {
        &self.core
    }
}

pub fn use_tooltip_runtime<F>(
    tooltip: Tooltip,
    provider_runtime: Option<TooltipProviderRuntime>,
    on_open_change: F,
) -> TooltipRuntime
where
    F: Fn(bool) + 'static,
{
    use_tooltip_runtime_with_complete(tooltip, provider_runtime, on_open_change, None)
}

pub fn use_tooltip_runtime_with_complete<F>(
    tooltip: Tooltip,
    provider_runtime: Option<TooltipProviderRuntime>,
    on_open_change: F,
    on_open_change_complete: Option<EventHandler<bool>>,
) -> TooltipRuntime
where
    F: Fn(bool) + 'static,
{
    use_tooltip_runtime_inner(
        tooltip,
        provider_runtime,
        None,
        Rc::new(on_open_change),
        on_open_change_complete,
        false,
        None,
        None,
        Vec::new(),
        TooltipTrackCursorAxis::None,
    )
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn use_tooltip_runtime_with_ctl(
    tooltip: Tooltip,
    provider_runtime: Option<TooltipProviderRuntime>,
    open_ctl: ControllableSignal<bool>,
    on_open_change_complete: Option<EventHandler<bool>>,
    disabled: bool,
    handle_active_trigger_id: Option<String>,
    handle_active_trigger_mounted: Option<Rc<MountedData>>,
    handle_trigger_ids: Vec<String>,
    track_cursor_axis: TooltipTrackCursorAxis,
) -> TooltipRuntime {
    let fallback: TooltipOpenChangeHandler = Rc::new(move |next_open: bool| {
        open_ctl.set(next_open);
    });
    use_tooltip_runtime_inner(
        tooltip,
        provider_runtime,
        Some(open_ctl),
        fallback,
        on_open_change_complete,
        disabled,
        handle_active_trigger_id,
        handle_active_trigger_mounted,
        handle_trigger_ids,
        track_cursor_axis,
    )
}

#[allow(clippy::too_many_arguments)]
fn use_tooltip_runtime_inner(
    tooltip: Tooltip,
    provider_runtime: Option<TooltipProviderRuntime>,
    open_ctl: Option<ControllableSignal<bool>>,
    synced_open_change: TooltipOpenChangeHandler,
    on_open_change_complete: Option<EventHandler<bool>>,
    disabled: bool,
    handle_active_trigger_id: Option<String>,
    handle_active_trigger_mounted: Option<Rc<MountedData>>,
    handle_trigger_ids: Vec<String>,
    track_cursor_axis_prop: TooltipTrackCursorAxis,
) -> TooltipRuntime {
    let is_open_now = tooltip.is_open();
    let core = use_tooltip_runtime_with_host(
        tooltip,
        provider_runtime,
        open_ctl,
        synced_open_change,
        on_open_change_complete,
        disabled,
        handle_active_trigger_id,
        handle_active_trigger_mounted,
        handle_trigger_ids,
        track_cursor_axis_prop,
        dom_host(),
        &DOM_TOOLTIP_HOST_ADAPTER,
    );

    let effective_content_id = core.effective_content_id();
    let registered_positioner_id = core
        .state
        .positioner_id
        .read()
        .clone()
        .filter(|id| !id.is_empty())
        .or_else(|| {
            core.state
                .floating_overrides
                .read()
                .positioner_id
                .clone()
                .filter(|id| !id.is_empty())
        });
    let (vp_current_id, vp_previous_id) = core
        .state
        .viewport_ids
        .read()
        .clone()
        .map(|(c, p)| (Some(c), Some(p)))
        .unwrap_or((None, None));
    let auto_resize = use_popup_auto_resize(
        is_open_now,
        core.should_render_content() && !core.is_presence_hidden(),
        core.content_key(),
        effective_content_id,
        registered_positioner_id,
        vp_previous_id,
        vp_current_id,
        Some(core.state.floating),
    );

    let should_render_now = core.should_render_content();
    let presence_hidden_now = core.is_presence_hidden();
    use_effect(use_reactive(
        (&is_open_now, &should_render_now, &presence_hidden_now),
        move |(open_now, render_now, presence_hidden)| {
            if !open_now && (!render_now || presence_hidden) {
                auto_resize.reset();
            }
        },
    ));

    TooltipRuntime {
        core,
        auto_resize: Some(auto_resize),
    }
}

impl TooltipRuntime {
    fn from_core(core: monoxus_core::tooltip::TooltipRuntime) -> Self {
        Self {
            core,
            auto_resize: None,
        }
    }

    pub fn should_render_portal(&self) -> bool {
        self.core.should_render_portal()
    }

    pub fn should_render_content(&self) -> bool {
        self.core.should_render_content()
    }

    pub fn placement(&self) -> Option<FloatingPlacement> {
        self.core.placement()
    }

    pub fn mount_trigger(&self) -> impl FnMut(MountedEvent) + 'static {
        self.core.mount_trigger()
    }

    pub fn mount_content(&self) -> impl FnMut(MountedEvent) + 'static {
        self.core.mount_content()
    }

    pub fn escape_keydown(&self) -> impl FnMut(Event<KeyboardData>) + 'static {
        self.core.escape_keydown()
    }

    pub fn popup_size(&self) -> Option<(f32, f32)> {
        self.auto_resize
            .and_then(|ar| ar.committed_size().map(|s| (s.width(), s.height())))
            .or_else(|| self.core.popup_size())
    }

    pub fn previous_popup_size(&self) -> Option<(f32, f32)> {
        self.auto_resize
            .and_then(|ar| ar.previous_size().map(|s| (s.width(), s.height())))
            .or_else(|| self.core.previous_popup_size())
    }

    pub fn popup_size_vars(&self) -> Option<String> {
        self.auto_resize.and_then(|ar| ar.popup_size_vars())
    }

    pub fn positioner_size_vars(&self) -> Option<String> {
        self.auto_resize.and_then(|ar| ar.positioner_size_vars())
    }

    pub fn popup_anchoring_style(&self, side: PlacementSide, is_rtl: bool) -> Option<&'static str> {
        let has_viewport = self.core.state.viewport_ids.read().is_some();
        self.auto_resize
            .and_then(|ar| ar.anchoring_style(side, is_rtl, has_viewport))
    }

    pub fn auto_resize(&self) -> PopupAutoResizeHandle {
        self.auto_resize
            .expect("TooltipRuntime::auto_resize requires a root-mounted TooltipRuntime")
    }

    pub fn measure_popup_size(&self, popup_id: &str) {
        let Some(ar) = self.auto_resize else {
            return;
        };
        let pos_id = self
            .core
            .state
            .positioner_id
            .try_peek()
            .ok()
            .and_then(|g| g.clone());
        let (cur_id, prev_id) = self
            .core
            .state
            .viewport_ids
            .try_peek()
            .ok()
            .and_then(|g| g.clone())
            .map(|(c, p)| (Some(c), Some(p)))
            .unwrap_or((None, None));
        ar.measure_and_transition(
            popup_id,
            pos_id.as_deref(),
            prev_id.as_deref(),
            cur_id.as_deref(),
            Some(self.core.state.floating),
        );
    }

    pub fn clear_popup_size(&self) {
        if let Some(ar) = self.auto_resize {
            ar.reset();
        }
        self.core.clear_popup_size();
    }
}

#[cfg(test)]
mod tests {
    use monoxus_core::tooltip::tooltip_content_css_variables;
    use monoxus_dom_foundation::foundation::overlay::{
        FloatingReadiness, GeometryVars, GraceTransitStatus, Point2D, Presence,
        PresenceController, PresenceState, Rect2D, serialize_css_custom_properties,
    };

    use super::TooltipGraceTransit;

    #[test]
    fn phase_3_7_step_4_tooltip_presence_lane_retains_content_until_close_completion() {
        let presence = Presence::new(true).with_retained_mount(true);
        let mut controller = PresenceController::new(presence.desired_present())
            .with_retained_mount(presence.retain_mount());

        let close = controller.sync(false);
        let cycle_id = close.started_close_cycle().unwrap();

        assert_eq!(close.state(), PresenceState::Suspended);
        assert!(controller.should_render());

        assert!(controller.complete_close_cycle(cycle_id));
        assert!(!controller.should_render());
    }

    #[test]
    fn tooltip_content_css_variables_include_monoxus_and_radix_compatibility_names() {
        let default_geometry = GeometryVars::new(
            "tooltip", 24.0, 44.0, 26.0, 0.0, 120.0, 80.0, 40.0, 16.0, 30.0, 12.0,
        );
        assert_eq!(
            default_geometry.css_get("--ui-tooltip-floating-x"),
            Some("24px".to_string())
        );

        let geometry = default_geometry.with_css_prefix("monoxus");
        let variables = tooltip_content_css_variables(&geometry);
        let serialized = serialize_css_custom_properties(&variables);

        assert!(serialized.contains("--monoxus-tooltip-floating-x: 24px;"));
        assert!(serialized.contains("--monoxus-tooltip-content-transform-origin: 26px 0px;"));
        assert!(serialized.contains("--radix-tooltip-content-transform-origin: 26px 0px;"));
        assert!(serialized.contains("--radix-tooltip-trigger-height: 16px;"));
    }

    #[test]
    fn tooltip_readiness_and_positioning_state_contract() {
        let initial = FloatingReadiness::default();
        assert_eq!(initial, FloatingReadiness::Measuring);
        assert_eq!(initial.positioning_state(), "unpositioned");

        let ready = FloatingReadiness::Ready;
        assert_eq!(ready.positioning_state(), "positioned");
    }

    #[test]
    fn test_tooltip_grace_transit_vertical_corridor() {
        let trigger = Rect2D::new(100.0, 50.0, 50.0, 20.0);
        let content = Rect2D::new(80.0, 100.0, 90.0, 40.0);
        let exit_point = Point2D::new(125.0, 70.0);

        let transit = TooltipGraceTransit::new(exit_point, trigger, content, Some(5.0));
        assert!(transit.corridor.len() >= 3);

        assert_eq!(
            transit.inspect_point(Point2D::new(125.0, 85.0)),
            GraceTransitStatus::InTransit
        );
        assert_eq!(
            transit.inspect_point(Point2D::new(125.0, 115.0)),
            GraceTransitStatus::ReachedTarget
        );
        assert_eq!(
            transit.inspect_point(Point2D::new(0.0, 85.0)),
            GraceTransitStatus::ExitedCorridor
        );
    }

    #[test]
    fn test_tooltip_grace_guard_lifecycle() {
        use monoxus_dom_foundation::foundation::browser::DocumentPointerStreamGuard;

        let mut guard = DocumentPointerStreamGuard::noop();
        guard.stop();
        drop(guard);
    }
}
