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
fn p1_navigation_menu_content_and_viewport_reopen_clears_pointer_events() {
    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());

    #[component]
    fn NavPointerEventsScenario() -> Element {
        let mut val = use_signal(String::new);
        let mut vp_val = use_signal(String::new);
        rsx! {
            div { style: "padding: 16px;",
                button {
                    id: "p1-nm-toggle-inline",
                    r#type: "button",
                    style: "width: 80px; height: 24px;",
                    onclick: move |_| {
                        if val().is_empty() {
                            val.set("one".to_string());
                        } else {
                            val.set(String::new());
                        }
                    },
                    "Toggle Inline"
                }
                button {
                    id: "p1-nm-toggle-vp",
                    r#type: "button",
                    style: "width: 80px; height: 24px;",
                    onclick: move |_| {
                        if vp_val().is_empty() {
                            vp_val.set("vp1".to_string());
                        } else {
                            vp_val.set(String::new());
                        }
                    },
                    "Toggle VP"
                }
                NavigationMenuRoot {
                    id: "p1-nm-inline-root",
                    value: Some(val()),
                    on_value_change: move |next| val.set(next),
                    NavigationMenuList {
                        NavigationMenuItem {
                            value: Some("one".to_string()),
                            NavigationMenuTrigger { id: "p1-nm-inline-trig", "One" }
                            NavigationMenuContent {
                                id: "p1-nm-inline-content",
                                force_mount: true,
                                style: "width: 180px; height: 80px;",
                                NavigationMenuLink { href: "#a", "Link A" }
                            }
                        }
                    }
                }
                NavigationMenuRoot {
                    id: "p1-nm-vp-root",
                    value: Some(vp_val()),
                    on_value_change: move |next| vp_val.set(next),
                    NavigationMenuList {
                        NavigationMenuItem {
                            value: Some("vp1".to_string()),
                            NavigationMenuTrigger { id: "p1-nm-vp-trig", "VP" }
                            NavigationMenuContent {
                                id: "p1-nm-vp-content",
                                style: "width: 180px; height: 80px;",
                                NavigationMenuLink { href: "#b", "Link B" }
                            }
                        }
                    }
                    NavigationMenuViewport {
                        id: "p1-nm-viewport",
                        force_mount: true,
                        style: "background: white;",
                    }
                }
            }
        }
    }

    let mut harness = mount_native_scenario(NavPointerEventsScenario);
    advance_frame_and_pump(&mut harness, 0.02);

    // Initially closed: both inline content and viewport emit pointer-events: none via Some("style")
    let inline_closed = harness
        .attr("#p1-nm-inline-content", "style")
        .unwrap_or_default();
    assert!(
        inline_closed.contains("pointer-events: none"),
        "closed inline NavigationMenuContent must emit pointer-events: none, got: {inline_closed}"
    );
    let vp_closed = harness
        .attr("#p1-nm-viewport", "style")
        .unwrap_or_default();
    assert!(
        vp_closed.contains("pointer-events: none"),
        "closed NavigationMenuViewport must emit pointer-events: none, got: {vp_closed}"
    );

    // Open inline menu -> pointer-events: none flips to pointer-events: auto (N-P0-05)
    click_and_pump(&mut harness, "#p1-nm-toggle-inline");
    advance_frame_and_pump(&mut harness, 0.02);

    let inline_open = harness
        .attr("#p1-nm-inline-content", "style")
        .unwrap_or_default();
    assert!(
        inline_open.contains("pointer-events: auto") && !inline_open.contains("pointer-events: none"),
        "reopened inline NavigationMenuContent must emit pointer-events: auto, got: {inline_open}"
    );

    // Open viewport menu -> pointer-events: none flips to pointer-events: auto (N-P0-05)
    click_and_pump(&mut harness, "#p1-nm-toggle-vp");
    advance_frame_and_pump(&mut harness, 0.02);

    let vp_open = harness
        .attr("#p1-nm-viewport", "style")
        .unwrap_or_default();
    assert!(
        vp_open.contains("pointer-events: auto") && !vp_open.contains("pointer-events: none"),
        "reopened NavigationMenuViewport must emit pointer-events: auto, got: {vp_open}"
    );
}

