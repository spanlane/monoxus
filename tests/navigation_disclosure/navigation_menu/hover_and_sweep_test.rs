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
fn native_navigation_menu_hover_delay_grace_skip_delay_and_motion_direction() {
    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut harness = mount_native_scenario(NativeNavMenuViewportScenario);

    // Hover trig-one -> wait 20ms (not open yet), wait past 60ms -> opens
    let (t1x, t1y) = harness.center_of("#trig-one");
    harness.move_mouse_to(t1x, t1y);
    advance_frame_and_pump(&mut harness, 0.02);
    assert!(harness.query("#content-one").is_none());

    std::thread::sleep(std::time::Duration::from_millis(80));
    advance_frame_and_pump(&mut harness, 0.02);
    assert!(harness.query("#content-one").is_some());

    // Immediate click right after hover-open within 300ms guard keeps content-one open (3C D-5)
    click_and_pump(&mut harness, "#trig-one");
    assert!(
        harness.query("#content-one").is_some(),
        "has_pointer_move_opened guard must keep hover-opened menu open on immediate click"
    );

    // Hover trig-two while open -> immediate switch without delay, and data-motion="from-end"
    let (t2x, t2y) = harness.center_of("#trig-two");
    harness.move_mouse_to(t2x, t2y);
    advance_frame_and_pump(&mut harness, 0.02);
    assert!(harness.query("#content-two").is_some());
    assert_eq!(
        harness.attr("#content-two", "data-motion").as_deref(),
        Some("from-end")
    );

    // Switch back to trig-one -> data-motion="from-start"
    harness.move_mouse_to(t1x, t1y);
    advance_frame_and_pump(&mut harness, 0.02);
    assert_eq!(
        harness.attr("#content-one", "data-motion").as_deref(),
        Some("from-start")
    );

    // Move into viewport -> stays open past 150ms close grace
    let (vx, vy) = harness.center_of("#native-nm-viewport");
    harness.move_mouse_to(vx, vy);
    std::thread::sleep(std::time::Duration::from_millis(180));
    advance_frame_and_pump(&mut harness, 0.02);
    assert!(harness.query("#content-one").is_some());

    // Hover direct list link -> dismisses open hover menu immediately (3C D-5)
    let (dlx, dly) = harness.center_of("#direct-list-link");
    harness.move_mouse_to(dlx, dly);
    advance_frame_and_pump(&mut harness, 0.02);
    assert!(harness.query("#content-one").is_none());

    // Re-enter trig-one within skipDelayDuration (160ms) -> opens immediately without 60ms delay
    harness.move_mouse_to(t1x, t1y);
    advance_frame_and_pump(&mut harness, 0.02);
    assert!(harness.query("#content-one").is_some());

    // Leave outside and wait past 150ms close grace -> closes
    harness.move_mouse_to(2.0, 2.0);
    std::thread::sleep(std::time::Duration::from_millis(180));
    advance_frame_and_pump(&mut harness, 0.02);
    advance_frame_and_pump(&mut harness, 0.02);
    assert!(harness.query("#content-one").is_none());
}

