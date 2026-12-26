#![allow(unused_imports)]

use std::{cell::RefCell, rc::Rc};

use crate::common::native_fixture::*;
use dioxus::prelude::*;
use keyboard_types::{Code, Key, NamedKey};
use monoxus::foundation::shared::Direction;
use monoxus_dom_menus::menu::*;
use monoxus_dom_menus::menubar::{Menubar, MenubarRoot, MenubarRuntimeContext};

use super::fixtures::NativeMenubarScenario;

#[component]
fn NativeMenubarReactiveCallbackAndCustomIdScenario() -> Element {
    let mut use_cb2 = use_signal(|| false);
    let mut cb1_log = use_signal(Vec::<String>::new);
    let mut cb2_log = use_signal(Vec::<String>::new);
    let mut mount_sub = use_signal(|| true);

    let on_change = if use_cb2() {
        EventHandler::new(move |val: String| cb2_log.write().push(val))
    } else {
        EventHandler::new(move |val: String| cb1_log.write().push(val))
    };

    #[component]
    fn SubcontentsProbe() -> Element {
        use monoxus_dom_menus::menu::MenuRootContext;
        let root = use_context::<MenuRootContext>();
        let joined = root.root_surface.child_subcontents.read().join(",");
        rsx! {
            span { id: "w1-mb-subcontents", "{joined}" }
        }
    }

    rsx! {
        div { style: "padding: 24px;",
            button {
                id: "w1-mb-swap-cb",
                r#type: "button",
                style: "width: 90px; height: 24px;",
                onclick: move |_| use_cb2.set(true),
                "Swap CB"
            }
            span { id: "w1-mb-cb1", "{cb1_log.read().join(\",\")}" }
            span { id: "w1-mb-cb2", "{cb2_log.read().join(\",\")}" }

            MenubarRoot {
                id: Some("w1-custom-menubar-root".to_string()),
                on_value_change: on_change,
                style: "display: flex; gap: 8px;",
                MenuRoot {
                    SubcontentsProbe {}
                    MenuTrigger {
                        id: "w1-mb-trig-file",
                        style: "width: 60px; height: 28px;",
                        "File"
                    }
                    MenuPopup {
                        id: "w1-mb-content-file",
                        button {
                            id: "w1-mb-unmount-sub",
                            r#type: "button",
                            style: "width: 110px; height: 24px;",
                            onclick: move |_| mount_sub.set(false),
                            "Unmount Sub"
                        }
                        MenuItem { id: "w1-mb-file-new", "New" }
                        if mount_sub() {
                            MenuSubmenuRoot {
                                default_open: true,
                                MenuSubmenuTrigger {
                                    id: "w1-mb-sub-trig",
                                    "More"
                                }
                                MenuPopup {
                                    id: "w1-custom-mb-sub-drop",
                                    MenuItem { id: "w1-mb-sub-item", "Sub Item" }
                                }
                            }
                        }
                    }
                }
                MenuRoot {
                    MenuTrigger {
                        id: "w1-mb-trig-edit",
                        style: "width: 60px; height: 28px;",
                        "Edit"
                    }
                    MenuPopup {
                        id: "w1-mb-content-edit",
                        MenuItem { id: "w1-mb-edit-undo", "Undo" }
                    }
                }
            }
        }
    }
}

