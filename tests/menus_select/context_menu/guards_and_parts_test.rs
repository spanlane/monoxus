#![allow(unused_imports)]

use std::{cell::RefCell, rc::Rc};

use blitz_traits::events::{BlitzPointerEvent, BlitzPointerId, MouseEventButton, MouseEventButtons, PointerCoords, PointerDetails, UiEvent};
use crate::common::native_fixture::*;
use dioxus::prelude::*;
use keyboard_types::{Code, Key, NamedKey};
use monoxus_dom_menus::context_menu::{CheckedState, ContextMenu, ContextMenuCheckboxItem, ContextMenuGroup, ContextMenuPopup, ContextMenuPositioner, ContextMenuItem, ContextMenuCheckboxItemIndicator, ContextMenuRadioItemIndicator, ContextMenuPortal, ContextMenuRadioGroup, ContextMenuRadioItem, ContextMenuRoot, ContextMenuSubmenuRoot, ContextMenuSubmenuTrigger, ContextMenuTrigger, MenuRootContext};

use super::fixtures::{make_pointer_event, right_click_at};

#[component]
fn NativeContextMenuVirtualHideAndSiblingScenario() -> Element {
    rsx! {
        div { style: "padding: 20px; display: flex; gap: 16px;",
            ContextMenuRoot {
                modal: true,
                ContextMenuTrigger {
                    id: "cm-vh-trig-a",
                    style: "width: 160px; height: 80px; background: #eee;",
                    "Region A"
                }
                ContextMenuPortal {
                    ContextMenuPositioner {
                        hide_when_detached: true,
    ContextMenuPopup {
                        id: "cm-vh-content-a",
                        style: "width: 140px; padding: 4px; background: white;",
                        ContextMenuItem { id: "cm-vh-a1", "Alpha" }
                    }
}
                }
            }
            ContextMenuRoot {
                modal: true,
                ContextMenuTrigger {
                    id: "cm-vh-trig-b",
                    style: "width: 160px; height: 80px; background: #eef;",
                    "Region B"
                }
                ContextMenuPortal {
                    ContextMenuPositioner { ContextMenuPopup {
                        id: "cm-vh-content-b",
                        style: "width: 140px; padding: 4px; background: white;",
                        ContextMenuItem { id: "cm-vh-b1", "Beta" }
                    } }
                }
            }
        }
    }
}

#[test]
fn fm_ovl_5_and_7_context_menu_virtual_hide_and_aria_hidden_only_sibling() {
    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut harness = mount_native_scenario(NativeContextMenuVirtualHideAndSiblingScenario);

    // Right-click Region A with `hide_when_detached: true` on VirtualPoint anchor -> no panic (`FM-OVL-5`).
    let (ax, ay) = harness.center_of("#cm-vh-trig-a");
    right_click_at(&mut harness, ax, ay);
    assert!(harness.query("#cm-vh-content-a").is_some());
    assert_eq!(
        harness.attr("#cm-vh-content-a", "data-side").as_deref(),
        Some("bottom")
    );

    // Modal ContextMenu uses `ModalShieldPolicy::AriaHiddenOnly` so sibling Region B is NOT inert
    // and right-clicking Region B closes A and opens B (`FM-OVL-5`).
    assert_eq!(harness.attr("#cm-vh-trig-b", "inert"), None);
    let (bx, by) = harness.center_of("#cm-vh-trig-b");
    right_click_at(&mut harness, bx, by);
    assert!(harness.query("#cm-vh-content-a").is_none());
    assert!(harness.query("#cm-vh-content-b").is_some());
}

