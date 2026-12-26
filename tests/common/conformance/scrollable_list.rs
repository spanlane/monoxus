//! Archetype 1 (Scrollable Listbox / Menu) DOM conformance runner.

#![allow(dead_code)]

use blitz_test_harness::Harness;
use dioxus::prelude::Element;
use dioxus_native_dom::DioxusDocument;
use keyboard_types::{Code, Key, NamedKey};

use crate::common::native_fixture::*;

/// Attribute used by a scrollable list primitive to mark the active/highlighted item.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActiveItemAttr {
    /// `data-highlighted` (`Select`, `Combobox`, `Menu`, `ContextMenu`, `Menubar`).
    DataHighlighted,
    /// `data-selected` + `aria-selected="true"` (`Command`).
    DataSelected,
}

/// Controlled / uncontrolled probe contract for `A1_CONTROLLED_UNCONTROLLED`.
pub struct ScrollableListControlledSpec {
    pub app: fn() -> Element,
    pub controlled_popup_sel: &'static str,
    pub controlled_open_btn: &'static str,
    pub controlled_close_btn: &'static str,
    pub controlled_change_count_sel: &'static str,
    pub uncontrolled_popup_sel: &'static str,
    pub open_uncontrolled: fn(&mut Harness<DioxusDocument>),
}

/// Declarative descriptor for running all 8 Archetype 1 invariants against a component.
pub struct ScrollableListSpec {
    pub component: &'static str,
    pub app: fn() -> Element,
    pub open: fn(&mut Harness<DioxusDocument>),
    pub arrow_up_open: Option<fn(&mut Harness<DioxusDocument>)>,
    pub trigger_sel: &'static str,
    pub popup_sel: &'static str,
    pub list_role_sel: &'static str,
    pub scroll_container_sel: &'static str,
    pub scroll_padding_y: f32,
    pub down_steps_for_scroll: usize,
    pub up_steps_for_scroll: usize,
    pub item_sel: &'static str,
    pub first_enabled_item_sel: &'static str,
    pub disabled_item_sel: &'static str,
    pub after_disabled_item_sel: &'static str,
    pub last_enabled_item_sel: &'static str,
    pub supports_home_end: bool,
    pub expected_list_role: &'static str,
    pub expected_item_role: &'static str,
    pub active_attr: ActiveItemAttr,
    pub trigger_has_aria_expanded: bool,
    pub focus_return_id: &'static str,
    pub outside_point: (f32, f32),
    pub reopen_expected_item_sel: Option<&'static str>,
    pub controlled: ScrollableListControlledSpec,
}

fn settle_frames(harness: &mut Harness<DioxusDocument>, count: usize) {
    for _ in 0..count {
        advance_frame_and_pump(harness, 0.02);
    }
    drain_polls_and_resolve(harness);
}

fn is_item_active(
    harness: &Harness<DioxusDocument>,
    node_id: blitz_dom::NodeId,
    active_attr: ActiveItemAttr,
) -> bool {
    let base = harness.base();
    let Some(el) = base.get_node(node_id).and_then(|n| n.element_data()) else {
        return false;
    };
    let has_attr = |name: &str| el.attrs().iter().any(|a| &*a.name.local == name);
    let attr_val = |name: &str| {
        el.attrs()
            .iter()
            .find(|a| &*a.name.local == name)
            .map(|a| a.value.as_str())
    };
    match active_attr {
        ActiveItemAttr::DataHighlighted => has_attr("data-highlighted"),
        ActiveItemAttr::DataSelected => {
            has_attr("data-selected") || attr_val("aria-selected") == Some("true")
        }
    }
}

fn active_item_node(
    harness: &Harness<DioxusDocument>,
    spec: &ScrollableListSpec,
) -> Option<blitz_dom::NodeId> {
    harness
        .query_all(spec.item_sel)
        .into_iter()
        .find(|&nid| is_item_active(harness, nid, spec.active_attr))
}

