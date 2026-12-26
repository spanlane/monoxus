use std::{borrow::Borrow, ops::Deref, rc::Rc};

use dioxus::prelude::*;
use monoxus_core::{
    host::{HostGuard, HostHandle},
    preview_card::{
        PreviewCardHostAdapter, PreviewCardMountedHandle, PreviewCardOpenChangeHandler,
        lookup_detached_preview_card_runtime as lookup_core_detached_preview_card_runtime,
        use_preview_card_runtime_with_host,
    },
};

pub use monoxus_core::preview_card::{PreviewCardFloatingOverrides, PreviewCardOutsideConfig};
pub use monoxus_dom_foundation::foundation::compose::{
    compose_part_event_handlers, compose_part_refs, project_as_child,
};

use monoxus_dom_foundation::foundation::{
    browser::{
        document_has_text_selection, is_element_focus_visible_by_id, is_element_focused_by_id,
        remove_from_tab_order, restore_body_user_select, restore_tab_order,
        set_body_user_select_none, start_document_pointer_up_observer,
    },
    host::dom_host,
    overlay::{
        AnyPreviewCardHandle, OverlayLayerSpec, PlacementSide, PopupAutoResizeHandle,
        active_overlay_layers_snapshot, compute_dom_activation_direction,
        is_overlay_escape_consumed, is_topmost_overlay_layer, mark_outside_press_propagating,
        mark_overlay_escape_consumed, sync_overlay_layer_spec, use_popup_auto_resize,
    },
    state::ControllableSignal,
};

use super::{
    attrs::{
        PreviewCardArrowAttributes, PreviewCardBackdropAttributes, PreviewCardContentAttributes,
        PreviewCardContentStaticAttributes, PreviewCardPopupAttributes,
        PreviewCardPositionerAttributes, PreviewCardTriggerAttributes,
        PreviewCardViewportAttributes,
    },
    state::PreviewCard,
};

struct DomPreviewCardHostAdapter;

impl PreviewCardHostAdapter for DomPreviewCardHostAdapter {
    fn is_trigger_focused(
        &self,
        trigger_id: &str,
        trigger_handle: Option<PreviewCardMountedHandle>,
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
        trigger_handle: Option<PreviewCardMountedHandle>,
    ) -> Option<bool> {
        trigger_handle
            .map(oxidase::Element::from_mounted)
            .filter(|el| el.tag_name().is_some())
            .map(|el| el.matches_focus_visible())
            .or_else(|| is_element_focus_visible_by_id(trigger_id))
    }

    fn set_body_user_select_none(&self) {
        set_body_user_select_none();
    }

    fn clear_body_user_select(&self) {
        restore_body_user_select();
    }

    fn arm_pointer_up_listener(&self, on_up: Rc<dyn Fn()>) -> Option<HostGuard> {
        Some(HostGuard::new(start_document_pointer_up_observer(
            move || {
                on_up();
            },
        )))
    }

    fn remove_from_tab_order(&self, content_id: &str) {
        remove_from_tab_order(content_id);
    }

    fn restore_tab_order(&self, content_id: &str) {
        restore_tab_order(content_id);
    }