#[test]
fn fm_w1_ctx_menubar_post_mount_on_value_change_and_custom_id_dom_order() {
    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut harness = mount_native_scenario(NativeMenubarReactiveCallbackAndCustomIdScenario);
    advance_frame_and_pump(&mut harness, 0.02);

    // H-6: Swap on_value_change post-mount before interacting
    click_and_pump(&mut harness, "#w1-mb-swap-cb");

    // Open File menu -> cb2 fires (not stale cb1)
    click_and_pump(&mut harness, "#w1-mb-trig-file");
    advance_frame_and_pump(&mut harness, 0.02);
    assert_eq!(harness.text_content("#w1-mb-cb1"), "");
    let cb2_first = harness.text_content("#w1-mb-cb2");
    assert!(!cb2_first.is_empty(), "expected cb2 to log opened menu value");

    // H-6: ArrowRight with custom MenubarRoot id queries live DOM order and switches to Edit
    send_key_and_pump(
        &mut harness,
        Key::Named(NamedKey::ArrowRight),
        Code::ArrowRight,
    );
    advance_frame_and_pump(&mut harness, 0.02);
    assert!(harness.query("#w1-mb-content-edit").is_some());
    assert_eq!(harness.text_content("#w1-mb-cb1"), "");
    let cb2_second = harness.text_content("#w1-mb-cb2");
    let parts: Vec<&str> = cb2_second.split(',').collect();
    assert_eq!(parts.len(), 2, "expected 2 menu values in cb2, got: {cb2_second}");
    assert_ne!(parts[0], parts[1]);
}

#[test]
fn fm_w1_guard_menubar_ime_trigger_and_submenu_custom_id_drop_cleanup() {
    use blitz_traits::events::{BlitzKeyEvent, KeyState, UiEvent};
    use keyboard_types::{Location, Modifiers};

    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut harness = mount_native_scenario(NativeMenubarReactiveCallbackAndCustomIdScenario);
    advance_frame_and_pump(&mut harness, 0.02);

    // M-1: IME composing Enter & ArrowDown on MenuTrigger must NOT open menu
    focus_node(&mut harness, "#w1-mb-trig-file");
    for (key, code) in [
        (Key::Named(NamedKey::Enter), Code::Enter),
        (Key::Named(NamedKey::ArrowDown), Code::ArrowDown),
    ] {
        let down = BlitzKeyEvent {
            key: key.clone(),
            code,
            modifiers: Modifiers::default(),
            location: Location::Standard,
            is_auto_repeating: false,
            is_composing: true,
            state: KeyState::Pressed,
            text: None,
        };
        let up = BlitzKeyEvent {
            key,
            code,
            modifiers: Modifiers::default(),
            location: Location::Standard,
            is_auto_repeating: false,
            is_composing: true,
            state: KeyState::Released,
            text: None,
        };
        harness.dispatch(UiEvent::untimed(blitz_traits::events::UiEventData::KeyDown(down)));
        harness.dispatch(UiEvent::untimed(blitz_traits::events::UiEventData::KeyUp(up)));
        drain_polls_and_resolve(&mut harness);
        advance_frame_and_pump(&mut harness, 0.02);
        assert!(
            harness.query("#w1-mb-content-file").is_none(),
            "M-1: IME composing key on MenuTrigger must NOT open menu"
        );
    }

    // M-6: Open File menu -> custom MenuPopup id registers in parent child_subcontents
    click_and_pump(&mut harness, "#w1-mb-trig-file");
    advance_frame_and_pump(&mut harness, 0.02);
    assert!(
        harness
            .text_content("#w1-mb-subcontents")
            .contains("w1-custom-mb-sub-drop"),
        "Expected custom submenu content id in parent child_subcontents"
    );

    // Unmount MenuSubmenuRoot while open -> use_drop must unregister live custom content_id
    click_and_pump(&mut harness, "#w1-mb-unmount-sub");
    advance_frame_and_pump(&mut harness, 0.02);
    assert!(
        !harness
            .text_content("#w1-mb-subcontents")
            .contains("w1-custom-mb-sub-drop"),
        "M-6: Dropping MenuSubmenuRoot must unregister live custom surface.content_id, left: {}",
        harness.text_content("#w1-mb-subcontents")
    );
}

