//! `[KEEP-MONOXUS-BRAND]` `react-resizable-panels`-compatible attribute projections for `Resizable`.
//!
//! Vendored shadcn / `react-resizable-panels` stylesheets and consumers may target
//! `data-panel-group-direction`, `data-panel-size`, and `data-resize-handle-state`.
//! Keeping these projections in `monoxus::compat` preserves full CSS/selector
//! compatibility without leaking brand-specific attributes into `ui-sdk`.

use dioxus::prelude::Attribute;
use ui_sdk::resizable::{ResizableHandleInteractionState, ResizableOrientation};

/// Brand-compat attribute name for panel group direction (`"horizontal"` / `"vertical"`).
pub const RESIZABLE_PANEL_GROUP_DIRECTION_ATTR: &str = "data-panel-group-direction";

/// Brand-compat attribute name for a panel's current percentage size.
pub const RESIZABLE_PANEL_SIZE_ATTR: &str = "data-panel-size";

/// Brand-compat attribute name for resize handle interaction state (`"inactive"` / `"hover"` / `"drag"`).
pub const RESIZABLE_HANDLE_STATE_ATTR: &str = "data-resize-handle-state";

/// Projects a [`ResizableOrientation`] onto its `data-panel-group-direction` string value.
pub const fn resizable_group_direction_value(orientation: ResizableOrientation) -> &'static str {
    orientation.as_str()
}

/// Builds the `data-panel-group-direction` [`Attribute`] list for `orientation`.
pub fn resizable_group_compat_attrs(orientation: ResizableOrientation) -> Vec<Attribute> {
    vec![Attribute::new(
        RESIZABLE_PANEL_GROUP_DIRECTION_ATTR,
        resizable_group_direction_value(orientation),
        None,
        false,
    )]
}

/// Pushes the `data-panel-group-direction` [`Attribute`] into `attrs`.
pub fn push_resizable_group_compat_attrs(
    attrs: &mut Vec<Attribute>,
    orientation: ResizableOrientation,
) {
    attrs.push(Attribute::new(
        RESIZABLE_PANEL_GROUP_DIRECTION_ATTR,
        resizable_group_direction_value(orientation),
        None,
        false,
    ));
}

/// Formats a panel percentage size compactly (rounded to at most 2 decimal places,
/// stripping trailing zeroes and non-finite inputs normalized to `"0"`).
pub fn resizable_panel_size_value(size_percent: f64) -> String {
    if !size_percent.is_finite() {
        return String::from("0");
    }
    let rounded = (size_percent * 100.0).round() / 100.0;
    if rounded == 0.0 {
        return String::from("0");
    }
    let formatted = format!("{rounded:.2}");
    let trimmed = formatted.trim_end_matches('0').trim_end_matches('.');
    String::from(trimmed)
}

/// Pushes the `data-panel-size` [`Attribute`] into `attrs`.
pub fn push_resizable_panel_compat_attrs(attrs: &mut Vec<Attribute>, size_percent: f64) {
    attrs.push(Attribute::new(
        RESIZABLE_PANEL_SIZE_ATTR,
        resizable_panel_size_value(size_percent),
        None,
        false,
    ));
}

/// Projects a [`ResizableHandleInteractionState`] onto its `data-resize-handle-state` value.
pub const fn resizable_handle_state_value(
    state: ResizableHandleInteractionState,
) -> &'static str {
    state.as_str()
}

/// Pushes the `data-resize-handle-state` [`Attribute`] into `attrs`.
pub fn push_resizable_handle_compat_attrs(
    attrs: &mut Vec<Attribute>,
    state: ResizableHandleInteractionState,
) {
    attrs.push(Attribute::new(
        RESIZABLE_HANDLE_STATE_ATTR,
        resizable_handle_state_value(state),
        None,
        false,
    ));
}
