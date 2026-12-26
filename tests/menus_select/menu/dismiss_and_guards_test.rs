#![allow(unused_imports)]

use std::{cell::RefCell, rc::Rc};

use crate::common::native_fixture::*;
use dioxus::prelude::*;
use keyboard_types::{Code, Key, NamedKey};
use monoxus::foundation::shared::Direction;
use monoxus_dom_menus::menu::{CheckedState, Menu, MenuArrow, MenuCheckboxItem, MenuPopup, MenuPositioner, MenuGroup, MenuGroupLabel, MenuItem, MenuCheckboxItemIndicator, MenuRadioItemIndicator, MenuPortal, MenuRadioGroup, MenuRadioItem, MenuRoot, MenuRootContext, MenuSelectEvent, MenuSeparator, MenuSubmenuRoot, MenuSubmenuTrigger, MenuTrigger};

use super::fixtures::NativeDropdownFullScenario;
use super::keyboard_and_selection_test::NativeDropdownLoopClampScenario;

#[test]
fn fm_ovl_1_menu_ime_process_key_does_not_dismiss() {
    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut harness = mount_native_scenario(NativeDropdownLoopClampScenario);

    focus_node(&mut harness, "#dm-clamp-trig");
    send_key_and_pump(&mut harness, Key::Named(NamedKey::Enter), Code::Enter);
    advance_frame_and_pump(&mut harness, 0.02);
    assert!(harness.query("#dm-clamp-content").is_some());

    // IME Process key must not dismiss open menu (`FM-OVL-1`, `radix#4153`).
    send_key_and_pump(
        &mut harness,
        Key::Named(NamedKey::Process),
        Code::Unidentified,
    );
    advance_frame_and_pump(&mut harness, 0.02);
    assert!(harness.query("#dm-clamp-content").is_some());

    // Normal Escape closes menu and restores trigger focus.
    send_key_and_pump(&mut harness, Key::Named(NamedKey::Escape), Code::Escape);
    advance_frame_and_pump(&mut harness, 0.02);
    assert!(harness.query("#dm-clamp-content").is_none());
    assert_native_focus_id(&harness, "dm-clamp-trig");
}

#[component]
fn NativeDropdownCallbackToggleScenario() -> Element {
    let mut stage = use_signal(|| 0_u8);
    let mut cb1_hits = use_signal(|| 0_u32);
    let mut cb2_hits = use_signal(|| 0_u32);

    let on_esc = match stage() {
        0 => None,
        1 => Some(EventHandler::new(
            move |_evt: monoxus_dom_menus::menu::MenuPreventableEvent| {
                cb1_hits.set(cb1_hits() + 1);
            },
        )),
        _ => Some(EventHandler::new(
            move |evt: monoxus_dom_menus::menu::MenuPreventableEvent| {
                cb2_hits.set(cb2_hits() + 1);
                evt.prevent_default();
            },
        )),
    };

    rsx! {
        div { style: "padding: 24px;",
            button {
                id: "dm-cb-next-stage",
                r#type: "button",
                style: "width: 80px; height: 24px;",
                onclick: move |_| stage.set(stage() + 1),
                "Next Stage"
            }
            span { id: "dm-cb-hits", "{cb1_hits()}:{cb2_hits()}" }
            MenuRoot {
                MenuTrigger {
                    id: "dm-cb-trig",
                    style: "width: 100px; height: 28px;",
                    "Toggle Menu"
                }
                MenuPortal {
                    MenuPositioner { MenuPopup {
                        id: "dm-cb-content",
                        style: "width: 140px; padding: 4px; background: white;",
                        on_escape_key_down: on_esc,
                        MenuItem { id: "dm-cb-item-1", "Alpha" }
                    } }
                }
            }
        }
    }
}

#[test]
fn fm_api_4_menu_content_callback_toggle_none_some_some() {
    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut harness = mount_native_scenario(NativeDropdownCallbackToggleScenario);

    // Toggle `on_escape_key_down` across `None -> Some(cb1) -> Some(cb2)` without panic (`Dioxus #5894`).
    click_and_pump(&mut harness, "#dm-cb-next-stage"); // None -> Some(cb1)
    click_and_pump(&mut harness, "#dm-cb-next-stage"); // Some(cb1) -> Some(cb2)

    focus_node(&mut harness, "#dm-cb-trig");
    send_key_and_pump(&mut harness, Key::Named(NamedKey::Enter), Code::Enter);
    advance_frame_and_pump(&mut harness, 0.02);
    assert!(harness.query("#dm-cb-content").is_some());

    // Escape must invoke `cb2` (which calls `prevent_default()` -> menu stays open).
    send_key_and_pump(&mut harness, Key::Named(NamedKey::Escape), Code::Escape);
    advance_frame_and_pump(&mut harness, 0.02);
    assert!(harness.query("#dm-cb-content").is_some());
    assert_eq!(harness.text_content("#dm-cb-hits"), "0:1");
}

