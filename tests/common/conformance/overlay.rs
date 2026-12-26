//! Archetype 2 (Overlay / Floating Popup) DOM conformance runner.

#![allow(dead_code)]

use blitz_test_harness::Harness;
use dioxus::prelude::Element;
use dioxus_native_dom::DioxusDocument;
use keyboard_types::{Code, Key, NamedKey};

use crate::common::native_fixture::*;

/// Floating placement flip + shift spec for `A2_PLACEMENT_FLIP_SHIFT`.
pub struct OverlayPlacementSpec {
    pub app: fn() -> Element,
    pub open: fn(&mut Harness<DioxusDocument>),
    pub trigger_sel: &'static str,
    pub positioner_sel: &'static str,
    pub popup_sel: &'static str,
    /// Expected flipped `data-side` attribute (e.g. `"top"` when requested `"bottom"` near bottom edge).
    pub expected_flipped_side: &'static str,
}

/// Portal reparenting, document-order stacking, optional consumer `z-index`, and LIFO Escape spec.
pub struct OverlayNestedSpec {
    pub app: fn() -> Element,
    pub open_outer: fn(&mut Harness<DioxusDocument>),
    pub open_inner: fn(&mut Harness<DioxusDocument>),
    pub outer_popup_sel: &'static str,
    pub inner_popup_sel: &'static str,
    /// Optional `(element_id, expected_z_index)` when the fixture supplies an explicit consumer
    /// `z-index`. Unstyled DOM overlays stay `z-index: auto` and pass `None`.
    pub inner_consumer_z_index: Option<(&'static str, &'static str)>,
}

/// Modal sibling shield + outside-pointer policy + Escape focus-return spec.
pub struct OverlayModalSpec {
    pub app: fn() -> Element,
    pub open: fn(&mut Harness<DioxusDocument>),
    pub popup_sel: &'static str,
    pub outside_sibling_sel: &'static str,
    pub outside_point: (f32, f32),
    /// `false` for `AlertDialog` (outside click must not dismiss), `true` for `Dialog`/`Drawer`/`Popover(modal)`.
    pub dismisses_on_outside_pointer: bool,
    pub focus_return_id: &'static str,
}

/// `force_mount: true` + 1-rAF `data-starting-style` / `data-ending-style` presence spec.
pub struct OverlayPresenceSpec {
    pub force_mount_app: fn() -> Element,
    pub force_mount_open: fn(&mut Harness<DioxusDocument>),
    pub force_mount_popup_sel: &'static str,
    pub presence_app: fn() -> Element,
    pub open_without_tick: fn(&mut Harness<DioxusDocument>),
    pub close_without_settle: fn(&mut Harness<DioxusDocument>),
    pub presence_popup_sel: &'static str,
    pub exit_settle_secs: f64,
}

/// Controlled (`open` + `on_open_change`) vs uncontrolled (`default_open`) spec.
pub struct OverlayControlledSpec {
    pub app: fn() -> Element,
    pub controlled_popup_sel: &'static str,
    pub controlled_open_btn: &'static str,
    pub controlled_close_btn: &'static str,
    pub controlled_change_count_sel: &'static str,
    pub uncontrolled_popup_sel: &'static str,
    pub open_uncontrolled: fn(&mut Harness<DioxusDocument>),
}

/// Declarative descriptor for running Archetype 2 invariants against an overlay component.
pub struct OverlaySpec {
    pub component: &'static str,
    pub placement: Option<OverlayPlacementSpec>,
    pub nested: OverlayNestedSpec,
    pub modal: Option<OverlayModalSpec>,
    pub presence: OverlayPresenceSpec,
    pub controlled: OverlayControlledSpec,
}

fn settle_frames(harness: &mut Harness<DioxusDocument>, count: usize) {
    for _ in 0..count {
        advance_frame_and_pump(harness, 0.02);
    }
    drain_polls_and_resolve(harness);
}

