use dioxus::prelude::*;
use ui_sdk::kernel::ChangeEvent;

use monoxus_dom_foundation::foundation::{browser::get_element_client_rect, host::dom_host};

use super::{
    relationships::RatingGroupRelationships, state::RatingGroupDefinition,
    types::RatingGroupAriaValuetext,
};

pub use monoxus_core::rating_group::{
    RatingGroupContext, RatingGroupItemContext, RatingGroupRectMeasurer, RatingGroupRuntime,
    f64_bits_eq, translate_keyboard_key, try_use_rating_group_context,
    try_use_rating_group_item_context, use_rating_group_context, use_rating_group_item_context,
    use_rating_group_runtime_with_host,
};

fn dom_measure_item_rect(id: &str) -> Option<(f64, f64, f64, f64)> {
    get_element_client_rect(id).map(|r| (r.left(), r.top(), r.width, r.height))
}

#[allow(clippy::too_many_arguments)]
pub fn use_rating_group_runtime(
    def: RatingGroupDefinition,
    rels: RatingGroupRelationships,
    root_dom_id: String,
    value: Option<f64>,
    default_value: f64,
    on_value_change: Option<EventHandler<f64>>,
    aria_label: Option<String>,
    aria_labelledby: Option<String>,
    aria_valuetext: Option<RatingGroupAriaValuetext>,
) -> RatingGroupRuntime {
    let default_opt = if default_value.to_bits() == 0.0_f64.to_bits() {
        None
    } else {
        Some(default_value)
    };
    use_rating_group_runtime_with_host(
        def,
        rels,
        root_dom_id,
        value,
        default_opt,
        on_value_change,
        None,
        aria_label,
        aria_labelledby,
        aria_valuetext,
        dom_host(),
        dom_measure_item_rect,
    )
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn use_rating_group_runtime_with_details(
    def: RatingGroupDefinition,
    rels: RatingGroupRelationships,
    root_dom_id: String,
    value: Option<f64>,
    default_value: Option<f64>,
    on_value_change: Option<EventHandler<f64>>,
    on_value_change_details: Option<EventHandler<ChangeEvent<f64>>>,
    aria_label: Option<String>,
    aria_labelledby: Option<String>,
    aria_valuetext: Option<RatingGroupAriaValuetext>,
) -> RatingGroupRuntime {
    use_rating_group_runtime_with_host(
        def,
        rels,
        root_dom_id,
        value,
        default_value,
        on_value_change,
        on_value_change_details,
        aria_label,
        aria_labelledby,
        aria_valuetext,
        dom_host(),
        dom_measure_item_rect,
    )
}
