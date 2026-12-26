#[allow(unused_imports)]
use std::{cell::RefCell, rc::Rc};

#[allow(unused_imports)]
use dioxus::prelude::*;
#[allow(unused_imports)]
use keyboard_types::{Code, Key, NamedKey};
#[allow(unused_imports)]
use monoxus::foundation::shared::{Direction, Orientation};
#[allow(unused_imports)]
use monoxus_dom_navigation::navigation_menu::{
    NavigationMenu, NavigationMenuActivationMode, NavigationMenuArrow, NavigationMenuBackdrop,
    NavigationMenuChangeEventDetails, NavigationMenuContent, NavigationMenuIcon,
    NavigationMenuIndicator, NavigationMenuItem, NavigationMenuLink,
    NavigationMenuLinkSelectEvent, NavigationMenuList, NavigationMenuOpenChangeReason,
    NavigationMenuPopup, NavigationMenuPortal, NavigationMenuPositioner, NavigationMenuRoot,
    NavigationMenuSub, NavigationMenuTrigger, NavigationMenuViewport, PlacementAlign,
    PlacementSide,
};

#[allow(unused_imports)]
use crate::common::native_fixture::*;
#[allow(unused_imports)]
use super::fixtures::NativeNavMenuViewportScenario;

#[test]
fn native_navigation_menu_roving_arrows_entry_key_focus_proxy_and_content_arrows() {
    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut harness = mount_native_scenario(NativeNavMenuViewportScenario);

    // List roving arrows skip disabled trigger and stop at boundary (non-looping)
    focus_node(&mut harness, "#trig-one");
    send_key_and_pump(
        &mut harness,
        Key::Named(NamedKey::ArrowRight),
        Code::ArrowRight,
    );
    assert_native_focus_id(&harness, "trig-two");

    send_key_and_pump(
        &mut harness,
        Key::Named(NamedKey::ArrowRight),
        Code::ArrowRight,
    );
    assert_native_focus_id(&harness, "direct-list-link");

    // Clamped at end (no wrap)
    send_key_and_pump(
        &mut harness,
        Key::Named(NamedKey::ArrowRight),
        Code::ArrowRight,
    );
    assert_native_focus_id(&harness, "direct-list-link");

    send_key_and_pump(&mut harness, Key::Named(NamedKey::Home), Code::Home);
    assert_native_focus_id(&harness, "trig-one");

    // Open trig-one via Enter, then press ArrowDown entry key -> focuses first tabbable inside content-one
    send_key_and_pump(&mut harness, Key::Named(NamedKey::Enter), Code::Enter);
    assert!(harness.query("#content-one").is_some());
    send_key_and_pump(
        &mut harness,
        Key::Named(NamedKey::ArrowDown),
        Code::ArrowDown,
    );
    assert_native_focus_id(&harness, "link-one-a");

    // 4-way arrow navigation inside content-one
    send_key_and_pump(
        &mut harness,
        Key::Named(NamedKey::ArrowDown),
        Code::ArrowDown,
    );
    assert_native_focus_id(&harness, "btn-one-b");
    send_key_and_pump(&mut harness, Key::Named(NamedKey::ArrowUp), Code::ArrowUp);
    assert_native_focus_id(&harness, "link-one-a");

    // Escape inside content closes menu and restores focus to trig-one
    send_key_and_pump(&mut harness, Key::Named(NamedKey::Escape), Code::Escape);
    advance_frame_and_pump(&mut harness, 0.02);
    assert!(harness.query("#content-one").is_none());
    assert_native_focus_id(&harness, "trig-one");

    // Open trig-two via Enter, press Tab -> FocusProxy routes focus into content-two
    send_key_and_pump(
        &mut harness,
        Key::Named(NamedKey::ArrowRight),
        Code::ArrowRight,
    );
    assert_native_focus_id(&harness, "trig-two");
    send_key_and_pump(&mut harness, Key::Named(NamedKey::Enter), Code::Enter);
    assert!(harness.query("#content-two").is_some());
    send_key_and_pump(&mut harness, Key::Named(NamedKey::Tab), Code::Tab);
    assert_native_focus_id(&harness, "link-two-a");

    // Tab through content-two -> input-two -> link-two-b
    send_key_and_pump(&mut harness, Key::Named(NamedKey::Tab), Code::Tab);
    assert_native_focus_id(&harness, "input-two");
    // ArrowRight inside <input> is ignored (enable_ignored_element)
    send_key_and_pump(
        &mut harness,
        Key::Named(NamedKey::ArrowRight),
        Code::ArrowRight,
    );
    assert_native_focus_id(&harness, "input-two");

    send_key_and_pump(&mut harness, Key::Named(NamedKey::Tab), Code::Tab);
    assert_native_focus_id(&harness, "link-two-b");

    // Shift+Tab walks backward inside content-two -> input-two -> link-two-a
    send_key_and_pump_with(
        &mut harness,
        Key::Named(NamedKey::Tab),
        Code::Tab,
        Modifiers::SHIFT,
    );
    assert_native_focus_id(&harness, "input-two");
}

