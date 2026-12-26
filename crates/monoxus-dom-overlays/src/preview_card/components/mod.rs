pub mod arrow;
pub mod backdrop;
pub mod popup;
pub mod portal;
pub mod positioner;
pub mod root;
pub mod trigger;
pub mod viewport;

pub use self::{
    arrow::{PreviewCardArrow, PreviewCardArrowProps},
    backdrop::{PreviewCardBackdrop, PreviewCardBackdropProps},
    popup::{PreviewCardPopup, PreviewCardPopupProps},
    portal::{PreviewCardPortal, PreviewCardPortalContext, PreviewCardPortalProps},
    positioner::{PreviewCardPositioner, PreviewCardPositionerContext, PreviewCardPositionerProps},
    root::{PreviewCard, PreviewCardRoot, PreviewCardRootProps},
    trigger::{PreviewCardTrigger, PreviewCardTriggerProps},
    viewport::{PreviewCardViewport, PreviewCardViewportProps},
};

use dioxus::prelude::*;
use monoxus_dom_foundation::foundation::overlay::{
    AnyPreviewCardHandle, use_overlay_handle_version,
};

use super::{relationships::PreviewCardRelationships, runtime::PreviewCardRuntime};

#[derive(Clone)]
pub struct PreviewCardRootContext {
    pub runtime: Signal<PreviewCardRuntime>,
    pub open: Signal<bool>,
    pub on_open_change: Option<EventHandler<bool>>,
    pub relationships: PreviewCardRelationships,
    pub handle: Signal<Option<AnyPreviewCardHandle>>,
}

/// Reads the typed payload from the enclosing [`PreviewCardRoot`]'s attached handle,
/// subscribing reactively to payload and handle updates.
pub fn use_preview_card_payload<P: Clone + 'static>() -> Option<P> {
    let ctx = try_consume_context::<PreviewCardRootContext>()?;
    let handle = ctx.handle.read().clone()?;
    let _version = use_overlay_handle_version(Some(&handle));
    handle
        .raw_payload()
        .and_then(|payload| payload.downcast_cloned::<P>())
}