#[test]
fn p2_navigation_menu_viewport_frame0_suppression_data_instant_and_resize_observer() {
    use blitz_traits::events::{UiEvent, UiEventData};

    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());

    #[component]
    fn NavViewportFrame0Scenario() -> Element {
        let mut expanded_two = use_signal(|| false);
        let item_two_height = if expanded_two() { 260 } else { 180 };
        let content_two_style =
            format!("box-sizing: border-box; width: 340px; height: {item_two_height}px;");
        rsx! {
            div { style: "padding: 20px;",
                NavigationMenuRoot {
                    id: "p2-nm-root",
                    activation_mode: NavigationMenuActivationMode::Manual,
                    NavigationMenuList {
                        id: "p2-nm-list",
                        style: "display: flex; flex-direction: row; gap: 12px; list-style: none; padding: 0; margin: 0;",
                        NavigationMenuItem {
                            value: Some("one".to_string()),
                            NavigationMenuTrigger {
                                id: "p2-nm-trig-one",
                                style: "box-sizing: border-box; width: 90px; height: 28px;",
                                "One"
                            }
                            NavigationMenuContent {
                                id: "p2-nm-content-one",
                                style: "box-sizing: border-box; width: 220px; height: 110px;",
                                NavigationMenuLink {
                                    id: "p2-nm-link-one",
                                    href: "#one",
                                    "One Link"
                                }
                            }
                        }
                        NavigationMenuItem {
                            value: Some("two".to_string()),
                            NavigationMenuTrigger {
                                id: "p2-nm-trig-two",
                                style: "box-sizing: border-box; width: 90px; height: 28px;",
                                "Two"
                            }
                            NavigationMenuContent {
                                id: "p2-nm-content-two",
                                style: content_two_style,
                                button {
                                    id: "p2-nm-expand-two",
                                    r#type: "button",
                                    style: "width: 100px; height: 28px;",
                                    onclick: move |_| expanded_two.set(true),
                                    "Expand Two"
                                }
                                NavigationMenuLink {
                                    id: "p2-nm-link-two",
                                    href: "#two",
                                    "Two Link"
                                }
                            }
                        }
                    }
                    NavigationMenuViewport {
                        id: "p2-nm-viewport",
                        style: "background: white;",
                    }
                }
            }
        }
    }

    let mut harness = mount_native_scenario(NavViewportFrame0Scenario);
    assert!(harness.query("#p2-nm-viewport").is_none());

    // (a) Frame 0 (open triggered, polls & initial layout resolved, NO frame tick yet):
    // With synchronous `Element::offset_rect()` layout resolution (`O1`), Native matches Web
    // reflow and immediately measures 220x110 on Frame 0 while holding `data-instant=""` and
    // `data-starting-style=""` until the next frame tick clears them.
    let (t1x, t1y) = harness.center_of("#p2-nm-trig-one");
    let ptr_one = blitz_test_harness::mouse_pointer_event(t1x, t1y);
    harness.dispatch(UiEvent::untimed(UiEventData::PointerDown(ptr_one.clone())));
    harness.dispatch(UiEvent::untimed(UiEventData::PointerUp(ptr_one)));
    drain_polls_and_resolve(&mut harness);

    assert!(harness.query("#p2-nm-viewport").is_some());
    let frame0_style = harness
        .attr("#p2-nm-viewport", "style")
        .unwrap_or_default();
    assert!(
        frame0_style.contains("visibility: visible;")
            && !frame0_style.contains("visibility: hidden;"),
        "Frame-0 synchronously measured viewport must emit visibility: visible, got: {frame0_style}"
    );
    assert!(
        frame0_style.contains("pointer-events: auto;")
            && !frame0_style.contains("pointer-events: none;"),
        "Frame-0 synchronously measured viewport must emit pointer-events: auto, got: {frame0_style}"
    );
    assert!(
        frame0_style.contains("--radix-navigation-menu-viewport-width: 220px;")
            && frame0_style.contains("--radix-navigation-menu-viewport-height: 110px;"),
        "Frame-0 synchronously measured viewport must expose 220x110 vars, got: {frame0_style}"
    );
    assert_eq!(
        harness
            .attr("#p2-nm-viewport", "data-starting-style")
            .as_deref(),
        Some(""),
        "Frame-0 viewport must hold data-starting-style until next frame"
    );
    assert_eq!(
        harness.attr("#p2-nm-viewport", "data-instant").as_deref(),
        Some(""),
        "Frame-0 initial None -> Some(220, 110) must emit data-instant to suppress initial size transition"
    );

    // (b) Frame ticks clear data-instant (1st frame) and data-starting-style (double-rAF)
    // while staying visible & interactive.
    advance_frame_and_pump(&mut harness, 0.02);
    assert_eq!(
        harness.attr("#p2-nm-viewport", "data-instant"),
        None,
        "data-instant must clear on the next frame"
    );
    advance_frame_and_pump(&mut harness, 0.02);
    assert_eq!(
        harness.attr("#p2-nm-viewport", "data-starting-style"),
        None,
        "data-starting-style must clear after measurement double-rAF"
    );
    let frame1_style = harness
        .attr("#p2-nm-viewport", "style")
        .unwrap_or_default();
    assert!(
        frame1_style.contains("visibility: visible;")
            && frame1_style.contains("pointer-events: auto;"),
        "Settled open viewport must retain visibility: visible and pointer-events: auto, got: {frame1_style}"
    );

    // (c) Switching from item one (220x110) to item two (340x180) updates vars WITHOUT data-instant.
    click_and_pump(&mut harness, "#p2-nm-trig-two");

    let switch_style = harness
        .attr("#p2-nm-viewport", "style")
        .unwrap_or_default();
    assert!(
        switch_style.contains("--radix-navigation-menu-viewport-width: 340px;")
            && switch_style.contains("--radix-navigation-menu-viewport-height: 180px;"),
        "Switching to item two must update viewport vars to 340x180, got: {switch_style}"
    );
    assert!(
        switch_style.contains("visibility: visible;")
            && switch_style.contains("pointer-events: auto;"),
        "Switching items must preserve visibility: visible and pointer-events: auto, got: {switch_style}"
    );
    assert_eq!(
        harness.attr("#p2-nm-viewport", "data-instant"),
        None,
        "Switching between items (Some -> Some) must NOT emit data-instant"
    );

    // (d) Live ResizeObserver updates viewport dimensions when active content resizes (180 -> 260px) WITHOUT data-instant.
    click_and_pump(&mut harness, "#p2-nm-expand-two");
    advance_frame_and_pump(&mut harness, 0.02);

    let resized_style = harness
        .attr("#p2-nm-viewport", "style")
        .unwrap_or_default();
    assert!(
        resized_style.contains("--radix-navigation-menu-viewport-width: 340px;")
            && resized_style.contains("--radix-navigation-menu-viewport-height: 260px;"),
        "ResizeObserver must update viewport height to 260px on active content resize, got: {resized_style}"
    );
    assert_eq!(
        harness.attr("#p2-nm-viewport", "data-instant"),
        None,
        "Active content resize (Some -> Some) must NOT emit data-instant"
    );

    // (e) Unmeasured (0x0 initial content) suppression contract: viewport STILL emits
    // visibility: hidden + pointer-events: none + data-starting-style + data-instant and omits
    // width/height vars until non-zero layout arrives.
    #[component]
    fn NavViewportZeroInitialScenario() -> Element {
        let mut sized = use_signal(|| false);
        let content_style = if sized() {
            "box-sizing: border-box; width: 200px; height: 90px;"
        } else {
            "box-sizing: border-box; width: 0px; height: 0px; overflow: hidden;"
        };
        rsx! {
            div { style: "padding: 20px;",
                NavigationMenuRoot {
                    id: "p2-nm-zero-root",
                    activation_mode: NavigationMenuActivationMode::Manual,
                    NavigationMenuList {
                        id: "p2-nm-zero-list",
                        style: "display: flex; flex-direction: row; list-style: none; padding: 0; margin: 0;",
                        NavigationMenuItem {
                            value: Some("zero".to_string()),
                            NavigationMenuTrigger {
                                id: "p2-nm-zero-trig",
                                style: "box-sizing: border-box; width: 90px; height: 28px;",
                                "Zero"
                            }
                            NavigationMenuContent {
                                id: "p2-nm-zero-content",
                                style: content_style,
                                NavigationMenuLink {
                                    id: "p2-nm-zero-link",
                                    href: "#zero",
                                    "Zero Link"
                                }
                            }
                        }
                        button {
                            id: "p2-nm-zero-size-btn",
                            r#type: "button",
                            style: "width: 90px; height: 28px;",
                            onclick: move |_| sized.set(true),
                            "Reveal Size"
                        }
                    }
                    NavigationMenuViewport {
                        id: "p2-nm-zero-viewport",
                        style: "background: white;",
                    }
                }
            }
        }
    }

    let mut zero_harness = mount_native_scenario(NavViewportZeroInitialScenario);
    let (zx, zy) = zero_harness.center_of("#p2-nm-zero-trig");
    let ptr_zero = blitz_test_harness::mouse_pointer_event(zx, zy);
    zero_harness.dispatch(UiEvent::untimed(UiEventData::PointerDown(ptr_zero.clone())));
    zero_harness.dispatch(UiEvent::untimed(UiEventData::PointerUp(ptr_zero)));
    drain_polls_and_resolve(&mut zero_harness);

    let zero_style = zero_harness
        .attr("#p2-nm-zero-viewport", "style")
        .unwrap_or_default();
    assert!(
        zero_style.contains("visibility: hidden;")
            && !zero_style.contains("visibility: visible;"),
        "Unmeasured 0x0 viewport must emit visibility: hidden, got: {zero_style}"
    );
    assert!(
        zero_style.contains("pointer-events: none;")
            && !zero_style.contains("pointer-events: auto;"),
        "Unmeasured 0x0 viewport must emit pointer-events: none, got: {zero_style}"
    );
    assert!(
        !zero_style.contains("--radix-navigation-menu-viewport-width:")
            && !zero_style.contains("--radix-navigation-menu-viewport-height:"),
        "Unmeasured 0x0 viewport must omit width/height vars, got: {zero_style}"
    );
    assert_eq!(
        zero_harness
            .attr("#p2-nm-zero-viewport", "data-starting-style")
            .as_deref(),
        Some(""),
        "Unmeasured 0x0 viewport must hold data-starting-style"
    );
    assert_eq!(
        zero_harness
            .attr("#p2-nm-zero-viewport", "data-instant")
            .as_deref(),
        Some(""),
        "Unmeasured 0x0 viewport must hold data-instant"
    );

    // Once non-zero layout arrives, viewport reveals with measured vars.
    click_and_pump(&mut zero_harness, "#p2-nm-zero-size-btn");
    advance_frame_and_pump(&mut zero_harness, 0.02);
    let revealed_style = zero_harness
        .attr("#p2-nm-zero-viewport", "style")
        .unwrap_or_default();
    assert!(
        revealed_style.contains("visibility: visible;")
            && revealed_style.contains("pointer-events: auto;")
            && revealed_style.contains("--radix-navigation-menu-viewport-width: 200px;")
            && revealed_style.contains("--radix-navigation-menu-viewport-height: 90px;"),
        "Viewport must reveal with 200x90 vars once non-zero layout arrives, got: {revealed_style}"
    );
}

