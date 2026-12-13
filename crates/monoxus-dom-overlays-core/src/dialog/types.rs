use monoxus_dom_foundation::foundation::compose::MountedHandle;

pub use crate::compat::dialog::types::*;
pub use monoxus_dom_foundation::foundation::shared::{
    CloseAutoFocusEvent, EscapeKeyDownEvent, FocusOutsideEvent, InteractOutsideEvent,
    OpenAutoFocusEvent, PointerDownOutsideEvent, PreventableEvent,
};

pub type DialogMountedHandle = MountedHandle;
pub type DialogPreventableEvent = PreventableEvent<()>;