#[component]
fn NativeMenubarReactiveIndicatorScenario() -> Element {
    let mut disabled_flag = use_signal(|| false);
    let mut swap_cb = use_signal(|| false);
    let mut cb_log1 = use_signal(Vec::<String>::new);
    let mut cb_log2 = use_signal(Vec::<String>::new);
    let mut cb_vals = use_signal(|| vec!["wrap".to_string()]);
    let mut radio_log1 = use_signal(Vec::<String>::new);
    let mut radio_log2 = use_signal(Vec::<String>::new);

    let cb_on_change = if swap_cb() {
        EventHandler::new(move |vals: Vec<String>| cb_log2.write().push(vals.join("+")))
    } else {
        EventHandler::new(move |vals: Vec<String>| cb_log1.write().push(vals.join("+")))
    };
    let radio_on_change = if swap_cb() {
        EventHandler::new(move |val: String| radio_log2.write().push(val))
    } else {
        EventHandler::new(move |val: String| radio_log1.write().push(val))
    };

    rsx! {
        div { style: "padding: 20px;",
            span { id: "mb-d6-cbg-log1", "{cb_log1.read().join(\",\")}" }
            span { id: "mb-d6-cbg-log2", "{cb_log2.read().join(\",\")}" }
            span { id: "mb-d6-rg-log1", "{radio_log1.read().join(\",\")}" }
            span { id: "mb-d6-rg-log2", "{radio_log2.read().join(\",\")}" }

            MenubarRoot {
                MenuRoot {
                    default_open: true,
                    MenuTrigger { id: "mb-d6-trig", "View" }
                    MenuPopup {
                        id: "mb-d6-content",
                        button {
                            id: "mb-d6-toggle-disabled",
                            r#type: "button",
                            onclick: move |_| disabled_flag.toggle(),
                            "Toggle Disabled"
                        }
                        button {
                            id: "mb-d6-swap-cb",
                            r#type: "button",
                            onclick: move |_| swap_cb.set(true),
                            "Swap Callbacks"
                        }
                        MenuCheckboxItem {
                            id: "mb-d6-tri",
                            default_checked: CheckedState::Indeterminate,
                            disabled: disabled_flag(),
                            close_on_select: false,
                            MenuCheckboxItemIndicator { id: "mb-d6-tri-ind", "*" }
                            "Minimap"
                        }
                        MenuGroup {
                            MenuCheckboxItem {
                                id: "mb-d6-wrap",
                                checked: Some(CheckedState::from(cb_vals.read().iter().any(|v| v == "wrap"))),
                                disabled: disabled_flag(),
                                on_checked_change: move |next: CheckedState| {
                                    let mut vals = cb_vals.read().clone();
                                    if matches!(next, CheckedState::Checked) {
                                        if !vals.iter().any(|v| v == "wrap") {
                                            vals.push("wrap".to_string());
                                        }
                                    } else {
                                        vals.retain(|v| v != "wrap");
                                    }
                                    cb_vals.set(vals.clone());
                                    cb_on_change.call(vals);
                                },
                                close_on_select: false,
                                MenuCheckboxItemIndicator { id: "mb-d6-wrap-ind", "✓" }
                                "Word Wrap"
                            }
                            MenuCheckboxItem {
                                id: "mb-d6-status",
                                checked: Some(CheckedState::from(cb_vals.read().iter().any(|v| v == "status"))),
                                disabled: disabled_flag(),
                                on_checked_change: move |next: CheckedState| {
                                    let mut vals = cb_vals.read().clone();
                                    if matches!(next, CheckedState::Checked) {
                                        if !vals.iter().any(|v| v == "status") {
                                            vals.push("status".to_string());
                                        }
                                    } else {
                                        vals.retain(|v| v != "status");
                                    }
                                    cb_vals.set(vals.clone());
                                    cb_on_change.call(vals);
                                },
                                close_on_select: false,
                                MenuCheckboxItemIndicator {
                                    id: "mb-d6-status-ind",
                                    force_mount: true,
                                    "✓"
                                }
                                "Status Bar"
                            }
                        }
                        MenuRadioGroup {
                            default_value: Some("tabs".to_string()),
                            on_value_change: Some(radio_on_change),
                            MenuRadioItem {
                                id: "mb-d6-r-tabs",
                                value: "tabs".to_string(),
                                disabled: disabled_flag(),
                                close_on_select: false,
                                MenuRadioItemIndicator { id: "mb-d6-r-tabs-ind", "●" }
                                "Tabs"
                            }
                            MenuRadioItem {
                                id: "mb-d6-r-spaces",
                                value: "spaces".to_string(),
                                close_on_select: false,
                                MenuRadioItemIndicator {
                                    id: "mb-d6-r-spaces-ind",
                                    force_mount: true,
                                    "●"
                                }
                                "Spaces"
                            }
                        }
                    }
                }
            }
        }
    }
}