#[test]
fn native_navigation_menu_link_select_and_focus_outside_guard() {
    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut harness = mount_native_scenario(NativeNavMenuViewportScenario);

    // Open trig-one without focusing inside menu
    click_and_pump(&mut harness, "#trig-one");
    assert!(harness.query("#content-one").is_some());

    // Focusing #nm-prev-btn when focus came from trig-one (inside menu) dismisses menu
    focus_node(&mut harness, "#nm-prev-btn");
    advance_frame_and_pump(&mut harness, 0.02);
    assert!(harness.query("#content-one").is_none());

    // Enable prevent_default on link-one-prevent, reopen trig-one, click link -> stays open
    click_and_pump(&mut harness, "#nm-toggle-prevent");
    click_and_pump(&mut harness, "#trig-one");
    assert!(harness.query("#content-one").is_some());
    click_and_pump(&mut harness, "#link-one-prevent");
    assert!(
        harness.query("#content-one").is_some(),
        "prevent_default on NavigationMenuLink.on_select must keep menu open"
    );

    // Click link-one-a without prevent_default -> dismisses menu
    click_and_pump(&mut harness, "#link-one-a");
    advance_frame_and_pump(&mut harness, 0.02);
    assert!(
        harness.query("#content-one").is_none(),
        "default NavigationMenuLink click without prevent_default must dismiss menu"
    );

    // Reopen and click outside #nm-prev-btn -> dismisses
    click_and_pump(&mut harness, "#trig-one");
    assert!(harness.query("#content-one").is_some());
    click_and_pump(&mut harness, "#nm-prev-btn");
    advance_frame_and_pump(&mut harness, 0.02);
    assert!(harness.query("#content-one").is_none());
}