#[component]
fn NativeContextMenuReactiveIndicatorScenario() -> Element {
    let mut disabled_flag = use_signal(|| false);
    let mut swap_cb = use_signal(|| false);
    let mut cb_log1 = use_signal(Vec::<String>::new);
    let mut cb_log2 = use_signal(Vec::<String>::new);
    let mut cb_vals = use_signal(|| vec!["rulers".to_string()]);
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
            span { id: "cm-d6-cbg-log1", "{cb_log1.read().join(\",\")}" }
            span { id: "cm-d6-cbg-log2", "{cb_log2.read().join(\",\")}" }
            span { id: "cm-d6-rg-log1", "{radio_log1.read().join(\",\")}" }
            span { id: "cm-d6-rg-log2", "{radio_log2.read().join(\",\")}" }

            ContextMenuRoot {
                modal: false,
                default_open: true,
                ContextMenuTrigger { id: "cm-d6-trig", "Canvas" }
                ContextMenuPopup {
                    id: "cm-d6-content",
                    button {
                        id: "cm-d6-toggle-disabled",
                        r#type: "button",
                        onclick: move |_| disabled_flag.toggle(),
                        "Toggle Disabled"
                    }
                    button {
                        id: "cm-d6-swap-cb",
                        r#type: "button",
                        onclick: move |_| swap_cb.set(true),
                        "Swap Callbacks"
                    }
                    ContextMenuCheckboxItem {
                        id: "cm-d6-tri",
                        default_checked: CheckedState::Indeterminate,
                        disabled: disabled_flag(),
                        close_on_select: false,
                        ContextMenuCheckboxItemIndicator { id: "cm-d6-tri-ind", "*" }
                        "Grid"
                    }
                    ContextMenuGroup {
                        ContextMenuCheckboxItem {
                            id: "cm-d6-rulers",
                            checked: Some(CheckedState::from(cb_vals.read().iter().any(|v| v == "rulers"))),
                            disabled: disabled_flag(),
                            on_checked_change: move |next: CheckedState| {
                                let mut vals = cb_vals.read().clone();
                                if matches!(next, CheckedState::Checked) {
                                    if !vals.iter().any(|v| v == "rulers") {
                                        vals.push("rulers".to_string());
                                    }
                                } else {
                                    vals.retain(|v| v != "rulers");
                                }
                                cb_vals.set(vals.clone());
                                cb_on_change.call(vals);
                            },
                            close_on_select: false,
                            ContextMenuCheckboxItemIndicator { id: "cm-d6-rulers-ind", "✓" }
                            "Rulers"
                        }
                        ContextMenuCheckboxItem {
                            id: "cm-d6-guides",
                            checked: Some(CheckedState::from(cb_vals.read().iter().any(|v| v == "guides"))),
                            disabled: disabled_flag(),
                            on_checked_change: move |next: CheckedState| {
                                let mut vals = cb_vals.read().clone();
                                if matches!(next, CheckedState::Checked) {
                                    if !vals.iter().any(|v| v == "guides") {
                                        vals.push("guides".to_string());
                                    }
                                } else {
                                    vals.retain(|v| v != "guides");
                                }
                                cb_vals.set(vals.clone());
                                cb_on_change.call(vals);
                            },
                            close_on_select: false,
                            ContextMenuCheckboxItemIndicator {
                                id: "cm-d6-guides-ind",
                                force_mount: true,
                                "✓"
                            }
                            "Guides"
                        }
                    }
                    ContextMenuRadioGroup {
                        default_value: Some("light".to_string()),
                        on_value_change: Some(radio_on_change),
                        ContextMenuRadioItem {
                            id: "cm-d6-r-light",
                            value: "light".to_string(),
                            disabled: disabled_flag(),
                            close_on_select: false,
                            ContextMenuRadioItemIndicator { id: "cm-d6-r-light-ind", "●" }
                            "Light"
                        }
                        ContextMenuRadioItem {
                            id: "cm-d6-r-dark",
                            value: "dark".to_string(),
                            close_on_select: false,
                            ContextMenuRadioItemIndicator {
                                id: "cm-d6-r-dark-ind",
                                force_mount: true,
                                "●"
                            }
                            "Dark"
                        }
                    }
                }
            }
        }
    }
}