#[test]
fn fm_nm_3_diagonal_hover_grace_corridor_across_side_offset_gap() {
    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());

    #[component]
    fn NavGraceScenario() -> Element {
        rsx! {
            div { style: "padding: 40px;",
                NavigationMenuRoot {
                    id: "fm3-nm-root",
                    delay: Some(40),
                    close_delay: 50,
                    NavigationMenuList {
                        id: "fm3-nm-list",
                        style: "display: flex; flex-direction: row; gap: 12px; list-style: none; padding: 0; margin: 0;",
                        NavigationMenuItem {
                            value: Some("products".to_string()),
                            NavigationMenuTrigger {
                                id: "fm3-trig-products",
                                style: "box-sizing: border-box; width: 100px; height: 32px;",
                                "Products"
                            }
                            NavigationMenuContent {
                                id: "fm3-content-products",
                                style: "box-sizing: border-box; width: 320px; height: 140px;",
                                NavigationMenuLink {
                                    id: "fm3-link-a",
                                    href: "#a",
                                    "Product A"
                                }
                            }
                        }
                    }
                    NavigationMenuPortal {
                        NavigationMenuPositioner {
                            id: "fm3-positioner",
                            side: PlacementSide::Bottom,
                            align: PlacementAlign::Start,
                            side_offset: 8.0,
                            NavigationMenuPopup {
                                id: "fm3-popup",
                                style: "box-sizing: border-box; width: 320px; height: 140px; background: white;",
                                NavigationMenuViewport { id: "fm3-viewport" }
                            }
                        }
                    }
                }
            }
        }
    }

    let mut harness = mount_native_scenario(NavGraceScenario);
    let (t_x, t_y) = harness.center_of("#fm3-trig-products");
    harness.move_mouse_to(t_x, t_y);
    std::thread::sleep(std::time::Duration::from_millis(60));
    advance_frame_and_pump(&mut harness, 0.02);
    advance_frame_and_pump(&mut harness, 0.02);
    assert!(harness.query("#fm3-positioner").is_some());

    let trig_rect = harness.layout_rect("#fm3-trig-products");
    let pos_rect = harness.layout_rect("#fm3-positioner");

    // Move diagonally across the 8px gap from trigger bottom toward wider positioner right side.
    let gap_y = (trig_rect.y + trig_rect.height) + 4.0;
    let diag_x = trig_rect.x + trig_rect.width + 20.0;
    harness.move_mouse_to(diag_x as f32, gap_y as f32);
    std::thread::sleep(std::time::Duration::from_millis(70));
    advance_frame_and_pump(&mut harness, 0.02);
    assert!(
        harness.query("#fm3-positioner").is_some(),
        "FM-NM-3: Diagonal pointer transit inside safe-polygon corridor across 8px gap must keep menu open"
    );

    // Land inside positioner and wait past close_delay -> stays open.
    harness.move_mouse_to(
        (pos_rect.x + pos_rect.width * 0.5) as f32,
        (pos_rect.y + pos_rect.height * 0.5) as f32,
    );
    std::thread::sleep(std::time::Duration::from_millis(80));
    advance_frame_and_pump(&mut harness, 0.02);
    assert!(harness.query("#fm3-positioner").is_some());

    // Move far outside -> closes after close_delay.
    harness.move_mouse_to(2.0, 2.0);
    std::thread::sleep(std::time::Duration::from_millis(90));
    advance_frame_and_pump(&mut harness, 0.02);
    advance_frame_and_pump(&mut harness, 0.02);
    assert!(harness.query("#fm3-positioner").is_none());
}