/// A2_PLACEMENT_FLIP_SHIFT: trigger-relative flip near viewport edge + cross-axis shift.
pub fn run_a2_placement_flip_shift(spec: &OverlaySpec) {
    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let placement = spec.placement.as_ref().unwrap_or_else(|| {
        panic!(
            "[{}] A2_PLACEMENT_FLIP_SHIFT requires OverlaySpec::placement",
            spec.component
        )
    });

    let mut harness = mount_native_scenario(placement.app);
    (placement.open)(&mut harness);
    settle_frames(&mut harness, 6);

    assert!(
        harness.query(placement.popup_sel).is_some(),
        "[{}] A2_PLACEMENT_FLIP_SHIFT: popup '{}' must be mounted",
        spec.component,
        placement.popup_sel
    );
    assert_rect_non_empty(&harness, placement.popup_sel);

    assert_eq!(
        harness.attr(placement.positioner_sel, "data-side").as_deref(),
        Some(placement.expected_flipped_side),
        "[{}] A2_PLACEMENT_FLIP_SHIFT: positioner '{}' must flip to data-side=\"{}\"",
        spec.component,
        placement.positioner_sel,
        placement.expected_flipped_side
    );

    if placement.expected_flipped_side == "top" {
        assert_relative_above(&harness, placement.trigger_sel, placement.popup_sel, 2.0);
    } else if placement.expected_flipped_side == "bottom" {
        assert_relative_below(&harness, placement.trigger_sel, placement.popup_sel, 2.0);
    }

    let vp_width = harness.base().viewport().window_size.0 as f32;
    let popup_rect = harness.layout_rect(placement.popup_sel);
    assert!(
        popup_rect.x >= -2.0 && popup_rect.x + popup_rect.width <= vp_width + 2.0,
        "[{}] A2_PLACEMENT_FLIP_SHIFT: shifted popup rect {popup_rect:?} must stay within viewport width {vp_width}",
        spec.component
    );
}

/// A2_PORTAL_ZINDEX_NESTED_ESC: `#main [data-portal-host="default"]` reparenting,
/// inner portal following outer portal in `#main` document order (+ optional consumer
/// `z-index` preservation), and LIFO nested Escape.
pub fn run_a2_portal_zindex_nested_esc(spec: &OverlaySpec) {
    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let nested = &spec.nested;
    let mut harness = mount_native_scenario(nested.app);

    (nested.open_outer)(&mut harness);
    settle_frames(&mut harness, 5);
    assert!(
        harness.query(nested.outer_popup_sel).is_some(),
        "[{}] A2_PORTAL_ZINDEX_NESTED_ESC: outer popup '{}' must open",
        spec.component,
        nested.outer_popup_sel
    );
    let outer_host = assert_portal_in_main(&harness, nested.outer_popup_sel);

    (nested.open_inner)(&mut harness);
    settle_frames(&mut harness, 5);
    assert!(
        harness.query(nested.inner_popup_sel).is_some(),
        "[{}] A2_PORTAL_ZINDEX_NESTED_ESC: inner popup '{}' must open",
        spec.component,
        nested.inner_popup_sel
    );
    let inner_host = assert_portal_in_main(&harness, nested.inner_popup_sel);

    let hosts = harness.query_all("#main [data-portal-host=\"default\"]");
    let outer_pos = hosts
        .iter()
        .position(|&id| id == outer_host)
        .unwrap_or_else(|| {
            panic!(
                "[{}] A2_PORTAL_ZINDEX_NESTED_ESC: outer portal host {outer_host:?} not found in #main [data-portal-host=\"default\"]",
                spec.component
            )
        });
    let inner_pos = hosts
        .iter()
        .position(|&id| id == inner_host)
        .unwrap_or_else(|| {
            panic!(
                "[{}] A2_PORTAL_ZINDEX_NESTED_ESC: inner portal host {inner_host:?} not found in #main [data-portal-host=\"default\"]",
                spec.component
            )
        });
    assert!(
        inner_pos > outer_pos,
        "[{}] A2_PORTAL_ZINDEX_NESTED_ESC: inner portal (idx {inner_pos}) must follow outer portal (idx {outer_pos}) in #main document order",
        spec.component
    );

    if let Some((z_id, expected_z)) = nested.inner_consumer_z_index {
        let doc = oxidase::dom::document();
        assert_eq!(
            doc.computed_z_index_by_id(z_id).as_deref(),
            Some(expected_z),
            "[{}] A2_PORTAL_ZINDEX_NESTED_ESC: consumer z-index on '#{z_id}' must be preserved as '{expected_z}'",
            spec.component
        );
    }

    // First Escape closes innermost overlay only (LIFO)
    send_key_and_pump(&mut harness, Key::Named(NamedKey::Escape), Code::Escape);
    settle_frames(&mut harness, 5);
    assert!(
        harness.query(nested.inner_popup_sel).is_none(),
        "[{}] A2_PORTAL_ZINDEX_NESTED_ESC: first Escape must close inner popup '{}'",
        spec.component,
        nested.inner_popup_sel
    );
    assert!(
        harness.query(nested.outer_popup_sel).is_some(),
        "[{}] A2_PORTAL_ZINDEX_NESTED_ESC: first Escape must leave outer popup '{}' open",
        spec.component,
        nested.outer_popup_sel
    );

    // Second Escape closes outer overlay
    send_key_and_pump(&mut harness, Key::Named(NamedKey::Escape), Code::Escape);
    settle_frames(&mut harness, 5);
    assert!(
        harness.query(nested.outer_popup_sel).is_none(),
        "[{}] A2_PORTAL_ZINDEX_NESTED_ESC: second Escape must close outer popup '{}'",
        spec.component,
        nested.outer_popup_sel
    );
}