#[component]
fn NativeMenuPointerEventsScenario() -> Element {
    use monoxus_dom_overlays_core::dialog::{DialogClose, DialogPopup, DialogPortal, DialogRoot};

    let float_open = use_signal(|| false);
    let mut dlg_open = use_signal(|| true);

    rsx! {
        div { style: "padding: 24px;",
            // Part 1: Floating MenuPopup, MenuPositioner force_mount closed -> open pointer-events gating
            MenuRoot {
                open: Some(float_open()),
                on_open_change: move |next| {
                    let mut sig = float_open;
                    sig.set(next);
                },
                MenuTrigger {
                    id: "w1-pe-float-trig",
                    style: "width: 100px; height: 28px;",
                    "Float Trigger"
                }
                MenuPositioner {
                    id: "w1-pe-float-pos",
                    force_mount: true,
                    MenuPopup {
                        id: "w1-pe-float-content",
                        style: "width: 140px; background: white;",
                        MenuItem { id: "w1-pe-float-item", "Float Item" }
                    }
                }
            }

            // Part 2: Non-modal Static MenuPopup inside modal Dialog (modal pointer lock from Dialog)
            DialogRoot {
                id: "w1-pe-modal-dlg",
                open: Some(dlg_open()),
                on_open_change: move |v| dlg_open.set(v),
                DialogPortal {
                    DialogPopup {
                        id: "w1-pe-modal-dlg-content",
                        style: "width: 320px; height: 200px; padding: 12px; background: white;",
                        DialogClose {
                            id: "w1-pe-close-dlg",
                            style: "width: 100px; height: 28px;",
                            "Close Dialog"
                        }
                        MenuRoot {
                            modal: false,
                            default_open: true,
                            MenuTrigger {
                                id: "w1-pe-static-trig",
                                style: "width: 100px; height: 28px;",
                                "Static Trigger"
                            }
                            MenuPopup {
                                id: "w1-pe-static-content",
                                MenuItem { id: "w1-pe-static-item", "Static Item" }
                            }
                        }
                    }
                }
            }
        }
    }
}

#[test]
fn fm_w1_pe_menu_floating_closed_pointer_events_none_and_static_modal_auto() {
    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut harness = mount_native_scenario(NativeMenuPointerEventsScenario);
    advance_frame_and_pump(&mut harness, 0.02);

    let inline_style_css = |harness: &blitz_test_harness::Harness<dioxus_native_dom::DioxusDocument>,
                            selector: &str| {
        let nid = harness.node(selector);
        let base = harness.base();
        let node = base.get_node(nid).unwrap();
        let mut css = String::new();
        if let Some(block) = node
            .element_data()
            .and_then(|el| el.style_attribute.as_ref())
        {
            let _ = block.read_with(&node.guard().read()).to_css(&mut css);
        }
        css
    };

    // H-5 (floating closed force_mount): both wrapper & content must emit pointer-events: none; (never auto)
    let closed_wrapper_style =
        inline_style_css(&harness, "#w1-pe-float-pos");
    assert!(
        closed_wrapper_style.contains("pointer-events: none;")
            && !closed_wrapper_style.contains("pointer-events: auto;"),
        "H-5: closed floating wrapper must emit pointer-events: none; (not auto), got: {closed_wrapper_style}"
    );
    let closed_float_style = inline_style_css(&harness, "#w1-pe-float-content");
    assert_eq!(
        harness
            .attr("#w1-pe-float-content", "data-state")
            .as_deref(),
        Some("closed")
    );
    assert!(
        closed_float_style.contains("pointer-events: none;"),
        "H-5: closed floating MenuPopup, MenuPositioner must emit pointer-events: none;, got: {closed_float_style}"
    );
    assert!(
        !closed_float_style.contains("pointer-events: auto;"),
        "H-5: closed floating MenuPopup, MenuPositioner must NOT emit pointer-events: auto;, got: {closed_float_style}"
    );

    // H-5 (static under modal pointer lock): must emit pointer-events: auto;
    let static_modal_style = inline_style_css(&harness, "#w1-pe-static-content");
    assert_eq!(
        harness
            .attr("#w1-pe-static-content", "data-state")
            .as_deref(),
        Some("open")
    );
    assert!(
        static_modal_style.contains("pointer-events: auto;"),
        "H-5: open MenuPopup under modal pointer lock must emit pointer-events: auto;, got: {static_modal_style}"
    );

    // Close modal dialog cleanly via DialogClose so floating trigger is unshielded
    click_and_pump(&mut harness, "#w1-pe-close-dlg");
    advance_frame_and_pump(&mut harness, 0.02);
    assert!(
        harness.query("#w1-pe-modal-dlg-content").is_none(),
        "Modal dialog must close cleanly before opening floating dropdown"
    );

    click_and_pump(&mut harness, "#w1-pe-float-trig");
    advance_frame_and_pump(&mut harness, 0.02);
    let open_float_style = inline_style_css(&harness, "#w1-pe-float-content");
    assert_eq!(
        harness
            .attr("#w1-pe-float-content", "data-state")
            .as_deref(),
        Some("open")
    );
    assert!(
        open_float_style.contains("pointer-events: auto;"),
        "H-5: open floating MenuPopup, MenuPositioner must emit pointer-events: auto;, got: {open_float_style}"
    );
}