#[test]
fn fm_w3_d6_menubar_reactive_item_indicator_and_group_callbacks() {
    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut harness = mount_native_scenario(NativeMenubarReactiveIndicatorScenario);
    advance_frame_and_pump(&mut harness, 0.02);

    // Standalone tri-state CheckboxItem
    assert_eq!(
        harness.attr("#mb-d6-tri-ind", "data-state").as_deref(),
        Some("indeterminate")
    );
    click_and_pump(&mut harness, "#mb-d6-tri");
    assert_eq!(
        harness.attr("#mb-d6-tri-ind", "data-state").as_deref(),
        Some("checked")
    );
    click_and_pump(&mut harness, "#mb-d6-tri");
    assert!(harness.query("#mb-d6-tri-ind").is_none());
    click_and_pump(&mut harness, "#mb-d6-tri");
    assert_eq!(
        harness.attr("#mb-d6-tri-ind", "data-state").as_deref(),
        Some("checked")
    );

    // Swap callbacks post-mount then exercise CheckboxGroup & RadioGroup
    click_and_pump(&mut harness, "#mb-d6-swap-cb");
    click_and_pump(&mut harness, "#mb-d6-wrap");
    assert!(harness.query("#mb-d6-wrap-ind").is_none());
    click_and_pump(&mut harness, "#mb-d6-status");
    assert_eq!(
        harness.attr("#mb-d6-status-ind", "data-state").as_deref(),
        Some("checked")
    );
    assert_eq!(harness.text_content("#mb-d6-cbg-log1"), "");
    assert_eq!(harness.text_content("#mb-d6-cbg-log2"), ",status");

    click_and_pump(&mut harness, "#mb-d6-r-spaces");
    assert!(harness.query("#mb-d6-r-tabs-ind").is_none());
    assert_eq!(
        harness.attr("#mb-d6-r-spaces-ind", "data-state").as_deref(),
        Some("checked")
    );
    assert_eq!(harness.text_content("#mb-d6-rg-log1"), "");
    assert_eq!(harness.text_content("#mb-d6-rg-log2"), "spaces");

    // Dynamic disabled propagation
    click_and_pump(&mut harness, "#mb-d6-r-tabs");
    assert!(harness.query("#mb-d6-r-tabs-ind").is_some());
    click_and_pump(&mut harness, "#mb-d6-toggle-disabled");
    assert_eq!(
        harness.attr("#mb-d6-tri-ind", "data-disabled").as_deref(),
        Some("")
    );
    assert_eq!(
        harness
            .attr("#mb-d6-status-ind", "data-disabled")
            .as_deref(),
        Some("")
    );
    assert_eq!(
        harness
            .attr("#mb-d6-r-tabs-ind", "data-disabled")
            .as_deref(),
        Some("")
    );
}

