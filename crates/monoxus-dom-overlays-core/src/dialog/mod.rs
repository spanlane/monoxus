pub mod components;
pub mod runtime;
pub mod types;

pub use crate::compat::dialog::{attrs, relationships, state};
pub use crate::compat::dialog::{attrs::*, relationships::*, state::*};

pub use self::{components::*, runtime::*, types::*};

pub use self::{
    DialogBackdrop as Backdrop, DialogBackdropProps as BackdropProps, DialogClose as Close,
    DialogCloseProps as CloseProps, DialogDescription as Description,
    DialogDescriptionProps as DescriptionProps, DialogPopup as Popup, DialogPopupProps as PopupProps,
    DialogPortal as Portal, DialogPortalProps as PortalProps, DialogRoot as Root,
    DialogRootProps as RootProps, DialogTitle as Title, DialogTitleProps as TitleProps,
    DialogTrigger as Trigger, DialogTriggerProps as TriggerProps, DialogViewport as Viewport,
    DialogViewportProps as ViewportProps,
};
