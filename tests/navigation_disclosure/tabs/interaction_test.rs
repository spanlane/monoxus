use crate::common::native_fixture::*;
use crate::playground_fixtures::playground_tabs;
use dioxus::prelude::*;
use keyboard_types::{Code, Key, NamedKey};

#[test]
fn test_native_tabs_arrow_navigation_and_roving_focus() {
    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut harness = mount_native_scenario(playground_tabs::TabsPlayground);

    // Default state: #tabs-trigger-1 active, content 1 rendered, content 2 unmounted
    assert_eq!(
        harness.attr("#tabs-trigger-1", "data-state").as_deref(),
        Some("active"),
        "Trigger 1 should be active by default"
    );
    assert_eq!(
        harness.attr("#tabs-trigger-1", "tabindex").as_deref(),
        Some("0"),
        "Trigger 1 should have tabindex=0 as initial tab stop"
    );
    assert_eq!(
        harness.attr("#tabs-trigger-2", "data-state").as_deref(),
        Some("inactive"),
        "Trigger 2 should be inactive by default"
    );
    assert_eq!(
        harness.attr("#tabs-trigger-2", "tabindex").as_deref(),
        Some("-1"),
        "Trigger 2 should have tabindex=-1"
    );
    assert!(
        harness.query("#tabs-content-1").is_some(),
        "Content 1 should be mounted"
    );
    assert!(
        harness.query("#tabs-content-2").is_none(),
        "Content 2 should be unmounted"
    );

    // Initial focus on #tabs-trigger-1
    focus_node(&mut harness, "#tabs-trigger-1");
    assert_native_focus_id(&harness, "tabs-trigger-1");

    // Keyboard navigation: ArrowRight -> moves roving focus and active tab to #tabs-trigger-2
    send_key_and_pump(
        &mut harness,
        Key::Named(NamedKey::ArrowRight),
        Code::ArrowRight,
    );

    assert_eq!(
        harness.attr("#tabs-trigger-2", "data-state").as_deref(),
        Some("active"),
        "Trigger 2 should transition to active after ArrowRight"
    );
    assert_eq!(
        harness.attr("#tabs-trigger-2", "tabindex").as_deref(),
        Some("0"),
        "Trigger 2 should become current tab stop (tabindex=0)"
    );
    assert_eq!(
        harness.attr("#tabs-trigger-1", "data-state").as_deref(),
        Some("inactive"),
        "Trigger 1 should become inactive after ArrowRight"
    );
    assert_eq!(
        harness.attr("#tabs-trigger-1", "tabindex").as_deref(),
        Some("-1"),
        "Trigger 1 should have tabindex=-1"
    );
    assert!(
        harness.query("#tabs-content-2").is_some(),
        "Content 2 should mount upon active tab transition"
    );
    assert!(
        harness.query("#tabs-content-1").is_none(),
        "Content 1 should unmount upon active tab transition"
    );
    assert_native_focus_id(&harness, "tabs-trigger-2");

    // Boundary Navigation: End -> jumps to #tabs-trigger-3
    send_key_and_pump(&mut harness, Key::Named(NamedKey::End), Code::End);
    assert_eq!(
        harness.attr("#tabs-trigger-3", "data-state").as_deref(),
        Some("active"),
        "Trigger 3 should be active after End key"
    );
    assert_eq!(
        harness.attr("#tabs-trigger-3", "tabindex").as_deref(),
        Some("0")
    );
    assert!(harness.query("#tabs-content-3").is_some());
    assert!(harness.query("#tabs-content-2").is_none());
    assert_native_focus_id(&harness, "tabs-trigger-3");

    // Boundary Navigation: Home -> jumps to #tabs-trigger-1
    send_key_and_pump(&mut harness, Key::Named(NamedKey::Home), Code::Home);
    assert_eq!(
        harness.attr("#tabs-trigger-1", "data-state").as_deref(),
        Some("active"),
        "Trigger 1 should be active after Home key"
    );
    assert_eq!(
        harness.attr("#tabs-trigger-1", "tabindex").as_deref(),
        Some("0")
    );
    assert!(harness.query("#tabs-content-1").is_some());
    assert!(harness.query("#tabs-content-3").is_none());
    assert_native_focus_id(&harness, "tabs-trigger-1");

    // Navigation: ArrowLeft -> wraps to #tabs-trigger-3 (looping focus)
    send_key_and_pump(
        &mut harness,
        Key::Named(NamedKey::ArrowLeft),
        Code::ArrowLeft,
    );
    assert_eq!(
        harness.attr("#tabs-trigger-3", "data-state").as_deref(),
        Some("active"),
        "Trigger 3 should wrap around on ArrowLeft from first tab"
    );
    assert_native_focus_id(&harness, "tabs-trigger-3");
}


#[component]
fn NativeTabsManualScenario() -> Element {
    rsx! {
        monoxus_dom_navigation::tabs::TabsRoot {
            id: "tabs-vertical-manual".to_string(),
            default_value: "profile".to_string(),
            orientation: monoxus_dom_navigation::tabs::TabsOrientation::Vertical,
            activation_mode: monoxus_dom_navigation::tabs::TabsActivationMode::Manual,
            monoxus_dom_navigation::tabs::TabsList {
                id: "tabs-vert-list".to_string(),
                monoxus_dom_navigation::tabs::TabsTab {
                    id: "tabs-vert-profile".to_string(),
                    value: "profile".to_string(),
                    "Profile"
                }
                monoxus_dom_navigation::tabs::TabsTab {
                    id: "tabs-vert-notifications".to_string(),
                    value: "notifications".to_string(),
                    "Notifications"
                }
                monoxus_dom_navigation::tabs::TabsTab {
                    id: "tabs-vert-billing".to_string(),
                    value: "billing".to_string(),
                    "Billing"
                }
            }
            monoxus_dom_navigation::tabs::TabsPanel {
                id: "tabs-vert-content-profile".to_string(),
                value: "profile".to_string(),
                "Profile Settings"
            }
            monoxus_dom_navigation::tabs::TabsPanel {
                id: "tabs-vert-content-notifications".to_string(),
                value: "notifications".to_string(),
                "Notification Preferences"
            }
            monoxus_dom_navigation::tabs::TabsPanel {
                id: "tabs-vert-content-billing".to_string(),
                value: "billing".to_string(),
                "Billing & Invoices"
            }
        }
    }
}

