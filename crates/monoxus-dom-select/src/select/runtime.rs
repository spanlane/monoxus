use std::{borrow::Borrow, ops::Deref};

use dioxus::prelude::*;
use monoxus_core::{
    host::HostHandle,
    select::{
        SelectHostAdapter, SelectRuntime as CoreSelectRuntime, SelectScrollMetrics,
        use_select_runtime_controllable_with_host, use_select_runtime_full_with_host,
    },
};

pub use monoxus_core::select::{
    SELECT_RADIX_ANCHOR_LABEL, SELECT_RADIX_COMPATIBILITY_PREFIX,
    SELECT_SCROLL_EDGE_TOLERANCE_PX, SelectDismissHandle, SelectOpenChangeCompleteHandler,
    SelectOpenChangeHandler, SelectRuntimeState, SelectValueChangeHandler,
    SelectValuesChangeHandler, select_content_css_variables,
};
pub use monoxus_dom_foundation::foundation::overlay::serialize_css_custom_properties;
pub use monoxus_dom_foundation::foundation::shared::{
    CloseAutoFocusEvent, EscapeKeyDownEvent, FocusOutsideEvent, InteractOutsideEvent,
    OpenAutoFocusEvent, PointerDownOutsideEvent,
};

use monoxus_dom_foundation::foundation::{
    browser::{
        FocusOptions, get_element_scroll_metrics, restore_focus_element_by_id,
        restore_focus_element_by_id_with_options, set_element_scroll_position,
    },
    form::use_form_control_sync_with_epoch,
    host::dom_host,
    overlay::{
        FloatingMonitorSpec, FloatingPlacement, FloatingPositionMethod, ModalLayerConfig,
        ModalLayerHandle, ModalShieldPolicy, OverlayPositionConfig, compute_overlay_position,
        ensure_active_overlay_layer, is_overlay_escape_consumed, mark_overlay_escape_consumed,
        resolve_effective_position_method, unregister_active_overlay_layer, use_modal_layer,
    },
    shared::{Direction, use_direction_context},
    state::ControllableSignal,
};

use super::state::Select;

struct DomSelectHostAdapter;

impl SelectHostAdapter for DomSelectHostAdapter {
    fn resolve_effective_position_method(
        &self,
        requested: Option<FloatingPositionMethod>,
    ) -> FloatingPositionMethod {
        resolve_effective_position_method(requested)
    }

    fn ensure_active_overlay_layer(&self, content_id: &str) {
        ensure_active_overlay_layer(content_id);
    }

    fn unregister_active_overlay_layer(&self, content_id: &str) {
        unregister_active_overlay_layer(content_id);
    }

    fn is_overlay_escape_consumed(&self) -> bool {
        is_overlay_escape_consumed()
    }

    fn mark_overlay_escape_consumed(&self) {
        mark_overlay_escape_consumed();
    }

    fn get_scroll_metrics(&self, viewport_id: &str) -> Option<SelectScrollMetrics> {
        get_element_scroll_metrics(viewport_id).map(|m| SelectScrollMetrics {
            scroll_top: m.scroll_top,
            scroll_left: m.scroll_left,
            client_height: m.client_height,
            scroll_height: m.scroll_height,
            can_scroll_up: m.scroll_top > SELECT_SCROLL_EDGE_TOLERANCE_PX,
            can_scroll_down: m.scroll_top + m.client_height
                < m.scroll_height - SELECT_SCROLL_EDGE_TOLERANCE_PX,
        })
    }

    fn set_scroll_position(&self, viewport_id: &str, left: f64, top: f64) {
        set_element_scroll_position(viewport_id, left, top);
    }

    fn scroll_item_into_view(&self, viewport_id: &str, content_id: &str, item_id: &str) {
        super::viewport::scroll_item_within_container(viewport_id, content_id, item_id);
    }

    fn viewport_window_size(&self) -> Option<(f64, f64)> {
        Some(oxidase::dom::document().inner_size())
    }