#[test]
fn p4_dec_03_menubar_window_blur_policy() {
    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());

    #[component]
    fn MenubarBlurScenario(dismiss_on_window_blur: bool) -> Element {
        rsx! {
            div { style: "padding: 40px;",
                MenubarRoot {
                    dismiss_on_window_blur,
                    MenuRoot {
                        default_open: true,
                        MenuTrigger {
                            id: "p4-mb-trigger",
                            style: "width: 80px; height: 28px;",
                            "File"
                        }
                        MenuPortal {
                            MenuPositioner { MenuPopup {
                                id: "p4-mb-content",
                                style: "width: 160px; background: white;",
                                MenuItem { id: "p4-mb-item-1", "New Tab" }
                            } }
                        }
                    }
                }
            }
        }
    }

    // Default `dismiss_on_window_blur = false` stays open on window blur.
    let mut harness = mount_native_scenario_with_props(
        MenubarBlurScenario,
        MenubarBlurScenarioProps {
            dismiss_on_window_blur: false,
        },
    );
    advance_frame_and_pump(&mut harness, 0.02);
    assert_eq!(
        harness.attr("#p4-mb-trigger", "data-state").as_deref(),
        Some("open")
    );
    oxidase::dom::document().dispatch_window_blur();
    drain_polls_and_resolve(&mut harness);
    assert_eq!(
        harness.attr("#p4-mb-trigger", "data-state").as_deref(),
        Some("open"),
        "Default MenubarRoot (dismiss_on_window_blur = false) must stay open on window blur"
    );

    // Opt-in `dismiss_on_window_blur = true` closes on window blur.
    let mut harness_opt_in = mount_native_scenario_with_props(
        MenubarBlurScenario,
        MenubarBlurScenarioProps {
            dismiss_on_window_blur: true,
        },
    );
    advance_frame_and_pump(&mut harness_opt_in, 0.02);
    assert_eq!(
        harness_opt_in
            .attr("#p4-mb-trigger", "data-state")
            .as_deref(),
        Some("open")
    );
    oxidase::dom::document().dispatch_window_blur();
    drain_polls_and_resolve(&mut harness_opt_in);
    advance_frame_and_pump(&mut harness_opt_in, 0.02);
    assert_eq!(
        harness_opt_in
            .attr("#p4-mb-trigger", "data-state")
            .as_deref(),
        Some("closed"),
        "MenubarRoot with dismiss_on_window_blur = true must close on window blur"
    );
}