#[component]
fn NativeNavManualSubAndRtlScenario() -> Element {
    rsx! {
        div {
            style: "padding: 20px;",
            button { id: "outside-a", r#type: "button", "Out A" }
            button { id: "outside-b", r#type: "button", "Out B" }
            NavigationMenuRoot {
                id: "manual-nm",
                default_value: Some("group".to_string()),
                activation_mode: NavigationMenuActivationMode::Manual,
                dir: Direction::Rtl,
                NavigationMenuList {
                    NavigationMenuItem {
                        value: Some("group".to_string()),
                        NavigationMenuTrigger { id: "m-trig-1", "Group" }
                        NavigationMenuContent {
                            id: "m-content-1",
                            NavigationMenuSub {
                                id: "m-sub",
                                default_value: Some("s1".to_string()),
                                NavigationMenuList {
                                    NavigationMenuItem {
                                        value: Some("s1".to_string()),
                                        NavigationMenuTrigger { id: "sub-t1", "S1" }
                                        NavigationMenuContent {
                                            id: "sub-c1",
                                            NavigationMenuLink { id: "sub-l1", href: "#s1", "L1" }
                                        }
                                    }
                                    NavigationMenuItem {
                                        value: Some("s2".to_string()),
                                        NavigationMenuTrigger { id: "sub-t2", "S2" }
                                        NavigationMenuContent {
                                            id: "sub-c2",
                                            NavigationMenuLink { id: "sub-l2", href: "#s2", "L2" }
                                        }
                                    }
                                }
                            }
                        }
                    }
                    NavigationMenuItem {
                        value: Some("click-only".to_string()),
                        open_on_hover: Some(false),
                        NavigationMenuTrigger { id: "m-trig-2", "Click Only" }
                        NavigationMenuContent {
                            id: "m-content-2",
                            NavigationMenuLink { id: "m-link-2", href: "#2", "M2" }
                        }
                    }
                }
            }
        }
    }
}

#[test]
fn native_navigation_menu_manual_sub_disable_toggle_and_focus_outside_3473() {
    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut harness = mount_native_scenario(NativeNavManualSubAndRtlScenario);

    // Inline mode: content renders inside item, no viewport
    assert!(harness.query("#m-content-1").is_some());
    assert!(harness.query("#sub-c1").is_some());

    // #3473 guard: moving focus between outside-a and outside-b never originated in menu -> stays open
    focus_node(&mut harness, "#outside-a");
    focus_node(&mut harness, "#outside-b");
    advance_frame_and_pump(&mut harness, 0.02);
    assert!(
        harness.query("#m-content-1").is_some(),
        "#3473: focus never originated in menu, so external focus move must not dismiss"
    );

    // Manual mode inherited by Sub: hovering sub-t2 must NOT switch sub-c1 -> sub-c2
    let (s2x, s2y) = harness.center_of("#sub-t2");
    harness.move_mouse_to(s2x, s2y);
    std::thread::sleep(std::time::Duration::from_millis(80));
    advance_frame_and_pump(&mut harness, 0.02);
    assert!(harness.query("#sub-c1").is_some());
    assert!(harness.query("#sub-c2").is_none());

    // Clicking sub-t2 switches to sub-c2, and re-clicking sub-t2 keeps it open (disable_toggle=true)
    click_and_pump(&mut harness, "#sub-t2");
    assert!(harness.query("#sub-c2").is_some());
    click_and_pump(&mut harness, "#sub-t2");
    assert!(harness.query("#sub-c2").is_some());

    // RTL ArrowLeft on m-trig-1 moves forward to m-trig-2
    focus_node(&mut harness, "#m-trig-1");
    send_key_and_pump(
        &mut harness,
        Key::Named(NamedKey::ArrowLeft),
        Code::ArrowLeft,
    );
    assert_native_focus_id(&harness, "m-trig-2");

    // Manual mode click toggles m-trig-2 open and closed
    click_and_pump(&mut harness, "#m-trig-2");
    assert!(harness.query("#m-content-2").is_some());
    click_and_pump(&mut harness, "#m-trig-2");
    assert!(harness.query("#m-content-2").is_none());
}

#[test]
fn native_navigation_menu_escape_inside_content_restores_focus_visible() {
    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut harness = mount_native_scenario(NativeNavMenuViewportScenario);

    focus_node(&mut harness, "#trig-one");
    send_key_and_pump(&mut harness, Key::Named(NamedKey::Enter), Code::Enter);
    assert!(harness.query("#content-one").is_some());

    send_key_and_pump(
        &mut harness,
        Key::Named(NamedKey::ArrowDown),
        Code::ArrowDown,
    );
    assert_native_focus_id(&harness, "link-one-a");

    send_key_and_pump(&mut harness, Key::Named(NamedKey::Escape), Code::Escape);
    advance_frame_and_pump(&mut harness, 0.02);
    assert!(harness.query("#content-one").is_none());
    assert_native_focus_visible(&harness, "trig-one", true);
}

#[component]
fn NativeNavMenuWithNestedPopoverScenario() -> Element {
    use monoxus_dom_overlays_core::popover::{PopoverPositioner, PopoverPopup, PopoverPortal, PopoverRoot, PopoverTrigger};

    let mut nav_val = use_signal(|| "products".to_string());
    let mut pop_open = use_signal(|| false);

    rsx! {
        div {
            id: "nav-nested-wrapper",
            NavigationMenuRoot {
                id: "nav-nested-root",
                value: Some(nav_val()),
                on_value_change: move |v| nav_val.set(v),
                NavigationMenuList {
                    NavigationMenuItem {
                        value: Some("products".to_string()),
                        NavigationMenuTrigger { id: "nav-nested-trig", "Products" }
                        NavigationMenuContent {
                            id: "nav-nested-content",
                            PopoverRoot {
                                id: "nav-inner-popover",
                                open: pop_open(),
                                on_open_change: move |v| pop_open.set(v),
                                PopoverTrigger { id: "nav-inner-pop-trig", "Nested Popover" }
                                PopoverPortal {
                                    PopoverPositioner {
                    PopoverPopup {
                                        id: "nav-inner-pop-content",
                                        button { id: "nav-inner-pop-btn", "Pop Action" }
                                    }
                }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

#[test]
fn fm_ovl_1_and_fm_ovl_8_navigation_menu_ime_escape_and_nested_popover_escape_coordination() {
    use blitz_traits::events::{BlitzKeyEvent, KeyState, UiEvent};
    use keyboard_types::{Location, Modifiers};

    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut harness = mount_native_scenario(NativeNavMenuWithNestedPopoverScenario);
    advance_frame_and_pump(&mut harness, 0.02);

    assert!(harness.query("#nav-nested-content").is_some());

    // Open nested Popover inside NavigationMenuContent
    click_and_pump(&mut harness, "#nav-inner-pop-trig");
    advance_frame_and_pump(&mut harness, 0.02);
    assert!(harness.query("#nav-inner-pop-content").is_some());
    assert!(harness.query("#nav-nested-content").is_some());

    // FM-OVL-1: IME composing Escape must dismiss neither nested Popover nor NavigationMenu
    let ime_down = BlitzKeyEvent {
        key: Key::Named(NamedKey::Escape),
        code: Code::Escape,
        modifiers: Modifiers::default(),
        location: Location::Standard,
        is_auto_repeating: false,
        is_composing: true,
        state: KeyState::Pressed,
        text: None,
    };
    let ime_up = BlitzKeyEvent {
        key: Key::Named(NamedKey::Escape),
        code: Code::Escape,
        modifiers: Modifiers::default(),
        location: Location::Standard,
        is_auto_repeating: false,
        is_composing: true,
        state: KeyState::Released,
        text: None,
    };
    harness.dispatch(UiEvent::untimed(blitz_traits::events::UiEventData::KeyDown(ime_down)));
    harness.dispatch(UiEvent::untimed(blitz_traits::events::UiEventData::KeyUp(ime_up)));
    drain_polls_and_resolve(&mut harness);
    advance_frame_and_pump(&mut harness, 0.02);
    assert!(harness.query("#nav-inner-pop-content").is_some());
    assert!(harness.query("#nav-nested-content").is_some());

    // FM-OVL-8: First normal Escape closes ONLY nested Popover; NavigationMenu stays open
    send_key_and_pump(&mut harness, Key::Named(NamedKey::Escape), Code::Escape);
    advance_frame_and_pump(&mut harness, 0.02);
    assert!(
        harness.query("#nav-inner-pop-content").is_none(),
        "First Escape must close nested Popover"
    );
    assert!(
        harness.query("#nav-nested-content").is_some(),
        "NavigationMenu must remain open when nested Popover consumes Escape"
    );

    // Second normal Escape closes NavigationMenu
    send_key_and_pump(&mut harness, Key::Named(NamedKey::Escape), Code::Escape);
    advance_frame_and_pump(&mut harness, 0.02);
    assert!(
        harness.query("#nav-nested-content").is_none(),
        "Second Escape must close NavigationMenu"
    );
}

#[component]
fn NativeNavSubDismissAndDialogChainScenario() -> Element {
    use monoxus_dom_overlays_core::dialog::{DialogPopup, DialogPortal, DialogRoot};
    use monoxus_dom_overlays_core::popover::{PopoverPositioner, PopoverPopup, PopoverPortal, PopoverRoot, PopoverTrigger};

    let mut sub_root_val = use_signal(|| "docs".to_string());
    let mut dlg_open = use_signal(|| true);
    let mut dlg_nav_val = use_signal(|| "menu-a".to_string());
    let mut nested_pop_open = use_signal(|| false);
    let mut pop_action_clicks = use_signal(|| 0_u32);

    #[component]
    fn DialogBranchesProbe() -> Element {
        use monoxus_dom_overlays_core::dialog::DialogContext;
        let ctx = use_context::<DialogContext>();
        let branches = ctx.runtime.read().branches().join(",");
        rsx! {
            span { id: "w1-nav-dlg-branches", "{branches}" }
        }
    }

    rsx! {
        div { style: "padding: 24px;",
            // Part 1 (H-4a): NavigationMenuSub link click must dismiss enclosing NavigationMenuRoot
            NavigationMenuRoot {
                id: "w1-sub-root",
                value: Some(sub_root_val()),
                on_value_change: move |v| sub_root_val.set(v),
                NavigationMenuList {
                    NavigationMenuItem {
                        value: Some("docs".to_string()),
                        NavigationMenuTrigger { id: "w1-sub-root-trig", "Docs" }
                        NavigationMenuContent {
                            id: "w1-sub-root-content",
                            NavigationMenuSub {
                                id: "w1-inner-sub",
                                default_value: Some("guides".to_string()),
                                NavigationMenuList {
                                    NavigationMenuItem {
                                        value: Some("guides".to_string()),
                                        NavigationMenuTrigger { id: "w1-inner-sub-trig", "Guides" }
                                        NavigationMenuContent {
                                            id: "w1-inner-sub-content",
                                            NavigationMenuLink {
                                                id: "w1-inner-sub-link",
                                                href: "#guides",
                                                close_on_click: true,
                                                style: "display: inline-block; width: 100px; height: 28px;",
                                                "Getting Started"
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }

            // Part 2 (H-4b, M-2): Dialog > NavigationMenu > Popover branch chaining
            DialogRoot {
                id: "w1-nav-dlg",
                open: Some(dlg_open()),
                on_open_change: move |v| dlg_open.set(v),
                DialogPortal {
                    DialogPopup {
                        id: "w1-nav-dlg-content",
                        style: "width: 480px; height: 320px; padding: 16px; background: white;",
                        DialogBranchesProbe {}
                        span { id: "w1-nav-pop-clicks", "{pop_action_clicks()}" }
                        NavigationMenuRoot {
                            id: "w1-dlg-nav-root",
                            value: Some(dlg_nav_val()),
                            on_value_change: move |v| dlg_nav_val.set(v),
                            NavigationMenuList {
                                NavigationMenuItem {
                                    value: Some("menu-a".to_string()),
                                    NavigationMenuTrigger { id: "w1-dlg-nav-trig", "Menu A" }
                                    NavigationMenuContent {
                                        id: "w1-dlg-nav-content",
                                        force_mount: true,
                                        PopoverRoot {
                                            id: "w1-dlg-nav-pop",
                                            open: Some(nested_pop_open()),
                                            on_open_change: move |v| nested_pop_open.set(v),
                                            PopoverTrigger {
                                                id: "w1-dlg-nav-pop-trig",
                                                style: "width: 120px; height: 28px;",
                                                "Open Inner Popover"
                                            }
                                            PopoverPortal {
                                                PopoverPositioner {
                    PopoverPopup {
                                                    id: "w1-dlg-nav-pop-content",
                                                    style: "width: 160px; padding: 8px; background: white;",
                                                    button {
                                                        id: "w1-dlg-nav-pop-btn",
                                                        r#type: "button",
                                                        style: "width: 120px; height: 28px;",
                                                        onclick: move |_| pop_action_clicks.set(pop_action_clicks() + 1),
                                                        "Inner Action"
                                                    }
                                                }
                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

#[test]
fn fm_w1_nav_sub_link_dismisses_root_and_dialog_nav_popover_keeps_dialog_open() {
    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut harness = mount_native_scenario(NativeNavSubDismissAndDialogChainScenario);
    advance_frame_and_pump(&mut harness, 0.02);

    // H-4b: Dialog > NavigationMenu > Popover keeps Dialog open on Popover interaction
    assert!(harness.query("#w1-nav-dlg-content").is_some());
    assert!(harness.query("#w1-dlg-nav-content").is_some());
    click_and_pump(&mut harness, "#w1-dlg-nav-pop-trig");
    advance_frame_and_pump(&mut harness, 0.02);
    assert!(harness.query("#w1-dlg-nav-pop-content").is_some());

    // Clicking inside portalled Popover must NOT dismiss enclosing Dialog or NavigationMenu
    click_and_pump(&mut harness, "#w1-dlg-nav-pop-btn");
    advance_frame_and_pump(&mut harness, 0.02);
    assert_eq!(harness.text_content("#w1-nav-pop-clicks"), "1");
    assert!(
        harness.query("#w1-nav-dlg-content").is_some(),
        "H-4b: Dialog must remain open when clicking inside Dialog > NavigationMenu > Popover"
    );
    assert!(
        harness.query("#w1-dlg-nav-content").is_some(),
        "H-4b: NavigationMenu must remain open when clicking inside nested Popover"
    );

    // M-2: Close inner Popover & NavigationMenu (force_mount: true) -> branch must unregister from Dialog
    send_key_and_pump(&mut harness, Key::Named(NamedKey::Escape), Code::Escape);
    advance_frame_and_pump(&mut harness, 0.02);
    assert!(harness.query("#w1-dlg-nav-pop-content").is_none());
    send_key_and_pump(&mut harness, Key::Named(NamedKey::Escape), Code::Escape);
    advance_frame_and_pump(&mut harness, 0.02);
    assert!(
        !harness
            .text_content("#w1-nav-dlg-branches")
            .contains("w1-dlg-nav-content"),
        "M-2: closed force_mount NavigationMenuContent must unregister from parent Dialog OverlayBranchContext"
    );

    // Close Dialog so Part 1 sub-menu is unshielded and interactive
    send_key_and_pump(&mut harness, Key::Named(NamedKey::Escape), Code::Escape);
    advance_frame_and_pump(&mut harness, 0.02);
    assert!(harness.query("#w1-nav-dlg-content").is_none());

    // H-4a: Clicking NavigationMenuLink inside NavigationMenuSub dismisses enclosing NavigationMenuRoot
    assert!(harness.query("#w1-sub-root-content").is_some());
    assert!(harness.query("#w1-inner-sub-link").is_some());
    click_and_pump(&mut harness, "#w1-inner-sub-link");
    advance_frame_and_pump(&mut harness, 0.02);
    assert!(
        harness.query("#w1-sub-root-content").is_none(),
        "H-4a: Clicking NavigationMenuLink inside NavigationMenuSub must dismiss enclosing NavigationMenuRoot"
    );
}

#[test]
fn w8a_arrow_data_uncentered_reads_uncentered_and_focus_return_policy() {
    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());

    #[component]
    fn ArrowAndFocusReturnScenario() -> Element {
        let mut last_reason = use_signal(|| String::from("init"));
        rsx! {
            div { style: "padding: 4px;",
                button {
                    id: "w8a-outside-btn",
                    r#type: "button",
                    style: "width: 100px; height: 30px; margin-bottom: 16px;",
                    "Outside"
                }
                NavigationMenuRoot {
                    id: "w8a-af-root",
                    activation_mode: NavigationMenuActivationMode::Manual,
                    on_value_change_event: move |details: monoxus::NavigationMenu::ChangeEventDetails| {
                        last_reason.set(format!("{:?}", details.reason()));
                    },
                    NavigationMenuList {
                        id: "w8a-af-list",
                        style: "display: flex; flex-direction: row; list-style: none; padding: 0; margin: 0;",
                        NavigationMenuItem {
                            value: Some("one".to_string()),
                            NavigationMenuTrigger {
                                id: "w8a-af-trig",
                                style: "width: 24px; height: 24px;",
                                "T"
                            }
                            NavigationMenuContent {
                                id: "w8a-af-content",
                                style: "width: 220px; height: 80px;",
                                NavigationMenuLink {
                                    id: "w8a-af-link",
                                    href: "#one",
                                    close_on_click: true,
                                    "One"
                                }
                            }
                        }
                    }
                    NavigationMenuPortal {
                        NavigationMenuPositioner {
                            id: "w8a-af-pos",
                            side: PlacementSide::Bottom,
                            align: PlacementAlign::Center,
                            collision_padding: 20.0,
                            arrow_padding: 80.0,
                            NavigationMenuPopup {
                                id: "w8a-af-popup",
                                NavigationMenuArrow {
                                    id: "w8a-af-arrow",
                                    style: "width: 10px; height: 10px;",
                                }
                                NavigationMenuViewport { id: "w8a-af-vp" }
                            }
                        }
                    }
                }
                span { id: "w8a-last-reason", "{last_reason}" }
            }
        }
    }

    let mut harness = mount_native_scenario(ArrowAndFocusReturnScenario);
    harness.set_viewport_size(800, 600);
    advance_frame_and_pump(&mut harness, 0.02);

    // Open trigger -> arrow_padding (60px) forces arrow off-center on a 24px trigger,
    // so data-uncentered="" must be set from `arrow.uncentered()`.
    click_and_pump(&mut harness, "#w8a-af-trig");
    advance_frame_and_pump(&mut harness, 0.04);
    advance_frame_and_pump(&mut harness, 0.04);
    assert_eq!(
        harness.attr("#w8a-af-arrow", "data-uncentered").as_deref(),
        Some(""),
        "Clamped arrow must emit data-uncentered from arrow.uncentered(); style={:?} trig={:?} pos={:?} arrow={:?}",
        harness.attr("#w8a-af-arrow", "style"),
        harness.layout_rect("#w8a-af-trig"),
        harness.layout_rect("#w8a-af-pos"),
        harness.layout_rect("#w8a-af-arrow"),
    );

    // Escape while focus is on the trigger itself closes menu and keeps focus on trigger.
    send_key_and_pump(&mut harness, Key::Named(NamedKey::Escape), Code::Escape);
    advance_frame_and_pump(&mut harness, 0.02);
    assert_eq!(harness.attr("#w8a-af-root", "data-open"), None);
    assert_native_focus_id(&harness, "w8a-af-trig");

    // Re-open, then click outside button -> OutsidePress closes menu without stealing focus back.
    click_and_pump(&mut harness, "#w8a-af-trig");
    advance_frame_and_pump(&mut harness, 0.04);
    assert_eq!(harness.attr("#w8a-af-root", "data-open").as_deref(), Some(""));
    click_and_pump(&mut harness, "#w8a-outside-btn");
    advance_frame_and_pump(&mut harness, 0.04);
    assert_eq!(harness.attr("#w8a-af-root", "data-open"), None);
    assert_native_focus_id(&harness, "w8a-outside-btn");
}