/// Test 6: Tabs Manual Activation Mode with Space & Enter
#[test]
fn test_native_tabs_manual_activation_mode_space_and_enter() {
    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut harness = mount_native_scenario(NativeTabsManualScenario);

    // Initial state: profile active
    assert_eq!(
        harness.attr("#tabs-vert-profile", "data-state").as_deref(),
        Some("active")
    );
    assert_eq!(
        harness
            .attr("#tabs-vert-profile", "aria-selected")
            .as_deref(),
        Some("true")
    );
    assert!(harness.query("#tabs-vert-content-profile").is_some());
    assert!(harness.query("#tabs-vert-content-notifications").is_none());

    // Focus profile tab
    focus_node(&mut harness, "#tabs-vert-profile");

    // ArrowDown roves focus to notifications tab, but manual mode does NOT activate
    send_key_and_pump(
        &mut harness,
        Key::Named(NamedKey::ArrowDown),
        Code::ArrowDown,
    );
    assert_native_focus_id(&harness, "tabs-vert-notifications");
    assert_eq!(
        harness
            .attr("#tabs-vert-notifications", "data-state")
            .as_deref(),
        Some("inactive"),
        "Notifications tab must remain inactive until explicit Space/Enter in manual mode"
    );
    assert_eq!(
        harness.attr("#tabs-vert-profile", "data-state").as_deref(),
        Some("active"),
        "Profile tab must remain active"
    );

    // Press Space on focused notifications tab -> selects and activates!
    send_key_and_pump(&mut harness, Key::Character(" ".into()), Code::Space);
    assert_eq!(
        harness
            .attr("#tabs-vert-notifications", "data-state")
            .as_deref(),
        Some("active")
    );
    assert_eq!(
        harness
            .attr("#tabs-vert-notifications", "aria-selected")
            .as_deref(),
        Some("true")
    );
    assert!(harness.query("#tabs-vert-content-notifications").is_some());
    assert!(harness.query("#tabs-vert-content-profile").is_none());

    // ArrowDown to billing tab
    send_key_and_pump(
        &mut harness,
        Key::Named(NamedKey::ArrowDown),
        Code::ArrowDown,
    );
    assert_native_focus_id(&harness, "tabs-vert-billing");
    assert_eq!(
        harness.attr("#tabs-vert-billing", "data-state").as_deref(),
        Some("inactive")
    );

    // Press Enter on focused billing tab -> selects and activates!
    send_key_and_pump(&mut harness, Key::Named(NamedKey::Enter), Code::Enter);
    assert_eq!(
        harness.attr("#tabs-vert-billing", "data-state").as_deref(),
        Some("active")
    );
    assert_eq!(
        harness
            .attr("#tabs-vert-billing", "aria-selected")
            .as_deref(),
        Some("true")
    );
    assert!(harness.query("#tabs-vert-content-billing").is_some());
    assert!(harness.query("#tabs-vert-content-notifications").is_none());
}

#[component]
fn UnguardedInputTabsApp() -> Element {
    rsx! {
        monoxus_dom_navigation::tabs::TabsRoot {
            default_value: "tab1".to_string(),
            activation_mode: monoxus_dom_navigation::tabs::TabsActivationMode::Manual,
            monoxus_dom_navigation::tabs::TabsList {
                monoxus_dom_navigation::tabs::TabsTab {
                    id: "u-tab-1".to_string(),
                    value: "tab1".to_string(),
                    "Tab 1"
                }
                monoxus_dom_navigation::tabs::TabsTab {
                    id: "u-tab-2".to_string(),
                    value: "tab2".to_string(),
                    "Tab 2"
                }
            }
            monoxus_dom_navigation::tabs::TabsPanel {
                id: "u-content-1".to_string(),
                value: "tab1".to_string(),
                input {
                    id: "unguarded-tab-input",
                    r#type: "text",
                }
            }
            monoxus_dom_navigation::tabs::TabsPanel {
                id: "u-content-2".to_string(),
                value: "tab2".to_string(),
                "Panel 2"
            }
        }
    }
}

/// Test 7: Unguarded <input type="text"> Space Key in TabsPanel Does Not Switch Tabs
#[test]
fn test_native_tabs_unguarded_descendant_input_space() {
    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut harness = mount_native_scenario(UnguardedInputTabsApp);

    assert_eq!(
        harness.attr("#u-tab-1", "data-state").as_deref(),
        Some("active")
    );

    // Focus descendant input inside tab panel 1
    focus_node(&mut harness, "#unguarded-tab-input");

    // Send Space key to focused text input
    send_key_and_pump(&mut harness, Key::Character(" ".into()), Code::Space);

    // Tab 1 must STILL be active, Tab 2 must NOT activate
    assert_eq!(
        harness.attr("#u-tab-1", "data-state").as_deref(),
        Some("active"),
        "Tab 1 must stay active when typing Space in descendant input"
    );
    assert_eq!(
        harness.attr("#u-tab-2", "data-state").as_deref(),
        Some("inactive")
    );
}