    fn query_first_enabled_option_id(&self, content_id: &str) -> Option<String> {
        oxidase::dom::document()
            .element_by_id(content_id)
            .and_then(|content| {
                content
                    .query_selector("[role='option']:not([aria-disabled='true'])")
                    .or_else(|| content.query_selector("[role='option']"))
            })
            .and_then(|el| el.get_attribute("id"))
    }

    fn is_option_enabled_in_host(&self, item_id: &str) -> bool {
        oxidase::dom::document()
            .element_by_id(item_id)
            .and_then(|element| element.get_attribute("aria-disabled"))
            .as_deref()
            != Some("true")
    }

    fn query_option_value_in_host(&self, content_id: &str, last: bool) -> Option<String> {
        oxidase::dom::document()
            .element_by_id(content_id)
            .and_then(|content| {
                if last {
                    content
                        .query_selector_all("[role='option']:not([aria-disabled='true'])")
                        .into_iter()
                        .last()
                } else {
                    content.query_selector("[role='option']:not([aria-disabled='true'])")
                }
            })
            .and_then(|item| item.get_attribute("data-value"))
    }

    fn compute_fallback_position(&self, spec: &FloatingMonitorSpec) -> Option<FloatingPlacement> {
        let config = OverlayPositionConfig {
            anchor_id: &spec.anchor_id,
            content_id: &spec.content_id,
            wrapper_id: spec.wrapper_id.as_deref(),
            arrow_id: spec.arrow_id.as_deref(),
            boundary_id: spec.boundary_id.as_deref(),
            side: spec.side,
            align: spec.align,
            side_offset: spec.side_offset,
            align_offset: spec.align_offset,
            avoid_collisions: spec.avoid_collisions,
            collision_padding: spec.collision_padding,
            arrow_padding: spec.arrow_padding,
            hide_when_detached: spec.hide_when_detached,
            sticky: spec.sticky,
            namespace: spec.namespace.as_deref(),
            position_method: spec.position_method,
            collision_avoidance: spec.collision_avoidance,
            emit_unprefixed_vars: spec.emit_unprefixed_vars,
            ..OverlayPositionConfig::new(&spec.anchor_id, &spec.content_id)
        };
        compute_overlay_position(&config)
    }

    fn restore_focus_fallback(&self, _host: HostHandle, target_id: &str, was_pointer: bool) {
        if was_pointer {
            restore_focus_element_by_id_with_options(
                target_id,
                FocusOptions::with_focus_visible(false, Some(false)),
            );
        } else {
            restore_focus_element_by_id(target_id);
        }
    }
}

static DOM_SELECT_HOST_ADAPTER: DomSelectHostAdapter = DomSelectHostAdapter;

/// Thin DOM wrapper over [`monoxus_core::select::SelectRuntime`].
#[derive(Clone)]
pub struct SelectRuntime {
    core: CoreSelectRuntime,
    pub state: SelectRuntimeState,
    #[allow(dead_code)]
    modal_layer: Option<ModalLayerHandle>,
}

impl PartialEq for SelectRuntime {
    fn eq(&self, other: &Self) -> bool {
        self.core == other.core
    }
}

impl Deref for SelectRuntime {
    type Target = CoreSelectRuntime;

    fn deref(&self) -> &Self::Target {
        &self.core
    }
}

impl Borrow<CoreSelectRuntime> for SelectRuntime {
    fn borrow(&self) -> &CoreSelectRuntime {
        &self.core
    }
}

