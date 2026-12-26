pub mod arrow;
pub mod popup;
pub mod portal;
pub mod positioner;
pub mod provider;
pub mod root;
pub mod trigger;
pub mod viewport;

pub use self::{
    arrow::{TooltipArrow, TooltipArrowProps},
    popup::{TooltipPopup, TooltipPopupProps},
    portal::{TooltipPortal, TooltipPortalContext, TooltipPortalProps},
    positioner::{TooltipPositioner, TooltipPositionerContext, TooltipPositionerProps},
    provider::{TooltipProvider, TooltipProviderProps},
    root::{TooltipRoot, TooltipRootProps},
    trigger::{TooltipTrigger, TooltipTriggerProps},
    viewport::{TooltipViewport, TooltipViewportProps},
};

use dioxus::prelude::*;
use monoxus_dom_foundation::foundation::overlay::{AnyTooltipHandle, use_overlay_handle_version};

use super::{
    relationships::TooltipRelationships,
    runtime::{TooltipProviderRuntime, TooltipRuntime},
};

#[derive(Clone, Copy)]
pub struct TooltipProviderContext {
    pub runtime: Signal<TooltipProviderRuntime>,
}

#[derive(Clone)]
pub struct TooltipRootContext {
    pub runtime: Signal<TooltipRuntime>,
    pub open: Signal<bool>,
    pub on_open_change: Option<EventHandler<bool>>,
    pub relationships: TooltipRelationships,
    pub handle: Signal<Option<AnyTooltipHandle>>,
}

/// Reads the typed payload from the enclosing [`TooltipRoot`]'s attached handle,
/// subscribing reactively to payload and handle updates.
pub fn use_tooltip_payload<P: Clone + 'static>() -> Option<P> {
    let ctx = try_consume_context::<TooltipRootContext>()?;
    let handle = ctx.handle.read().clone()?;
    let _version = use_overlay_handle_version(Some(&handle));
    handle
        .raw_payload()
        .and_then(|payload| payload.downcast_cloned::<P>())
}