/// A2_MODAL_SHIELD_FOCUS_RETURN: `inert` + `aria-hidden="true"` shield, outside-pointer
/// policy (`dismisses_on_outside_pointer`), and Escape focus return.
pub fn run_a2_modal_shield_focus_return(spec: &OverlaySpec) {
    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let modal = spec.modal.as_ref().unwrap_or_else(|| {
        panic!(
            "[{}] A2_MODAL_SHIELD_FOCUS_RETURN requires OverlaySpec::modal",
            spec.component
        )
    });

    let mut harness = mount_native_scenario(modal.app);
    (modal.open)(&mut harness);
    settle_frames(&mut harness, 5);

    assert!(
        harness.query(modal.popup_sel).is_some(),
        "[{}] A2_MODAL_SHIELD_FOCUS_RETURN: modal popup '{}' must open",
        spec.component,
        modal.popup_sel
    );
    assert!(
        harness.attr(modal.outside_sibling_sel, "inert").is_some(),
        "[{}] A2_MODAL_SHIELD_FOCUS_RETURN: outside sibling '{}' must be marked inert while modal is open",
        spec.component,
        modal.outside_sibling_sel
    );
    assert_eq!(
        harness.attr(modal.outside_sibling_sel, "aria-hidden").as_deref(),
        Some("true"),
        "[{}] A2_MODAL_SHIELD_FOCUS_RETURN: outside sibling '{}' must have aria-hidden=\"true\"",
        spec.component,
        modal.outside_sibling_sel
    );

    // Outside pointer behavior
    let (ox, oy) = modal.outside_point;
    click_at_and_pump(&mut harness, ox, oy);
    settle_frames(&mut harness, 5);
    if modal.dismisses_on_outside_pointer {
        assert!(
            harness.query(modal.popup_sel).is_none(),
            "[{}] A2_MODAL_SHIELD_FOCUS_RETURN: outside click ({ox}, {oy}) must dismiss '{}'",
            spec.component,
            modal.popup_sel
        );
        // Reopen to test Escape focus return
        (modal.open)(&mut harness);
        settle_frames(&mut harness, 5);
        assert!(harness.query(modal.popup_sel).is_some());
    } else {
        assert!(
            harness.query(modal.popup_sel).is_some(),
            "[{}] A2_MODAL_SHIELD_FOCUS_RETURN: outside click ({ox}, {oy}) must NOT dismiss '{}'",
            spec.component,
            modal.popup_sel
        );
    }

    // Escape closes and restores focus to trigger + clears sibling shield
    send_key_and_pump(&mut harness, Key::Named(NamedKey::Escape), Code::Escape);
    settle_frames(&mut harness, 5);
    assert!(
        harness.query(modal.popup_sel).is_none(),
        "[{}] A2_MODAL_SHIELD_FOCUS_RETURN: Escape must close '{}'",
        spec.component,
        modal.popup_sel
    );
    assert_native_focus_id(&harness, modal.focus_return_id);
    assert!(
        harness.attr(modal.outside_sibling_sel, "inert").is_none(),
        "[{}] A2_MODAL_SHIELD_FOCUS_RETURN: outside sibling '{}' must clear inert after close",
        spec.component,
        modal.outside_sibling_sel
    );
    assert_eq!(
        harness.attr(modal.outside_sibling_sel, "aria-hidden").as_deref(),
        None,
        "[{}] A2_MODAL_SHIELD_FOCUS_RETURN: outside sibling '{}' must clear aria-hidden after close",
        spec.component,
        modal.outside_sibling_sel
    );
}

