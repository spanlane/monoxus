use std::{cell::RefCell, rc::Rc};

use dioxus::prelude::*;
use monoxus_dom_forms::toggle_group::ToggleGroupContext;
use monoxus_dom_navigation::{
    accordion::AccordionContext,
    collapsible::CollapsibleContext,
    scroll_area::ScrollAreaContext,
    tabs::TabsContext,
};
use monoxus_dom_overlays::tooltip::{TooltipProviderContext, TooltipRootContext};
use monoxus_dom_overlays_core::dialog::DialogContext;
use monoxus_dom_select::select::SelectContext;

#[derive(Clone, Default, PartialEq)]
pub(super) struct CollectedIds {
    ids: Rc<RefCell<Vec<(String, String)>>>,
}

impl CollectedIds {
    pub(super) fn record(&self, label: &str, id: impl Into<String>) {
        self.ids.borrow_mut().push((label.to_string(), id.into()));
    }

    pub(super) fn entries(&self) -> Vec<(String, String)> {
        self.ids.borrow().clone()
    }
}

#[component]
pub(super) fn AccordionIdProbe(label: String, sink: CollectedIds) -> Element {
    let ctx = use_context::<AccordionContext>();
    sink.record(&label, ctx.runtime.root().id().to_string());
    rsx! {}
}

#[component]
pub(super) fn DialogIdProbe(label: String, sink: CollectedIds) -> Element {
    let ctx = use_context::<DialogContext>();
    sink.record(&label, ctx.runtime.read().root().id().to_string());
    rsx! {}
}

#[component]
pub(super) fn CollapsibleIdProbe(label: String, sink: CollectedIds) -> Element {
    let ctx = use_context::<CollapsibleContext>();
    sink.record(&label, ctx.runtime.read().root().id().to_string());
    rsx! {}
}

#[component]
pub(super) fn ScrollAreaIdProbe(label: String, sink: CollectedIds) -> Element {
    let ctx = use_context::<ScrollAreaContext>();
    sink.record(&label, ctx.relationships.read().root_id().to_string());
    rsx! {}
}

#[component]
pub(super) fn SelectIdProbe(label: String, sink: CollectedIds) -> Element {
    let ctx = use_context::<SelectContext>();
    sink.record(&label, ctx.runtime.root_attributes().id().to_string());
    rsx! {}
}

#[component]
pub(super) fn TabsIdProbe(label: String, sink: CollectedIds) -> Element {
    let ctx = use_context::<TabsContext>();
    sink.record(&label, ctx.runtime.root().id().to_string());
    rsx! {}
}

#[component]
pub(super) fn ToggleGroupIdProbe(label: String, sink: CollectedIds) -> Element {
    let ctx = use_context::<ToggleGroupContext>();
    sink.record(&label, ctx.runtime.root_attributes(None).id().to_string());
    rsx! {}
}

#[component]
pub(super) fn TooltipRootIdProbe(label: String, sink: CollectedIds) -> Element {
    let ctx = use_context::<TooltipRootContext>();
    sink.record(&label, ctx.runtime.read().root().id().to_string());
    rsx! {}
}

#[component]
pub(super) fn TooltipProviderIdProbe(label: String, sink: CollectedIds) -> Element {
    let ctx = use_context::<TooltipProviderContext>();
    sink.record(&label, ctx.runtime.read().provider().id().to_string());
    rsx! {}
}