#[test]
fn fm_nm_4_rapid_trigger_switch_cancels_stale_popup_auto_size_reset() {
    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());

    #[component]
    fn NavSizingCancelScenario() -> Element {
        rsx! {
            style {
                "#fm4-popup {{ width: var(--popup-width); height: var(--popup-height); background: white; transition: width 180ms ease, height 180ms ease; }}"
            }
            div { style: "padding: 20px;",
                NavigationMenuRoot {
                    id: "fm4-root",
                    activation_mode: NavigationMenuActivationMode::Manual,
                    NavigationMenuList {
                        style: "display: flex; flex-direction: row; gap: 12px; list-style: none; padding: 0; margin: 0;",
                        NavigationMenuItem {
                            value: Some("a".to_string()),
                            NavigationMenuTrigger {
                                id: "fm4-trig-a",
                                style: "width: 90px; height: 28px;",
                                "A"
                            }
                            NavigationMenuContent {
                                id: "fm4-content-a",
                                style: "box-sizing: border-box; width: 220px; height: 110px;",
                                NavigationMenuLink { href: "#a", "A Link" }
                            }
                        }
                        NavigationMenuItem {
                            value: Some("b".to_string()),
                            NavigationMenuTrigger {
                                id: "fm4-trig-b",
                                style: "width: 90px; height: 28px;",
                                "B"
                            }
                            NavigationMenuContent {
                                id: "fm4-content-b",
                                style: "box-sizing: border-box; width: 360px; height: 190px;",
                                NavigationMenuLink { href: "#b", "B Link" }
                            }
                        }
                    }
                    NavigationMenuPortal {
                        NavigationMenuPositioner {
                            id: "fm4-positioner",
                            side_offset: 8.0,
                            NavigationMenuPopup {
                                id: "fm4-popup",
                                NavigationMenuViewport { id: "fm4-viewport" }
                            }
                        }
                    }
                }
            }
        }
    }

    let mut harness = mount_native_scenario(NavSizingCancelScenario);

    // Open A -> commits 220x110 and arms transition watcher for A.
    click_and_pump(&mut harness, "#fm4-trig-a");
    advance_frame_and_pump(&mut harness, 0.02);
    let pos_a = harness.attr("#fm4-positioner", "style").unwrap_or_default();
    assert!(
        pos_a.contains("--positioner-width: 220px;")
            && pos_a.contains("--positioner-height: 110px;"),
        "FM-NM-4: Trigger A must measure 220x110, got: {pos_a}"
    );

    // Rapidly switch to B before A's 180ms transition finishes.
    click_and_pump(&mut harness, "#fm4-trig-b");
    advance_frame_and_pump(&mut harness, 0.02);
    let pos_b = harness.attr("#fm4-positioner", "style").unwrap_or_default();
    let pop_b = harness.attr("#fm4-popup", "style").unwrap_or_default();
    assert!(
        pos_b.contains("--positioner-width: 360px;")
            && pos_b.contains("--positioner-height: 190px;"),
        "FM-NM-4: Trigger B must update positioner vars to 360x190, got: {pos_b}"
    );
    assert!(
        pop_b.contains("--popup-width: 360px;") && pop_b.contains("--popup-height: 190px;"),
        "FM-NM-4: Trigger B must lock popup vars to 360x190 without stale A reset clobbering to auto, got: {pop_b}"
    );

    // After B's transition finishes, popup resets to auto while positioner retains 360x190.
    advance_frame_and_pump(&mut harness, 0.02);
    advance_frame_and_pump(&mut harness, 0.25);
    let pop_settled = harness.attr("#fm4-popup", "style").unwrap_or_default();
    let pos_settled = harness.attr("#fm4-positioner", "style").unwrap_or_default();
    assert!(
        pop_settled.contains("--popup-width: auto;")
            && pop_settled.contains("--popup-height: auto;"),
        "FM-NM-4: Settled popup must reset to auto after B's transition ends, got: {pop_settled}"
    );
    assert!(
        pos_settled.contains("--positioner-width: 360px;")
            && pos_settled.contains("--positioner-height: 190px;"),
        "FM-NM-4: Settled positioner must retain 360x190, got: {pos_settled}"
    );
}

