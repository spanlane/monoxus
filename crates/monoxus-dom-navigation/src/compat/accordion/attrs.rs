// [KEEP-MONOXUS-BRAND]
//! Thin compatibility shim over [`ui_sdk::accordion::attrs`] preserving
//! legacy `--radix-accordion-*` and `--monoxus-accordion-*` CSS custom
//! properties.

pub use ui_sdk::accordion::attrs::{
    AccordionContentAttributes, AccordionHeaderAttributes, AccordionItemAttributes,
    AccordionRootAttributes, AccordionTriggerAttributes, format_accordion_css_vars_value_with_prefix,
    format_accordion_css_vars_with_prefix, format_accordion_dimension,
    format_accordion_panel_css_vars, format_accordion_panel_css_vars_value,
    format_disclosure_dimension, merge_disclosure_styles, resolve_accordion_content_mount,
};

pub use ui_sdk::foundation::shared::DisclosureSizeValue;
use ui_sdk::foundation::shared::ElementSize;

// [KEEP-MONOXUS-BRAND] Emit `--radix-accordion-*`, `--monoxus-accordion-*`, and Base UI `--accordion-panel-*` CSS custom properties.
/// Formats the accordion content/panel dimension CSS custom properties
/// (`--radix-*`, `--monoxus-*`, and Base UI `--accordion-panel-*`).
pub fn format_accordion_css_vars(size: ElementSize) -> String {
    format!(
        "{} {} {}",
        format_accordion_css_vars_with_prefix(size, "radix"),
        format_accordion_css_vars_with_prefix(size, "monoxus"),
        format_accordion_panel_css_vars(size),
    )
}

/// Formats the accordion content/panel dimension CSS custom properties
/// (`auto` or `<N>px`) for `--radix-*`, `--monoxus-*`, and Base UI `--accordion-panel-*`.
pub fn format_accordion_css_vars_value(size: DisclosureSizeValue) -> String {
    format!(
        "{} {} {}",
        format_accordion_css_vars_value_with_prefix(size, "radix"),
        format_accordion_css_vars_value_with_prefix(size, "monoxus"),
        format_accordion_panel_css_vars_value(size),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn format_accordion_css_vars_emits_radix_and_monoxus_prefixes() {
        let size = ElementSize {
            width: 240.0,
            height: 90.5,
        };
        assert_eq!(
            format_accordion_css_vars(size),
            "--radix-accordion-content-height: 90.5px; --radix-accordion-content-width: 240px; --monoxus-accordion-content-height: 90.5px; --monoxus-accordion-content-width: 240px; --accordion-panel-height: 90.5px; --accordion-panel-width: 240px;"
        );
        assert_eq!(
            format_accordion_css_vars_value(DisclosureSizeValue::Auto),
            "--radix-accordion-content-height: auto; --radix-accordion-content-width: auto; --monoxus-accordion-content-height: auto; --monoxus-accordion-content-width: auto; --accordion-panel-height: auto; --accordion-panel-width: auto;"
        );
        assert_eq!(
            format_accordion_css_vars_value(DisclosureSizeValue::Measured(size)),
            "--radix-accordion-content-height: 90.5px; --radix-accordion-content-width: 240px; --monoxus-accordion-content-height: 90.5px; --monoxus-accordion-content-width: 240px; --accordion-panel-height: 90.5px; --accordion-panel-width: 240px;"
        );
    }
}
