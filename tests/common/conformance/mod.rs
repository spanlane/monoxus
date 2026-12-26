//! Shared DOM conformance schema, canonical invariant IDs, and typed runners.
//!
//! The archetype enum, canonical 13 `A1_*` / `A2_*` invariant IDs, and registry
//! descriptor types are unconditional so `foundation_core` structural guards
//! compile and run under both `--no-default-features` and `--features native`.

#![allow(dead_code)]

#[cfg(feature = "native")]
pub mod overlay;
#[cfg(feature = "native")]
pub mod scrollable_list;

/// Component conformance archetype classification.
///
/// Wave 1 covers `ScrollableList` and `Overlay`; remaining variants reserve the
/// schema for subsequent waves without breaking the ratcheting guard.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Archetype {
    ScrollableList,
    Overlay,
    FormControl,
    Disclosure,
    DateTime,
    Toast,
}

// ---------------------------------------------------------------------------
// Archetype 1: Scrollable Listbox / Menu (8 canonical invariants)
// ---------------------------------------------------------------------------

pub const A1_SCALED_SCROLL_PADDING: &str = "A1_SCALED_SCROLL_PADDING";
pub const A1_KBD_NAV_VIEWPORT_VIS: &str = "A1_KBD_NAV_VIEWPORT_VIS";
pub const A1_SCROLL_LEFT_PRESERVE: &str = "A1_SCROLL_LEFT_PRESERVE";
pub const A1_REOPEN_SCROLL_IDEMPOTENCY: &str = "A1_REOPEN_SCROLL_IDEMPOTENCY";
pub const A1_DISMISS_ESC_OUTSIDE_FOCUS_RETURN: &str = "A1_DISMISS_ESC_OUTSIDE_FOCUS_RETURN";
pub const A1_DISABLED_ITEM_SKIP: &str = "A1_DISABLED_ITEM_SKIP";
pub const A1_CONTROLLED_UNCONTROLLED: &str = "A1_CONTROLLED_UNCONTROLLED";
pub const A1_ARIA_DATA_ATTRS: &str = "A1_ARIA_DATA_ATTRS";

pub const ARCHETYPE_1_INVARIANTS: &[&str] = &[
    A1_SCALED_SCROLL_PADDING,
    A1_KBD_NAV_VIEWPORT_VIS,
    A1_SCROLL_LEFT_PRESERVE,
    A1_REOPEN_SCROLL_IDEMPOTENCY,
    A1_DISMISS_ESC_OUTSIDE_FOCUS_RETURN,
    A1_DISABLED_ITEM_SKIP,
    A1_CONTROLLED_UNCONTROLLED,
    A1_ARIA_DATA_ATTRS,
];

// ---------------------------------------------------------------------------
// Archetype 2: Overlay / Floating Popup (5 canonical invariants)
// ---------------------------------------------------------------------------

pub const A2_PLACEMENT_FLIP_SHIFT: &str = "A2_PLACEMENT_FLIP_SHIFT";
pub const A2_PORTAL_ZINDEX_NESTED_ESC: &str = "A2_PORTAL_ZINDEX_NESTED_ESC";
pub const A2_MODAL_SHIELD_FOCUS_RETURN: &str = "A2_MODAL_SHIELD_FOCUS_RETURN";
pub const A2_FORCE_MOUNT_1RAF_PRESENCE: &str = "A2_FORCE_MOUNT_1RAF_PRESENCE";
pub const A2_CONTROLLED_UNCONTROLLED: &str = "A2_CONTROLLED_UNCONTROLLED";

pub const ARCHETYPE_2_INVARIANTS: &[&str] = &[
    A2_PLACEMENT_FLIP_SHIFT,
    A2_PORTAL_ZINDEX_NESTED_ESC,
    A2_MODAL_SHIELD_FOCUS_RETURN,
    A2_FORCE_MOUNT_1RAF_PRESENCE,
    A2_CONTROLLED_UNCONTROLLED,
];

impl Archetype {
    /// Canonical invariant IDs required for this archetype.
    pub const fn invariants(self) -> &'static [&'static str] {
        match self {
            Self::ScrollableList => ARCHETYPE_1_INVARIANTS,
            Self::Overlay => ARCHETYPE_2_INVARIANTS,
            Self::FormControl | Self::Disclosure | Self::DateTime | Self::Toast => &[],
        }
    }

    /// Conformance declaration macro name required in `<component>/conformance_test.rs`.
    pub const fn macro_name(self) -> &'static str {
        match self {
            Self::ScrollableList => "declare_scrollable_list_conformance_tests!",
            Self::Overlay => "declare_overlay_conformance_tests!",
            Self::FormControl => "declare_form_control_conformance_tests!",
            Self::Disclosure => "declare_disclosure_conformance_tests!",
            Self::DateTime => "declare_datetime_conformance_tests!",
            Self::Toast => "declare_toast_conformance_tests!",
        }
    }
}

/// Explicit, reasoned capability exemption for one component/invariant pair.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InvariantExemption {
    pub component: &'static str,
    pub invariant: &'static str,
    pub reason: &'static str,
}

/// Registry entry linking a component directory to its conformance archetype.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ComponentConformanceEntry {
    pub domain: &'static str,
    pub component: &'static str,
    pub archetype: Archetype,
}