#[test]
fn p4_navigation_menu_viewport_mid_exit_reopen_suppresses_starting_style() {
    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());

    #[component]
    fn NavViewportMidExitScenario() -> Element {
        rsx! {
            style {
                "#p4-nm-viewport {{ background: white; transition: opacity 200ms ease; }} #p4-nm-viewport[data-ending-style] {{ opacity: 0; }}"
            }
            div { style: "padding: 20px;",
                NavigationMenuRoot {
                    id: "p4-nm-root",
                    activation_mode: NavigationMenuActivationMode::Manual,
                    NavigationMenuList {
                        id: "p4-nm-list",
                        style: "display: flex; flex-direction: row; gap: 12px; list-style: none; padding: 0; margin: 0;",
                        NavigationMenuItem {
                            value: Some("one".to_string()),
                            NavigationMenuTrigger {
                                id: "p4-nm-trig-one",
                                style: "box-sizing: border-box; width: 90px; height: 28px;",
                                "One"
                            }
                            NavigationMenuContent {
                                id: "p4-nm-content-one",
                                style: "box-sizing: border-box; width: 220px; height: 110px;",
                                NavigationMenuLink {
                                    id: "p4-nm-link-one",
                                    href: "#one",
                                    "One Link"
                                }
                            }
                        }
                    }
                    NavigationMenuViewport {
                        id: "p4-nm-viewport",
                    }
                }
            }
        }
    }

    let mut harness = mount_native_scenario(NavViewportMidExitScenario);
    assert!(harness.query("#p4-nm-viewport").is_none());

    // 1. Open and settle (Frame 0 -> Frame 1 -> Frame 2).
    click_and_pump(&mut harness, "#p4-nm-trig-one");
    advance_frame_and_pump(&mut harness, 0.02);
    assert!(harness.query("#p4-nm-viewport").is_some());
    assert_eq!(
        harness.attr("#p4-nm-viewport", "data-state").as_deref(),
        Some("open")
    );
    assert_eq!(harness.attr("#p4-nm-viewport", "data-starting-style"), None);
    assert_eq!(harness.attr("#p4-nm-viewport", "data-instant"), None);

    // 2. Close via Escape -> enters Suspended exit transition (still mounted with data-ending-style).
    send_key_and_pump(&mut harness, Key::Named(NamedKey::Escape), Code::Escape);
    assert!(
        harness.query("#p4-nm-viewport").is_some(),
        "Viewport must stay mounted during exit transition"
    );
    assert_eq!(
        harness.attr("#p4-nm-viewport", "data-state").as_deref(),
        Some("closed")
    );
    assert_eq!(
        harness
            .attr("#p4-nm-viewport", "data-ending-style")
            .as_deref(),
        Some(""),
        "Closing viewport must emit data-ending-style while exiting"
    );

    // 3. Reopen mid-exit before transition completes -> MUST NOT snap back to data-starting-style or data-instant.
    let (tx, ty) = harness.center_of("#p4-nm-trig-one");
    let ptr = blitz_test_harness::mouse_pointer_event(tx, ty);
    harness.dispatch(blitz_traits::events::UiEvent::untimed(
        blitz_traits::events::UiEventData::PointerDown(ptr.clone()),
    ));
    harness.dispatch(blitz_traits::events::UiEvent::untimed(
        blitz_traits::events::UiEventData::PointerUp(ptr),
    ));
    drain_polls_and_resolve(&mut harness);

    assert_eq!(
        harness.attr("#p4-nm-viewport", "data-state").as_deref(),
        Some("open")
    );
    assert_eq!(
        harness.attr("#p4-nm-viewport", "data-starting-style"),
        None,
        "Mid-exit reopen must suppress data-starting-style so CSS transition reverses smoothly"
    );
    assert_eq!(
        harness.attr("#p4-nm-viewport", "data-ending-style"),
        None,
        "Mid-exit reopen must clear data-ending-style"
    );
    assert_eq!(
        harness.attr("#p4-nm-viewport", "data-instant"),
        None,
        "Mid-exit reopen with retained size must not emit data-instant"
    );

    // 4. Close fully past transition duration -> unmounts, then fresh reopen emits data-starting-style + data-instant on Frame 0 again.
    advance_frame_and_pump(&mut harness, 0.02);
    send_key_and_pump(&mut harness, Key::Named(NamedKey::Escape), Code::Escape);
    advance_frame_and_pump(&mut harness, 0.30);
    assert!(
        harness.query("#p4-nm-viewport").is_none(),
        "Viewport must unmount once exit transition finishes"
    );

    let (tx, ty) = harness.center_of("#p4-nm-trig-one");
    let ptr2 = blitz_test_harness::mouse_pointer_event(tx, ty);
    harness.dispatch(blitz_traits::events::UiEvent::untimed(
        blitz_traits::events::UiEventData::PointerDown(ptr2.clone()),
    ));
    harness.dispatch(blitz_traits::events::UiEvent::untimed(
        blitz_traits::events::UiEventData::PointerUp(ptr2),
    ));
    drain_polls_and_resolve(&mut harness);
    assert_eq!(
        harness
            .attr("#p4-nm-viewport", "data-starting-style")
            .as_deref(),
        Some(""),
        "Fresh open after full close must restore Frame-0 data-starting-style"
    );
    assert_eq!(
        harness.attr("#p4-nm-viewport", "data-instant").as_deref(),
        Some(""),
        "Fresh open after full close must emit Frame-0 data-instant"
    );
}