#[test]
fn wave6c_menubar_base_ui_composition_modal_instant_and_attrs() {
    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());

    #[component]
    fn BaseUiMenubarScenario() -> Element {
        let mut file_open_events = use_signal(Vec::<bool>::new);
        let open_log: String = file_open_events
            .read()
            .iter()
            .map(|b| if *b { "1" } else { "0" })
            .collect::<Vec<_>>()
            .join(",");

        rsx! {
            div {
                style: "padding: 24px 24px 24px 220px;",
                monoxus::Menubar {
                    id: "w6c-mb-root",
                    style: "display: flex; gap: 8px;",
                    monoxus::Menu {
                        on_open_change: move |open: bool| {
                            file_open_events.write().push(open);
                        },
                        monoxus::Menu::Trigger {
                            id: "w6c-trig-file",
                            style: "box-sizing: border-box; width: 64px; height: 28px;",
                            "File"
                        }
                        monoxus::Menu::Portal {
                            monoxus::Menu::Positioner {
                                id: "w6c-pos-file",
                                monoxus::Menu::Popup {
                                    id: "w6c-popup-file",
                                    style: "width: 160px; padding: 4px; background: white;",
                                    monoxus::Menu::Item { id: "w6c-file-new", "New" }
                                    monoxus::Menu::Item { id: "w6c-file-open", "Open" }
                                }
                            }
                        }
                    }
                    monoxus::Menu {
                        monoxus::Menu::Trigger {
                            id: "w6c-trig-edit",
                            style: "box-sizing: border-box; width: 64px; height: 28px;",
                            "Edit"
                        }
                        monoxus::Menu::Portal {
                            monoxus::Menu::Positioner {
                                id: "w6c-pos-edit",
                                monoxus::Menu::Popup {
                                    id: "w6c-popup-edit",
                                    style: "width: 160px; padding: 4px; background: white;",
                                    monoxus::Menu::Item { id: "w6c-edit-cut", "Cut" }
                                    monoxus::Menu::Item { id: "w6c-edit-copy", "Copy" }
                                }
                            }
                        }
                    }
                    monoxus::Menu {
                        disabled: true,
                        monoxus::Menu::Trigger {
                            id: "w6c-trig-help",
                            style: "box-sizing: border-box; width: 64px; height: 28px;",
                            "Help"
                        }
                        monoxus::Menu::Portal {
                            monoxus::Menu::Positioner {
                                id: "w6c-pos-help",
                                monoxus::Menu::Popup {
                                    id: "w6c-popup-help",
                                    monoxus::Menu::Item { id: "w6c-help-about", "About" }
                                }
                            }
                        }
                    }
                }
                div {
                    id: "w6c-open-log",
                    "{open_log}"
                }
            }
        }
    }

    let mut harness = mount_native_scenario(BaseUiMenubarScenario);
    advance_frame_and_pump(&mut harness, 0.02);

    // Custom id preservation & default Base UI root attrs
    assert!(harness.query("#w6c-mb-root").is_some());
    assert_eq!(
        harness.attr("#w6c-mb-root", "role").as_deref(),
        Some("menubar")
    );
    assert_eq!(
        harness.attr("#w6c-mb-root", "aria-orientation").as_deref(),
        Some("horizontal")
    );
    assert_eq!(
        harness.attr("#w6c-mb-root", "data-orientation").as_deref(),
        Some("horizontal")
    );
    assert_eq!(
        harness.attr("#w6c-mb-root", "data-modal").as_deref(),
        Some("")
    );
    assert_eq!(harness.attr("#w6c-mb-root", "data-has-submenu-open"), None);
    assert_eq!(harness.attr("#w6c-mb-root", "data-disabled"), None);

    // <Menu disabled: true> disables its trigger without oscillating
    assert_eq!(
        harness.attr("#w6c-trig-help", "data-disabled").as_deref(),
        Some("")
    );
    assert_eq!(
        harness.attr("#w6c-trig-help", "tabindex").as_deref(),
        Some("-1")
    );
    click_and_pump(&mut harness, "#w6c-trig-help");
    assert!(harness.query("#w6c-popup-help").is_none());

    // Fresh open File: data-has-submenu-open, data-popup-open, data-pressed, align=start, side=bottom, NO data-instant
    click_without_frame_tick(&mut harness, "#w6c-trig-file");
    assert_eq!(
        harness.attr("#w6c-mb-root", "data-has-submenu-open").as_deref(),
        Some("")
    );
    assert_eq!(
        harness.attr("#w6c-trig-file", "data-popup-open").as_deref(),
        Some("")
    );
    assert_eq!(
        harness.attr("#w6c-trig-file", "data-pressed").as_deref(),
        Some("")
    );
    assert_eq!(
        harness.attr("#w6c-pos-file", "data-side").as_deref(),
        Some("bottom")
    );
    assert_eq!(
        harness.attr("#w6c-pos-file", "data-align").as_deref(),
        Some("start")
    );
    assert_eq!(
        harness.attr("#w6c-pos-file", "data-instant").as_deref(),
        Some("measuring")
    );
    advance_frame_and_pump(&mut harness, 0.02);
    assert_eq!(harness.attr("#w6c-pos-file", "data-instant"), None);
    assert_eq!(harness.text_content("#w6c-open-log"), "1");

    // Hover-swap to Edit while modal is active -> modal cutout allows hover-swap & sets data-instant="group"
    let (ex, ey) = harness.center_of("#w6c-trig-edit");
    harness.move_mouse_to(ex, ey);
    drain_polls_and_resolve(&mut harness);
    advance_frame_and_pump(&mut harness, 0.02);
    drain_polls_and_resolve(&mut harness);

    assert!(harness.query("#w6c-popup-edit").is_some());
    assert_eq!(
        harness.attr("#w6c-trig-edit", "data-popup-open").as_deref(),
        Some("")
    );
    assert_eq!(
        harness.attr("#w6c-trig-edit", "data-pressed").as_deref(),
        Some("")
    );
    assert_eq!(harness.attr("#w6c-trig-file", "data-popup-open"), None);
    assert_eq!(harness.attr("#w6c-trig-file", "data-pressed"), None);
    assert_eq!(
        harness.attr("#w6c-pos-edit", "data-instant").as_deref(),
        Some("group")
    );
    assert_eq!(harness.text_content("#w6c-open-log"), "1,0");

    // Escape closes Edit and clears instant_reason
    send_key_and_pump(&mut harness, Key::Named(NamedKey::Escape), Code::Escape);
    advance_frame_and_pump(&mut harness, 0.02);
    assert!(harness.query("#w6c-popup-edit").is_none());
    assert_eq!(harness.attr("#w6c-mb-root", "data-has-submenu-open"), None);

    // Fresh reopen of Edit must NOT carry stale data-instant="group"
    click_without_frame_tick(&mut harness, "#w6c-trig-edit");
    assert!(harness.query("#w6c-popup-edit").is_some());
    assert_eq!(
        harness.attr("#w6c-pos-edit", "data-instant").as_deref(),
        Some("measuring")
    );
    advance_frame_and_pump(&mut harness, 0.02);
    assert_eq!(harness.attr("#w6c-pos-edit", "data-instant"), None);
}