fn active_item_selector(
    harness: &Harness<DioxusDocument>,
    spec: &ScrollableListSpec,
) -> Option<String> {
    let nid = active_item_node(harness, spec)?;
    let base = harness.base();
    let id = base
        .get_node(nid)
        .and_then(|n| n.element_data())
        .and_then(|el| el.attr(blitz_dom::local_name!("id")))?;
    Some(format!("#{id}"))
}

fn assert_active_visible(harness: &Harness<DioxusDocument>, spec: &ScrollableListSpec, ctx: &str) {
    let active_sel = active_item_selector(harness, spec).unwrap_or_else(|| {
        panic!(
            "[{}] {ctx}: expected an active item with id matching '{}' ({:?})",
            spec.component, spec.item_sel, spec.active_attr
        )
    });
    assert_item_visible_with_scroll_padding(
        harness,
        spec.scroll_container_sel,
        &active_sel,
        spec.scroll_padding_y,
        2.0,
    );
}

fn press_key(harness: &mut Harness<DioxusDocument>, key: NamedKey, code: Code, times: usize) {
    for _ in 0..times {
        send_key_and_pump(harness, Key::Named(key), code);
        advance_frame_and_pump(harness, 0.02);
    }
}

/// A1_SCALED_SCROLL_PADDING: symmetric `scroll-padding-block` honored under `scale(0.98)`.
pub fn run_a1_scaled_scroll_padding(spec: &ScrollableListSpec) {
    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut harness = mount_native_scenario(spec.app);
    (spec.open)(&mut harness);
    settle_frames(&mut harness, 4);

    press_key(&mut harness, NamedKey::ArrowDown, Code::ArrowDown, spec.down_steps_for_scroll);
    settle_frames(&mut harness, 3);

    let (_, scroll_down) = scroll_offset(&harness, spec.scroll_container_sel);
    assert!(
        scroll_down > 0.0,
        "[{}] A1_SCALED_SCROLL_PADDING: ArrowDown x{} must scroll '{}' downward, got {scroll_down}",
        spec.component,
        spec.down_steps_for_scroll,
        spec.scroll_container_sel
    );
    assert_eq!(
        harness.base().viewport_scroll().y,
        0.0,
        "[{}] A1_SCALED_SCROLL_PADDING: list auto-scroll must not scroll root viewport",
        spec.component
    );
    assert_active_visible(&harness, spec, "A1_SCALED_SCROLL_PADDING (ArrowDown)");

    press_key(&mut harness, NamedKey::ArrowUp, Code::ArrowUp, spec.up_steps_for_scroll);
    settle_frames(&mut harness, 3);
    assert_active_visible(&harness, spec, "A1_SCALED_SCROLL_PADDING (ArrowUp)");
}