    fn has_text_selection_after_pointer_up(&self, _content_id: &str) -> bool {
        document_has_text_selection()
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

static DOM_PREVIEW_CARD_HOST_ADAPTER: DomPreviewCardHostAdapter = DomPreviewCardHostAdapter;

pub(crate) fn lookup_detached_preview_card_runtime(
    handle: &AnyPreviewCardHandle,
) -> Option<PreviewCardRuntime> {
    lookup_core_detached_preview_card_runtime(dom_host().lane_id(), handle)
        .map(PreviewCardRuntime::from_core)
}

#[derive(Clone)]
pub struct PreviewCardRuntime {
    core: monoxus_core::preview_card::PreviewCardRuntime,
    auto_resize: Option<PopupAutoResizeHandle>,
}

impl PartialEq for PreviewCardRuntime {
    fn eq(&self, other: &Self) -> bool {
        self.core == other.core
    }
}

impl Deref for PreviewCardRuntime {
    type Target = monoxus_core::preview_card::PreviewCardRuntime;

    fn deref(&self) -> &Self::Target {
        &self.core
    }
}

impl Borrow<monoxus_core::preview_card::PreviewCardRuntime> for PreviewCardRuntime {
    fn borrow(&self) -> &monoxus_core::preview_card::PreviewCardRuntime {
        &self.core
    }
}

pub fn use_preview_card_runtime<F>(
    preview_card: PreviewCard,
    on_open_change: F,
    on_open_change_complete: Option<PreviewCardOpenChangeHandler>,
) -> PreviewCardRuntime
where
    F: Fn(bool) + 'static,
{
    use_preview_card_runtime_inner(
        preview_card,
        None,
        Rc::new(on_open_change),
        on_open_change_complete,
        None,
        None,
    )
}

pub(crate) fn use_preview_card_runtime_with_ctl(
    preview_card: PreviewCard,
    open_ctl: ControllableSignal<bool>,
    on_open_change_complete: Option<PreviewCardOpenChangeHandler>,
    handle_active_trigger_id: Option<String>,
    handle_active_trigger_mounted: Option<PreviewCardMountedHandle>,
) -> PreviewCardRuntime {
    let fallback: PreviewCardOpenChangeHandler = Rc::new(move |next_open: bool| {
        open_ctl.set(next_open);
    });
    use_preview_card_runtime_inner(
        preview_card,
        Some(open_ctl),
        fallback,
        on_open_change_complete,
        handle_active_trigger_id,
        handle_active_trigger_mounted,
    )
}

fn use_preview_card_runtime_inner(
    preview_card: PreviewCard,
    open_ctl: Option<ControllableSignal<bool>>,
    synced_open_change: PreviewCardOpenChangeHandler,
    on_open_change_complete: Option<PreviewCardOpenChangeHandler>,
    handle_active_trigger_id: Option<String>,
    handle_active_trigger_mounted: Option<PreviewCardMountedHandle>,
) -> PreviewCardRuntime {
    let is_open_now = preview_card.is_open();
    let core = use_preview_card_runtime_with_host(
        preview_card.into_inner(),
        open_ctl,
        synced_open_change,
        on_open_change_complete,
        handle_active_trigger_id,
        handle_active_trigger_mounted,
        dom_host(),
        &DOM_PREVIEW_CARD_HOST_ADAPTER,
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

    PreviewCardRuntime {
        core,
        auto_resize: Some(auto_resize),
    }
}

impl PreviewCardRuntime {
    fn from_core(core: monoxus_core::preview_card::PreviewCardRuntime) -> Self {
        Self {
            core,
            auto_resize: None,
        }
    }

    pub fn trigger(
        &self,
        href: Option<String>,
        target: Option<String>,
        rel: Option<String>,
        disabled: bool,
    ) -> PreviewCardTriggerAttributes {
        self.core.trigger(href, target, rel, disabled).into()
    }

    pub fn backdrop(&self) -> PreviewCardBackdropAttributes {
        self.core.backdrop().into()
    }

    pub fn positioner(&self) -> PreviewCardPositionerAttributes {
        self.core.positioner().into()
    }

    pub fn popup(&self) -> PreviewCardPopupAttributes {
        self.core.popup().into()
    }

    pub fn viewport(&self) -> PreviewCardViewportAttributes {
        self.core.viewport().into()
    }

    pub fn content(&self) -> PreviewCardContentAttributes {
        self.core.content().into()
    }

    pub fn content_static(&self) -> PreviewCardContentStaticAttributes {
        self.core.content_static().into()
    }

    pub fn arrow(&self) -> PreviewCardArrowAttributes {
        self.core.arrow().into()
    }

    pub fn content_css_variables(&self) -> Vec<(String, String)> {
        self.placement()
            .map(|placement| PreviewCard::content_css_variables(placement.geometry()))
            .unwrap_or_default()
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
            .expect("PreviewCardRuntime::auto_resize requires a root-mounted PreviewCardRuntime")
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
    use crate::preview_card::{PREVIEW_CARD_GEOMETRY_NAMESPACE, PreviewCard};
    use monoxus_dom_foundation::foundation::overlay::{
        GeometryVars, Presence, PresenceController, PresenceState, serialize_css_custom_properties,
    };

    #[test]
    fn preview_card_presence_lane_retains_content_until_close_completion() {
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
        );
        let vars = PreviewCard::content_css_variables(&geometry);
        let serialized = serialize_css_custom_properties(&vars);

        assert!(serialized.contains("--monoxus-preview-card-floating-x: 10px;"));
        assert!(serialized.contains("--transform-origin: 15px 0px;"));
        assert!(serialized.contains("--anchor-width: 60px;"));
        assert!(serialized.contains("--available-height: 150px;"));
        assert!(!serialized.contains("--radix-"));
    }
}
