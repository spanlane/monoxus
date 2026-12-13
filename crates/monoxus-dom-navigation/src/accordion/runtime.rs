use dioxus::prelude::*;

use monoxus_dom_foundation::foundation::{host::dom_host, state::ControllableSignal};

use super::state::Accordion;

pub use monoxus_core::accordion::{
    AccordionRuntime, AccordionRuntimeState, use_accordion_runtime_controllable_with_host,
    use_accordion_runtime_with_control_and_host,
};

pub fn use_accordion_runtime<F>(
    accordion: Accordion,
    on_value_change: Option<F>,
) -> AccordionRuntime
where
    F: Fn(Vec<String>) + 'static,
{
    use_accordion_runtime_with_control_and_host(accordion, true, on_value_change, dom_host())
}

#[allow(dead_code)]
pub(crate) fn use_accordion_runtime_with_control<F>(
    accordion: Accordion,
    controlled: bool,
    on_value_change: Option<F>,
) -> AccordionRuntime
where
    F: Fn(Vec<String>) + 'static,
{
    use_accordion_runtime_with_control_and_host(accordion, controlled, on_value_change, dom_host())
}

pub(crate) fn use_accordion_runtime_controllable(
    accordion: Accordion,
    active_ctl: ControllableSignal<Vec<String>>,
    on_value_change: Option<EventHandler<String>>,
    on_values_change: Option<EventHandler<Vec<String>>>,
) -> AccordionRuntime {
    let root_dom_id = accordion.relationships().root_id().to_owned();
    use_accordion_runtime_controllable_with_host(
        accordion,
        root_dom_id,
        active_ctl,
        on_value_change,
        on_values_change,
        dom_host(),
    )
}
