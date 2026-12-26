//! [KEEP-MONOXUS-BRAND] Monoxus/Radix collapsible CSS variable compatibility shim.
//! Thin compatibility shim over [`ui_sdk::collapsible::attrs`] preserving
//! legacy `--radix-collapsible-*` and `--monoxus-collapsible-*` CSS custom
//! properties during Strangler Fig migration waves.

pub use ui_sdk::collapsible::attrs::{
    CollapsibleContentAttributes, CollapsibleRootAttributes, CollapsibleTriggerAttributes,
    format_collapsible_css_vars_value_with_prefix, format_collapsible_dimension,
    format_collapsible_panel_css_vars, format_collapsible_panel_css_vars_value,
    format_disclosure_dimension, merge_disclosure_styles, resolve_collapsible_content_mount,
    resolve_collapsible_panel_mount,
};

pub use ui_sdk::foundation::shared::DisclosureSizeValue;
use ui_sdk::foundation::shared::ElementSize;

/// Formats the collapsible content/panel dimension CSS custom properties
/// (`--radix-*`, `--monoxus-*`, and Base UI `--collapsible-panel-*`).
pub fn format_collapsible_css_vars(size: ElementSize) -> String {
    let h = format_disclosure_dimension(size.height);
    let w = format_disclosure_dimension(size.width);
    format!(
        "--radix-collapsible-content-height: {h}; --radix-collapsible-content-width: {w}; --monoxus-collapsible-content-height: {h}; --monoxus-collapsible-content-width: {w}; {}",
        format_collapsible_panel_css_vars(size),
    )
}

/// Formats the collapsible content/panel dimension CSS custom properties
/// (`auto` or `<N>px`) for `--radix-*`, `--monoxus-*`, and Base UI `--collapsible-panel-*`.
pub fn format_collapsible_css_vars_value(size: DisclosureSizeValue) -> String {
    format!(
        "{} {} {}",
        format_collapsible_css_vars_value_with_prefix(size, "radix"),
        format_collapsible_css_vars_value_with_prefix(size, "monoxus"),
        format_collapsible_panel_css_vars_value(size),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn format_collapsible_css_vars_emits_radix_monoxus_and_panel_vars() {
        let size = ElementSize {
            width: 320.0,
            height: 145.5,
        };
        assert_eq!(
            format_collapsible_css_vars(size),
            "--radix-collapsible-content-height: 145.5px; --radix-collapsible-content-width: 320px; --monoxus-collapsible-content-height: 145.5px; --monoxus-collapsible-content-width: 320px; --collapsible-panel-height: 145.5px; --collapsible-panel-width: 320px;"
        );
        assert_eq!(
            format_collapsible_css_vars_value(DisclosureSizeValue::Auto),
            "--radix-collapsible-content-height: auto; --radix-collapsible-content-width: auto; --monoxus-collapsible-content-height: auto; --monoxus-collapsible-content-width: auto; --collapsible-panel-height: auto; --collapsible-panel-width: auto;"
        );
        assert_eq!(
            format_collapsible_css_vars_value(DisclosureSizeValue::Measured(size)),
            "--radix-collapsible-content-height: 145.5px; --radix-collapsible-content-width: 320px; --monoxus-collapsible-content-height: 145.5px; --monoxus-collapsible-content-width: 320px; --collapsible-panel-height: 145.5px; --collapsible-panel-width: 320px;"
        );
    }
}