#[test]
fn rc_4_2_rapid_horizontal_sweep_no_spurious_close_no_lockout_and_click_guard() {
    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());

    #[component]
    fn Rc42SweepScenario() -> Element {
        rsx! {
            div { style: "padding: 40px;",
                NavigationMenuRoot {
                    id: "rc42-root",
                    delay: Some(40),
                    close_delay: 50,
                    skip_delay_duration: 300,
                    NavigationMenuList {
                        id: "rc42-list",
                        style: "display: flex; flex-direction: row; gap: 10px; list-style: none; padding: 0; margin: 0;",
                        NavigationMenuItem {
                            value: Some("a".to_string()),
                            NavigationMenuTrigger {
                                id: "rc42-trig-a",
                                style: "box-sizing: border-box; width: 100px; height: 32px;",
                                "Trigger A"
                            }
                            NavigationMenuContent {
                                id: "rc42-content-a",
                                style: "box-sizing: border-box; width: 260px; height: 120px;",
                                NavigationMenuLink { href: "#a", "Link A" }
                            }
                        }
                        NavigationMenuItem {
                            value: Some("b".to_string()),
                            NavigationMenuTrigger {
                                id: "rc42-trig-b",
                                style: "box-sizing: border-box; width: 100px; height: 32px;",
                                "Trigger B"
                            }
                            NavigationMenuContent {
                                id: "rc42-content-b",
                                style: "box-sizing: border-box; width: 320px; height: 150px;",
                                NavigationMenuLink { href: "#b", "Link B" }
                            }
                        }
                        NavigationMenuItem {
                            value: Some("c".to_string()),
                            NavigationMenuTrigger {
                                id: "rc42-trig-c",
                                style: "box-sizing: border-box; width: 100px; height: 32px;",
                                "Trigger C"
                            }
                            NavigationMenuContent {
                                id: "rc42-content-c",
                                style: "box-sizing: border-box; width: 200px; height: 110px;",
                                NavigationMenuLink { href: "#c", "Link C" }
                            }
                        }
                        NavigationMenuItem {
                            value: Some("docs".to_string()),
                            NavigationMenuLink {
                                id: "rc42-link-docs",
                                href: "#docs",
                                style: "display: inline-block; box-sizing: border-box; width: 80px; height: 32px;",
                                "Docs"
                            }
                        }
                    }
                    NavigationMenuPortal {
                        NavigationMenuPositioner {
                            id: "rc42-positioner",
                            side: PlacementSide::Bottom,
                            align: PlacementAlign::Start,
                            side_offset: 8.0,
                            NavigationMenuPopup {
                                id: "rc42-popup",
                                style: "background: white;",
                                NavigationMenuViewport { id: "rc42-viewport" }
                            }
                        }
                    }
                }
            }
        }
    }

    let mut harness = mount_native_scenario(Rc42SweepScenario);
    harness.set_viewport_size(1024, 900);
    advance_frame_and_pump(&mut harness, 0.02);

    let (ax, ay) = harness.center_of("#rc42-trig-a");
    let (bx, by) = harness.center_of("#rc42-trig-b");
    let (cx, cy) = harness.center_of("#rc42-trig-c");
    let (dx, dy) = harness.center_of("#rc42-link-docs");
    let rect_a = harness.layout_rect("#rc42-trig-a");

    // 1. Hover Trigger A -> wait past 40ms open delay -> opens
    harness.move_mouse_to(ax, ay);
    std::thread::sleep(std::time::Duration::from_millis(60));
    advance_frame_and_pump(&mut harness, 0.02);
    assert!(harness.query("#rc42-content-a").is_some());

    // Immediate click within 300ms click guard still keeps Trigger A open
    click_and_pump(&mut harness, "#rc42-trig-a");
    assert!(
        harness.query("#rc42-content-a").is_some(),
        "RC-4.2: Click within 300ms hover click guard must keep Trigger A open"
    );

    // 2. Step into gap between A and B (arming Trigger A's grace corridor) then sweep into B -> C
    let gap_ab_x = (rect_a.x + rect_a.width + 4.0) as f32;
    harness.move_mouse_to(gap_ab_x, ay);
    harness.move_mouse_to(bx, by);
    advance_frame_and_pump(&mut harness, 0.02);
    assert!(
        harness.query("#rc42-content-b").is_some(),
        "RC-4.2: Sweeping A -> gap -> B must open B immediately"
    );

    // Wait past close_delay (50ms) -> Trigger A's stale corridor must NOT close Trigger B
    std::thread::sleep(std::time::Duration::from_millis(80));
    advance_frame_and_pump(&mut harness, 0.02);
    assert!(
        harness.query("#rc42-content-b").is_some(),
        "RC-4.2: Stale corridor from A must never close B"
    );

    // Sweep B -> C -> A -> B rapidly within <300ms -> zero spurious closes & zero lockout
    harness.move_mouse_to(cx, cy);
    advance_frame_and_pump(&mut harness, 0.02);
    assert!(harness.query("#rc42-content-c").is_some());

    harness.move_mouse_to(ax, ay);
    advance_frame_and_pump(&mut harness, 0.02);
    assert!(
        harness.query("#rc42-content-a").is_some(),
        "RC-4.2: Re-hovering Trigger A within 300ms must not be locked out"
    );

    harness.move_mouse_to(bx, by);
    advance_frame_and_pump(&mut harness, 0.02);
    assert!(harness.query("#rc42-content-b").is_some());

    // 3. Hover direct Docs link -> closes cleanly
    harness.move_mouse_to(dx, dy);
    advance_frame_and_pump(&mut harness, 0.02);
    assert!(
        harness.query("#rc42-positioner").is_none(),
        "RC-4.2: Hovering direct Docs link must close menu cleanly"
    );

    // 4. Re-hover Trigger B within <300ms -> opens immediately (zero 300ms hover lockout)
    harness.move_mouse_to(bx, by);
    advance_frame_and_pump(&mut harness, 0.02);
    assert!(
        harness.query("#rc42-content-b").is_some(),
        "RC-4.2: Re-hovering Trigger B within 300ms after Docs close must reopen cleanly"
    );
}