/// A1_KBD_NAV_VIEWPORT_VIS: keyboard navigation keeps active item inside padded viewport.
pub fn run_a1_kbd_nav_viewport_vis(spec: &ScrollableListSpec) {
    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut harness = mount_native_scenario(spec.app);
    (spec.open)(&mut harness);
    settle_frames(&mut harness, 4);

    press_key(&mut harness, NamedKey::ArrowDown, Code::ArrowDown, 1);
    settle_frames(&mut harness, 2);
    assert_active_visible(&harness, spec, "A1_KBD_NAV_VIEWPORT_VIS (ArrowDown)");

    if spec.supports_home_end {
        send_key_and_pump(&mut harness, Key::Named(NamedKey::End), Code::End);
        settle_frames(&mut harness, 4);
        assert!(
            is_item_active(&harness, harness.node(spec.last_enabled_item_sel), spec.active_attr),
            "[{}] A1_KBD_NAV_VIEWPORT_VIS: End must activate '{}'",
            spec.component,
            spec.last_enabled_item_sel
        );
        let (_, scroll_end) = scroll_offset(&harness, spec.scroll_container_sel);
        assert!(
            scroll_end > 0.0,
            "[{}] A1_KBD_NAV_VIEWPORT_VIS: End must scroll downward, got {scroll_end}",
            spec.component
        );
        assert_item_visible_with_scroll_padding(
            &harness,
            spec.scroll_container_sel,
            spec.last_enabled_item_sel,
            spec.scroll_padding_y,
            2.0,
        );

        send_key_and_pump(&mut harness, Key::Named(NamedKey::Home), Code::Home);
        settle_frames(&mut harness, 4);
        assert!(
            is_item_active(&harness, harness.node(spec.first_enabled_item_sel), spec.active_attr),
            "[{}] A1_KBD_NAV_VIEWPORT_VIS: Home must activate '{}'",
            spec.component,
            spec.first_enabled_item_sel
        );
        let (_, scroll_home) = scroll_offset(&harness, spec.scroll_container_sel);
        assert!(
            scroll_home <= 1.0,
            "[{}] A1_KBD_NAV_VIEWPORT_VIS: Home must restore scroll_y near 0, got {scroll_home}",
            spec.component
        );
        assert_item_visible_with_scroll_padding(
            &harness,
            spec.scroll_container_sel,
            spec.first_enabled_item_sel,
            spec.scroll_padding_y,
            2.0,
        );
    } else {
        press_key(&mut harness, NamedKey::PageDown, Code::PageDown, 1);
        settle_frames(&mut harness, 3);
        let (_, scroll_pd) = scroll_offset(&harness, spec.scroll_container_sel);
        assert!(
            scroll_pd > 0.0,
            "[{}] A1_KBD_NAV_VIEWPORT_VIS: PageDown must scroll downward, got {scroll_pd}",
            spec.component
        );
        assert_active_visible(&harness, spec, "A1_KBD_NAV_VIEWPORT_VIS (PageDown)");

        press_key(&mut harness, NamedKey::PageUp, Code::PageUp, 1);
        settle_frames(&mut harness, 3);
        assert_active_visible(&harness, spec, "A1_KBD_NAV_VIEWPORT_VIS (PageUp)");
    }
}

/// A1_SCROLL_LEFT_PRESERVE: vertical auto-scroll preserves non-zero horizontal `scroll_left`.
pub fn run_a1_scroll_left_preserve(spec: &ScrollableListSpec) {
    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut harness = mount_native_scenario(spec.app);
    (spec.open)(&mut harness);
    settle_frames(&mut harness, 4);

    let initial_x = 40.0;
    set_scroll_offset(&mut harness, spec.scroll_container_sel, initial_x, 0.0);
    let (seeded_x, _) = scroll_offset(&harness, spec.scroll_container_sel);
    assert!(
        (seeded_x - initial_x).abs() <= 0.5,
        "[{}] A1_SCROLL_LEFT_PRESERVE: failed to seed scroll_left={initial_x}, got {seeded_x}",
        spec.component
    );

    press_key(&mut harness, NamedKey::ArrowDown, Code::ArrowDown, spec.down_steps_for_scroll);
    settle_frames(&mut harness, 3);

    let (after_x, after_y) = scroll_offset(&harness, spec.scroll_container_sel);
    assert!(
        after_y > 0.0,
        "[{}] A1_SCROLL_LEFT_PRESERVE: expected vertical auto-scroll > 0, got {after_y}",
        spec.component
    );
    assert!(
        (after_x - initial_x).abs() <= 1.0,
        "[{}] A1_SCROLL_LEFT_PRESERVE: scroll_left clobbered (expected {initial_x}, got {after_x})",
        spec.component
    );
}

