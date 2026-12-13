//! [KEEP-MONOXUS-BRAND] Monoxus/Radix collapsible CSS variable compatibility shim.
//! Thin compatibility shim over [`ui_sdk::collapsible::attrs`] preserving
//! legacy `--radix-collapsible-*` and `--monoxus-collapsible-*` CSS custom
//! properties during Strangler Fig migration waves.

pub use ui_sdk::collapsible::attrs::{
    CollapsibleContentAttributes, CollapsibleRootAttributes, CollapsibleTriggerAttributes,
    format_collapsible_css_vars_value_with_prefix, format_collapsible_dimension,
    format_disclosure_dimension, merge_disclosure_styles,
};

pub use ui_sdk::foundation::shared::DisclosureSizeValue;
use ui_sdk::foundation::shared::ElementSize;

/// Formats the four standard collapsible content dimension CSS custom properties
/// (`--radix-*` and `--monoxus-*`).
pub fn format_collapsible_css_vars(size: ElementSize) -> String {
    let h = format_disclosure_dimension(size.height);
    let w = format_disclosure_dimension(size.width);
    format!(
        "--radix-collapsible-content-height: {h}; --radix-collapsible-content-width: {w}; --monoxus-collapsible-content-height: {h}; --monoxus-collapsible-content-width: {w}"
    )
}

/// Formats the four standard collapsible content dimension CSS custom properties
/// (`auto` or `<N>px`) for both `--radix-*` and `--monoxus-*` prefixes.
pub fn format_collapsible_css_vars_value(size: DisclosureSizeValue) -> String {
    format!(
        "{} {}",
        format_collapsible_css_vars_value_with_prefix(size, "radix"),
        format_collapsible_css_vars_value_with_prefix(size, "monoxus"),
    )
}
