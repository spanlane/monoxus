use dioxus::prelude::*;

use monoxus_dom_foundation::foundation::{host::dom_host, shared::Direction, state::ControllableSignal};

use super::types::RadioGroupOrientation;

pub use monoxus_core::radio_group::{RadioGroupRuntime, use_radio_group_runtime_with_host};

#[allow(clippy::too_many_arguments)]
pub fn use_radio_group_runtime(
    value_ctl: ControllableSignal<Option<String>>,
    initial_value: Option<String>,
    orientation: Option<RadioGroupOrientation>,
    dir: Direction,
    loop_focus: bool,
    disabled: bool,
    required: bool,
    read_only: bool,
    name: Option<String>,
    form: Option<String>,
    autocomplete: Option<String>,
    root_id: String,
    root_dom_id: String,
    should_render_hidden_inputs: bool,
    on_value_change: Option<EventHandler<String>>,
) -> RadioGroupRuntime {
    use_radio_group_runtime_with_host(
        value_ctl,
        initial_value,
        orientation,
        dir,
        loop_focus,
        disabled,
        required,
        read_only,
        name,
        form,
        autocomplete,
        root_id,
        root_dom_id,
        should_render_hidden_inputs,
        on_value_change,
        dom_host(),
    )
}
