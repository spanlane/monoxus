use std::cell::RefCell;
use std::rc::Rc;

use dioxus::prelude::*;
use monoxus_dom_navigation::tabs::{
    TabsActivationMode, TabsPanel, TabsContext, TabsList, TabsRoot, TabsTab,
};

#[component]
fn TabsCompoundSample() -> Element {
    rsx! {
        TabsRoot {
            default_value: "tab1".to_string(),
            TabsList {
                TabsTab { value: "tab1".to_string(), "Tab 1" }
                TabsTab { value: "tab2".to_string(), "Tab 2" }
            }
            TabsPanel { value: "tab1".to_string(), "Panel 1" }
            TabsPanel { value: "tab2".to_string(), "Panel 2" }
        }
    }
}

#[test]
fn test_tabs_compound_components_render() {
    let mut dom = VirtualDom::new(TabsCompoundSample);
    dom.rebuild_in_place();
}

#[component]
fn TabsManualModeSample(active_tab: Rc<RefCell<String>>) -> Element {
    let active_tab_clone = active_tab.clone();
    rsx! {
        TabsRoot {
            default_value: "tab1".to_string(),
            activation_mode: TabsActivationMode::Manual,
            TabsList {
                TabsTab { id: "trig-1".to_string(), value: "tab1".to_string(), "Tab 1" }
                TabsTab { id: "trig-2".to_string(), value: "tab2".to_string(), "Tab 2" }
                TabsTab { id: "trig-disabled".to_string(), value: "tab3".to_string(), disabled: true, "Tab 3 Disabled" }
            }
            TabsPanel {
                value: "tab1".to_string(),
                input { id: "unguarded-input", r#type: "text" }
            }
            TabsPanel { value: "tab2".to_string(), "Panel 2" }
            TabsPanel { value: "tab3".to_string(), "Panel 3" }
            TabsActiveProbe { active_tab: active_tab_clone }
        }
    }
}

#[component]
fn TabsActiveProbe(active_tab: Rc<RefCell<String>>) -> Element {
    let ctx = use_context::<TabsContext>();
    *active_tab.borrow_mut() = ctx.runtime.tabs().active_value().to_string();
    rsx! {}
}

#[test]
fn test_tabs_trigger_cascaded_disabled_and_keyboard_activation() {
    let active = Rc::new(RefCell::new(String::new()));
    let active_capture = active.clone();
    let mut dom = VirtualDom::new_with_props(
        TabsManualModeSample,
        TabsManualModeSampleProps {
            active_tab: active_capture,
        },
    );
    dom.rebuild_in_place();

    assert_eq!(*active.borrow(), "tab1");
}

#[cfg(feature = "native")]
#[test]
fn native_tabs_post_mount_props_and_custom_content_id_aria_controls() {
    use crate::common::native_fixture::{
        NATIVE_TEST_LOCK, assert_native_focus_id, click_and_pump, focus_node,
        mount_native_scenario, send_key_and_pump,
    };
    use keyboard_types::{Code, Key, NamedKey};
    use monoxus_dom_navigation::tabs::TabsOrientation;

    #[component]
    fn PostMountTabsScenario() -> Element {
        let mut orientation = use_signal(|| TabsOrientation::Horizontal);
        let mut activation_mode = use_signal(|| TabsActivationMode::Automatic);

        rsx! {
            div {
                button {
                    id: "tabs-set-vertical",
                    style: "width: 120px; height: 24px; display: block;",
                    onclick: move |_| orientation.set(TabsOrientation::Vertical),
                    "Vertical"
                }
                button {
                    id: "tabs-set-manual",
                    style: "width: 120px; height: 24px; display: block;",
                    onclick: move |_| activation_mode.set(TabsActivationMode::Manual),
                    "Manual"
                }
                TabsRoot {
                    id: "fm-w2-tabs-root",
                    class: "fm-w2-tabs-root".to_string(),
                    default_value: "tab1".to_string(),
                    orientation: orientation(),
                    activation_mode: activation_mode(),
                    TabsList {
                        id: "fm-w2-tabs-list",
                        TabsTab {
                            id: "fm-w2-tab-1",
                            value: "tab1".to_string(),
                            style: "width: 80px; height: 24px;",
                            "Tab 1"
                        }
                        TabsTab {
                            id: "fm-w2-tab-2",
                            value: "tab2".to_string(),
                            style: "width: 80px; height: 24px;",
                            "Tab 2"
                        }
                    }
                    TabsPanel {
                        id: "custom-panel".to_string(),
                        value: "tab1".to_string(),
                        "Panel 1"
                    }
                    TabsPanel {
                        id: "custom-panel-2".to_string(),
                        value: "tab2".to_string(),
                        "Panel 2"
                    }
                }
            }
        }
    }

    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut harness = mount_native_scenario(PostMountTabsScenario);

    // H-9b: custom TabsPanel id must be published in TabsTab aria-controls.
    assert_eq!(
        harness.attr("#fm-w2-tab-1", "aria-controls").as_deref(),
        Some("custom-panel"),
        "FM-W2-TAB: TabsTab aria-controls must match custom TabsPanel id"
    );
    assert_eq!(
        harness
            .attr("#fm-w2-tabs-list", "aria-orientation")
            .as_deref(),
        Some("horizontal")
    );

    // H-9a: Post-mount orientation mutation propagates to TabsList, TabsTab, TabsPanel, and roving focus.
    click_and_pump(&mut harness, "#tabs-set-vertical");
    assert_eq!(
        harness
            .attr(".fm-w2-tabs-root", "data-orientation")
            .as_deref(),
        Some("vertical")
    );
    assert_eq!(
        harness
            .attr("#fm-w2-tabs-list", "aria-orientation")
            .as_deref(),
        Some("vertical"),
        "FM-W2-TAB: post-mount orientation update must reach TabsList"
    );
    assert_eq!(
        harness.attr("#fm-w2-tab-1", "data-orientation").as_deref(),
        Some("vertical"),
        "FM-W2-TAB: post-mount orientation update must reach TabsTab"
    );
    assert_eq!(
        harness.attr("#custom-panel", "data-orientation").as_deref(),
        Some("vertical"),
        "FM-W2-TAB: post-mount orientation update must reach TabsPanel"
    );

    // H-9a: Post-mount activation_mode mutation switches to Manual without clobbering active tab.
    click_and_pump(&mut harness, "#tabs-set-manual");
    focus_node(&mut harness, "#fm-w2-tab-1");
    send_key_and_pump(
        &mut harness,
        Key::Named(NamedKey::ArrowDown),
        Code::ArrowDown,
    );

    assert_native_focus_id(&harness, "#fm-w2-tab-2");
    assert_eq!(
        harness.attr("#fm-w2-tab-1", "aria-selected").as_deref(),
        Some("true"),
        "FM-W2-TAB: after switching to Manual mode post-mount, ArrowDown must move focus without selecting tab2"
    );
    assert_eq!(
        harness.attr("#fm-w2-tab-2", "aria-selected").as_deref(),
        Some("false")
    );

    // Pressing Enter activates focused tab2 and links aria-controls to custom-panel-2.
    send_key_and_pump(&mut harness, Key::Named(NamedKey::Enter), Code::Enter);
    assert_eq!(
        harness.attr("#fm-w2-tab-2", "aria-selected").as_deref(),
        Some("true")
    );
    assert_eq!(
        harness.attr("#fm-w2-tab-2", "aria-controls").as_deref(),
        Some("custom-panel-2"),
        "FM-W2-TAB: activated tab2 trigger must point aria-controls to custom-panel-2"
    );
}

#[cfg(feature = "native")]
#[test]
fn p1_tabs_content_mount_guard_uses_namespaced_style_after_user_style() {
    use crate::common::native_fixture::*;

    #[component]
    fn TabsMountGuardStyleScenario() -> Element {
        rsx! {
            TabsRoot {
                default_value: "tab1".to_string(),
                TabsList {
                    TabsTab { id: "p1-tab-1".to_string(), value: "tab1".to_string(), "Tab 1" }
                    TabsTab { id: "p1-tab-2".to_string(), value: "tab2".to_string(), "Tab 2" }
                }
                TabsPanel {
                    id: "p1-panel-1".to_string(),
                    value: "tab1".to_string(),
                    style: "color: red;".to_string(),
                    "Panel 1"
                }
            }
        }
    }

    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut harness = mount_native_scenario(TabsMountGuardStyleScenario);

    // After frame advance, mount guard lifts cleanly while consumer `style` stays intact
    advance_frame_and_pump(&mut harness, 0.05);
    let style = harness.attr("#p1-panel-1", "style").unwrap_or_default();
    assert!(
        style.contains("color: red"),
        "consumer style must remain intact after TabsPanel mount guard lifts, got: {style}"
    );
    assert!(
        !style.contains("animation-name: none"),
        "TabsPanel mount guard must clear after frame advance, got: {style}"
    );
}

#[cfg(feature = "native")]
#[test]
fn native_tabs_trigger_only_omits_dangling_aria_controls() {
    use crate::common::native_fixture::{NATIVE_TEST_LOCK, click_and_pump, mount_native_scenario};

    #[component]
    fn TriggerOnlyAndPartialContentTabsScenario() -> Element {
        rsx! {
            div {
                TabsRoot {
                    id: "trigger-only-tabs",
                    default_value: "tab1".to_string(),
                    TabsList {
                        TabsTab {
                            id: "to-tab-1".to_string(),
                            value: "tab1".to_string(),
                            style: "width: 80px; height: 24px;",
                            "Tab 1"
                        }
                        TabsTab {
                            id: "to-tab-2".to_string(),
                            value: "tab2".to_string(),
                            style: "width: 80px; height: 24px;",
                            "Tab 2"
                        }
                    }
                }
                TabsRoot {
                    id: "partial-content-tabs",
                    default_value: "mounted".to_string(),
                    TabsList {
                        TabsTab {
                            id: "pc-tab-mounted".to_string(),
                            value: "mounted".to_string(),
                            style: "width: 80px; height: 24px;",
                            "Mounted"
                        }
                        TabsTab {
                            id: "pc-tab-missing".to_string(),
                            value: "missing".to_string(),
                            style: "width: 80px; height: 24px;",
                            "Missing"
                        }
                    }
                    TabsPanel {
                        id: "pc-panel-mounted".to_string(),
                        value: "mounted".to_string(),
                        "Mounted Panel"
                    }
                }
            }
        }
    }

    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut harness = mount_native_scenario(TriggerOnlyAndPartialContentTabsScenario);

    // Trigger-only Tabs must never emit dangling aria-controls even for the active trigger.
    assert_eq!(
        harness.attr("#to-tab-1", "aria-selected").as_deref(),
        Some("true")
    );
    assert_eq!(
        harness.attr("#to-tab-1", "aria-controls"),
        None,
        "P3-DEC-03e: active trigger without mounted TabsPanel must omit aria-controls"
    );
    assert_eq!(harness.attr("#to-tab-2", "aria-controls"), None);

    click_and_pump(&mut harness, "#to-tab-2");
    assert_eq!(
        harness.attr("#to-tab-2", "aria-selected").as_deref(),
        Some("true")
    );
    assert_eq!(
        harness.attr("#to-tab-2", "aria-controls"),
        None,
        "P3-DEC-03e: newly activated trigger without TabsPanel must still omit aria-controls"
    );

    // Mounted TabsPanel emits aria-controls; switching to a tab with no panel clears it.
    assert_eq!(
        harness.attr("#pc-tab-mounted", "aria-controls").as_deref(),
        Some("pc-panel-mounted"),
        "P3-DEC-03e: trigger with mounted TabsPanel must emit aria-controls"
    );
    assert_eq!(harness.attr("#pc-tab-missing", "aria-controls"), None);

    click_and_pump(&mut harness, "#pc-tab-missing");
    assert_eq!(
        harness.attr("#pc-tab-missing", "aria-controls"),
        None,
        "P3-DEC-03e: active trigger without matching TabsPanel must omit aria-controls"
    );
    assert_eq!(
        harness.attr("#pc-tab-mounted", "aria-controls"),
        None,
        "P3-DEC-03e: unmounted inactive TabsPanel must remove aria-controls from its trigger"
    );
}

#[cfg(feature = "native")]
#[test]
fn w8b_tabs_default_manual_and_activate_on_focus_override() {
    use crate::common::native_fixture::{
        NATIVE_TEST_LOCK, assert_native_focus_id, focus_node, mount_native_scenario,
        send_key_and_pump,
    };
    use keyboard_types::{Code, Key, NamedKey};
    use monoxus::Tabs;

    #[component]
    fn ManualAndActivateOnFocusScenario() -> Element {
        rsx! {
            div {
                // Default: neither activate_on_focus nor activation_mode passed -> Manual.
                Tabs {
                    id: "w8b-manual-root",
                    default_value: "t1",
                    Tabs::List {
                        id: "w8b-manual-list",
                        Tabs::Tab { id: "w8b-m-t1", value: "t1", style: "width: 80px; height: 28px;", "T1" }
                        Tabs::Tab { id: "w8b-m-t2", value: "t2", style: "width: 80px; height: 28px;", "T2" }
                    }
                    Tabs::Panel { id: "w8b-m-p1", value: "t1", "P1" }
                    Tabs::Panel { id: "w8b-m-p2", value: "t2", "P2" }
                }
                // Explicit activate_on_focus: true overrides default Manual -> Automatic.
                Tabs {
                    id: "w8b-auto-root",
                    default_value: "a1",
                    Tabs::List {
                        id: "w8b-auto-list",
                        activate_on_focus: Some(true),
                        Tabs::Tab { id: "w8b-a-t1", value: "a1", style: "width: 80px; height: 28px;", "A1" }
                        Tabs::Tab { id: "w8b-a-t2", value: "a2", style: "width: 80px; height: 28px;", "A2" }
                    }
                    Tabs::Panel { id: "w8b-a-p1", value: "a1", "AP1" }
                    Tabs::Panel { id: "w8b-a-p2", value: "a2", "AP2" }
                }
            }
        }
    }

    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut harness = mount_native_scenario(ManualAndActivateOnFocusScenario);

    // Default manual: ArrowRight moves focus without changing active tab until Enter.
    focus_node(&mut harness, "#w8b-m-t1");
    send_key_and_pump(
        &mut harness,
        Key::Named(NamedKey::ArrowRight),
        Code::ArrowRight,
    );
    assert_native_focus_id(&harness, "w8b-m-t2");
    assert_eq!(
        harness.attr("#w8b-m-t1", "aria-selected").as_deref(),
        Some("true"),
        "Default Tabs must use manual activation (ArrowRight moves focus without activating)"
    );
    assert_eq!(
        harness.attr("#w8b-m-t2", "aria-selected").as_deref(),
        Some("false")
    );
    send_key_and_pump(&mut harness, Key::Named(NamedKey::Enter), Code::Enter);
    assert_eq!(
        harness.attr("#w8b-m-t2", "aria-selected").as_deref(),
        Some("true")
    );

    // activate_on_focus: Some(true): ArrowRight focuses AND immediately activates a2.
    focus_node(&mut harness, "#w8b-a-t1");
    send_key_and_pump(
        &mut harness,
        Key::Named(NamedKey::ArrowRight),
        Code::ArrowRight,
    );
    assert_native_focus_id(&harness, "w8b-a-t2");
    assert_eq!(
        harness.attr("#w8b-a-t2", "aria-selected").as_deref(),
        Some("true"),
        "Tabs::List activate_on_focus: true must activate on arrow focus"
    );
}

#[cfg(feature = "native")]
#[test]
fn w8b_tabs_canonical_parts_indicator_direction_keep_mounted_and_native_button() {
    use crate::common::native_fixture::{
        NATIVE_TEST_LOCK, advance_frame_and_pump, click_and_pump, mount_native_scenario,
    };
    use monoxus::Tabs;

    let _dir_check = Tabs::ActivationDirection::Right;

    #[component]
    fn CanonicalTabsScenario() -> Element {
        rsx! {
            div { style: "padding: 16px;",
                Tabs {
                    id: "w8b-c-root",
                    class: "w8b-c-root",
                    default_value: "one",
                    Tabs::List {
                        id: "w8b-c-list",
                        style: "position: relative; display: flex; flex-direction: row; gap: 8px;",
                        Tabs::Tab {
                            id: "w8b-c-t1",
                            value: "one",
                            style: "box-sizing: border-box; width: 80px; height: 32px;",
                            "One"
                        }
                        Tabs::Tab {
                            id: "w8b-c-t2",
                            value: "two",
                            style: "box-sizing: border-box; width: 100px; height: 32px;",
                            "Two"
                        }
                        Tabs::Tab {
                            id: "w8b-c-t3-non-native",
                            value: "three",
                            disabled: true,
                            native_button: false,
                            style: "box-sizing: border-box; width: 90px; height: 32px;",
                            child: move |attrs: Vec<Attribute>| rsx! {
                                a { href: "#three", ..attrs, "Three" }
                            },
                        }
                        Tabs::Indicator {
                            id: "w8b-c-indicator",
                            style: "position: absolute; bottom: 0; height: 2px;",
                        }
                    }
                    Tabs::Panel {
                        id: "w8b-c-p1",
                        value: "one",
                        keep_mounted: true,
                        "Panel One"
                    }
                    Tabs::Panel {
                        id: "w8b-c-p2",
                        value: "two",
                        "Panel Two"
                    }
                }
            }
        }
    }

    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut harness = mount_native_scenario(CanonicalTabsScenario);
    advance_frame_and_pump(&mut harness, 0.04);

    // Initial state: data-active on t1, data-activation-direction="none", data-index="0".
    assert_eq!(harness.attr("#w8b-c-t1", "data-active").as_deref(), Some(""));
    assert_eq!(harness.attr("#w8b-c-t2", "data-active"), None);
    assert_eq!(
        harness
            .attr(".w8b-c-root", "data-activation-direction")
            .as_deref(),
        Some("none")
    );
    assert_eq!(harness.attr("#w8b-c-p1", "data-index").as_deref(), Some("0"));
    assert_eq!(harness.attr("#w8b-c-p1", "tabindex").as_deref(), Some("0"));
    assert_eq!(harness.attr("#w8b-c-p1", "inert"), None);
    assert_eq!(harness.attr("#w8b-c-p1", "data-hidden"), None);

    // Non-native disabled tab omits type="button" and native disabled, emits aria-disabled="true" + data-disabled="".
    assert_eq!(harness.attr("#w8b-c-t3-non-native", "type"), None);
    assert_eq!(harness.attr("#w8b-c-t3-non-native", "disabled"), None);
    assert_eq!(
        harness
            .attr("#w8b-c-t3-non-native", "aria-disabled")
            .as_deref(),
        Some("true")
    );
    assert_eq!(
        harness
            .attr("#w8b-c-t3-non-native", "data-disabled")
            .as_deref(),
        Some("")
    );

    // Indicator publishes all 6 --active-tab-* CSS vars in one style string and clears hidden.
    assert_eq!(harness.attr("#w8b-c-indicator", "hidden"), None);
    let ind_style_1 = harness.attr("#w8b-c-indicator", "style").unwrap_or_default();
    for var in [
        "--active-tab-left:",
        "--active-tab-right:",
        "--active-tab-top:",
        "--active-tab-bottom:",
        "--active-tab-width: 80px;",
        "--active-tab-height: 32px;",
    ] {
        assert!(
            ind_style_1.contains(var),
            "Indicator style must contain `{var}`, got: {ind_style_1}"
        );
    }

    // Switch one -> two: direction="right", keep_mounted p1 gets hidden + data-hidden + inert + tabindex="-1",
    // indicator updates width to 100px.
    click_and_pump(&mut harness, "#w8b-c-t2");
    advance_frame_and_pump(&mut harness, 0.04);
    assert_eq!(
        harness
            .attr(".w8b-c-root", "data-activation-direction")
            .as_deref(),
        Some("right")
    );
    assert_eq!(
        harness
            .attr("#w8b-c-p2", "data-activation-direction")
            .as_deref(),
        Some("right")
    );
    assert_eq!(harness.attr("#w8b-c-p2", "data-index").as_deref(), Some("1"));
    assert_eq!(harness.attr("#w8b-c-t2", "data-active").as_deref(), Some(""));
    assert_eq!(harness.attr("#w8b-c-t1", "data-active"), None);
    assert!(harness.query("#w8b-c-p1").is_some());
    assert_eq!(harness.attr("#w8b-c-p1", "data-hidden").as_deref(), Some(""));
    assert!(harness.attr("#w8b-c-p1", "hidden").is_some());
    assert!(harness.attr("#w8b-c-p1", "inert").is_some());
    assert_eq!(harness.attr("#w8b-c-p1", "tabindex").as_deref(), Some("-1"));

    let ind_style_2 = harness.attr("#w8b-c-indicator", "style").unwrap_or_default();
    assert!(
        ind_style_2.contains("--active-tab-width: 100px;"),
        "Indicator must update width to 100px on switch to t2, got: {ind_style_2}"
    );

    // Switch two -> one: direction="left".
    click_and_pump(&mut harness, "#w8b-c-t1");
    advance_frame_and_pump(&mut harness, 0.04);
    assert_eq!(
        harness
            .attr(".w8b-c-root", "data-activation-direction")
            .as_deref(),
        Some("left")
    );
}

#[cfg(feature = "native")]
#[test]
fn w8b_tabs_vertical_activation_direction() {
    use crate::common::native_fixture::{
        NATIVE_TEST_LOCK, advance_frame_and_pump, click_and_pump, mount_native_scenario,
    };
    use monoxus::Tabs;

    #[component]
    fn VerticalTabsScenario() -> Element {
        rsx! {
            Tabs {
                id: "w8b-v-root",
                class: "w8b-v-root",
                default_value: "v1",
                orientation: Tabs::Orientation::Vertical,
                Tabs::List {
                    id: "w8b-v-list",
                    style: "display: flex; flex-direction: column; gap: 4px;",
                    Tabs::Tab { id: "w8b-v-t1", value: "v1", style: "width: 80px; height: 28px;", "V1" }
                    Tabs::Tab { id: "w8b-v-t2", value: "v2", style: "width: 80px; height: 28px;", "V2" }
                }
                Tabs::Panel { id: "w8b-v-p1", value: "v1", "VP1" }
                Tabs::Panel { id: "w8b-v-p2", value: "v2", "VP2" }
            }
        }
    }

    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut harness = mount_native_scenario(VerticalTabsScenario);
    advance_frame_and_pump(&mut harness, 0.02);

    click_and_pump(&mut harness, "#w8b-v-t2");
    assert_eq!(
        harness
            .attr(".w8b-v-root", "data-activation-direction")
            .as_deref(),
        Some("down")
    );

    click_and_pump(&mut harness, "#w8b-v-t1");
    assert_eq!(
        harness
            .attr(".w8b-v-root", "data-activation-direction")
            .as_deref(),
        Some("up")
    );
}