#[test]
fn fm_nm_5_and_6_controlled_close_size_freeze_and_mid_exit_reopen_suppresses_starting_style() {
    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());

    #[component]
    fn NavControlledCloseScenario() -> Element {
        let mut val = use_signal(String::new);
        rsx! {
            style {
                "#fm5-popup {{ background: white; transition: opacity 200ms ease; }} #fm5-popup[data-ending-style] {{ opacity: 0; }}"
            }
            div { style: "padding: 20px;",
                button {
                    id: "fm5-open-btn",
                    r#type: "button",
                    onclick: move |_| val.set("one".to_string()),
                    "Open Controlled"
                }
                button {
                    id: "fm5-close-btn",
                    r#type: "button",
                    onclick: move |_| val.set(String::new()),
                    "Close Controlled"
                }
                NavigationMenuRoot {
                    id: "fm5-root",
                    value: Some(val()),
                    on_value_change: move |next| val.set(next),
                    activation_mode: NavigationMenuActivationMode::Manual,
                    NavigationMenuList {
                        style: "display: flex; flex-direction: row; gap: 12px; list-style: none; padding: 0; margin: 0;",
                        NavigationMenuItem {
                            value: Some("one".to_string()),
                            NavigationMenuTrigger {
                                id: "fm5-trig-one",
                                style: "width: 90px; height: 28px;",
                                "One"
                            }
                            NavigationMenuContent {
                                id: "fm5-content-one",
                                style: "box-sizing: border-box; width: 240px; height: 130px;",
                                NavigationMenuLink { href: "#one", "One Link" }
                            }
                        }
                    }
                    NavigationMenuPortal {
                        NavigationMenuPositioner {
                            id: "fm5-positioner",
                            side_offset: 8.0,
                            NavigationMenuPopup {
                                id: "fm5-popup",
                                NavigationMenuViewport { id: "fm5-viewport" }
                            }
                        }
                    }
                }
            }
        }
    }

    let mut harness = mount_native_scenario(NavControlledCloseScenario);

    // Open controlled and settle past transition so --popup-width/height reset to auto.
    click_and_pump(&mut harness, "#fm5-open-btn");
    advance_frame_and_pump(&mut harness, 0.25);
    assert!(harness.query("#fm5-popup").is_some());
    let open_pos_style = harness.attr("#fm5-positioner", "style").unwrap_or_default();
    assert!(
        open_pos_style.contains("--positioner-width: 240px;")
            && open_pos_style.contains("--positioner-height: 130px;"),
        "Settled positioner must hold 240x130, got: {open_pos_style}"
    );

    // FM-NM-5: Controlled close sets value = "" -> freezes last valid positioner size (240x130)
    // into --popup-width / --popup-height during exit transition.
    click_and_pump(&mut harness, "#fm5-close-btn");
    assert!(
        harness.query("#fm5-popup").is_some(),
        "Popup must remain mounted during exit transition"
    );
    assert_eq!(
        harness.attr("#fm5-popup", "data-closed").as_deref(),
        Some("")
    );
    assert_eq!(
        harness.attr("#fm5-popup", "data-ending-style").as_deref(),
        Some("")
    );
    let frozen_popup_style = harness.attr("#fm5-popup", "style").unwrap_or_default();
    assert!(
        frozen_popup_style.contains("--popup-width: 240px;")
            && frozen_popup_style.contains("--popup-height: 130px;"),
        "FM-NM-5: Controlled close must freeze last valid positioner size into --popup-*, got: {frozen_popup_style}"
    );

    // FM-NM-6: Mid-exit re-entry suppresses data-starting-style replay on Popup.
    click_and_pump(&mut harness, "#fm5-open-btn");
    assert_eq!(
        harness.attr("#fm5-popup", "data-open").as_deref(),
        Some("")
    );
    assert_eq!(harness.attr("#fm5-popup", "data-ending-style"), None);
    assert_eq!(
        harness.attr("#fm5-popup", "data-starting-style"),
        None,
        "FM-NM-6: Re-entering mid-exit must suppress data-starting-style replay"
    );
}

