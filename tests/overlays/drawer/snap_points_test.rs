#![allow(unused_imports)]

use dioxus::prelude::*;
use monoxus::foundation::overlay::OverlayPayload;
use monoxus::foundation::shared::ScopeHandle;
use monoxus::kernel::{ChangeEvent, ChangeReason, ChangeSource};
use monoxus_dom_overlays::drawer::{self, DrawerBackdrop, DrawerClose, DrawerContent, DrawerDef, DrawerDescription, DrawerDirection, DrawerDragPhysics, DrawerDragReleaseInput, DrawerIndent, DrawerIndentBackground, DrawerMode, DrawerRoot, DrawerOpenChangeReason, DrawerPopup, DrawerPortal, DrawerProvider, DrawerReleaseDecision, DrawerSnapContext, DrawerSnapPoint, DrawerState, DrawerSwipeArea, DrawerSwipeDirection, DrawerSwipeHandle, DrawerTitle, DrawerTrigger, DrawerViewport, evaluate_drag_release, resolve_snap_points, use_drawer_context, use_drawer_handle, use_drawer_payload};
use monoxus_dom_overlays_core::dialog::{DialogPopup, DialogPortal, DialogRoot, DialogTitle, DialogTrigger};

use crate::common;

use blitz_traits::events::{BlitzPointerEvent, BlitzPointerId, MouseEventButton, MouseEventButtons, PointerCoords, PointerDetails, UiEvent, UiEventData};
use common::native_fixture::*;
use keyboard_types::{Code, Key, NamedKey};
use super::fixtures::{make_mouse_ptr, make_touch_ptr, parse_css_px_var};

