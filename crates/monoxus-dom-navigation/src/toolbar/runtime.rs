use dioxus::prelude::*;
use ui_sdk::kernel::ChangeEvent;
use ui_sdk::toggle_group::{ToggleGroupMode, ToggleGroupOrientation};

use monoxus_dom_foundation::foundation::{host::dom_host, shared::Direction};

use super::state::Toolbar;

pub use monoxus_core::toolbar::{
    ToolbarRuntime, ToolbarToggleGroupRuntime, use_toolbar_runtime_with_host,
    use_toolbar_toggle_group_runtime_with_host,
};

pub fn use_toolbar_runtime(toolbar: Toolbar, root_dom_id: String) -> ToolbarRuntime {
    use_toolbar_runtime_with_host(toolbar, root_dom_id, dom_host())
}

#[allow(clippy::too_many_arguments)]
pub fn use_toolbar_toggle_group_runtime(
    mode: ToggleGroupMode,
    value: Option<String>,
    default_value: Option<String>,
    on_value_change: Option<EventHandler<String>>,
    values: Option<Vec<String>>,
    default_values: Option<Vec<String>>,
    on_values_change: Option<EventHandler<Vec<String>>>,
    orientation: ToggleGroupOrientation,
    dir: Direction,
    disabled: bool,
    group_id: String,
    group_dom_id: String,
) -> ToolbarToggleGroupRuntime {
    use_toolbar_toggle_group_runtime_with_host(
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
        disabled,
        group_id,
        group_dom_id,
        dom_host(),
    )
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn use_toolbar_toggle_group_runtime_with_details(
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
    disabled: bool,
    group_id: String,
    group_dom_id: String,
) -> ToolbarToggleGroupRuntime {
    use_toolbar_toggle_group_runtime_with_host(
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
        disabled,
        group_id,
        group_dom_id,
        dom_host(),
    )
}