#[test]
fn fm_w1_guard_dropdown_trigger_ime_composing_blocked() {
    use blitz_traits::events::{BlitzKeyEvent, KeyState, UiEvent};
    use keyboard_types::{Location, Modifiers};

    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut harness = mount_native_scenario(NativeDropdownCallbackToggleScenario);
    advance_frame_and_pump(&mut harness, 0.02);

    focus_node(&mut harness, "#dm-cb-trig");
    for (key, code) in [
        (Key::Named(NamedKey::Enter), Code::Enter),
        (Key::Character(" ".to_string()), Code::Space),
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
            harness.query("#dm-cb-content").is_none(),
            "M-1: IME composing key on MenuTrigger must NOT open menu"
        );
    }

    // Normal Enter opens menu cleanly
    send_key_and_pump(&mut harness, Key::Named(NamedKey::Enter), Code::Enter);
    advance_frame_and_pump(&mut harness, 0.02);
    assert!(harness.query("#dm-cb-content").is_some());
}

#[test]
fn p4_dec_03_menu_measuring_gate_and_window_blur_policy() {
    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());

    #[component]
    fn DropdownMeasuringAndBlurScenario(dismiss_on_window_blur: bool) -> Element {
        rsx! {
            div { style: "padding: 40px;",
                MenuRoot {
                    default_open: true,
                    dismiss_on_window_blur,
                    MenuTrigger {
                        id: "p4-dm-trigger",
                        style: "width: 100px; height: 32px;",
                        "Actions"
                    }
                    MenuPortal {
                        MenuPositioner {
                            id: "p4-dm-pos",
                            MenuPopup {
                                id: "p4-dm-content",
                                style: "width: 160px; background: white;",
                                MenuItem { id: "p4-dm-item-1", "Profile" }
                            }
                        }
                    }
                }
            }
        }
    }

    // 1. Default (`dismiss_on_window_blur = false`): Ready reveals MenuPositioner,
    // and window blur keeps it open (shadcn-ui v4 parity).
    let mut harness = mount_native_scenario_with_props(
        DropdownMeasuringAndBlurScenario,
        DropdownMeasuringAndBlurScenarioProps {
            dismiss_on_window_blur: false,
        },
    );
    advance_frame_and_pump(&mut harness, 0.02);
    advance_frame_and_pump(&mut harness, 0.02);
    let ready_style = harness.attr("#p4-dm-pos", "style").unwrap_or_default();
    assert!(
        ready_style.contains("visibility: visible;")
            && !ready_style.contains("visibility: hidden;"),
        "Ready MenuPositioner must flip to visibility: visible, got: {ready_style}"
    );

    oxidase::dom::document().dispatch_window_blur();
    drain_polls_and_resolve(&mut harness);
    assert_eq!(
        harness.attr("#p4-dm-trigger", "data-state").as_deref(),
        Some("open"),
        "Default MenuRoot (dismiss_on_window_blur = false) must stay open on window blur"
    );
    assert!(harness.query("#p4-dm-content").is_some());

    // 2. Opt-in (`dismiss_on_window_blur = true`): window blur dismisses the open menu (Radix 2.2.1 parity).
    let mut harness_opt_in = mount_native_scenario_with_props(
        DropdownMeasuringAndBlurScenario,
        DropdownMeasuringAndBlurScenarioProps {
            dismiss_on_window_blur: true,
        },
    );
    advance_frame_and_pump(&mut harness_opt_in, 0.02);
    assert_eq!(
        harness_opt_in
            .attr("#p4-dm-trigger", "data-state")
            .as_deref(),
        Some("open")
    );

    oxidase::dom::document().dispatch_window_blur();
    drain_polls_and_resolve(&mut harness_opt_in);
    advance_frame_and_pump(&mut harness_opt_in, 0.02);
    assert_eq!(
        harness_opt_in
            .attr("#p4-dm-trigger", "data-state")
            .as_deref(),
        Some("closed"),
        "MenuRoot with dismiss_on_window_blur = true must close on window blur"
    );
}
