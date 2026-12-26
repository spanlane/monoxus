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
fn fm_nm_1_and_2_positioner_inset_adaptive_origin_data_instant_and_window_resize() {
    use blitz_traits::events::{UiEvent, UiEventData};

    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());

    #[component]
    fn NavPositionerScenario() -> Element {
        rsx! {
            div { style: "padding: 24px;",
                NavigationMenuRoot {
                    id: "fm1-nm-root",
                    activation_mode: NavigationMenuActivationMode::Manual,
                    NavigationMenuList {
                        id: "fm1-nm-list",
                        style: "display: flex; flex-direction: row; gap: 12px; list-style: none; padding: 0; margin: 0;",
                        NavigationMenuItem {
                            value: Some("guides".to_string()),
                            NavigationMenuTrigger {
                                id: "fm1-trig-guides",
                                style: "box-sizing: border-box; width: 110px; height: 32px;",
                                "Guides"
                                NavigationMenuIcon { id: "fm1-icon-guides" }
                            }
                            NavigationMenuContent {
                                id: "fm1-content-guides",
                                style: "box-sizing: border-box; width: 260px; height: 140px;",
                                NavigationMenuLink {
                                    id: "fm1-link-intro",
                                    href: "#intro",
                                    "Intro"
                                }
                            }
                        }
                    }
                    NavigationMenuPortal {
                        id: "fm1-portal",
                        NavigationMenuBackdrop { id: "fm1-backdrop" }
                        NavigationMenuPositioner {
                            id: "fm1-positioner",
                            side: PlacementSide::Bottom,
                            align: PlacementAlign::Start,
                            side_offset: 8.0,
                            NavigationMenuPopup {
                                id: "fm1-popup",
                                style: "box-sizing: border-box; width: 260px; height: 140px; background: white;",
                                NavigationMenuArrow {
                                    id: "fm1-arrow",
                                    style: "width: 10px; height: 6px;",
                                }
                                NavigationMenuViewport {
                                    id: "fm1-viewport",
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    let mut harness = mount_native_scenario(NavPositionerScenario);
    assert!(harness.query("#fm1-positioner").is_none());
    assert_eq!(harness.attr("#fm1-trig-guides", "data-popup-open"), None);
    assert_eq!(harness.attr("#fm1-icon-guides", "data-popup-open"), None);
    assert_eq!(
        harness.attr("#fm1-icon-guides", "aria-hidden").as_deref(),
        Some("true")
    );
    assert_eq!(harness.text_content("#fm1-icon-guides").trim(), "▼");
    assert_eq!(
        harness
            .attr("#fm1-trig-guides", "data-navigation-menu-trigger")
            .as_deref(),
        Some("")
    );

    // FM-NM-1 Frame 0: click trigger without advancing animation frame yet.
    let (tx, ty) = harness.center_of("#fm1-trig-guides");
    let ptr = blitz_test_harness::mouse_pointer_event(tx, ty);
    harness.dispatch(UiEvent::untimed(UiEventData::PointerDown(ptr.clone())));
    harness.dispatch(UiEvent::untimed(UiEventData::PointerUp(ptr)));
    drain_polls_and_resolve(&mut harness);

    assert!(harness.query("#fm1-positioner").is_some());
    assert!(harness.query("#fm1-popup").is_some());
    assert!(harness.query("#fm1-backdrop").is_some());
    assert!(harness.query("#fm1-arrow").is_some());

    assert_eq!(
        harness.attr("#fm1-trig-guides", "data-popup-open").as_deref(),
        Some("")
    );
    assert_eq!(
        harness.attr("#fm1-trig-guides", "data-pressed").as_deref(),
        Some("")
    );
    assert_eq!(
        harness.attr("#fm1-trig-guides", "aria-controls").as_deref(),
        Some("fm1-popup")
    );
    assert_eq!(
        harness.attr("#fm1-icon-guides", "data-popup-open").as_deref(),
        Some("")
    );
    assert_eq!(
        harness.attr("#fm1-positioner", "data-open").as_deref(),
        Some("")
    );
    assert_eq!(harness.attr("#fm1-positioner", "data-closed"), None);
    assert_eq!(
        harness.attr("#fm1-positioner", "data-instant").as_deref(),
        Some(""),
        "FM-NM-1: Initial open must mount Positioner with data-instant=\"\""
    );
    assert_eq!(
        harness.attr("#fm1-backdrop", "role").as_deref(),
        Some("presentation")
    );
    assert_eq!(
        harness.attr("#fm1-backdrop", "data-open").as_deref(),
        Some("")
    );
    assert_eq!(
        harness.attr("#fm1-arrow", "aria-hidden").as_deref(),
        Some("true")
    );

    // Advance past coordinate lock frame -> inset left/top without transform: translate,
    // unprefixed CSS vars populated, and data-instant removed.
    advance_frame_and_pump(&mut harness, 0.02);
    advance_frame_and_pump(&mut harness, 0.02);

    let pos_style = harness
        .attr("#fm1-positioner", "style")
        .unwrap_or_default();
    assert!(
        pos_style.contains("left:") && pos_style.contains("top:"),
        "FM-NM-1: InsetAdaptiveOrigin must use inset left/top coordinates, got: {pos_style}"
    );
    assert!(
        !pos_style.contains("transform: translate"),
        "FM-NM-1: InsetAdaptiveOrigin must not emit transform: translate, got: {pos_style}"
    );
    assert!(
        pos_style.contains("--available-width:")
            && pos_style.contains("--available-height:")
            && pos_style.contains("--anchor-width:")
            && pos_style.contains("--anchor-height:")
            && pos_style.contains("--transform-origin:"),
        "Positioner must publish unprefixed floating CSS vars, got: {pos_style}"
    );
    assert_eq!(
        harness.attr("#fm1-positioner", "data-instant"),
        None,
        "FM-NM-1: data-instant must clear after coordinate lock (pos_style={pos_style})"
    );

    // FM-NM-2: Window resize via dispatch_window_resize() arms data-instant for 100ms.
    oxidase::dom::document().dispatch_window_resize();
    drain_polls_and_resolve(&mut harness);
    assert_eq!(
        harness.attr("#fm1-positioner", "data-instant").as_deref(),
        Some(""),
        "FM-NM-2: dispatch_window_resize() must arm data-instant synchronously"
    );

    std::thread::sleep(std::time::Duration::from_millis(120));
    advance_frame_and_pump(&mut harness, 0.02);
    assert_eq!(
        harness.attr("#fm1-positioner", "data-instant"),
        None,
        "FM-NM-2: data-instant must clear after 100ms resize timeout"
    );
}

#[test]
fn fm_nm_7_9_10_rtl_activation_direction_portaled_click_patient_click_and_link_close_on_click()
{
    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());

    #[component]
    fn NavBehaviorScenario() -> Element {
        let mut reasons = use_signal(Vec::<String>::new);
        let mut popup_btn_clicks = use_signal(|| 0_u32);
        rsx! {
            div { style: "padding: 24px;",
                span { id: "fm7-reasons", "{reasons().join(\",\")}" }
                span { id: "fm9-popup-clicks", "{popup_btn_clicks()}" }
                NavigationMenuRoot {
                    id: "fm7-root",
                    dir: Direction::Rtl,
                    delay: Some(30),
                    close_delay: 50,
                    on_value_change_event: move |evt: NavigationMenuChangeEventDetails| {
                        reasons.write().push(evt.reason().as_str().to_string());
                    },
                    NavigationMenuList {
                        id: "fm7-list",
                        style: "display: flex; flex-direction: row; gap: 12px; list-style: none; padding: 0; margin: 0; direction: rtl;",
                        NavigationMenuItem {
                            value: Some("first".to_string()),
                            NavigationMenuTrigger {
                                id: "fm7-trig-first",
                                style: "box-sizing: border-box; width: 100px; height: 32px;",
                                "First"
                            }
                            NavigationMenuContent {
                                id: "fm7-content-first",
                                style: "box-sizing: border-box; width: 280px; height: 150px;",
                                button {
                                    id: "fm9-inner-popup-btn",
                                    r#type: "button",
                                    style: "width: 100px; height: 28px;",
                                    onclick: move |_| popup_btn_clicks.set(popup_btn_clicks() + 1),
                                    "Popup Action"
                                }
                                NavigationMenuLink {
                                    id: "fm10-link-default",
                                    href: "#stay",
                                    style: "display: inline-block; width: 80px; height: 24px;",
                                    "Default Stay"
                                }
                                // Nested NavigationMenuRoot auto-detects nesting -> renders <div> with data-nested=""
                                NavigationMenuRoot {
                                    id: "fm10-nested-root",
                                    default_value: Some("sub-one".to_string()),
                                    NavigationMenuList {
                                        NavigationMenuItem {
                                            value: Some("sub-one".to_string()),
                                            NavigationMenuTrigger {
                                                id: "fm10-nested-trig",
                                                "Sub One"
                                            }
                                            NavigationMenuContent {
                                                id: "fm10-nested-content",
                                                NavigationMenuLink {
                                                    id: "fm10-nested-link-close",
                                                    href: "#cascade-close",
                                                    close_on_click: true,
                                                    style: "display: inline-block; width: 90px; height: 24px;",
                                                    "Close Cascade"
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                        NavigationMenuItem {
                            value: Some("second".to_string()),
                            NavigationMenuTrigger {
                                id: "fm7-trig-second",
                                style: "box-sizing: border-box; width: 100px; height: 32px;",
                                "Second"
                            }
                            NavigationMenuContent {
                                id: "fm7-content-second",
                                style: "box-sizing: border-box; width: 280px; height: 150px;",
                                NavigationMenuLink {
                                    id: "fm7-link-second",
                                    href: "#second",
                                    "Second Link"
                                }
                            }
                        }
                    }
                    NavigationMenuPortal {
                        NavigationMenuPositioner {
                            id: "fm7-positioner",
                            side_offset: 8.0,
                            NavigationMenuPopup {
                                id: "fm7-popup",
                                style: "background: white;",
                                NavigationMenuViewport { id: "fm7-viewport" }
                            }
                        }
                    }
                }
            }
        }
    }

    let mut harness = mount_native_scenario(NavBehaviorScenario);

    // FM-NM-10 (Patient click): Hover-open trig-first (30ms delay), click at ~120ms (<500ms) -> STAYS OPEN;
    // then wait past 550ms -> click closes it!
    let (f_x, f_y) = harness.center_of("#fm7-trig-first");
    harness.move_mouse_to(f_x, f_y);
    std::thread::sleep(std::time::Duration::from_millis(50));
    advance_frame_and_pump(&mut harness, 0.02);
    assert!(harness.query("#fm7-content-first").is_some());

    std::thread::sleep(std::time::Duration::from_millis(120));
    click_and_pump(&mut harness, "#fm7-trig-first");
    assert!(
        harness.query("#fm7-content-first").is_some(),
        "FM-NM-10: Clicking hover-opened trigger at 120ms (<500ms patient-click threshold) must keep menu open"
    );

    // FM-NM-9: Clicking inside portaled Popup must NOT trigger outside-press dismissal.
    click_and_pump(&mut harness, "#fm9-inner-popup-btn");
    advance_frame_and_pump(&mut harness, 0.02);
    assert_eq!(harness.text_content("#fm9-popup-clicks"), "1");
    assert!(
        harness.query("#fm7-content-first").is_some(),
        "FM-NM-9: Click inside portaled Popup must not dismiss menu"
    );

    // FM-NM-10 (Link default close_on_click = false): Clicking default Link keeps menu open.
    click_and_pump(&mut harness, "#fm10-link-default");
    advance_frame_and_pump(&mut harness, 0.02);
    assert!(
        harness.query("#fm7-content-first").is_some(),
        "FM-NM-10: NavigationMenuLink with default close_on_click=false must keep menu open"
    );

    // Nested NavigationMenuRoot auto-detects nesting -> emits data-nested="" and renders <div>.
    assert_eq!(
        harness.attr("#fm10-nested-root", "data-nested").as_deref(),
        Some("")
    );

    // FM-NM-7: RTL physical-rect data-activation-direction.
    // In RTL flex row, trig-first is physically RIGHT of trig-second, so switching first -> second
    // moves physically LEFT (data-activation-direction="left"), and back moves RIGHT ("right").
    let r_first = harness.layout_rect("#fm7-trig-first");
    let r_second = harness.layout_rect("#fm7-trig-second");
    let expected_first_to_second = if r_second.x < r_first.x {
        "left"
    } else {
        "right"
    };
    let expected_second_to_first = if r_first.x < r_second.x {
        "left"
    } else {
        "right"
    };

    click_and_pump(&mut harness, "#fm7-trig-second");
    advance_frame_and_pump(&mut harness, 0.02);
    assert_eq!(
        harness
            .attr("#fm7-content-second", "data-activation-direction")
            .as_deref(),
        Some(expected_first_to_second),
        "FM-NM-7: RTL activation direction must match physical rect delta"
    );

    click_and_pump(&mut harness, "#fm7-trig-first");
    advance_frame_and_pump(&mut harness, 0.02);
    assert_eq!(
        harness
            .attr("#fm7-content-first", "data-activation-direction")
            .as_deref(),
        Some(expected_second_to_first),
        "FM-NM-7: Reverse switch must match physical rect delta"
    );

    // Wait past 550ms patient-click threshold -> clicking active trigger now closes it.
    std::thread::sleep(std::time::Duration::from_millis(450));
    click_and_pump(&mut harness, "#fm7-trig-first");
    advance_frame_and_pump(&mut harness, 0.02);
    assert!(
        harness.query("#fm7-content-first").is_none(),
        "FM-NM-10: Clicking active trigger after >=500ms must close menu"
    );

    // Reopen and click nested Link with close_on_click=true -> cascades LinkPress close to parent root!
    click_and_pump(&mut harness, "#fm7-trig-first");
    advance_frame_and_pump(&mut harness, 0.02);
    assert!(harness.query("#fm10-nested-link-close").is_some());
    click_and_pump(&mut harness, "#fm10-nested-link-close");
    advance_frame_and_pump(&mut harness, 0.02);
    assert!(
        harness.query("#fm7-content-first").is_none(),
        "FM-NM-10: Nested Link with close_on_click=true must cascade LinkPress close to parent root"
    );
    let logged_reasons = harness.text_content("#fm7-reasons");
    assert!(
        logged_reasons.contains(NavigationMenuOpenChangeReason::LinkPress.as_str()),
        "on_value_change_event must report link-press reason, got: {logged_reasons}"
    );
}

#[test]
fn rc_n1_w1_w2_real_css_positioned_alignment_unconstrained_sizing_and_no_motion() {
    use blitz_traits::events::{UiEvent, UiEventData};

    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());

    #[component]
    fn RealCssPositionedNavScenario() -> Element {
        rsx! {
            style {
                "body {{ margin: 0; padding: 0; }} \
                 #rc-positioner {{ width: var(--positioner-width); height: var(--positioner-height); }} \
                 #rc-popup {{ width: var(--popup-width); height: var(--popup-height); background: white; transition: width 180ms ease, height 180ms ease; }} \
                 #rc-viewport {{ width: 100%; height: 100%; overflow: hidden; }} \
                 .rc-nav-content {{ height: 100%; width: auto; }}"
            }
            NavigationMenuRoot {
                id: "rc-root",
                activation_mode: NavigationMenuActivationMode::Manual,
                style: "position: relative; margin-left: 400px; margin-top: 300px;",
                NavigationMenuList {
                    id: "rc-list",
                    style: "display: flex; flex-direction: row; gap: 12px; list-style: none; padding: 0; margin: 0;",
                    NavigationMenuItem {
                        value: Some("getting-started".to_string()),
                        NavigationMenuTrigger {
                            id: "rc-trig-getting-started",
                            style: "box-sizing: border-box; width: 120px; height: 32px;",
                            "Getting started"
                        }
                        NavigationMenuContent {
                            id: "rc-content-getting-started",
                            class: "rc-nav-content",
                            ul {
                                style: "box-sizing: border-box; width: 500px; height: 260px; margin: 0; padding: 0; list-style: none;",
                                li {
                                    NavigationMenuLink { href: "#gs", "Introduction" }
                                }
                            }
                        }
                    }
                    NavigationMenuItem {
                        value: Some("components".to_string()),
                        NavigationMenuTrigger {
                            id: "rc-trig-components",
                            style: "box-sizing: border-box; width: 110px; height: 32px;",
                            "Components"
                        }
                        NavigationMenuContent {
                            id: "rc-content-components",
                            class: "rc-nav-content",
                            ul {
                                style: "box-sizing: border-box; width: 600px; height: 310px; margin: 0; padding: 0; list-style: none;",
                                li {
                                    NavigationMenuLink { href: "#comp", "Alert Dialog" }
                                }
                            }
                        }
                    }
                    NavigationMenuItem {
                        value: Some("with-icon".to_string()),
                        NavigationMenuTrigger {
                            id: "rc-trig-with-icon",
                            style: "box-sizing: border-box; width: 100px; height: 32px;",
                            "With Icon"
                        }
                        NavigationMenuContent {
                            id: "rc-content-with-icon",
                            class: "rc-nav-content",
                            ul {
                                style: "box-sizing: border-box; width: 200px; height: 130px; margin: 0; padding: 0; list-style: none;",
                                li {
                                    NavigationMenuLink { href: "#icon", "Backlog" }
                                }
                            }
                        }
                    }
                }
                NavigationMenuPortal {
                    NavigationMenuPositioner {
                        id: "rc-positioner",
                        side: PlacementSide::Bottom,
                        align: PlacementAlign::Start,
                        side_offset: 8.0,
                        NavigationMenuPopup {
                            id: "rc-popup",
                            NavigationMenuViewport { id: "rc-viewport" }
                        }
                    }
                }
            }
        }
    }

    let mut harness = mount_native_scenario(RealCssPositionedNavScenario);
    harness.set_viewport_size(1024, 900);
    advance_frame_and_pump(&mut harness, 0.02);

    // 1. Cold open "Getting started" (500x260):
    //    - NO double-offset (pos_rect.x ≈ trig_rect.x ≈ 400, pos_rect.y ≈ trig_rect.bottom + 8.0 ≈ 340)
    //    - data-motion MUST be absent in positioned Base UI mode (RC-W2)
    click_and_pump(&mut harness, "#rc-trig-getting-started");
    advance_frame_and_pump(&mut harness, 0.02);
    advance_frame_and_pump(&mut harness, 0.02);

    assert!(harness.query("#rc-positioner").is_some());
    let trig_gs = harness.layout_rect("#rc-trig-getting-started");
    let pos_gs = harness.layout_rect("#rc-positioner");
    assert!(
        (pos_gs.x - trig_gs.x).abs() <= 2.0,
        "RC-N1: Cold open pos_rect.x ({}) must align with trig_rect.x ({}) without double-offset",
        pos_gs.x,
        trig_gs.x
    );
    let expected_gs_y = trig_gs.y + trig_gs.height + 8.0;
    assert!(
        (pos_gs.y - expected_gs_y).abs() <= 2.0,
        "RC-N1: Cold open pos_rect.y ({}) must equal trig_rect.bottom + 8.0 ({expected_gs_y}) without double-offset",
        pos_gs.y
    );
    let pos_gs_style = harness.attr("#rc-positioner", "style").unwrap_or_default();
    assert!(
        pos_gs_style.contains("--positioner-width: 500px;")
            && pos_gs_style.contains("--positioner-height: 260px;"),
        "RC-W1: Getting started must measure 500x260, got: {pos_gs_style}"
    );
    assert_eq!(
        harness.attr("#rc-content-getting-started", "data-motion"),
        None,
        "RC-W2: Positioned NavigationMenuContent must omit legacy data-motion"
    );

    // 2. Switch "Getting started" (500x260) -> "Components" (600x310):
    //    - Unconstrained measurement yields 600x310 (never clamped at 500px)
    //    - data-motion remains absent on switch
    click_and_pump(&mut harness, "#rc-trig-components");
    advance_frame_and_pump(&mut harness, 0.02);
    advance_frame_and_pump(&mut harness, 0.02);

    let pos_comp_style = harness.attr("#rc-positioner", "style").unwrap_or_default();
    assert!(
        pos_comp_style.contains("--positioner-width: 600px;")
            && pos_comp_style.contains("--positioner-height: 310px;"),
        "RC-W1: Components must update --positioner-width/height to 600x310 (never clamped at 500), got: {pos_comp_style}"
    );
    assert_eq!(
        harness.attr("#rc-content-components", "data-motion"),
        None,
        "RC-W2: Positioned NavigationMenuContent must omit legacy data-motion on switch"
    );

    // 3. Switch "Components" (600x310) -> "With Icon" (200x130):
    //    - Updates --positioner-width/height to 200x130
    //    - Reactive repositioning realigns positioner directly under "With Icon" trigger
    click_and_pump(&mut harness, "#rc-trig-with-icon");
    advance_frame_and_pump(&mut harness, 0.02);
    advance_frame_and_pump(&mut harness, 0.02);

    let pos_icon_style = harness.attr("#rc-positioner", "style").unwrap_or_default();
    assert!(
        pos_icon_style.contains("--positioner-width: 200px;")
            && pos_icon_style.contains("--positioner-height: 130px;"),
        "RC-W1: With Icon must update --positioner-width/height to 200x130, got: {pos_icon_style}"
    );
    let trig_icon = harness.layout_rect("#rc-trig-with-icon");
    let pos_icon = harness.layout_rect("#rc-positioner");
    assert!(
        (pos_icon.x - trig_icon.x).abs() <= 2.0,
        "RC-W1: With Icon pos_rect.x ({}) must realign under With Icon trigger ({}) instead of staying detached",
        pos_icon.x,
        trig_icon.x
    );
    let expected_icon_y = trig_icon.y + trig_icon.height + 8.0;
    assert!(
        (pos_icon.y - expected_icon_y).abs() <= 2.0,
        "RC-W1: With Icon pos_rect.y ({}) must equal trig_icon.bottom + 8.0 ({expected_icon_y})",
        pos_icon.y
    );
    assert_eq!(
        harness.attr("#rc-content-with-icon", "data-motion"),
        None,
        "RC-W2: Positioned NavigationMenuContent must omit legacy data-motion on With Icon"
    );

    // 4. Close + unmount -> fresh reopen "With Icon":
    //    - Opens directly at 200x130 without animating from stale 500x260 or 600x310.
    send_key_and_pump(&mut harness, Key::Named(NamedKey::Escape), Code::Escape);
    advance_frame_and_pump(&mut harness, 0.30);
    assert!(
        harness.query("#rc-positioner").is_none(),
        "Positioner must fully unmount after Escape close"
    );

    let (ix, iy) = harness.center_of("#rc-trig-with-icon");
    let ptr = blitz_test_harness::mouse_pointer_event(ix, iy);
    harness.dispatch(UiEvent::untimed(UiEventData::PointerDown(ptr.clone())));
    harness.dispatch(UiEvent::untimed(UiEventData::PointerUp(ptr)));
    drain_polls_and_resolve(&mut harness);

    let reopen_pos_style = harness.attr("#rc-positioner", "style").unwrap_or_default();
    let reopen_pop_style = harness.attr("#rc-popup", "style").unwrap_or_default();
    assert!(
        reopen_pos_style.contains("--positioner-width: 200px;")
            && reopen_pos_style.contains("--positioner-height: 130px;"),
        "RC-W1: Fresh reopen of With Icon must immediately measure 200x130, got: {reopen_pos_style}"
    );
    assert!(
        reopen_pop_style.contains("--popup-width: 200px;")
            && reopen_pop_style.contains("--popup-height: 130px;")
            && !reopen_pop_style.contains("500px")
            && !reopen_pop_style.contains("600px"),
        "RC-W1: Fresh reopen of With Icon must open directly at 200x130 without stale size, got: {reopen_pop_style}"
    );
}

#[test]
fn rc_4_1_double_raf_data_instant_and_transient_zero_readiness_preservation() {
    use blitz_traits::events::{UiEvent, UiEventData};

    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());

    #[component]
    fn Rc41Scenario() -> Element {
        let mut collapse_zero = use_signal(|| false);
        let pos_extra_style = if collapse_zero() {
            "width: 0px; height: 0px;"
        } else {
            ""
        };
        rsx! {
            style {
                "body {{ margin: 0; padding: 0; }} \
                 #rc41-positioner {{ width: var(--positioner-width); height: var(--positioner-height); }} \
                 #rc41-popup {{ width: var(--popup-width); height: var(--popup-height); background: white; }}"
            }
            NavigationMenuRoot {
                id: "rc41-root",
                activation_mode: NavigationMenuActivationMode::Manual,
                style: "position: relative; margin-left: 160px; margin-top: 80px;",
                NavigationMenuList {
                    style: "display: flex; flex-direction: row; gap: 12px; list-style: none; padding: 0; margin: 0;",
                    NavigationMenuItem {
                        value: Some("one".to_string()),
                        NavigationMenuTrigger {
                            id: "rc41-trig-one",
                            style: "box-sizing: border-box; width: 120px; height: 32px;",
                            "One"
                        }
                        NavigationMenuContent {
                            id: "rc41-content-one",
                            div {
                                style: "width: 260px; height: 140px;",
                                button {
                                    id: "rc41-collapse-btn",
                                    r#type: "button",
                                    style: "width: 100px; height: 30px;",
                                    onclick: move |_| collapse_zero.set(true),
                                    "Collapse"
                                }
                            }
                        }
                    }
                }
                NavigationMenuPortal {
                    NavigationMenuPositioner {
                        id: "rc41-positioner",
                        side: PlacementSide::Bottom,
                        align: PlacementAlign::Start,
                        side_offset: 8.0,
                        style: "{pos_extra_style}",
                        NavigationMenuPopup {
                            id: "rc41-popup",
                            NavigationMenuViewport { id: "rc41-viewport" }
                        }
                    }
                }
            }
        }
    }

    let mut harness = mount_native_scenario(Rc41Scenario);
    harness.set_viewport_size(1024, 900);
    advance_frame_and_pump(&mut harness, 0.02);

    // Cold open without advancing rAF yet (Frame 0)
    let (tx, ty) = harness.center_of("#rc41-trig-one");
    let ptr = blitz_test_harness::mouse_pointer_event(tx, ty);
    harness.dispatch(UiEvent::untimed(UiEventData::PointerDown(ptr.clone())));
    harness.dispatch(UiEvent::untimed(UiEventData::PointerUp(ptr)));
    drain_polls_and_resolve(&mut harness);

    assert!(harness.query("#rc41-positioner").is_some());
    assert_eq!(
        harness.attr("#rc41-positioner", "data-instant").as_deref(),
        Some(""),
        "RC-4.1: Frame 0 must mount Positioner with data-instant=\"\""
    );

    // Advance rAF_1: double-rAF must STILL hold data-instant="" across rAF_1!
    oxidase::frame::tick(std::time::Duration::from_millis(16));
    drain_polls_and_resolve(&mut harness);
    harness.tick(0.01);
    assert_eq!(
        harness.attr("#rc41-positioner", "data-instant").as_deref(),
        Some(""),
        "RC-4.1: Cold open must hold data-instant=\"\" across rAF_1"
    );

    // Advance rAF_2: data-instant clears only after rAF_2!
    oxidase::frame::tick(std::time::Duration::from_millis(16));
    drain_polls_and_resolve(&mut harness);
    harness.tick(0.01);
    assert_eq!(
        harness.attr("#rc41-positioner", "data-instant"),
        None,
        "RC-4.1: data-instant must clear after rAF_2"
    );

    let ready_style = harness.attr("#rc41-positioner", "style").unwrap_or_default();
    assert!(
        ready_style.contains("visibility: visible;")
            && !ready_style.contains("left: 0px; top: 0px;"),
        "RC-4.1: Settled Positioner must be visible at resolved coords, got: {ready_style}"
    );

    // Transient 0x0 measurement during recalculate_sync() (triggered via window resize) must
    // preserve Ready placement instead of regressing to Measuring (left: 0px; top: 0px; visibility: hidden;).
    click_and_pump(&mut harness, "#rc41-collapse-btn");
    oxidase::dom::document().dispatch_window_resize();
    drain_polls_and_resolve(&mut harness);
    let after_zero_style = harness.attr("#rc41-positioner", "style").unwrap_or_default();
    assert!(
        after_zero_style.contains("visibility: visible;")
            && !after_zero_style.contains("visibility: hidden;")
            && !after_zero_style.contains("left: 0px; top: 0px;"),
        "RC-4.1: Transient 0x0 recalculate_sync must preserve Ready placement, got: {after_zero_style}"
    );
}

#[test]
fn w8f_navigation_menu_portal_teleported_signal_gates_initial_popup_sizing() {
    use monoxus::foundation::overlay::PortalTeleportedSignal;

    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());

    #[component]
    fn GateWrapper(teleported: Signal<bool>, children: Element) -> Element {
        use_context_provider(|| PortalTeleportedSignal(teleported));
        rsx! { {children} }
    }

    #[component]
    fn W8fPortalGateScenario() -> Element {
        let mut teleported = use_signal(|| false);
        rsx! {
            div {
                style: "width: 800px; height: 500px; padding: 40px;",
                NavigationMenuRoot {
                    id: "w8f-gate-root",
                    NavigationMenuList {
                        NavigationMenuItem {
                            value: "handbook",
                            NavigationMenuTrigger {
                                id: "w8f-gate-trig",
                                style: "width: 110px; height: 32px;",
                                "Handbook"
                            }
                            NavigationMenuContent {
                                id: "w8f-gate-content",
                                style: "width: 320px; height: 120px;",
                                button {
                                    id: "w8f-finish-teleport",
                                    r#type: "button",
                                    style: "width: 120px; height: 32px;",
                                    onclick: move |_| teleported.set(true),
                                    "Finish Teleport"
                                }
                            }
                        }
                    }
                    NavigationMenuPortal {
                        GateWrapper {
                            teleported,
                            NavigationMenuPositioner {
                                id: "w8f-gate-pos",
                                side: PlacementSide::Bottom,
                                side_offset: 8.0,
                                NavigationMenuPopup {
                                    id: "w8f-gate-popup",
                                    NavigationMenuViewport { id: "w8f-gate-vp" }
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    let mut harness = mount_native_scenario(W8fPortalGateScenario);
    harness.set_viewport_size(800, 500);
    advance_frame_and_pump(&mut harness, 0.02);

    // Open menu while PortalTeleportedSignal is false: sizing must be deferred.
    click_and_pump(&mut harness, "#w8f-gate-trig");
    advance_frame_and_pump(&mut harness, 0.02);
    advance_frame_and_pump(&mut harness, 0.02);
    assert_eq!(harness.attr("#w8f-gate-root", "data-open").as_deref(), Some(""));
    let pos_style_before = harness.attr("#w8f-gate-pos", "style").unwrap_or_default();
    assert!(
        !pos_style_before.contains("--positioner-width:"),
        "W8F-1: NavigationMenuPopup sizing must defer while PortalTeleportedSignal is false, got style: {pos_style_before}"
    );

    // Flip PortalTeleportedSignal to true: popup sizing must run immediately and commit --positioner-width.
    click_and_pump(&mut harness, "#w8f-finish-teleport");
    advance_frame_and_pump(&mut harness, 0.02);
    advance_frame_and_pump(&mut harness, 0.02);
    let pos_style_after = harness.attr("#w8f-gate-pos", "style").unwrap_or_default();
    assert!(
        pos_style_after.contains("--positioner-width:"),
        "W8F-1: NavigationMenuPopup sizing must run once PortalTeleportedSignal flips to true, got style: {pos_style_after}"
    );
}