#[test]
fn rapid_sweep_reactivation_resets_exiting_overlay_style_and_preserves_adaptive_positioner() {
    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());

    #[component]
    fn RapidSweepReactivationScenario() -> Element {
        rsx! {
            style {
                "body {{ margin: 0; padding: 0; }} \
                 #rsr-positioner {{ width: var(--positioner-width); height: var(--positioner-height); }} \
                 #rsr-popup {{ width: var(--popup-width); height: var(--popup-height); background: white; transition: width 180ms ease, height 180ms ease; }} \
                 #rsr-viewport {{ width: 100%; height: 100%; overflow: hidden; position: relative; }} \
                 .rsr-content {{ height: 100%; width: auto; transition: opacity 350ms ease; }} \
                 .rsr-content[data-ending-style] {{ opacity: 0; }}"
            }
            NavigationMenuRoot {
                id: "rsr-root",
                activation_mode: NavigationMenuActivationMode::Manual,
                style: "position: relative; margin-left: 120px; margin-top: 60px;",
                NavigationMenuList {
                    style: "display: flex; flex-direction: row; gap: 12px; list-style: none; padding: 0; margin: 0;",
                    NavigationMenuItem {
                        value: Some("getting-started".to_string()),
                        NavigationMenuTrigger {
                            id: "rsr-trig-getting-started",
                            style: "box-sizing: border-box; width: 120px; height: 32px;",
                            "Getting started"
                        }
                        NavigationMenuContent {
                            id: "rsr-content-getting-started",
                            class: "rsr-content",
                            ul {
                                style: "box-sizing: border-box; width: 400px; height: 160px; margin: 0; padding: 0; list-style: none;",
                                li { NavigationMenuLink { href: "#gs", "Introduction" } }
                            }
                        }
                    }
                    NavigationMenuItem {
                        value: Some("components".to_string()),
                        NavigationMenuTrigger {
                            id: "rsr-trig-components",
                            style: "box-sizing: border-box; width: 110px; height: 32px;",
                            "Components"
                        }
                        NavigationMenuContent {
                            id: "rsr-content-components",
                            class: "rsr-content",
                            ul {
                                style: "box-sizing: border-box; width: 600px; height: 280px; margin: 0; padding: 0; list-style: none;",
                                li { NavigationMenuLink { href: "#comp", "Alert Dialog" } }
                            }
                        }
                    }
                    NavigationMenuItem {
                        value: Some("with-icon".to_string()),
                        NavigationMenuTrigger {
                            id: "rsr-trig-with-icon",
                            style: "box-sizing: border-box; width: 100px; height: 32px;",
                            "With Icon"
                        }
                        NavigationMenuContent {
                            id: "rsr-content-with-icon",
                            class: "rsr-content",
                            ul {
                                style: "box-sizing: border-box; width: 200px; height: 116px; margin: 0; padding: 0; list-style: none;",
                                li { NavigationMenuLink { href: "#icon", "Backlog" } }
                            }
                        }
                    }
                }
                NavigationMenuPortal {
                    NavigationMenuPositioner {
                        id: "rsr-positioner",
                        side: PlacementSide::Bottom,
                        align: PlacementAlign::Start,
                        side_offset: 8.0,
                        NavigationMenuPopup {
                            id: "rsr-popup",
                            NavigationMenuViewport { id: "rsr-viewport" }
                        }
                    }
                }
            }
        }
    }

    let assert_positioner_adaptive_style = |pos_style: &str, stage: &str| {
        assert!(
            !pos_style.contains("min-width: max-content")
                && !pos_style.contains("width: max-content"),
            "{stage}: Positioner inline style must never contain max-content sizing, got: {pos_style}"
        );
        assert!(
            pos_style.contains("right: auto;") && pos_style.contains("bottom: auto;"),
            "{stage}: Positioner inline style must explicitly reset opposite insets (right: auto; bottom: auto;), got: {pos_style}"
        );
    };

    let mut harness = mount_native_scenario(RapidSweepReactivationScenario);
    harness.set_viewport_size(1024, 900);
    advance_frame_and_pump(&mut harness, 0.02);

    // 1. Open Getting started (400x160)
    click_and_pump(&mut harness, "#rsr-trig-getting-started");
    assert_positioner_adaptive_style(
        &harness.attr("#rsr-positioner", "style").unwrap_or_default(),
        "initial-getting-started",
    );
    advance_frame_and_pump(&mut harness, 0.06);
    assert_positioner_adaptive_style(
        &harness.attr("#rsr-positioner", "style").unwrap_or_default(),
        "after-60ms-getting-started",
    );

    // 2. Switch to Components (600x280)
    click_and_pump(&mut harness, "#rsr-trig-components");
    assert_positioner_adaptive_style(
        &harness.attr("#rsr-positioner", "style").unwrap_or_default(),
        "switch-to-components",
    );
    advance_frame_and_pump(&mut harness, 0.06);

    // 3. Switch to With Icon (200x116) -> Components begins 350ms exit transition
    click_and_pump(&mut harness, "#rsr-trig-with-icon");
    assert_positioner_adaptive_style(
        &harness.attr("#rsr-positioner", "style").unwrap_or_default(),
        "switch-to-with-icon",
    );
    let comp_exiting_style = harness
        .attr("#rsr-content-components", "style")
        .expect("Components must remain mounted during 350ms exit transition");
    assert!(
        comp_exiting_style.contains("position: absolute; top: 0; left: 0; pointer-events: none;"),
        "Exiting Components content must carry exiting overlay style, got: {comp_exiting_style}"
    );
    advance_frame_and_pump(&mut harness, 0.06);

    // 4. Switch to Getting started (400x160) while Components is still mounted & exiting (~60ms < 350ms)
    click_and_pump(&mut harness, "#rsr-trig-getting-started");
    assert_positioner_adaptive_style(
        &harness.attr("#rsr-positioner", "style").unwrap_or_default(),
        "switch-back-to-getting-started",
    );
    assert!(
        harness.query("#rsr-content-components").is_some(),
        "Components must still be mounted in its 350ms exit transition before re-activation"
    );
    advance_frame_and_pump(&mut harness, 0.06);

    // 5. Re-activate Components (600x280) while still mounted (~120ms < 350ms)
    click_and_pump(&mut harness, "#rsr-trig-components");
    assert_positioner_adaptive_style(
        &harness.attr("#rsr-positioner", "style").unwrap_or_default(),
        "reactivate-components",
    );
    let comp_reactivated_style = harness
        .attr("#rsr-content-components", "style")
        .expect("Re-activated Components content must be mounted");
    assert!(
        comp_reactivated_style
            .contains("position: static; top: auto; left: auto; pointer-events: auto;"),
        "Re-activated Components content must explicitly reset exiting overlay styles, got: {comp_reactivated_style}"
    );
    assert!(
        !comp_reactivated_style.contains("position: absolute"),
        "Re-activated Components content must not retain position: absolute, got: {comp_reactivated_style}"
    );

    // 6. Settle past 350ms exit transition and 180ms popup transition
    advance_frame_and_pump(&mut harness, 0.02);
    advance_frame_and_pump(&mut harness, 0.25);
    advance_frame_and_pump(&mut harness, 0.20);
    assert_positioner_adaptive_style(
        &harness.attr("#rsr-positioner", "style").unwrap_or_default(),
        "settled-components",
    );

    let pos_settled_style = harness.attr("#rsr-positioner", "style").unwrap_or_default();
    let pop_settled_style = harness.attr("#rsr-popup", "style").unwrap_or_default();
    assert!(
        pos_settled_style.contains("--positioner-width: 600px;")
            && pos_settled_style.contains("--positioner-height: 280px;"),
        "Settled Components positioner must measure 600x280, got: {pos_settled_style}"
    );
    assert!(
        pop_settled_style.contains("--popup-width: auto;")
            && pop_settled_style.contains("--popup-height: auto;"),
        "Settled Components popup must reset to auto, got: {pop_settled_style}"
    );

    let pop_rect = harness.layout_rect("#rsr-popup");
    assert!(
        (pop_rect.width - 600.0).abs() <= 2.0 && (pop_rect.height - 280.0).abs() <= 2.0,
        "Settled Components popup layout rect must be ~600x280 (not 0x0 or stale 400x160), got: {}x{}",
        pop_rect.width,
        pop_rect.height
    );
}