#[test]
fn rc_4_3_and_4_4_single_owner_sizing_no_mount_guard_and_exiting_pointer_events() {
    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());

    #[component]
    fn Rc43And44Scenario() -> Element {
        rsx! {
            style {
                "body {{ margin: 0; padding: 0; }} \
                 #rc43-positioner {{ width: var(--positioner-width); height: var(--positioner-height); }} \
                 #rc43-popup {{ width: var(--popup-width); height: var(--popup-height); background: white; transition: width 180ms ease, height 180ms ease; }} \
                 #rc43-viewport {{ width: 100%; height: 100%; overflow: hidden; position: relative; }} \
                 .rc43-content {{ height: 100%; width: auto; transition: opacity 175ms ease; }} \
                 .rc43-content[data-ending-style] {{ opacity: 0; }}"
            }
            NavigationMenuRoot {
                id: "rc43-root",
                activation_mode: NavigationMenuActivationMode::Manual,
                style: "position: relative; margin-left: 120px; margin-top: 60px;",
                NavigationMenuList {
                    style: "display: flex; flex-direction: row; gap: 12px; list-style: none; padding: 0; margin: 0;",
                    NavigationMenuItem {
                        value: Some("components".to_string()),
                        NavigationMenuTrigger {
                            id: "rc43-trig-components",
                            style: "box-sizing: border-box; width: 110px; height: 32px;",
                            "Components"
                        }
                        NavigationMenuContent {
                            id: "rc43-content-components",
                            class: "rc43-content",
                            ul {
                                style: "box-sizing: border-box; width: 600px; height: 280px; margin: 0; padding: 0; list-style: none;",
                                li { NavigationMenuLink { href: "#comp", "Alert Dialog" } }
                            }
                        }
                    }
                    NavigationMenuItem {
                        value: Some("with-icon".to_string()),
                        NavigationMenuTrigger {
                            id: "rc43-trig-with-icon",
                            style: "box-sizing: border-box; width: 100px; height: 32px;",
                            "With Icon"
                        }
                        NavigationMenuContent {
                            id: "rc43-content-with-icon",
                            class: "rc43-content",
                            ul {
                                style: "box-sizing: border-box; width: 200px; height: 116px; margin: 0; padding: 0; list-style: none;",
                                li { NavigationMenuLink { href: "#icon", "Backlog" } }
                            }
                        }
                    }
                }
                NavigationMenuPortal {
                    NavigationMenuPositioner {
                        id: "rc43-positioner",
                        side: PlacementSide::Bottom,
                        align: PlacementAlign::Start,
                        side_offset: 8.0,
                        NavigationMenuPopup {
                            id: "rc43-popup",
                            NavigationMenuViewport { id: "rc43-viewport" }
                        }
                    }
                }
            }
        }
    }

    let mut harness = mount_native_scenario(Rc43And44Scenario);
    harness.set_viewport_size(1024, 900);
    advance_frame_and_pump(&mut harness, 0.02);

    // 1. Open Components (600x280)
    click_and_pump(&mut harness, "#rc43-trig-components");
    let comp_style_initial = harness
        .attr("#rc43-content-components", "style")
        .unwrap_or_default();
    assert!(
        !comp_style_initial.contains("transition-duration: 0s")
            && !comp_style_initial.contains("animation-name: none"),
        "RC-4.4: Positioned NavigationMenuContent must not inject mount-guard transition-duration: 0s, got: {comp_style_initial}"
    );
    advance_frame_and_pump(&mut harness, 0.02);
    advance_frame_and_pump(&mut harness, 0.25);

    let pos_comp_style = harness.attr("#rc43-positioner", "style").unwrap_or_default();
    assert!(
        pos_comp_style.contains("--positioner-width: 600px;")
            && pos_comp_style.contains("--positioner-height: 280px;"),
        "RC-4.3: Components must settle at 600x280, got: {pos_comp_style}"
    );

    // 2. Switch Components (600x280) -> With Icon (200x116)
    click_and_pump(&mut harness, "#rc43-trig-with-icon");

    // Exiting Components content must stay mounted during 175ms exit and carry pointer-events: none
    let exiting_style = harness
        .attr("#rc43-content-components", "style")
        .expect("RC-4.4: Exiting positioned content must remain mounted during opacity transition");
    assert!(
        exiting_style.contains("pointer-events: none;"),
        "RC-4.4: Exiting positioned content must carry pointer-events: none;, got: {exiting_style}"
    );

    let icon_content_style = harness
        .attr("#rc43-content-with-icon", "style")
        .unwrap_or_default();
    assert!(
        !icon_content_style.contains("transition-duration: 0s"),
        "RC-4.4: Entering positioned NavigationMenuContent must not inject transition-duration: 0s, got: {icon_content_style}"
    );

    // Advance past 180ms popup transition -> settles BOTH width (200px) AND height (116px)
    advance_frame_and_pump(&mut harness, 0.02);
    advance_frame_and_pump(&mut harness, 0.25);

    let pos_icon_style = harness.attr("#rc43-positioner", "style").unwrap_or_default();
    let pop_icon_style = harness.attr("#rc43-popup", "style").unwrap_or_default();
    assert!(
        pos_icon_style.contains("--positioner-width: 200px;")
            && pos_icon_style.contains("--positioner-height: 116px;"),
        "RC-4.3: With Icon must settle BOTH width (200px) and height (116px), got: {pos_icon_style}"
    );
    assert!(
        pop_icon_style.contains("--popup-width: auto;")
            && pop_icon_style.contains("--popup-height: auto;"),
        "RC-4.3: Settled popup must reset cleanly to auto without ResizeObserver re-entry, got: {pop_icon_style}"
    );

    let pop_rect = harness.layout_rect("#rc43-popup");
    assert!(
        (pop_rect.width - 200.0).abs() <= 2.0 && (pop_rect.height - 116.0).abs() <= 2.0,
        "RC-4.3: Settled popup layout box must be 200x116 (not stuck at 280px height), got: {}x{}",
        pop_rect.width,
        pop_rect.height
    );

    // Additional frame advances must NOT re-trigger ResizeObserver sizing transitions
    advance_frame_and_pump(&mut harness, 0.05);
    let pop_after_extra_frame = harness.attr("#rc43-popup", "style").unwrap_or_default();
    assert!(
        pop_after_extra_frame.contains("--popup-width: auto;")
            && pop_after_extra_frame.contains("--popup-height: auto;"),
        "RC-4.3: ResizeObserver must not re-enter sizing transitions after settling, got: {pop_after_extra_frame}"
    );
}
