pub use monoxus_core::select::{SelectGroupContext, SelectItemContext};
pub use monoxus_dom_foundation::foundation::shared::{
    CloseAutoFocusEvent, EscapeKeyDownEvent, FocusOutsideEvent, InteractOutsideEvent,
    OpenAutoFocusEvent, Orientation, PointerDownOutsideEvent,
};
pub use ui_sdk::select::types::*;

use super::runtime::SelectRuntime;

#[derive(Clone)]
pub struct SelectContext {
    pub runtime: SelectRuntime,
    pub name: Option<String>,
}

pub fn use_select_context() -> SelectContext {
    dioxus::prelude::use_context::<SelectContext>()
}