#[test]
fn w78_navigation_menu_hover_click_promotion_suppresses_hover_leave() {
    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());

    #[component]
    fn W78NavScenario() -> Element {
        rsx! {
            div {
                style: "width: 800px; height: 500px; padding: 60px;",
                NavigationMenuRoot {
                    id: "w78-nav-root",
                    delay_duration: 0,
                    close_delay: 0,
                    NavigationMenuList {
                        NavigationMenuItem {
                            value: "overview",
                            NavigationMenuTrigger {
                                id: "w78-nav-trig",
                                style: "width: 110px; height: 32px;",
                                "Overview"
                            }
                            NavigationMenuContent {
                                id: "w78-nav-content",
                                style: "width: 220px; height: 90px;",
                                NavigationMenuLink { href: "#a", "Overview Link" }
                            }
                        }
                    }
                    NavigationMenuPortal {
                        NavigationMenuPositioner {
                            id: "w78-nav-pos",
                            side: PlacementSide::Bottom,
                            side_offset: 14.0,
                            NavigationMenuPopup {
                                id: "w78-nav-popup",
                                NavigationMenuViewport { id: "w78-nav-vp" }
                            }
                        }
                    }
                }
            }
        }
    }

    let mut harness = mount_native_scenario(W78NavScenario);
    harness.set_viewport_size(800, 500);
    advance_frame_and_pump(&mut harness, 0.02);

    // Hover trigger -> opens immediately (delay_duration = 0).
    let (tx, ty) = harness.center_of("#w78-nav-trig");
    harness.move_mouse_to(tx, ty);
    advance_frame_and_pump(&mut harness, 0.02);
    advance_frame_and_pump(&mut harness, 0.02);
    assert_eq!(harness.attr("#w78-nav-root", "data-open").as_deref(), Some(""));

    // Impatient click (< 500ms) promotes hover-open to click-owned without closing.
    click_and_pump(&mut harness, "#w78-nav-trig");
    advance_frame_and_pump(&mut harness, 0.02);
    assert_eq!(
        harness.attr("#w78-nav-root", "data-open").as_deref(),
        Some(""),
        "LD-2: Impatient click (< 500ms) on hover-opened NavigationMenu trigger must stick open"
    );

    // Leaving trigger to outside coordinates must NOT close the click-promoted menu.
    harness.move_mouse_to(5.0, 5.0);
    advance_frame_and_pump(&mut harness, 0.03);
    advance_frame_and_pump(&mut harness, 0.03);
    assert_eq!(
        harness.attr("#w78-nav-root", "data-open").as_deref(),
        Some(""),
        "LD-2: Click-promoted NavigationMenu must suppress TriggerLeave/ContentLeave"
    );

    // Second click on trigger toggles closed.
    click_and_pump(&mut harness, "#w78-nav-trig");
    advance_frame_and_pump(&mut harness, 0.03);
    assert_eq!(harness.attr("#w78-nav-root", "data-open"), None);
}