#[test]
fn fm_w3_d6_context_menu_reactive_item_indicator_and_group_callbacks() {
    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut harness = mount_native_scenario(NativeContextMenuReactiveIndicatorScenario);
    advance_frame_and_pump(&mut harness, 0.02);

    // Standalone tri-state CheckboxItem
    assert_eq!(
        harness.attr("#cm-d6-tri-ind", "data-state").as_deref(),
        Some("indeterminate")
    );
    click_and_pump(&mut harness, "#cm-d6-tri");
    assert_eq!(
        harness.attr("#cm-d6-tri-ind", "data-state").as_deref(),
        Some("checked")
    );
    click_and_pump(&mut harness, "#cm-d6-tri");
    assert!(harness.query("#cm-d6-tri-ind").is_none());
    click_and_pump(&mut harness, "#cm-d6-tri");
    assert_eq!(
        harness.attr("#cm-d6-tri-ind", "data-state").as_deref(),
        Some("checked")
    );

    // Swap callbacks post-mount then exercise CheckboxGroup & RadioGroup
    click_and_pump(&mut harness, "#cm-d6-swap-cb");
    click_and_pump(&mut harness, "#cm-d6-rulers");
    assert!(harness.query("#cm-d6-rulers-ind").is_none());
    click_and_pump(&mut harness, "#cm-d6-guides");
    assert_eq!(
        harness.attr("#cm-d6-guides-ind", "data-state").as_deref(),
        Some("checked")
    );
    assert_eq!(harness.text_content("#cm-d6-cbg-log1"), "");
    assert_eq!(harness.text_content("#cm-d6-cbg-log2"), ",guides");

    click_and_pump(&mut harness, "#cm-d6-r-dark");
    assert!(harness.query("#cm-d6-r-light-ind").is_none());
    assert_eq!(
        harness.attr("#cm-d6-r-dark-ind", "data-state").as_deref(),
        Some("checked")
    );
    assert_eq!(harness.text_content("#cm-d6-rg-log1"), "");
    assert_eq!(harness.text_content("#cm-d6-rg-log2"), "dark");

    // Dynamic disabled propagation
    click_and_pump(&mut harness, "#cm-d6-r-light");
    assert!(harness.query("#cm-d6-r-light-ind").is_some());
    click_and_pump(&mut harness, "#cm-d6-toggle-disabled");
    assert_eq!(
        harness.attr("#cm-d6-tri-ind", "data-disabled").as_deref(),
        Some("")
    );
    assert_eq!(
        harness
            .attr("#cm-d6-guides-ind", "data-disabled")
            .as_deref(),
        Some("")
    );
    assert_eq!(
        harness
            .attr("#cm-d6-r-light-ind", "data-disabled")
            .as_deref(),
        Some("")
    );
}

#[test]
fn p4_dec_03_context_menu_window_blur_policy() {
    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());

    #[component]
    fn ContextMenuBlurScenario(dismiss_on_window_blur: bool) -> Element {
        rsx! {
            div { style: "padding: 40px;",
                ContextMenuRoot {
                    default_open: true,
                    dismiss_on_window_blur,
                    ContextMenuTrigger {
                        id: "p4-cm-trigger",
                        style: "width: 120px; height: 60px;",
                        "Canvas"
                    }
                    ContextMenuPortal {
                        ContextMenuPositioner { ContextMenuPopup {
                            id: "p4-cm-content",
                            style: "width: 160px; background: white;",
                            ContextMenuItem { id: "p4-cm-item-1", "Back" }
                        } }
                    }
                }
            }
        }
    }

    // Default `dismiss_on_window_blur = false` stays open on window blur.
    let mut harness = mount_native_scenario_with_props(
        ContextMenuBlurScenario,
        ContextMenuBlurScenarioProps {
            dismiss_on_window_blur: false,
        },
    );
    advance_frame_and_pump(&mut harness, 0.02);
    assert!(harness.query("#p4-cm-content").is_some());
    oxidase::dom::document().dispatch_window_blur();
    drain_polls_and_resolve(&mut harness);
    assert!(
        harness.query("#p4-cm-content").is_some(),
        "Default ContextMenuRoot (dismiss_on_window_blur = false) must stay open on window blur"
    );

    // Opt-in `dismiss_on_window_blur = true` closes on window blur.
    let mut harness_opt_in = mount_native_scenario_with_props(
        ContextMenuBlurScenario,
        ContextMenuBlurScenarioProps {
            dismiss_on_window_blur: true,
        },
    );
    advance_frame_and_pump(&mut harness_opt_in, 0.02);
    assert!(harness_opt_in.query("#p4-cm-content").is_some());
    oxidase::dom::document().dispatch_window_blur();
    drain_polls_and_resolve(&mut harness_opt_in);
    advance_frame_and_pump(&mut harness_opt_in, 0.02);
    assert!(
        harness_opt_in.query("#p4-cm-content").is_none(),
        "ContextMenuRoot with dismiss_on_window_blur = true must close on window blur"
    );
}

