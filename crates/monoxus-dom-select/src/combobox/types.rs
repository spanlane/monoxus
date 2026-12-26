pub use monoxus_dom_foundation::foundation::shared::{
    CloseAutoFocusEvent, EscapeKeyDownEvent, FocusOutsideEvent, OpenAutoFocusEvent, Orientation,
    PointerDownOutsideEvent,
};
pub use ui_sdk::combobox::attrs::*;
pub use ui_sdk::combobox::types::*;

use dioxus::prelude::Signal;

use super::runtime::ComboboxRuntime;

#[derive(Clone, PartialEq)]
pub struct ComboboxContext {
    pub runtime: ComboboxRuntime,
}

#[derive(Clone, PartialEq)]
pub struct ComboboxGroupContext {
    pub group_id: String,
    pub heading_id: Signal<Option<String>>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ComboboxPortalContext {
    pub host: PortalHost,
    pub disabled: bool,
    pub force_mount: bool,
    pub keep_mounted: Signal<bool>,
}

/// Marker context provided inside `ComboboxContent` / `ComboboxContentStatic` / `ComboboxPopup`
/// so nested `ComboboxInput` instances know they are mounted inside the popup rather than as the anchor.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct InComboboxContentContext;

/// Context provided by `ComboboxItem` so `ComboboxItemIndicator` reads selection state.
#[derive(Clone, Debug, PartialEq)]
pub struct ComboboxItemContext {
    pub value: String,
    pub selected: Signal<bool>,
    pub highlighted: Signal<bool>,
    pub disabled: Signal<bool>,
}

/// Marker context provided by `ComboboxRow` so descendant `ComboboxItem` emits `role="gridcell"`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ComboboxRowContext;