fn attach_dom_select_layers(core: CoreSelectRuntime, select: &Select) -> SelectRuntime {
    let content_id = core.current_content_id();
    let default_content_id = select.relationships().content_id().to_owned();
    let trigger_id = core.current_trigger_id();
    let uses_positioner = core.uses_positioner();
    let positioner_id = core
        .positioner_id()
        .unwrap_or_else(|| select.relationships().positioner_id());
    let backdrop_id = core
        .backdrop_id()
        .unwrap_or_else(|| select.relationships().backdrop_id());
    let wrapper_id = if uses_positioner {
        positioner_id.clone()
    } else {
        format!("{content_id}-wrapper")
    };
    let portal_id = format!("{default_content_id}-portal-root");
    let is_open = core.is_open();

    // Gate on `uses_positioner && (modal || item_aligned_active)` or legacy `prevent_scroll`
    // so legacy `SelectContent` (`uses_positioner == false`, `prevent_scroll == false`) preserves
    // `native_select_test.rs:471-563`.
    let effective_modal_lock = core.effective_modal_layer();
    let mut modal_keep_ids = if uses_positioner {
        vec![positioner_id, backdrop_id, content_id.clone(), portal_id]
    } else {
        vec![content_id.clone(), wrapper_id, portal_id]
    };
    if !trigger_id.is_empty() && !modal_keep_ids.contains(&trigger_id) {
        modal_keep_ids.push(trigger_id.clone());
    }
    let modal_cfg = ModalLayerConfig {
        lock_id: format!("select-scroll-lock-{content_id}"),
        keep_ids: modal_keep_ids,
        shield_policy: ModalShieldPolicy::None,
        prevent_scroll: effective_modal_lock,
        prevent_body_pointer_events: effective_modal_lock,
        restore_delay: None,
    };
    let modal_layer = use_modal_layer(is_open && effective_modal_lock, modal_cfg);

    let reset_core = core.clone();
    let (_has_form, reset_epoch) =
        use_form_control_sync_with_epoch(&trigger_id, select.name(), select.form(), move || {
            reset_core.handle_form_reset();
        });
    core.set_reset_epoch(reset_epoch);

    let state = core.state;
    SelectRuntime {
        core,
        state,
        modal_layer: Some(modal_layer),
    }
}

pub fn use_select_runtime<F1, F2>(
    select: Select,
    on_value_change: Option<F1>,
    on_open_change: Option<F2>,
) -> SelectRuntime
where
    F1: Fn(Option<String>) + 'static,
    F2: Fn(bool) + 'static,
{
    use_select_runtime_full(
        select,
        on_value_change,
        None::<fn(Vec<String>)>,
        on_open_change,
        None::<fn(bool)>,
    )
}

pub(crate) fn use_select_runtime_controllable(
    select: Select,
    value_ctl: ControllableSignal<Option<String>>,
    values_ctl: ControllableSignal<Vec<String>>,
    open_ctl: ControllableSignal<bool>,
    on_open_change_complete: Option<EventHandler<bool>>,
    dir: Direction,
) -> SelectRuntime {
    let core = use_select_runtime_controllable_with_host(
        select.clone(),
        value_ctl,
        values_ctl,
        open_ctl,
        None,
        true,
        on_open_change_complete,
        dir,
        dom_host(),
        &DOM_SELECT_HOST_ADAPTER,
    );
    attach_dom_select_layers(core, &select)
}

pub fn use_select_runtime_full<F1, F2, F3, F4>(
    select: Select,
    on_value_change: Option<F1>,
    on_values_change: Option<F2>,
    on_open_change: Option<F3>,
    on_open_change_complete: Option<F4>,
) -> SelectRuntime
where
    F1: Fn(Option<String>) + 'static,
    F2: Fn(Vec<String>) + 'static,
    F3: Fn(bool) + 'static,
    F4: Fn(bool) + 'static,
{
    let resolved_dir = use_direction_context(None);
    let core = use_select_runtime_full_with_host(
        select.clone(),
        on_value_change,
        on_values_change,
        on_open_change,
        on_open_change_complete,
        true,
        resolved_dir,
        true,
        dom_host(),
        &DOM_SELECT_HOST_ADAPTER,
    );
    attach_dom_select_layers(core, &select)
}

impl SelectRuntime {
    pub fn new(select: Select) -> Self {
        let core = CoreSelectRuntime::new_with_host(select, true, dom_host(), &DOM_SELECT_HOST_ADAPTER);
        let state = core.state;
        Self {
            core,
            state,
            modal_layer: None,
        }
    }

    pub fn should_render_portal(&self) -> bool {
        self.core.should_render_portal()
    }

    pub fn should_render_content(&self) -> bool {
        self.core.should_render_content()
    }
}