#[component]
fn NativeWave6bContextMenuScenario() -> Element {
    rsx! {
        div {
            style: "padding: 20px; display: flex; flex-direction: column; gap: 16px;",
            monoxus::ContextMenu {
                monoxus::ContextMenu::Trigger {
                    id: "w6b-cm-trig",
                    style: "width: 220px; height: 100px; background: #eee;",
                    "Wave 6B Canvas"
                }
                monoxus::ContextMenu::Portal {
                    monoxus::ContextMenu::Backdrop {
                        id: "w6b-cm-backdrop",
                    }
                    monoxus::ContextMenu::Positioner {
                        id: "w6b-cm-positioner",
                        monoxus::ContextMenu::Popup {
                            id: "w6b-cm-popup",
                            style: "width: 160px; padding: 6px; background: white;",
                            monoxus::ContextMenu::Item { id: "w6b-cm-item", "Inspect" }
                            monoxus::ContextMenu::SubmenuRoot {
                                monoxus::ContextMenu::SubmenuTrigger {
                                    id: "w6b-cm-sub-trig",
                                    "More"
                                }
                                monoxus::ContextMenu::Portal {
                                    monoxus::ContextMenu::Positioner {
                                        id: "w6b-cm-sub-pos",
                                        monoxus::ContextMenu::Popup {
                                            id: "w6b-cm-sub-popup",
                                            monoxus::ContextMenu::Item { "Share" }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
            monoxus::ContextMenu {
                disabled: true,
                monoxus::ContextMenu::Trigger {
                    id: "w6b-cm-root-disabled-trig",
                    style: "width: 220px; height: 60px; background: #fee;",
                    "Root Disabled Canvas"
                }
                monoxus::ContextMenu::Portal {
                    monoxus::ContextMenu::Positioner {
                        monoxus::ContextMenu::Popup {
                            id: "w6b-cm-root-disabled-popup",
                            monoxus::ContextMenu::Item { "Blocked" }
                        }
                    }
                }
            }
            monoxus::ContextMenu {
                default_open: true,
                monoxus::ContextMenu::Trigger {
                    id: "w6b-cm-as-child-trig",
                    child: move |props: Vec<Attribute>| rsx! {
                        section {
                            ..props,
                            "AsChild Trigger"
                        }
                    },
                }
                monoxus::ContextMenu::Portal {
                    monoxus::ContextMenu::Positioner {
                        monoxus::ContextMenu::Popup {
                            id: "w6b-cm-as-child-popup",
                            monoxus::ContextMenu::Item { "Child Item" }
                        }
                    }
                }
            }
        }
    }
}

#[test]
fn native_wave6b_context_menu_base_ui_parts_trigger_attrs_root_disabled_and_touch_slop() {
    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut harness = mount_native_scenario(NativeWave6bContextMenuScenario);
    advance_frame_and_pump(&mut harness, 0.02);

    // Closed trigger omits data-popup-open and data-pressed
    assert_eq!(harness.attr("#w6b-cm-trig", "data-state").as_deref(), Some("closed"));
    assert_eq!(harness.attr("#w6b-cm-trig", "data-popup-open"), None);
    assert_eq!(harness.attr("#w6b-cm-trig", "data-pressed"), None);

    // Open as_child trigger emits data-popup-open and data-pressed
    assert_eq!(
        harness.attr("#w6b-cm-as-child-trig", "data-popup-open").as_deref(),
        Some("")
    );
    assert_eq!(
        harness.attr("#w6b-cm-as-child-trig", "data-pressed").as_deref(),
        Some("")
    );

    // Root-disabled trigger emits data-disabled and blocks right-click + touch long-press
    assert_eq!(
        harness
            .attr("#w6b-cm-root-disabled-trig", "data-disabled")
            .as_deref(),
        Some("")
    );
    let (dx, dy) = harness.center_of("#w6b-cm-root-disabled-trig");
    right_click_at(&mut harness, dx, dy);
    assert!(
        harness.query("#w6b-cm-root-disabled-popup").is_none(),
        "ContextMenuRoot disabled=true must block right-click open"
    );
    harness.dispatch(UiEvent::untimed(
        blitz_traits::events::UiEventData::PointerDown(make_pointer_event(
            BlitzPointerId::finger(10),
            dx,
            dy,
            MouseEventButton::Main,
            MouseEventButtons::Primary,
        )),
    ));
    harness.pump();
    std::thread::sleep(std::time::Duration::from_millis(740));
    advance_frame_and_pump(&mut harness, 0.02);
    assert!(
        harness.query("#w6b-cm-root-disabled-popup").is_none(),
        "ContextMenuRoot disabled=true must block touch long-press open"
    );

    // Right-click opens Base UI Backdrop / Positioner / Popup and emits trigger attrs
    let (tx, ty) = harness.center_of("#w6b-cm-trig");
    right_click_at(&mut harness, tx, ty);
    assert!(harness.query("#w6b-cm-backdrop").is_some());
    assert!(harness.query("#w6b-cm-positioner").is_some());
    assert!(harness.query("#w6b-cm-popup").is_some());
    assert_eq!(
        harness.attr("#w6b-cm-trig", "data-popup-open").as_deref(),
        Some("")
    );
    assert_eq!(
        harness.attr("#w6b-cm-trig", "data-pressed").as_deref(),
        Some("")
    );
    assert_eq!(
        harness.attr("#w6b-cm-positioner", "data-side").as_deref(),
        Some("bottom")
    );
    assert_eq!(
        harness.attr("#w6b-cm-positioner", "data-align").as_deref(),
        Some("start")
    );
    let pos_style = harness.attr("#w6b-cm-positioner", "style").unwrap_or_default();
    assert!(
        pos_style.contains("position: fixed;"),
        "ContextMenu Positioner must use fixed positioning: pos_style={pos_style}"
    );

    // Close via Escape
    send_key_and_pump(&mut harness, Key::Named(NamedKey::Escape), Code::Escape);
    advance_frame_and_pump(&mut harness, 0.02);
    assert!(harness.query("#w6b-cm-popup").is_none());

    // Touch long-press move > 10px cancels
    let rect = harness.layout_rect("#w6b-cm-trig");
    let sx = rect.x + 30.0;
    let sy = rect.y + 30.0;
    harness.dispatch(UiEvent::untimed(
        blitz_traits::events::UiEventData::PointerDown(make_pointer_event(
            BlitzPointerId::finger(11),
            sx,
            sy,
            MouseEventButton::Main,
            MouseEventButtons::Primary,
        )),
    ));
    harness.pump();
    harness.dispatch(UiEvent::untimed(
        blitz_traits::events::UiEventData::PointerMove(make_pointer_event(
            BlitzPointerId::finger(11),
            sx + 11.0,
            sy,
            MouseEventButton::Main,
            MouseEventButtons::Primary,
        )),
    ));
    std::thread::sleep(std::time::Duration::from_millis(740));
    advance_frame_and_pump(&mut harness, 0.02);
    assert!(
        harness.query("#w6b-cm-popup").is_none(),
        "touch movement > 10px must cancel long-press"
    );

    // Touch long-press move <= 10px does NOT cancel and opens after 700ms
    harness.dispatch(UiEvent::untimed(
        blitz_traits::events::UiEventData::PointerDown(make_pointer_event(
            BlitzPointerId::finger(12),
            sx,
            sy,
            MouseEventButton::Main,
            MouseEventButtons::Primary,
        )),
    ));
    harness.pump();
    harness.dispatch(UiEvent::untimed(
        blitz_traits::events::UiEventData::PointerMove(make_pointer_event(
            BlitzPointerId::finger(12),
            sx + 8.0,
            sy + 6.0,
            MouseEventButton::Main,
            MouseEventButtons::Primary,
        )),
    ));
    std::thread::sleep(std::time::Duration::from_millis(740));
    advance_frame_and_pump(&mut harness, 0.02);
    assert!(
        harness.query("#w6b-cm-popup").is_some(),
        "touch movement <= 10px must NOT cancel long-press"
    );
}
