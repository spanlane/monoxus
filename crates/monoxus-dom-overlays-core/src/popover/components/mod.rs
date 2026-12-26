pub mod anchor;
pub mod arrow;
pub mod backdrop;
pub mod close;
pub mod content;
pub mod description;
pub mod popup;
pub mod portal;
pub mod positioner;
pub mod root;
pub mod title;
pub mod trigger;
pub mod viewport;

pub use self::{
    anchor::{PopoverAnchor, PopoverAnchorProps},
    arrow::{PopoverArrow, PopoverArrowProps},
    backdrop::{PopoverBackdrop, PopoverBackdropProps},
    close::{PopoverClose, PopoverCloseProps},
    description::{PopoverDescription, PopoverDescriptionProps},
    popup::{PopoverPopup, PopoverPopupProps},
    portal::{PopoverPortal, PopoverPortalContext, PopoverPortalProps},
    positioner::{PopoverPositioner, PopoverPositionerContext, PopoverPositionerProps},
    root::{PopoverRoot, PopoverRootProps},
    title::{PopoverTitle, PopoverTitleProps},
    trigger::{PopoverTrigger, PopoverTriggerProps},
    viewport::{PopoverViewport, PopoverViewportProps},
};

use dioxus::prelude::*;

use monoxus_dom_foundation::foundation::{
    overlay::{AnyPopoverHandle, use_overlay_handle_version},
    state::ControllableSignal,
};

use super::{relationships::PopoverRelationships, runtime::PopoverRuntime};

#[derive(Clone)]
pub struct PopoverContext {
    pub runtime: Signal<PopoverRuntime>,
    pub open: Signal<bool>,
    pub open_ctl: ControllableSignal<bool>,
    pub on_open_change: Option<EventHandler<bool>>,
    pub relationships: PopoverRelationships,
    pub title_id: Signal<Option<String>>,
    pub description_id: Signal<Option<String>>,
    pub content_id: Signal<Option<String>>,
    pub handle: Signal<Option<AnyPopoverHandle>>,
}

/// Reads the typed payload from the enclosing [`PopoverRoot`]'s attached handle,
/// subscribing reactively to payload and handle updates.
pub fn use_popover_payload<P: Clone + 'static>() -> Option<P> {
    let ctx = try_consume_context::<PopoverContext>()?;
    let handle = ctx.handle.read().clone()?;
    let _version = use_overlay_handle_version(Some(&handle));
    handle
        .raw_payload()
        .and_then(|payload| payload.downcast_cloned::<P>())
}