/// A1_REOPEN_SCROLL_IDEMPOTENCY: deep scroll -> close -> reopen restores deterministic scroll.
pub fn run_a1_reopen_scroll_idempotency(spec: &ScrollableListSpec) {
    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut harness = mount_native_scenario(spec.app);
    (spec.open)(&mut harness);
    settle_frames(&mut harness, 4);

    if spec.supports_home_end {
        send_key_and_pump(&mut harness, Key::Named(NamedKey::End), Code::End);
    } else {
        press_key(&mut harness, NamedKey::ArrowDown, Code::ArrowDown, spec.down_steps_for_scroll + 2);
    }
    settle_frames(&mut harness, 4);
    let (_, deep_y) = scroll_offset(&harness, spec.scroll_container_sel);
    assert!(
        deep_y > 0.0,
        "[{}] A1_REOPEN_SCROLL_IDEMPOTENCY: expected non-zero deep scroll, got {deep_y}",
        spec.component
    );

    send_key_and_pump(&mut harness, Key::Named(NamedKey::Escape), Code::Escape);
    settle_frames(&mut harness, 4);
    assert!(
        harness.query(spec.popup_sel).is_none(),
        "[{}] A1_REOPEN_SCROLL_IDEMPOTENCY: Escape must close '{}'",
        spec.component,
        spec.popup_sel
    );

    (spec.open)(&mut harness);
    settle_frames(&mut harness, 4);
    let (_, reopened_y) = scroll_offset(&harness, spec.scroll_container_sel);
    if let Some(expected_item_sel) = spec.reopen_expected_item_sel {
        assert!(
            reopened_y > 0.0,
            "[{}] A1_REOPEN_SCROLL_IDEMPOTENCY: reopened default item '{}' must scroll > 0, got {reopened_y}",
            spec.component,
            expected_item_sel
        );
        assert_item_visible_with_scroll_padding(
            &harness,
            spec.scroll_container_sel,
            expected_item_sel,
            spec.scroll_padding_y,
            2.0,
        );
    } else {
        assert!(
            reopened_y <= 1.0,
            "[{}] A1_REOPEN_SCROLL_IDEMPOTENCY: reopened list must reset scroll_y near 0, got {reopened_y}",
            spec.component
        );
        assert_item_visible_with_scroll_padding(
            &harness,
            spec.scroll_container_sel,
            spec.first_enabled_item_sel,
            spec.scroll_padding_y,
            2.0,
        );
    }

    if let Some(arrow_up_open) = spec.arrow_up_open {
        send_key_and_pump(&mut harness, Key::Named(NamedKey::Escape), Code::Escape);
        settle_frames(&mut harness, 4);
        assert!(harness.query(spec.popup_sel).is_none());

        arrow_up_open(&mut harness);
        settle_frames(&mut harness, 4);
        assert!(
            is_item_active(&harness, harness.node(spec.last_enabled_item_sel), spec.active_attr),
            "[{}] A1_REOPEN_SCROLL_IDEMPOTENCY: ArrowUp-open must activate '{}'",
            spec.component,
            spec.last_enabled_item_sel
        );
        let (_, arrow_up_y) = scroll_offset(&harness, spec.scroll_container_sel);
        assert!(
            arrow_up_y > 0.0,
            "[{}] A1_REOPEN_SCROLL_IDEMPOTENCY: ArrowUp-open must scroll to last item, got {arrow_up_y}",
            spec.component
        );
        assert_item_visible_with_scroll_padding(
            &harness,
            spec.scroll_container_sel,
            spec.last_enabled_item_sel,
            spec.scroll_padding_y,
            2.0,
        );
    }
}

/// A1_DISMISS_ESC_OUTSIDE_FOCUS_RETURN: Escape restores focus; outside pointer dismisses.
pub fn run_a1_dismiss_esc_outside_focus_return(spec: &ScrollableListSpec) {
    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut harness = mount_native_scenario(spec.app);

    (spec.open)(&mut harness);
    settle_frames(&mut harness, 4);
    assert!(harness.query(spec.popup_sel).is_some(), "[{}] popup must open", spec.component);

    send_key_and_pump(&mut harness, Key::Named(NamedKey::Escape), Code::Escape);
    settle_frames(&mut harness, 4);
    assert!(harness.query(spec.popup_sel).is_none(), "[{}] Escape must close popup", spec.component);
    assert_native_focus_id(&harness, spec.focus_return_id);

    (spec.open)(&mut harness);
    settle_frames(&mut harness, 4);
    assert!(harness.query(spec.popup_sel).is_some(), "[{}] popup must reopen", spec.component);

    let (ox, oy) = spec.outside_point;
    click_at_and_pump(&mut harness, ox, oy);
    settle_frames(&mut harness, 4);
    assert!(
        harness.query(spec.popup_sel).is_none(),
        "[{}] outside click ({ox}, {oy}) must close '{}'",
        spec.component,
        spec.popup_sel
    );
}

