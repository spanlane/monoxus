pub mod indicator;
pub mod list;
pub mod panel;
pub mod root;
pub mod tab;

use dioxus::prelude::*;
use monoxus_dom_foundation::foundation::browser::get_element_client_rect;
use monoxus_dom_foundation::foundation::state::ChangeOutcome;
use ui_sdk::kernel::ChangeContext;

use super::{runtime::TabsRuntime, types::TabsOrientation};

pub use self::{
    indicator::{TabsIndicator, TabsIndicatorProps},
    list::{TabsList, TabsListProps},
    panel::{TabsPanel, TabsPanelProps},
    root::{TabsRoot, TabsRootProps},
    tab::{TabsTab, TabsTabProps},
};

#[derive(Clone)]
pub struct TabsContext {
    pub runtime: TabsRuntime,
    pub value: Signal<String>,
    pub on_value_change: Option<EventHandler<String>>,
}

pub(crate) fn select_tab_with_dom_edges(
    runtime: &TabsRuntime,
    next_val: &str,
    ctx: ChangeContext,
) -> ChangeOutcome {
    let prev_val = runtime.active_value_peek();
    let (prev_edge, next_edge) = if !prev_val.is_empty() && !next_val.is_empty() && prev_val != next_val
    {
        let orientation = runtime.tabs().orientation();
        let prev_id = runtime.trigger_element_id(&prev_val);
        let next_id = runtime.trigger_element_id(next_val);
        let prev_rect = get_element_client_rect(&prev_id);
        let next_rect = get_element_client_rect(&next_id);
        match orientation {
            TabsOrientation::Horizontal => (prev_rect.map(|r| r.x), next_rect.map(|r| r.x)),
            TabsOrientation::Vertical => (prev_rect.map(|r| r.y), next_rect.map(|r| r.y)),
        }
    } else {
        (None, None)
    };
    runtime.select_tab_with_context_and_edges(next_val, ctx, prev_edge, next_edge)
}
