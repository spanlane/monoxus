use std::{borrow::Borrow, ops::Deref};

use dioxus::prelude::*;
use monoxus_core::{
    combobox::{
        ComboboxHostAdapter, ComboboxRuntime as CoreComboboxRuntime, ComboboxRuntimeInit,
        use_combobox_runtime_with_host,
    },
    host::HostHandle,
};

pub use monoxus_core::combobox::{
    ComboboxDismissHandle, ComboboxInputValueChangeHandler, ComboboxOpenChangeHandler,
    ComboboxPendingHighlight, ComboboxRuntimeState, ComboboxScrollMetrics,
    ComboboxValueChangeHandler, ComboboxValuesChangeHandler, combobox_content_css_variables,
    serialize_combobox_css_custom_properties, translate_combobox_key,
};

use monoxus_dom_foundation::foundation::{
    browser::{
        FocusOptions, focus_element_sync_or_defer, get_element_scroll_metrics,
        query_descendant_order, set_element_scroll_position, set_input_selection_range,
        set_input_value_by_id,
    },
    host::dom_host,
    overlay::{
        DismissBehavior, FloatingPositionMethod, OverlayLayerSpec, ensure_active_overlay_layer,
        is_overlay_escape_consumed, mark_overlay_escape_consumed,
        resolve_effective_position_method, sync_overlay_layer_spec,
        unregister_active_overlay_layer,
    },
};

use super::types::{ComboboxContext, ComboboxFilter, ComboboxItemData, ComboboxScrollAlignment};

struct DomComboboxHostAdapter;

impl ComboboxHostAdapter for DomComboboxHostAdapter {
    fn resolve_effective_position_method(
        &self,
        requested: Option<FloatingPositionMethod>,
    ) -> FloatingPositionMethod {
        resolve_effective_position_method(requested)
    }

    fn is_overlay_escape_consumed(&self) -> bool {
        is_overlay_escape_consumed()
    }

    fn mark_overlay_escape_consumed(&self) {
        mark_overlay_escape_consumed();
    }

    fn sync_active_overlay_layer(&self, id: &str, active: bool) {
        if active {
            ensure_active_overlay_layer(id);
        } else {
            unregister_active_overlay_layer(id);
        }
    }

    fn get_scroll_metrics(&self, id: &str) -> Option<ComboboxScrollMetrics> {
        get_element_scroll_metrics(id).map(|m| ComboboxScrollMetrics {
            scroll_top: m.scroll_top,
            scroll_left: m.scroll_left,
            client_height: m.client_height,
            scroll_height: m.scroll_height,
            can_scroll_up: m.scroll_top > 0.5,
            can_scroll_down: m.scroll_top + m.client_height < m.scroll_height - 0.5,
        })
    }

    fn scroll_by(&self, id: &str, dx: f64, dy: f64) -> bool {
        let Some(m) = get_element_scroll_metrics(id) else {
            return false;
        };
        let max_y = (m.scroll_height - m.client_height).max(0.0);
        let next_y = (m.scroll_top + dy).clamp(0.0, max_y);
        let next_x = (m.scroll_left + dx).max(0.0);
        set_element_scroll_position(id, next_x, next_y);
        true
    }

    fn scroll_to(&self, id: &str, x: f64, y: f64) -> bool {
        if id.is_empty() {
            return false;
        }
        set_element_scroll_position(id, x.max(0.0), y.max(0.0));
        true
    }

    fn set_input_value(&self, id: &str, value: &str) {
        set_input_value_by_id(id, value);
    }

    fn set_input_selection_range(&self, id: &str, start: usize, end: usize) {
        set_input_selection_range(id, start, end);
    }

    fn scroll_item_in_viewport(
        &self,
        list_id: Option<&str>,
        viewport_id: &str,
        fallback_content_id: &str,
        item_id: &str,
        alignment: ComboboxScrollAlignment,
    ) {
        super::monitors::scroll_item_in_viewport(
            list_id,
            viewport_id,
            fallback_content_id,
            item_id,
            alignment,
        );
    }

    fn try_scroll_item_in_viewport(
        &self,
        list_id: Option<&str>,
        viewport_id: &str,
        fallback_content_id: &str,
        item_id: &str,
        alignment: ComboboxScrollAlignment,
    ) -> bool {
        super::monitors::try_scroll_item_in_viewport(
            list_id,
            viewport_id,
            fallback_content_id,
            item_id,
            alignment,
        )
    }

    fn focus_input_element(&self, _host: HostHandle, input_id: &str) {
        focus_element_sync_or_defer(input_id, FocusOptions::new(true));
    }

    fn focus_chip_element(&self, _host: HostHandle, chip_id: &str) {
        focus_element_sync_or_defer(chip_id, FocusOptions::new(true));
    }

    fn query_descendant_order(
        &self,
        _host: HostHandle,
        content_id: &str,
        ids: &[&str],
    ) -> Option<Vec<String>> {
        query_descendant_order(content_id, ids).ok()
    }

    fn sync_open_overlay_spec(
        &self,
        content_id: &str,
        modal: bool,
        escape_behavior: DismissBehavior,
        outside_behavior: DismissBehavior,
    ) {
        sync_overlay_layer_spec(
            OverlayLayerSpec::new(content_id.to_owned())
                .with_modal(modal)
                .with_escape_behavior(escape_behavior)
                .with_outside_press_behavior(outside_behavior),
        );
    }
}

static DOM_COMBOBOX_HOST_ADAPTER: DomComboboxHostAdapter = DomComboboxHostAdapter;

/// Thin DOM wrapper over [`monoxus_core::combobox::ComboboxRuntime`].
#[derive(Clone)]
pub struct ComboboxRuntime {
    core: CoreComboboxRuntime,
    pub state: ComboboxRuntimeState,
}

impl PartialEq for ComboboxRuntime {
    fn eq(&self, other: &Self) -> bool {
        self.core == other.core
    }
}

impl Deref for ComboboxRuntime {
    type Target = CoreComboboxRuntime;

    fn deref(&self) -> &Self::Target {
        &self.core
    }
}

impl Borrow<CoreComboboxRuntime> for ComboboxRuntime {
    fn borrow(&self) -> &CoreComboboxRuntime {
        &self.core
    }
}

pub(crate) fn use_combobox_runtime(init: ComboboxRuntimeInit) -> ComboboxRuntime {
    let core = use_combobox_runtime_with_host(init, dom_host(), &DOM_COMBOBOX_HOST_ADAPTER);
    let state = core.state;
    ComboboxRuntime { core, state }
}

pub fn use_combobox_context() -> ComboboxContext {
    use_context::<ComboboxContext>()
}

/// Returns the currently filtered items for the enclosing `Combobox`, respecting `should_filter`,
/// `filter_mode`, `effective_filter_query`, and `limit`.
pub fn use_filtered_items() -> Vec<ComboboxItemData> {
    let ctx = use_combobox_context();
    ctx.runtime.filtered_items()
}

/// Returns a shared `Rc` to the memoized filtered items for the enclosing `Combobox`,
/// avoiding cloning the full `Vec` on every render.
pub fn use_filtered_items_rc() -> std::rc::Rc<Vec<ComboboxItemData>> {
    let ctx = use_combobox_context();
    ctx.runtime.filtered_items_rc()
}

/// Returns the case-insensitive string filter helper (`contains`, `starts_with`, `ends_with`).
pub fn use_filter() -> ComboboxFilter {
    monoxus_core::combobox::use_filter()
}