/// A2_FORCE_MOUNT_1RAF_PRESENCE: `force_mount: true` retention + 1-rAF enter/settled exit.
pub fn run_a2_force_mount_1raf_presence(spec: &OverlaySpec) {
    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let pres = &spec.presence;

    // 1. force_mount keeps popup mounted while closed, open, and closed again
    let mut fm_harness = mount_native_scenario(pres.force_mount_app);
    settle_frames(&mut fm_harness, 3);
    assert!(
        fm_harness.query(pres.force_mount_popup_sel).is_some(),
        "[{}] A2_FORCE_MOUNT_1RAF_PRESENCE: force_mount popup '{}' must stay mounted when closed",
        spec.component,
        pres.force_mount_popup_sel
    );
    assert_eq!(
        fm_harness.attr(pres.force_mount_popup_sel, "data-state").as_deref(),
        Some("closed"),
        "[{}] A2_FORCE_MOUNT_1RAF_PRESENCE: closed force_mount popup must have data-state=\"closed\"",
        spec.component
    );

    (pres.force_mount_open)(&mut fm_harness);
    settle_frames(&mut fm_harness, 4);
    assert_eq!(
        fm_harness.attr(pres.force_mount_popup_sel, "data-state").as_deref(),
        Some("open"),
        "[{}] A2_FORCE_MOUNT_1RAF_PRESENCE: open force_mount popup must have data-state=\"open\"",
        spec.component
    );

    send_key_and_pump(&mut fm_harness, Key::Named(NamedKey::Escape), Code::Escape);
    settle_frames(&mut fm_harness, 4);
    assert!(
        fm_harness.query(pres.force_mount_popup_sel).is_some(),
        "[{}] A2_FORCE_MOUNT_1RAF_PRESENCE: force_mount popup must remain mounted after Escape",
        spec.component
    );
    assert_eq!(
        fm_harness.attr(pres.force_mount_popup_sel, "data-state").as_deref(),
        Some("closed"),
        "[{}] A2_FORCE_MOUNT_1RAF_PRESENCE: closed force_mount popup must return to data-state=\"closed\"",
        spec.component
    );

    // 2. 1-rAF enter (data-starting-style) + CSS animation settled exit (data-ending-style)
    let mut pres_harness = mount_native_scenario(pres.presence_app);
    drain_polls_and_resolve(&mut pres_harness);
    assert!(
        pres_harness.query(pres.presence_popup_sel).is_none(),
        "[{}] A2_FORCE_MOUNT_1RAF_PRESENCE: presence popup '{}' must start unmounted",
        spec.component,
        pres.presence_popup_sel
    );
    assert_1raf_enter_and_settled_exit(
        &mut pres_harness,
        pres.presence_popup_sel,
        pres.open_without_tick,
        pres.close_without_settle,
        pres.exit_settle_secs,
    );
}

