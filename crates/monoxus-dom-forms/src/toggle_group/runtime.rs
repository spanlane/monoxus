use dioxus::prelude::*;
use ui_sdk::kernel::ChangeEvent;

use monoxus_dom_foundation::foundation::{host::dom_host, shared::Direction};

use super::types::{ToggleGroupMode, ToggleGroupOrientation};

pub use monoxus_core::toggle_group::{
    ToggleGroupContext, ToggleGroupRuntime, provide_toggle_group_context,
    try_use_toggle_group_context, use_toggle_group_runtime_with_host,
};

#[allow(clippy::too_many_arguments)]
pub fn use_toggle_group_runtime(
    mode: ToggleGroupMode,
    value: Option<String>,
    default_value: Option<String>,
    on_value_change: Option<EventHandler<String>>,
    values: Option<Vec<String>>,
    default_values: Option<Vec<String>>,
    on_values_change: Option<EventHandler<Vec<String>>>,
    orientation: ToggleGroupOrientation,
    dir: Direction,
    roving_focus: bool,
    loop_focus: bool,
    disabled: bool,
    root_id: String,
    root_dom_id: String,
) -> ToggleGroupRuntime {
    use_toggle_group_runtime_with_host(
        mode,
        value,
        default_value,
        on_value_change,
        None,
        values,
        default_values,
        on_values_change,
        None,
        orientation,
        dir,
        roving_focus,
        loop_focus,
        disabled,
        root_id,
        root_dom_id,
        dom_host(),
    )
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn use_toggle_group_runtime_with_details(
    mode: ToggleGroupMode,
    value: Option<String>,
    default_value: Option<String>,
    on_value_change: Option<EventHandler<String>>,
    on_value_change_details: Option<EventHandler<ChangeEvent<String>>>,
    values: Option<Vec<String>>,
    default_values: Option<Vec<String>>,
    on_values_change: Option<EventHandler<Vec<String>>>,
    on_values_change_details: Option<EventHandler<ChangeEvent<Vec<String>>>>,
    orientation: ToggleGroupOrientation,
    dir: Direction,
    roving_focus: bool,
    loop_focus: bool,
    disabled: bool,
    root_id: String,
    root_dom_id: String,
) -> ToggleGroupRuntime {
    use_toggle_group_runtime_with_host(
        mode,
        value,
        default_value,
        on_value_change,
        on_value_change_details,
        values,
        default_values,
        on_values_change,
        on_values_change_details,
        orientation,
        dir,
        roving_focus,
        loop_focus,
        disabled,
        root_id,
        root_dom_id,
        dom_host(),
    )
}