/// A1_DISABLED_ITEM_SKIP: keyboard navigation skips disabled items and never activates them.
pub fn run_a1_disabled_item_skip(spec: &ScrollableListSpec) {
    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut harness = mount_native_scenario(spec.app);
    (spec.open)(&mut harness);
    settle_frames(&mut harness, 4);

    let disabled_node = harness.node(spec.disabled_item_sel);
    let after_node = harness.node(spec.after_disabled_item_sel);
    let mut reached_after = false;

    for step in 0..8 {
        assert!(
            !is_item_active(&harness, disabled_node, spec.active_attr),
            "[{}] A1_DISABLED_ITEM_SKIP: disabled item '{}' activated on step {step}",
            spec.component,
            spec.disabled_item_sel
        );
        if active_item_node(&harness, spec) == Some(after_node) {
            reached_after = true;
            break;
        }
        press_key(&mut harness, NamedKey::ArrowDown, Code::ArrowDown, 1);
    }

    assert!(
        !is_item_active(&harness, disabled_node, spec.active_attr),
        "[{}] A1_DISABLED_ITEM_SKIP: disabled item '{}' must never become active",
        spec.component,
        spec.disabled_item_sel
    );
    assert!(
        reached_after,
        "[{}] A1_DISABLED_ITEM_SKIP: ArrowDown never reached '{}' past '{}'",
        spec.component,
        spec.after_disabled_item_sel,
        spec.disabled_item_sel
    );
}

/// A1_CONTROLLED_UNCONTROLLED: controlled open/value + callbacks vs uncontrolled default state.
pub fn run_a1_controlled_uncontrolled(spec: &ScrollableListSpec) {
    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let ctrl = &spec.controlled;
    let mut harness = mount_native_scenario(ctrl.app);
    settle_frames(&mut harness, 2);

    assert!(harness.query(ctrl.controlled_popup_sel).is_none());
    click_and_pump(&mut harness, ctrl.controlled_open_btn);
    settle_frames(&mut harness, 3);
    assert!(harness.query(ctrl.controlled_popup_sel).is_some());

    send_key_and_pump(&mut harness, Key::Named(NamedKey::Escape), Code::Escape);
    settle_frames(&mut harness, 3);
    let count: usize = harness
        .text_content(ctrl.controlled_change_count_sel)
        .trim()
        .parse()
        .unwrap_or_else(|err| panic!("[{}] expected integer change count: {err}", spec.component));
    assert!(count >= 1, "[{}] Escape must invoke controlled change callback", spec.component);
    assert!(harness.query(ctrl.controlled_popup_sel).is_none());

    click_and_pump(&mut harness, ctrl.controlled_open_btn);
    settle_frames(&mut harness, 3);
    assert!(harness.query(ctrl.controlled_popup_sel).is_some());
    click_and_pump(&mut harness, ctrl.controlled_close_btn);
    settle_frames(&mut harness, 3);
    assert!(harness.query(ctrl.controlled_popup_sel).is_none());

    assert!(harness.query(ctrl.uncontrolled_popup_sel).is_none());
    (ctrl.open_uncontrolled)(&mut harness);
    settle_frames(&mut harness, 3);
    assert!(harness.query(ctrl.uncontrolled_popup_sel).is_some());
    send_key_and_pump(&mut harness, Key::Named(NamedKey::Escape), Code::Escape);
    settle_frames(&mut harness, 3);
    assert!(harness.query(ctrl.uncontrolled_popup_sel).is_none());
}

