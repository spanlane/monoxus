use monoxus_dom_foundation::foundation::{host::dom_host, state::ControllableSignal};

pub use monoxus_dom_foundation::foundation::compose::{
    compose_part_event_handlers, compose_part_refs, project_as_child,
};
pub use monoxus_dom_foundation::foundation::state::{ControllableStateProps, use_controllable_state};

use super::state::Tabs;

pub use monoxus_core::tabs::{
    TabsRuntime, TabsRuntimeState, use_tabs_runtime_controllable_with_host,
    use_tabs_runtime_with_host,
};

pub fn use_tabs_runtime<F>(tabs: Tabs, on_value_change: Option<F>) -> TabsRuntime
where
    F: Fn(String) + 'static,
{
    use_tabs_runtime_with_host(tabs, on_value_change, dom_host())
}

pub(crate) fn use_tabs_runtime_controllable(
    tabs: Tabs,
    value_ctl: ControllableSignal<String>,
) -> TabsRuntime {
    let root_dom_id = tabs.relationships().root_id().to_owned();
    use_tabs_runtime_controllable_with_host(tabs, root_dom_id, value_ctl, dom_host())
}