#[component]
fn NativeSnapCancelDrawerApp() -> Element {
    let mut cancel_count = use_signal(|| 0usize);
    rsx! {
        div { style: "width: 600px; height: 600px;",
            span { id: "cancel-count", "data-count": "{cancel_count()}" }
            DrawerRoot {
                id: "snap-cancel-drawer",
                default_open: true,
                swipe_direction: DrawerSwipeDirection::Down,
                snap_points: vec![
                    DrawerSnapPoint::Fraction(0.5),
                    DrawerSnapPoint::Fraction(1.0),
                ],
                default_snap_point: Some(DrawerSnapPoint::Fraction(0.5)),
                on_snap_point_change_details: move |evt: ChangeEvent<Option<DrawerSnapPoint>>| {
                    if evt.value().is_none() {
                        cancel_count.set(cancel_count() + 1);
                        evt.cancel();
                    }
                },
                DrawerPortal {
                    DrawerBackdrop { id: "sc-backdrop", style: "position: fixed; inset: 0;" }
                    DrawerViewport {
                        id: "sc-viewport",
                        style: "position: fixed; inset: 0;",
                        DrawerPopup {
                            id: "sc-popup",
                            style: "position: fixed; left: 0; right: 0; bottom: 0; height: 300px;",
                            DrawerSwipeHandle {
                                id: "sc-handle",
                                style: "width: 100%; height: 32px;",
                            }
                            DrawerContent {
                                DrawerTitle { "Snap Cancel" }
                            }
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn NativeControlledRejectDrawerApp() -> Element {
    rsx! {
        div { style: "width: 600px; height: 600px;",
            DrawerRoot {
                id: "ctrl-reject-drawer",
                open: Some(true),
                swipe_direction: DrawerSwipeDirection::Down,
                DrawerPortal {
                    DrawerBackdrop { id: "cr-backdrop", style: "position: fixed; inset: 0;" }
                    DrawerViewport {
                        id: "cr-viewport",
                        style: "position: fixed; inset: 0;",
                        DrawerPopup {
                            id: "cr-popup",
                            style: "position: fixed; left: 0; right: 0; bottom: 0; height: 240px;",
                            DrawerSwipeHandle {
                                id: "cr-handle",
                                style: "width: 100%; height: 32px;",
                            }
                            DrawerContent {
                                DrawerTitle { "Controlled Reject" }
                            }
                        }
                    }
                }
            }
        }
    }
}

/// Assertion 5 (S5): Canceling `on_snap_point_change_details(None)` aborts swipe-dismiss before
/// `data-ending-style`; controlled `open: Some(true)` rejection resets movement and `data-swipe-dismiss`.
#[test]
fn test_native_drawer_snap_cancel_and_controlled_reject() {
    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());

    // 1. Cancelable on_snap_point_change_details(None).
    {
        let mut harness = mount_native_scenario(NativeSnapCancelDrawerApp);
        advance_frame_and_pump(&mut harness, 0.02);

        let (hx, hy) = harness.center_of("#sc-handle");
        harness.dispatch(UiEvent::untimed(UiEventData::PointerDown(make_mouse_ptr(
            hx,
            hy,
            MouseEventButtons::Primary,
        ))));
        harness.pump();
        harness.dispatch(UiEvent::untimed(UiEventData::PointerMove(make_mouse_ptr(
            hx,
            hy + 220.0,
            MouseEventButtons::Primary,
        ))));
        harness.pump();
        harness.dispatch(UiEvent::untimed(UiEventData::PointerUp(make_mouse_ptr(
            hx,
            hy + 220.0,
            MouseEventButtons::None,
        ))));
        harness.pump();

        assert_eq!(
            harness.attr("#cancel-count", "data-count").as_deref(),
            Some("1"),
            "on_snap_point_change_details(None) must have fired and canceled"
        );
        assert!(harness.query("#sc-popup").is_some());
        assert_eq!(harness.attr("#sc-popup", "data-ending-style"), None);
        assert_eq!(harness.attr("#sc-popup", "data-swipe-dismiss"), None);
        let style = harness.attr("#sc-popup", "style").unwrap_or_default();
        assert!(
            style.contains("--drawer-swipe-movement-y: 0px;"),
            "canceled snap dismiss must reset movement to 0px, got: {style}"
        );
    }

    // 2. Controlled `open: Some(true)` rejection reverts swipe state cleanly.
    {
        let mut harness = mount_native_scenario(NativeControlledRejectDrawerApp);
        advance_frame_and_pump(&mut harness, 0.02);

        let (hx, hy) = harness.center_of("#cr-handle");
        harness.dispatch(UiEvent::untimed(UiEventData::PointerDown(make_mouse_ptr(
            hx,
            hy,
            MouseEventButtons::Primary,
        ))));
        harness.pump();
        harness.dispatch(UiEvent::untimed(UiEventData::PointerMove(make_mouse_ptr(
            hx,
            hy + 180.0,
            MouseEventButtons::Primary,
        ))));
        harness.pump();
        harness.dispatch(UiEvent::untimed(UiEventData::PointerUp(make_mouse_ptr(
            hx,
            hy + 180.0,
            MouseEventButtons::None,
        ))));
        harness.pump();
        advance_frame_and_pump(&mut harness, 0.02);

        assert!(harness.query("#cr-popup").is_some());
        assert_eq!(harness.attr("#cr-popup", "data-swipe-dismiss"), None);
        assert_eq!(harness.attr("#cr-popup", "data-ending-style"), None);
        let style = harness.attr("#cr-popup", "style").unwrap_or_default();
        assert!(
            style.contains("--drawer-swipe-movement-y: 0px;"),
            "controlled rejection must reset --drawer-swipe-movement-y to 0px, got: {style}"
        );
    }
}

#[derive(Clone, PartialEq, Props)]
struct NativeSyncSnapDrawerProps {
    root_font_size_px: f64,
}

#[component]
fn NativeSyncSnapDrawerScenario(props: NativeSyncSnapDrawerProps) -> Element {
    use monoxus::Drawer;

    let mut open = use_signal(|| false);
    let root_css = format!("html {{ font-size: {}px; }}", props.root_font_size_px);

    rsx! {
        style { "{root_css}" }
        div {
            style: "width: 600px; height: 600px;",
            button {
                id: "b1-open-btn",
                style: "width: 90px; height: 32px;",
                onclick: move |_| open.set(true),
                "Open Snap"
            }
            Drawer {
                id: "b1-snap-drawer",
                open: Some(open()),
                on_open_change: move |next| open.set(next),
                snap_points: vec![
                    DrawerSnapPoint::Rem(10.0),
                    DrawerSnapPoint::Fraction(1.0),
                ],
                default_snap_point: Some(DrawerSnapPoint::Rem(10.0)),
                Drawer::Portal {
                    Drawer::Viewport {
                        id: "b1-snap-viewport",
                        style: "width: 600px; height: 600px;",
                        Drawer::Popup {
                            id: "b1-snap-popup",
                            style: "width: 600px; height: 600px;",
                            Drawer::Content {
                                Drawer::Title { "Snap Sheet" }
                            }
                        }
                    }
                }
            }
        }
    }
}

#[test]
fn test_native_drawer_sync_snap_offset_and_root_font_size() {
    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());

    // Case 1: Default 16px root font-size -> Rem(10.0) = 160px, offset = 600 - 160 = 440px.
    let mut harness_16 = mount_native_scenario_with_props(
        NativeSyncSnapDrawerScenario,
        NativeSyncSnapDrawerProps {
            root_font_size_px: 16.0,
        },
    );
    click_without_frame_tick(&mut harness_16, "#b1-open-btn");
    assert!(harness_16.query("#b1-snap-popup").is_some());
    assert!(
        harness_16
            .attr("#b1-snap-popup", "data-starting-style")
            .is_some(),
        "B1 must be verified before data-starting-style clears"
    );
    let style_16 = harness_16
        .attr("#b1-snap-popup", "style")
        .unwrap_or_default();
    let offset_16 = parse_css_px_var(&style_16, "--drawer-snap-point-offset")
        .expect("missing --drawer-snap-point-offset on 16px root");
    assert!(
        (offset_16 - 440.0).abs() < 1.0,
        "expected ~440px snap offset immediately on open with 16px root, got {offset_16}px (style: {style_16})"
    );

    // Case 2: Custom 20px root font-size -> Rem(10.0) = 200px, offset = 600 - 200 = 400px.
    let mut harness_20 = mount_native_scenario_with_props(
        NativeSyncSnapDrawerScenario,
        NativeSyncSnapDrawerProps {
            root_font_size_px: 20.0,
        },
    );
    click_without_frame_tick(&mut harness_20, "#b1-open-btn");
    assert!(harness_20.query("#b1-snap-popup").is_some());
    assert!(
        harness_20
            .attr("#b1-snap-popup", "data-starting-style")
            .is_some(),
        "B1 custom root font-size must resolve before data-starting-style clears"
    );
    let style_20 = harness_20
        .attr("#b1-snap-popup", "style")
        .unwrap_or_default();
    let offset_20 = parse_css_px_var(&style_20, "--drawer-snap-point-offset")
        .expect("missing --drawer-snap-point-offset on 20px root");
    assert!(
        (offset_20 - 400.0).abs() < 1.0,
        "expected ~400px snap offset with 20px root font-size, got {offset_20}px (style: {style_20})"
    );
}

#[component]
fn NativeCloseResetAndReactiveSnapScenario() -> Element {
    use monoxus::Drawer;

    let mut open = use_signal(|| false);
    let mut popup_height = use_signal(|| 500_u32);

    rsx! {
        div {
            style: "width: 600px; height: 600px;",
            button {
                id: "b2-open-btn",
                style: "width: 90px; height: 32px;",
                onclick: move |_| open.set(true),
                "Open"
            }
            button {
                id: "b2-close-btn",
                style: "width: 90px; height: 32px;",
                onclick: move |_| open.set(false),
                "Close"
            }
            button {
                id: "b2-shrink-btn",
                style: "width: 90px; height: 32px;",
                onclick: move |_| popup_height.set(348),
                "Shrink"
            }
            Drawer {
                id: "b2-snap-drawer",
                open: Some(open()),
                on_open_change: move |next| open.set(next),
                snap_points: vec![DrawerSnapPoint::Pixels(148.0)],
                default_snap_point: Some(DrawerSnapPoint::Pixels(148.0)),
                Drawer::Portal {
                    Drawer::Viewport {
                        id: "b2-snap-viewport",
                        style: "width: 600px; height: 600px;",
                        Drawer::Popup {
                            id: "b2-snap-popup",
                            style: format!("width: 600px; height: {}px;", popup_height()),
                            Drawer::Content {
                                Drawer::Title { "Fixed Pixel Snap" }
                                button {
                                    id: "b4-shrink-inside-btn",
                                    style: "width: 90px; height: 32px;",
                                    onclick: move |_| popup_height.set(348),
                                    "Shrink Inside"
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
fn test_native_drawer_close_resets_extent_and_reopen_uses_fresh_height() {
    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut harness = mount_native_scenario(NativeCloseResetAndReactiveSnapScenario);

    // First open at 500px height -> offset = 500 - 148 = 352px.
    click_and_pump(&mut harness, "#b2-open-btn");
    let style_first = harness
        .attr("#b2-snap-popup", "style")
        .unwrap_or_default();
    let offset_first = parse_css_px_var(&style_first, "--drawer-snap-point-offset")
        .expect("missing --drawer-snap-point-offset on first open");
    assert!(
        (offset_first - 352.0).abs() < 1.0,
        "expected ~352px on first open (500 - 148), got {offset_first}px (style: {style_first})"
    );

    // Close drawer -> popup unmounts and clears measured_extent_px (B2).
    click_and_pump(&mut harness, "#b2-close-btn");
    advance_frame_and_pump(&mut harness, 0.05);
    assert!(
        harness.query("#b2-snap-popup").is_none(),
        "popup should unmount on close"
    );

    // Change height while closed to 348px, then reopen -> must pick up 348 - 148 = 200px immediately.
    click_and_pump(&mut harness, "#b2-shrink-btn");
    click_and_pump(&mut harness, "#b2-open-btn");
    let style_reopen = harness
        .attr("#b2-snap-popup", "style")
        .unwrap_or_default();
    let offset_reopen = parse_css_px_var(&style_reopen, "--drawer-snap-point-offset")
        .expect("missing --drawer-snap-point-offset on reopen");
    assert!(
        (offset_reopen - 200.0).abs() < 1.0,
        "expected ~200px on reopen after height change (348 - 148), got {offset_reopen}px (style: {style_reopen})"
    );
}

#[test]
fn test_native_drawer_fixed_pixels_snap_updates_reactively_on_resize() {
    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut harness = mount_native_scenario(NativeCloseResetAndReactiveSnapScenario);

    // Open at 500px height -> offset = 500 - 148 = 352px.
    click_and_pump(&mut harness, "#b2-open-btn");
    advance_frame_and_pump(&mut harness, 0.02);
    let style_initial = harness
        .attr("#b2-snap-popup", "style")
        .unwrap_or_default();
    let offset_initial = parse_css_px_var(&style_initial, "--drawer-snap-point-offset")
        .expect("missing --drawer-snap-point-offset initially");
    assert!(
        (offset_initial - 352.0).abs() < 1.0,
        "expected ~352px initially, got {offset_initial}px (style: {style_initial})"
    );

    // Shrink popup height while open -> ResizeObserver updates measured_extent_px and
    // visual_metrics() reacts via measured_extent_px_reactive() (B4) -> 348 - 148 = 200px.
    click_and_pump(&mut harness, "#b4-shrink-inside-btn");
    advance_frame_and_pump(&mut harness, 0.05);
    let style_resized = harness
        .attr("#b2-snap-popup", "style")
        .unwrap_or_default();
    let offset_resized = parse_css_px_var(&style_resized, "--drawer-snap-point-offset")
        .expect("missing --drawer-snap-point-offset after resize");
    assert!(
        (offset_resized - 200.0).abs() < 1.0,
        "expected ~200px after live resize (348 - 148), got {offset_resized}px (style: {style_resized})"
    );
}

#[component]
fn NativeOppositeDragDefaultDrawerApp() -> Element {
    let mut open = use_signal(|| true);
    rsx! {
        div { style: "width: 600px; height: 700px;",
            span { id: "opp-open-state", "{open}" }
            DrawerRoot {
                id: "opp-default-drawer",
                open: Some(open()),
                on_open_change: move |next: bool| open.set(next),
                swipe_direction: DrawerSwipeDirection::Down,
                DrawerPortal {
                    DrawerBackdrop { id: "opp-backdrop", style: "position: fixed; inset: 0;" }
                    DrawerViewport {
                        id: "opp-viewport",
                        style: "position: fixed; inset: 0;",
                        DrawerPopup {
                            id: "opp-popup",
                            style: "position: fixed; left: 0; right: 0; bottom: 0; height: 300px;",
                            DrawerSwipeHandle {
                                id: "opp-handle",
                                style: "width: 80px; height: 24px; margin: 0 auto;",
                            }
                            DrawerContent {
                                id: "opp-content",
                                style: "width: 100%; height: 240px;",
                                "Body content text"
                            }
                        }
                    }
                }
            }
        }
    }
}

#[test]
fn test_native_drawer_opposite_drag_up_then_down_with_drift_dismisses() {
    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut harness = mount_native_scenario(NativeOppositeDragDefaultDrawerApp);

    // Verify DrawerSwipeHandle emits default inline user-select & touch-action guards.
    let handle_style = harness.attr("#opp-handle", "style").unwrap_or_default();
    assert!(
        handle_style.contains("user-select: none;")
            && handle_style.contains("-webkit-user-select: none;")
            && handle_style.contains("touch-action: none;"),
        "DrawerSwipeHandle must emit default inline user-select and touch-action styles, got: {handle_style}"
    );

    let (hx, hy) = harness.center_of("#opp-handle");
    harness.dispatch(UiEvent::untimed(UiEventData::PointerDown(make_mouse_ptr(
        hx,
        hy,
        MouseEventButtons::Primary,
    ))));
    harness.pump();

    // 1. Drag UP (opposite of collapse) with realistic horizontal drift (+12px).
    harness.dispatch(UiEvent::untimed(UiEventData::PointerMove(make_mouse_ptr(
        hx + 12.0,
        hy - 80.0,
        MouseEventButtons::Primary,
    ))));
    harness.pump();
    assert_eq!(
        harness.attr("#opp-popup", "data-swiping").as_deref(),
        Some(""),
        "UP drag must enter swiping state"
    );
    let style_up = harness.attr("#opp-popup", "style").unwrap_or_default();
    assert!(
        style_up.contains("user-select: none;")
            && style_up.contains("-webkit-user-select: none;"),
        "DrawerPopup must emit inline user-select: none while swiping, got: {style_up}"
    );
    let move_y_up = parse_css_px_var(&style_up, "--drawer-swipe-movement-y")
        .expect("missing --drawer-swipe-movement-y on UP drag");
    assert!(
        move_y_up < 0.0,
        "expected negative damped movement on UP drag, got {move_y_up}px"
    );

    // 2. Return DOWN through press origin (dy = 0, dx = +12px): must NOT abort mid-drag.
    harness.dispatch(UiEvent::untimed(UiEventData::PointerMove(make_mouse_ptr(
        hx + 12.0,
        hy,
        MouseEventButtons::Primary,
    ))));
    harness.pump();
    assert_eq!(
        harness.attr("#opp-popup", "data-swiping").as_deref(),
        Some(""),
        "crossing origin (dy=0, dx=+12) must keep data-swiping active without cross-axis abort"
    );
    let style_origin = harness.attr("#opp-popup", "style").unwrap_or_default();
    let move_y_origin = parse_css_px_var(&style_origin, "--drawer-swipe-movement-y")
        .expect("missing --drawer-swipe-movement-y at origin");
    assert!(
        move_y_origin.abs() < 0.5,
        "expected ~0px at origin, got {move_y_origin}px"
    );

    // 3. Continue DOWN toward dismiss (dy = +120, dx = +12px).
    harness.dispatch(UiEvent::untimed(UiEventData::PointerMove(make_mouse_ptr(
        hx + 12.0,
        hy + 120.0,
        MouseEventButtons::Primary,
    ))));
    harness.pump();
    assert_eq!(
        harness.attr("#opp-popup", "data-swiping").as_deref(),
        Some(""),
        "continuing DOWN (+120px) must remain swiping"
    );
    let style_down = harness.attr("#opp-popup", "style").unwrap_or_default();
    let move_y_down = parse_css_px_var(&style_down, "--drawer-swipe-movement-y")
        .expect("missing --drawer-swipe-movement-y on DOWN drag");
    assert!(
        (move_y_down - 120.0).abs() < 1.0,
        "expected ~120px on DOWN drag, got {move_y_down}px"
    );

    // 4. Release -> dismisses cleanly.
    harness.dispatch(UiEvent::untimed(UiEventData::PointerUp(make_mouse_ptr(
        hx + 12.0,
        hy + 120.0,
        MouseEventButtons::None,
    ))));
    harness.pump();
    assert_eq!(
        harness.text_content("#opp-open-state").trim(),
        "false",
        "releasing after UP->origin->DOWN (+120px) drag must dismiss drawer"
    );
}

#[component]
fn NativeOppositeDragSnapDrawerApp() -> Element {
    let mut open = use_signal(|| true);
    rsx! {
        div { style: "width: 600px; height: 700px;",
            span { id: "opp-snap-open-state", "{open}" }
            DrawerRoot {
                id: "opp-snap-drawer",
                open: Some(open()),
                on_open_change: move |next: bool| open.set(next),
                swipe_direction: DrawerSwipeDirection::Down,
                snap_points: vec![
                    DrawerSnapPoint::Fraction(0.5),
                    DrawerSnapPoint::Fraction(1.0),
                ],
                default_snap_point: Some(DrawerSnapPoint::Fraction(0.5)),
                DrawerPortal {
                    DrawerBackdrop { id: "opp-snap-backdrop", style: "position: fixed; inset: 0;" }
                    DrawerViewport {
                        id: "opp-snap-viewport",
                        style: "position: fixed; inset: 0;",
                        DrawerPopup {
                            id: "opp-snap-popup",
                            style: "position: fixed; left: 0; right: 0; bottom: 0; height: 400px;",
                            DrawerSwipeHandle {
                                id: "opp-snap-handle",
                                style: "width: 80px; height: 24px; margin: 0 auto;",
                            }
                            DrawerContent {
                                id: "opp-snap-content",
                                style: "width: 100%; height: 340px;",
                                "Snap body content"
                            }
                        }
                    }
                }
            }
        }
    }
}

#[test]
fn test_native_drawer_snap_points_opposite_drag_up_then_down_with_drift_dismisses() {
    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut harness = mount_native_scenario(NativeOppositeDragSnapDrawerApp);

    let (hx, hy) = harness.center_of("#opp-snap-handle");
    harness.dispatch(UiEvent::untimed(UiEventData::PointerDown(make_mouse_ptr(
        hx,
        hy,
        MouseEventButtons::Primary,
    ))));
    harness.pump();

    // 1. Drag UP (-80px) with horizontal drift (+12px).
    harness.dispatch(UiEvent::untimed(UiEventData::PointerMove(make_mouse_ptr(
        hx + 12.0,
        hy - 80.0,
        MouseEventButtons::Primary,
    ))));
    harness.pump();
    assert_eq!(
        harness.attr("#opp-snap-popup", "data-swiping").as_deref(),
        Some(""),
        "snap drawer UP drag must enter swiping state"
    );
    let style_up = harness.attr("#opp-snap-popup", "style").unwrap_or_default();
    let move_y_up = parse_css_px_var(&style_up, "--drawer-swipe-movement-y")
        .expect("missing --drawer-swipe-movement-y on snap UP drag");
    assert!(
        (move_y_up - (-80.0)).abs() < 1.0,
        "expected ~-80px on snap UP drag, got {move_y_up}px"
    );

    // 2. Return DOWN through origin (dy = 0, dx = +12px).
    harness.dispatch(UiEvent::untimed(UiEventData::PointerMove(make_mouse_ptr(
        hx + 12.0,
        hy,
        MouseEventButtons::Primary,
    ))));
    harness.pump();
    assert_eq!(
        harness.attr("#opp-snap-popup", "data-swiping").as_deref(),
        Some(""),
        "snap drawer crossing origin (dy=0, dx=+12) must remain swiping"
    );

    // 3. Continue DOWN (+120px, dx = +12px).
    harness.dispatch(UiEvent::untimed(UiEventData::PointerMove(make_mouse_ptr(
        hx + 12.0,
        hy + 120.0,
        MouseEventButtons::Primary,
    ))));
    harness.pump();
    assert_eq!(
        harness.attr("#opp-snap-popup", "data-swiping").as_deref(),
        Some(""),
        "snap drawer DOWN (+120px) must remain swiping"
    );
    let style_down = harness.attr("#opp-snap-popup", "style").unwrap_or_default();
    let move_y_down = parse_css_px_var(&style_down, "--drawer-swipe-movement-y")
        .expect("missing --drawer-swipe-movement-y on snap DOWN drag");
    assert!(
        (move_y_down - 120.0).abs() < 1.0,
        "expected ~120px on snap DOWN drag, got {move_y_down}px"
    );

    // 4. Release -> dismisses cleanly.
    harness.dispatch(UiEvent::untimed(UiEventData::PointerUp(make_mouse_ptr(
        hx + 12.0,
        hy + 120.0,
        MouseEventButtons::None,
    ))));
    harness.pump();
    assert_eq!(
        harness.text_content("#opp-snap-open-state").trim(),
        "false",
        "releasing snap drawer after UP->origin->DOWN (+120px) drag must dismiss"
    );
}
