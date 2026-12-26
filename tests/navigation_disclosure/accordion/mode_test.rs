use monoxus::foundation::shared::ScopeHandle;
use monoxus_dom_navigation::accordion::{Accordion, AccordionMode};

#[test]
fn accordion_single_non_collapsible_mode() {
    let scope = ScopeHandle::root("accordion-test").child("single-non-collapsible");
    let mut accordion =
        Accordion::new(scope, AccordionMode::Single { collapsible: false }).with_value("item-1");

    assert!(accordion.is_open("item-1"));
    assert!(!accordion.is_open("item-2"));

    // Item 1 trigger attributes (open in single non-collapsible)
    let trigger_1 = accordion.trigger("item-1", false);
    assert_eq!(trigger_1.aria_expanded(), "true");
    assert_eq!(trigger_1.aria_disabled(), Some("true")); // DEC-P3.4-004 & BI-P3.4-005
    assert_eq!(trigger_1.tabindex(), 0);
    assert_eq!(trigger_1.data_state_str(), "open");

    // Item 2 trigger attributes (closed)
    let trigger_2 = accordion.trigger("item-2", false);
    assert_eq!(trigger_2.aria_expanded(), "false");
    assert_eq!(trigger_2.aria_disabled(), None);
    assert_eq!(trigger_2.tabindex(), -1);
    assert_eq!(trigger_2.data_state_str(), "closed");

    // Toggling already-open item in non-collapsible mode is a NO-OP
    assert!(!accordion.toggle_item("item-1"));
    assert!(accordion.is_open("item-1"));

    // Toggling closed item opens it and closes item-1
    assert!(accordion.toggle_item("item-2"));
    assert!(!accordion.is_open("item-1"));
    assert!(accordion.is_open("item-2"));
    assert_eq!(accordion.current_tab_stop(), "item-2");

    let trigger_2_now_open = accordion.trigger("item-2", false);
    assert_eq!(trigger_2_now_open.aria_expanded(), "true");
    assert_eq!(trigger_2_now_open.aria_disabled(), Some("true"));
}

#[test]
fn accordion_single_collapsible_mode() {
    let scope = ScopeHandle::root("accordion-test").child("single-collapsible");
    let mut accordion =
        Accordion::new(scope, AccordionMode::Single { collapsible: true }).with_value("item-1");

    assert!(accordion.is_open("item-1"));
    let trigger_1 = accordion.trigger("item-1", false);
    assert_eq!(trigger_1.aria_disabled(), None); // Collapsible: trigger is not aria-disabled

    // Toggling open item collapses it
    assert!(accordion.toggle_item("item-1"));
    assert!(!accordion.is_open("item-1"));
    assert!(accordion.active_values().is_empty());

    let trigger_1_closed = accordion.trigger("item-1", false);
    assert_eq!(trigger_1_closed.aria_expanded(), "false");
    assert_eq!(trigger_1_closed.aria_disabled(), None);
}

#[test]
fn accordion_multiple_mode() {
    let scope = ScopeHandle::root("accordion-test").child("multiple");
    let mut accordion =
        Accordion::new(scope, AccordionMode::Multiple).with_values(vec!["item-1".to_string()]);

    assert!(accordion.is_open("item-1"));
    assert!(!accordion.is_open("item-2"));

    // Open item-2 simultaneously
    assert!(accordion.toggle_item("item-2"));
    assert!(accordion.is_open("item-1"));
    assert!(accordion.is_open("item-2"));
    assert_eq!(accordion.active_values(), &["item-1", "item-2"]);

    // Close item-1 while item-2 stays open
    assert!(accordion.toggle_item("item-1"));
    assert!(!accordion.is_open("item-1"));
    assert!(accordion.is_open("item-2"));
    assert_eq!(accordion.active_values(), &["item-2"]);
}


#[cfg(feature = "native")]
mod native_mode_tests {
    use crate::common::native_fixture::*;
    use crate::playground_fixtures::playground_accordion;
    use keyboard_types::{Code, Key, NamedKey};