/// A2_CONTROLLED_UNCONTROLLED: controlled `open` + `on_open_change` vs uncontrolled `default_open`.
pub fn run_a2_controlled_uncontrolled(spec: &OverlaySpec) {
    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let ctrl = &spec.controlled;
    let mut harness = mount_native_scenario(ctrl.app);
    settle_frames(&mut harness, 2);

    assert!(
        harness.query(ctrl.controlled_popup_sel).is_none(),
        "[{}] A2_CONTROLLED_UNCONTROLLED: controlled overlay must start closed",
        spec.component
    );
    click_and_pump(&mut harness, ctrl.controlled_open_btn);
    settle_frames(&mut harness, 4);
    assert!(
        harness.query(ctrl.controlled_popup_sel).is_some(),
        "[{}] A2_CONTROLLED_UNCONTROLLED: controlled open button must mount '{}'",
        spec.component,
        ctrl.controlled_popup_sel
    );

    send_key_and_pump(&mut harness, Key::Named(NamedKey::Escape), Code::Escape);
    settle_frames(&mut harness, 4);
    let count: usize = harness
        .text_content(ctrl.controlled_change_count_sel)
        .trim()
        .parse()
        .unwrap_or_else(|err| {
            panic!(
                "[{}] A2_CONTROLLED_UNCONTROLLED: expected integer count in '{}': {err}",
                spec.component, ctrl.controlled_change_count_sel
            )
        });
    assert!(
        count >= 1,
        "[{}] A2_CONTROLLED_UNCONTROLLED: Escape must invoke on_open_change (count={count})",
        spec.component
    );
    assert!(
        harness.query(ctrl.controlled_popup_sel).is_none(),
        "[{}] A2_CONTROLLED_UNCONTROLLED: controlled overlay must close when state updates",
        spec.component
    );

    click_and_pump(&mut harness, ctrl.controlled_open_btn);
    settle_frames(&mut harness, 4);
    assert!(harness.query(ctrl.controlled_popup_sel).is_some());
    click_and_pump(&mut harness, ctrl.controlled_close_btn);
    settle_frames(&mut harness, 4);
    assert!(
        harness.query(ctrl.controlled_popup_sel).is_none(),
        "[{}] A2_CONTROLLED_UNCONTROLLED: controlled close button must unmount '{}'",
        spec.component,
        ctrl.controlled_popup_sel
    );

    assert!(
        harness.query(ctrl.uncontrolled_popup_sel).is_none(),
        "[{}] A2_CONTROLLED_UNCONTROLLED: uncontrolled overlay must start closed",
        spec.component
    );
    (ctrl.open_uncontrolled)(&mut harness);
    settle_frames(&mut harness, 4);
    assert!(
        harness.query(ctrl.uncontrolled_popup_sel).is_some(),
        "[{}] A2_CONTROLLED_UNCONTROLLED: uncontrolled open must mount '{}'",
        spec.component,
        ctrl.uncontrolled_popup_sel
    );
    send_key_and_pump(&mut harness, Key::Named(NamedKey::Escape), Code::Escape);
    settle_frames(&mut harness, 4);
    assert!(
        harness.query(ctrl.uncontrolled_popup_sel).is_none(),
        "[{}] A2_CONTROLLED_UNCONTROLLED: Escape must close uncontrolled overlay",
        spec.component
    );
}

