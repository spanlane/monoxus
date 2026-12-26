pub mod panel;
pub mod root;
pub mod trigger;

pub use self::{
    panel::{CollapsiblePanel, CollapsiblePanelProps},
    root::{CollapsibleRoot, CollapsibleRootProps},
    trigger::{CollapsibleTrigger, CollapsibleTriggerProps},
};

use std::cell::Cell;
use std::rc::Rc;

use dioxus::prelude::*;
use monoxus_dom_foundation::foundation::overlay::TransitionStatus;

use super::{relationships::CollapsibleRelationships, runtime::CollapsibleRuntime};

#[derive(Clone)]
pub struct CollapsibleContext {
    pub runtime: Signal<CollapsibleRuntime>,
    pub open: Signal<bool>,
    pub disabled: Signal<bool>,
    pub content_id: Signal<Option<String>>,
    pub content_mounted: Signal<bool>,
    pub transition_status: Signal<TransitionStatus>,
    pub on_open_change: Option<EventHandler<bool>>,
    pub relationships: CollapsibleRelationships,
    pub trigger_ordinal_counter: Rc<Cell<usize>>,
}

impl CollapsibleContext {
    pub fn allocate_trigger_ordinal(&self) -> usize {
        let ordinal = self.trigger_ordinal_counter.get();
        self.trigger_ordinal_counter.set(ordinal.saturating_add(1));
        ordinal
    }
}
