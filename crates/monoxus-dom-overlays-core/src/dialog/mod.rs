pub mod components;
pub mod runtime;
pub mod types;

pub use crate::compat::dialog::{attrs, relationships, state};
pub use crate::compat::dialog::{attrs::*, relationships::*, state::*};

pub use self::{components::*, runtime::*, types::*};

pub use self::{
    DialogClose as Close, DialogCloseProps as CloseProps, DialogContent as Content,
    DialogContentProps as ContentProps, DialogDescription as Description,
    DialogDescriptionProps as DescriptionProps, DialogOverlay as Overlay,
    DialogOverlayProps as OverlayProps, DialogPortal as Portal, DialogPortalProps as PortalProps,
    DialogRoot as Root, DialogRootProps as RootProps, DialogTitle as Title,
    DialogTitleProps as TitleProps, DialogTrigger as Trigger, DialogTriggerProps as TriggerProps,
};