#[allow(unused_macros)]
macro_rules! __overlay_conformance_emit_one {
    ($spec_fn:path, $inv:ident, $test_name:ident, $runner:ident, []) => {
        #[test]
        fn $test_name() {
            $crate::common::conformance::overlay::$runner(&$spec_fn());
        }
    };
    ($spec_fn:path, A2_PLACEMENT_FLIP_SHIFT, $test_name:ident, $runner:ident, [A2_PLACEMENT_FLIP_SHIFT $(, $rest:ident)*]) => {};
    ($spec_fn:path, A2_PORTAL_ZINDEX_NESTED_ESC, $test_name:ident, $runner:ident, [A2_PORTAL_ZINDEX_NESTED_ESC $(, $rest:ident)*]) => {};
    ($spec_fn:path, A2_MODAL_SHIELD_FOCUS_RETURN, $test_name:ident, $runner:ident, [A2_MODAL_SHIELD_FOCUS_RETURN $(, $rest:ident)*]) => {};
    ($spec_fn:path, A2_FORCE_MOUNT_1RAF_PRESENCE, $test_name:ident, $runner:ident, [A2_FORCE_MOUNT_1RAF_PRESENCE $(, $rest:ident)*]) => {};
    ($spec_fn:path, A2_CONTROLLED_UNCONTROLLED, $test_name:ident, $runner:ident, [A2_CONTROLLED_UNCONTROLLED $(, $rest:ident)*]) => {};
    ($spec_fn:path, $inv:ident, $test_name:ident, $runner:ident, [$other:ident $(, $rest:ident)*]) => {
        $crate::common::conformance::overlay::__overlay_conformance_emit_one!(
            $spec_fn, $inv, $test_name, $runner, [$($rest),*]
        );
    };
}

/// Declares canonical Archetype 2 (`Overlay`) conformance tests, skipping any explicitly
/// exempted invariant IDs (`exempt: [A2_...]`).
///
/// The explicit `exempt: [A2_...]` token list is statically verified by
/// `tests/foundation_core/conformance_guard_test.rs` against the ratcheting exemption registry.
#[allow(unused_macros)]
macro_rules! declare_overlay_conformance_tests {
    ($spec_fn:path $(,)?) => {
        $crate::common::conformance::overlay::declare_overlay_conformance_tests!(
            $spec_fn,
            exempt: []
        );
    };
    ($spec_fn:path, exempt: [$($ex:ident),* $(,)?] $(,)?) => {
        const _: () = {
            $(let _: &str = $crate::common::conformance::$ex;)*
        };
        $crate::common::conformance::overlay::__overlay_conformance_emit_one!(
            $spec_fn,
            A2_PLACEMENT_FLIP_SHIFT,
            conformance_a2_placement_flip_shift,
            run_a2_placement_flip_shift,
            [$($ex),*]
        );
        $crate::common::conformance::overlay::__overlay_conformance_emit_one!(
            $spec_fn,
            A2_PORTAL_ZINDEX_NESTED_ESC,
            conformance_a2_portal_zindex_nested_esc,
            run_a2_portal_zindex_nested_esc,
            [$($ex),*]
        );
        $crate::common::conformance::overlay::__overlay_conformance_emit_one!(
            $spec_fn,
            A2_MODAL_SHIELD_FOCUS_RETURN,
            conformance_a2_modal_shield_focus_return,
            run_a2_modal_shield_focus_return,
            [$($ex),*]
        );
        $crate::common::conformance::overlay::__overlay_conformance_emit_one!(
            $spec_fn,
            A2_FORCE_MOUNT_1RAF_PRESENCE,
            conformance_a2_force_mount_1raf_presence,
            run_a2_force_mount_1raf_presence,
            [$($ex),*]
        );
        $crate::common::conformance::overlay::__overlay_conformance_emit_one!(
            $spec_fn,
            A2_CONTROLLED_UNCONTROLLED,
            conformance_a2_controlled_uncontrolled,
            run_a2_controlled_uncontrolled,
            [$($ex),*]
        );
    };
}

#[allow(unused_imports)]
pub(crate) use __overlay_conformance_emit_one;
#[allow(unused_imports)]
pub(crate) use declare_overlay_conformance_tests;