#[test]
fn wave6c_menubar_vertical_orientation_non_modal_and_root_disabled() {
    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());

    #[component]
    fn VerticalMenubarScenario(dir: Direction, disabled: bool) -> Element {
        rsx! {
            div {
                style: "padding: 24px 24px 24px 220px;",
                monoxus::Menubar {
                    id: "w6c-vert-root",
                    orientation: monoxus::Menubar::Orientation::Vertical,
                    modal: false,
                    disabled,
                    dir: Some(dir),
                    style: "display: flex; flex-direction: column; gap: 4px; width: 80px;",
                    monoxus::Menu {
                        monoxus::Menu::Trigger {
                            id: "w6c-vert-trig",
                            style: "width: 64px; height: 28px;",
                            "Tools"
                        }
                        monoxus::Menu::Portal {
                            monoxus::Menu::Positioner {
                                id: "w6c-vert-pos",
                                monoxus::Menu::Popup {
                                    id: "w6c-vert-popup",
                                    style: "width: 140px; padding: 4px; background: white;",
                                    monoxus::Menu::Item { id: "w6c-vert-item", "Inspect" }
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    // LTR vertical non-modal
    let mut harness = mount_native_scenario_with_props(
        VerticalMenubarScenario,
        VerticalMenubarScenarioProps {
            dir: Direction::Ltr,
            disabled: false,
        },
    );
    advance_frame_and_pump(&mut harness, 0.02);

    assert_eq!(
        harness.attr("#w6c-vert-root", "aria-orientation").as_deref(),
        Some("vertical")
    );
    assert_eq!(
        harness.attr("#w6c-vert-root", "data-orientation").as_deref(),
        Some("vertical")
    );
    assert_eq!(harness.attr("#w6c-vert-root", "data-modal"), None);

    click_and_pump(&mut harness, "#w6c-vert-trig");
    assert!(harness.query("#w6c-vert-popup").is_some());
    assert_eq!(
        harness.attr("#w6c-vert-pos", "data-side").as_deref(),
        Some("right")
    );
    assert_eq!(
        harness.attr("#w6c-vert-pos", "data-align").as_deref(),
        Some("start")
    );

    // RTL vertical non-modal -> default side is left
    let mut harness_rtl = mount_native_scenario_with_props(
        VerticalMenubarScenario,
        VerticalMenubarScenarioProps {
            dir: Direction::Rtl,
            disabled: false,
        },
    );
    advance_frame_and_pump(&mut harness_rtl, 0.02);
    click_and_pump(&mut harness_rtl, "#w6c-vert-trig");
    assert!(harness_rtl.query("#w6c-vert-popup").is_some());
    assert_eq!(
        harness_rtl.attr("#w6c-vert-pos", "data-side").as_deref(),
        Some("left")
    );

    // Root disabled: true disables menubar and all triggers
    let mut harness_dis = mount_native_scenario_with_props(
        VerticalMenubarScenario,
        VerticalMenubarScenarioProps {
            dir: Direction::Ltr,
            disabled: true,
        },
    );
    advance_frame_and_pump(&mut harness_dis, 0.02);
    assert_eq!(
        harness_dis
            .attr("#w6c-vert-root", "data-disabled")
            .as_deref(),
        Some("")
    );
    assert_eq!(
        harness_dis
            .attr("#w6c-vert-trig", "data-disabled")
            .as_deref(),
        Some("")
    );
    click_and_pump(&mut harness_dis, "#w6c-vert-trig");
    assert!(harness_dis.query("#w6c-vert-popup").is_none());
}

#[test]
fn native_w76_menubar_closing_item_pointerleave_and_outside_click_focus_return() {
    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());

    #[component]
    fn W76MenubarScenario() -> Element {
        rsx! {
            div { style: "width: 600px; height: 400px; padding: 40px;",
                div {
                    id: "w76-mb-bg",
                    style: "width: 40px; height: 40px; margin-bottom: 16px;",
                    "bg"
                }
                monoxus::Menubar {
                    id: "w76-mb-root",
                    modal: false,
                    monoxus::Menu {
                        monoxus::Menu::Trigger {
                            id: "w76-mb-file-trig",
                            style: "width: 80px; height: 28px;",
                            "File"
                        }
                        monoxus::Menu::Portal {
                            keep_mounted: true,
                            monoxus::Menu::Positioner {
                                monoxus::Menu::Popup {
                                    id: "w76-mb-file-popup",
                                    style: "width: 150px; background: white;",
                                    monoxus::Menu::Item {
                                        id: "w76-mb-file-new",
                                        style: "height: 28px;",
                                        "New"
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    let mut harness = mount_native_scenario(W76MenubarScenario);
    advance_frame_and_pump(&mut harness, 0.02);

    // 1. Open -> hover item -> click item -> move mouse away: trigger retains focus.
    click_and_pump(&mut harness, "#w76-mb-file-trig");
    advance_frame_and_pump(&mut harness, 0.02);
    assert_eq!(
        harness.attr("#w76-mb-file-trig", "data-state").as_deref(),
        Some("open")
    );
    let (ix, iy) = harness.center_of("#w76-mb-file-new");
    harness.move_mouse_to(ix, iy);
    advance_frame_and_pump(&mut harness, 0.02);
    click_and_pump(&mut harness, "#w76-mb-file-new");
    advance_frame_and_pump(&mut harness, 0.02);
    assert_eq!(
        harness.attr("#w76-mb-file-trig", "data-state").as_deref(),
        Some("closed")
    );
    assert_native_focus_id(&harness, "w76-mb-file-trig");

    harness.move_mouse_to(5.0, 5.0);
    advance_frame_and_pump(&mut harness, 0.02);
    assert_native_focus_id(&harness, "w76-mb-file-trig");

    // 2. Non-modal non-focusable outside click restores trigger focus.
    click_and_pump(&mut harness, "#w76-mb-file-trig");
    advance_frame_and_pump(&mut harness, 0.02);
    assert_eq!(
        harness.attr("#w76-mb-file-trig", "data-state").as_deref(),
        Some("open")
    );
    click_and_pump(&mut harness, "#w76-mb-bg");
    advance_frame_and_pump(&mut harness, 0.02);
    assert_eq!(
        harness.attr("#w76-mb-file-trig", "data-state").as_deref(),
        Some("closed")
    );
    assert_native_focus_id(&harness, "w76-mb-file-trig");
}