/// A1_ARIA_DATA_ATTRS: WAI-ARIA roles, `aria-expanded`, `data-state`, active attr, `data-disabled`.
pub fn run_a1_aria_data_attrs(spec: &ScrollableListSpec) {
    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut harness = mount_native_scenario(spec.app);
    settle_frames(&mut harness, 2);

    if spec.trigger_has_aria_expanded {
        assert_eq!(harness.attr(spec.trigger_sel, "aria-expanded").as_deref(), Some("false"));
    }

    (spec.open)(&mut harness);
    settle_frames(&mut harness, 4);

    if spec.trigger_has_aria_expanded {
        assert_eq!(harness.attr(spec.trigger_sel, "aria-expanded").as_deref(), Some("true"));
    }
    assert_eq!(harness.attr(spec.popup_sel, "data-state").as_deref(), Some("open"));
    assert_eq!(harness.attr(spec.list_role_sel, "role").as_deref(), Some(spec.expected_list_role));
    assert_eq!(
        harness.attr(spec.first_enabled_item_sel, "role").as_deref(),
        Some(spec.expected_item_role)
    );
    assert!(harness.attr(spec.disabled_item_sel, "data-disabled").is_some());

    if active_item_node(&harness, spec).is_none() {
        press_key(&mut harness, NamedKey::ArrowDown, Code::ArrowDown, 1);
        settle_frames(&mut harness, 2);
    }
    let active_sel = active_item_selector(&harness, spec).unwrap_or_else(|| {
        panic!("[{}] A1_ARIA_DATA_ATTRS: expected an active item", spec.component)
    });
    match spec.active_attr {
        ActiveItemAttr::DataHighlighted => {
            assert!(harness.attr(&active_sel, "data-highlighted").is_some());
        }
        ActiveItemAttr::DataSelected => {
            assert!(harness.attr(&active_sel, "data-selected").is_some());
            assert_eq!(harness.attr(&active_sel, "aria-selected").as_deref(), Some("true"));
        }
    }
}

/// Declares all 8 canonical Archetype 1 (`ScrollableList`) conformance tests.
#[allow(unused_macros)]
macro_rules! declare_scrollable_list_conformance_tests {
    ($spec_fn:path) => {
        #[test]
        fn conformance_a1_scaled_scroll_padding() {
            $crate::common::conformance::scrollable_list::run_a1_scaled_scroll_padding(&$spec_fn());
        }
        #[test]
        fn conformance_a1_kbd_nav_viewport_vis() {
            $crate::common::conformance::scrollable_list::run_a1_kbd_nav_viewport_vis(&$spec_fn());
        }
        #[test]
        fn conformance_a1_scroll_left_preserve() {
            $crate::common::conformance::scrollable_list::run_a1_scroll_left_preserve(&$spec_fn());
        }
        #[test]
        fn conformance_a1_reopen_scroll_idempotency() {
            $crate::common::conformance::scrollable_list::run_a1_reopen_scroll_idempotency(
                &$spec_fn(),
            );
        }
        #[test]
        fn conformance_a1_dismiss_esc_outside_focus_return() {
            $crate::common::conformance::scrollable_list::run_a1_dismiss_esc_outside_focus_return(
                &$spec_fn(),
            );
        }
        #[test]
        fn conformance_a1_disabled_item_skip() {
            $crate::common::conformance::scrollable_list::run_a1_disabled_item_skip(&$spec_fn());
        }
        #[test]
        fn conformance_a1_controlled_uncontrolled() {
            $crate::common::conformance::scrollable_list::run_a1_controlled_uncontrolled(
                &$spec_fn(),
            );
        }
        #[test]
        fn conformance_a1_aria_data_attrs() {
            $crate::common::conformance::scrollable_list::run_a1_aria_data_attrs(&$spec_fn());
        }
    };
}

#[allow(unused_imports)]
pub(crate) use declare_scrollable_list_conformance_tests;
