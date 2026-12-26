#![allow(dead_code)]

use monoxus::foundation::shared::ScopeHandle;
use monoxus_dom_select::select::{Select, SelectItemData};

pub fn make_fruit_items() -> Vec<SelectItemData> {
    vec![
        SelectItemData::new("apple", "Apple", false),
        SelectItemData::new("banana", "Banana", false),
        SelectItemData::new("blueberry", "Blueberry", false),
        SelectItemData::new("grapes", "Grapes", true), // disabled
        SelectItemData::new("pineapple", "Pineapple", false),
    ]
}

pub fn make_test_select(name: &'static str) -> Select {
    let scope = ScopeHandle::root("select-test").child(name);
    Select::new(scope).with_items(make_fruit_items())
}


#[cfg(feature = "native")]
pub mod native_helpers {
    use crate::common::native_fixture::*;
    use crate::playground_fixtures::playground_select;
    use dioxus::prelude::*;
    use keyboard_types::{Code, Key, NamedKey};

    #[component]
    pub fn StyledScrollableViewportSection() -> Element {
        rsx! {
            style { "{playground_select::SELECT_PLAYGROUND_CSS}" }
            playground_select::ScrollableViewportSection {}
        }
    }

    pub fn assert_native_select_active_value(
        harness: &blitz_test_harness::Harness<dioxus_native_dom::DioxusDocument>,
        expected_value: &str,
    ) {
        let option_selector = format!("[data-value='{expected_value}']");
        let expected_id = harness
            .attr(&option_selector, "id")
            .unwrap_or_else(|| panic!("Missing id for select option '{expected_value}'"));
        let active_descendant = harness.attr("[role='listbox']", "aria-activedescendant");

        assert_eq!(
            active_descendant.as_deref(),
            Some(expected_id.as_str()),
            "Expected aria-activedescendant to identify '{expected_value}', got {active_descendant:?}"
        );
    }

    pub fn assert_native_select_highlighted_value(
        harness: &blitz_test_harness::Harness<dioxus_native_dom::DioxusDocument>,
        expected_value: &str,
    ) {
        assert_native_select_active_value(harness, expected_value);

        let highlighted = harness.query_all("[role='option'][data-highlighted='true']");
        let expected_option = harness.node(&format!("[data-value='{expected_value}']"));
        assert_eq!(
            highlighted,
            vec![expected_option],
            "Expected only '{expected_value}' to remain highlighted"
        );
    }

    pub fn native_select_scroll_y(
        harness: &blitz_test_harness::Harness<dioxus_native_dom::DioxusDocument>,
        selector: &str,
    ) -> f64 {
        let node_id = harness.node(selector);
        harness
            .base()
            .get_node(node_id)
            .unwrap_or_else(|| panic!("Missing scroll node for '{selector}'"))
            .scroll_offset()
            .y
    }

    pub fn assert_native_select_reopen_highlight(
        scenario: fn() -> Element,
        trigger_selector: &str,
        expected_value: &str,
    ) {
        let mut harness = mount_native_scenario(scenario);

        for cycle in 1..=3 {
            click_and_pump(&mut harness, trigger_selector);
            advance_frame_and_pump(&mut harness, 0.02);
            advance_frame_and_pump(&mut harness, 0.02);

            assert!(
                harness.query("[role='listbox']").is_some(),
                "Listbox should mount on reopen cycle {cycle} for {expected_value}"
            );
            focus_node(&mut harness, "[role='listbox']");
            assert_native_select_active_value(&harness, expected_value);

            let highlighted = harness.query_all("[role='option'][data-highlighted='true']");
            assert_eq!(
                highlighted.len(),
                1,
                "Expected exactly one highlighted option on reopen cycle {cycle}, got {}",
                highlighted.len()
            );
            let expected_option = harness.node(&format!("[data-value='{expected_value}']"));
            assert_eq!(
                highlighted[0], expected_option,
                "Highlighted option should be '{expected_value}' on reopen cycle {cycle}"
            );

            send_key_and_pump(&mut harness, Key::Named(NamedKey::Escape), Code::Escape);
            advance_frame_and_pump(&mut harness, 0.30);
            assert!(
                harness.query("[role='listbox']").is_none(),
                "Listbox should unmount after Escape on reopen cycle {cycle}"
            );
        }
    }
}
