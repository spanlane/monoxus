pub mod button;
pub mod group;
pub mod input;
pub mod link;
pub mod root;
pub mod separator;

use dioxus::core::AttributeValue;
use dioxus::prelude::keyboard_types::{Key, NamedKey};
use dioxus::prelude::*;

pub use monoxus_core::toolbar::{
    ToolbarContext, ToolbarGroupContext, ToolbarRootContext, provide_toolbar_context,
    provide_toolbar_group_context, try_use_toolbar_context, try_use_toolbar_group_context,
};

pub use self::{
    button::{ToolbarButton, ToolbarButtonProps},
    group::{ToolbarGroup, ToolbarGroupProps},
    input::{ToolbarInput, ToolbarInputProps},
    link::{ToolbarLink, ToolbarLinkProps},
    root::{Toolbar, ToolbarRoot, ToolbarRootProps},
    separator::{ToolbarSeparator, ToolbarSeparatorProps},
};

pub(crate) fn extract_id_attr(attributes: &[Attribute]) -> Option<String> {
    attributes.iter().find_map(|attr| {
        if attr.namespace.is_none() && attr.name == "id" {
            match &attr.value {
                AttributeValue::Text(text) if !text.trim().is_empty() => Some(text.clone()),
                _ => None,
            }
        } else {
            None
        }
    })
}

pub(crate) fn keyboard_key_name(key: &Key) -> String {
    match key {
        Key::Named(NamedKey::ArrowLeft) => String::from("ArrowLeft"),
        Key::Named(NamedKey::ArrowRight) => String::from("ArrowRight"),
        Key::Named(NamedKey::ArrowUp) => String::from("ArrowUp"),
        Key::Named(NamedKey::ArrowDown) => String::from("ArrowDown"),
        Key::Named(NamedKey::Home) => String::from("Home"),
        Key::Named(NamedKey::End) => String::from("End"),
        Key::Named(NamedKey::PageUp) => String::from("PageUp"),
        Key::Named(NamedKey::PageDown) => String::from("PageDown"),
        Key::Named(NamedKey::Tab) => String::from("Tab"),
        Key::Named(NamedKey::Enter) => String::from("Enter"),
        Key::Character(ch) => ch.clone(),
        other => format!("{other:?}"),
    }
}