    #[test]
    fn test_native_accordion_single_and_multiple_expansion() {
        let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        // -------------------------------------------------------------------------
        // 1. Single Collapsible Mode: Mutual Exclusion
        // -------------------------------------------------------------------------
        let mut single_harness = mount_native_scenario(playground_accordion::SingleCollapsibleSection);

        // Initial state: closed
        assert_eq!(
            single_harness
                .attr("#accordion-trigger-1", "data-state")
                .as_deref(),
            Some("closed")
        );
        assert_eq!(
            single_harness
                .attr("#accordion-content-1", "data-state")
                .as_deref(),
            Some("closed")
        );

        // Click item 1 -> opens item 1
        click_and_pump(&mut single_harness, "#accordion-trigger-1");
        assert_eq!(
            single_harness
                .attr("#accordion-trigger-1", "data-state")
                .as_deref(),
            Some("open"),
            "Item 1 trigger should be open after click"
        );
        assert_eq!(
            single_harness
                .attr("#accordion-content-1", "data-state")
                .as_deref(),
            Some("open"),
            "Item 1 content should be open after click"
        );
        assert_rect_non_empty(&single_harness, "#accordion-content-1");

        // Click item 2 -> opens item 2 and closes item 1 (mutual exclusion)
        click_and_pump(&mut single_harness, "#accordion-trigger-2");
        assert_eq!(
            single_harness
                .attr("#accordion-trigger-2", "data-state")
                .as_deref(),
            Some("open"),
            "Item 2 trigger should be open after click"
        );
        assert_eq!(
            single_harness
                .attr("#accordion-content-2", "data-state")
                .as_deref(),
            Some("open"),
            "Item 2 content should be open after click"
        );
        assert_rect_non_empty(&single_harness, "#accordion-content-2");

        assert_eq!(
            single_harness
                .attr("#accordion-trigger-1", "data-state")
                .as_deref(),
            Some("closed"),
            "Item 1 trigger should close when item 2 opens in single mode"
        );
        assert_eq!(
            single_harness
                .attr("#accordion-content-1", "data-state")
                .as_deref(),
            Some("closed"),
            "Item 1 content should close when item 2 opens in single mode"
        );

        // -------------------------------------------------------------------------
        // 2. Multiple Selection Mode: Simultaneous Expansion
        // -------------------------------------------------------------------------
        let mut multi_harness = mount_native_scenario(playground_accordion::MultipleAccordionSection);

        // Initial state: closed
        assert_eq!(
            multi_harness
                .attr("#accordion-trigger-1", "data-state")
                .as_deref(),
            Some("closed")
        );
        assert_eq!(
            multi_harness
                .attr("#accordion-trigger-2", "data-state")
                .as_deref(),
            Some("closed")
        );

        // Click item 1 -> opens item 1
        click_and_pump(&mut multi_harness, "#accordion-trigger-1");
        assert_eq!(
            multi_harness
                .attr("#accordion-trigger-1", "data-state")
                .as_deref(),
            Some("open"),
            "Item 1 trigger should be open"
        );
        assert_eq!(
            multi_harness
                .attr("#accordion-content-1", "data-state")
                .as_deref(),
            Some("open"),
            "Item 1 content should be open"
        );

        // Click item 2 -> opens item 2 while keeping item 1 open
        click_and_pump(&mut multi_harness, "#accordion-trigger-2");
        assert_eq!(
            multi_harness
                .attr("#accordion-trigger-1", "data-state")
                .as_deref(),
            Some("open"),
            "Item 1 trigger must stay open in multiple mode"
        );
        assert_eq!(
            multi_harness
                .attr("#accordion-content-1", "data-state")
                .as_deref(),
            Some("open"),
            "Item 1 content must stay open in multiple mode"
        );
        assert_eq!(
            multi_harness
                .attr("#accordion-trigger-2", "data-state")
                .as_deref(),
            Some("open"),
            "Item 2 trigger must be open in multiple mode"
        );
        assert_eq!(
            multi_harness
                .attr("#accordion-content-2", "data-state")
                .as_deref(),
            Some("open"),
            "Item 2 content must be open in multiple mode"
        );
        assert_rect_non_empty(&multi_harness, "#accordion-content-1");
        assert_rect_non_empty(&multi_harness, "#accordion-content-2");
    }

    /// Test 3: Tabs Arrow Navigation and Roving Focus
    ///
    /// Verifies default active tab, keyboard navigation via ArrowRight / ArrowLeft,
    /// roving tabindex and focus ownership, automatic tab selection, and boundary
    /// navigation (Home / End).

    #[test]
    fn test_native_accordion_roving_and_enter_space_toggle() {
        let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let mut harness = mount_native_scenario(playground_accordion::SingleCollapsibleSection);

        // Initial state: Item 1 closed
        assert_eq!(
            harness
                .attr("#accordion-trigger-1", "data-state")
                .as_deref(),
            Some("closed")
        );

        // Focus Item 1 and press Enter -> opens Item 1
        focus_node(&mut harness, "#accordion-trigger-1");
        send_key_and_pump(&mut harness, Key::Named(NamedKey::Enter), Code::Enter);
        assert_eq!(
            harness
                .attr("#accordion-trigger-1", "data-state")
                .as_deref(),
            Some("open")
        );

        // ArrowDown roves focus to Item 2
        send_key_and_pump(
            &mut harness,
            Key::Named(NamedKey::ArrowDown),
            Code::ArrowDown,
        );
        assert_native_focus_id(&harness, "accordion-trigger-2");

        // Space on Item 2 -> opens Item 2, closes Item 1 in single mode
        send_key_and_pump(&mut harness, Key::Character(" ".into()), Code::Space);
        assert_eq!(
            harness
                .attr("#accordion-trigger-2", "data-state")
                .as_deref(),
            Some("open")
        );
        assert_eq!(
            harness
                .attr("#accordion-trigger-1", "data-state")
                .as_deref(),
            Some("closed")
        );

        // Space again on Item 2 -> collapses Item 2 (collapsible: true, zero double-fire)
        send_key_and_pump(&mut harness, Key::Character(" ".into()), Code::Space);
        assert_eq!(
            harness
                .attr("#accordion-trigger-2", "data-state")
                .as_deref(),
            Some("closed")
        );
    }

}
