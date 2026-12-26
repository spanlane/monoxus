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
fn NativeSwipeAreaGuardApp(modal: DrawerMode) -> Element {
    let physics = DrawerDragPhysics {
        velocity_threshold: 100.0,
        ..DrawerDragPhysics::ios_default()
    };
    rsx! {
        div { style: "width: 600px; height: 600px; position: relative;",
            button {
                id: "sa-guard-outside-btn",
                style: "position: fixed; left: 400px; top: 180px; width: 120px; height: 40px;",
                "Outside"
            }
            DrawerRoot {
                id: "sa-guard-root",
                modal: modal,
                swipe_direction: DrawerSwipeDirection::Left,
                physics: Some(physics),
                DrawerSwipeArea {
                    id: "sa-guard-zone",
                    style: "position: fixed; left: 0; top: 0; bottom: 0; width: 40px;",
                }
                DrawerPortal {
                    DrawerBackdrop {
                        id: "sa-guard-backdrop",
                        style: "position: fixed; inset: 0;",
                    }
                    DrawerViewport {
                        id: "sa-guard-viewport",
                        style: "position: fixed; left: 0; top: 0; bottom: 0; width: 200px;",
                        DrawerPopup {
                            id: "sa-guard-popup",
                            style: "position: fixed; left: 0; top: 0; bottom: 0; width: 200px;",
                            DrawerContent {
                                DrawerTitle { "Swipe Area Guard" }
                            }
                        }
                    }
                }
            }
        }
    }
}

/// `FM-W2-DR-4` & `W2-GAP-1`: Swipe-open releasing past the popup suppresses the
/// synthesized trailing physical click (both Modal backdrop and NonModal outside-press
/// `dismiss_details_handler` paths), while the very next fresh deliberate outside press
/// dismisses 10/10 times deterministically on Blitz Native.
#[test]
fn test_native_drawer_swipe_area_trailing_click_guard_deterministic_10x() {
    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());

    for mode in [DrawerMode::Modal, DrawerMode::NonModal] {
        let mut harness = mount_native_scenario_with_props(
            NativeSwipeAreaGuardApp,
            NativeSwipeAreaGuardAppProps { modal: mode },
        );

        for iter in 0..10 {
            assert!(
                harness.query("#sa-guard-popup").is_none(),
                "mode={mode:?} iteration {iter}: drawer should start closed"
            );

            // Drag right from edge strip (`x=10`) past the 200px popup onto the outside/backdrop
            // (`x=300`) and release; PointerUp synthesizes a physical click (`detail=1`).
            harness.dispatch(UiEvent::untimed(UiEventData::PointerDown(make_mouse_ptr(
                10.0,
                200.0,
                MouseEventButtons::Primary,
            ))));
            harness.pump();
            harness.dispatch(UiEvent::untimed(UiEventData::PointerMove(make_mouse_ptr(
                80.0,
                200.0,
                MouseEventButtons::Primary,
            ))));
            harness.pump();
            harness.dispatch(UiEvent::untimed(UiEventData::PointerMove(make_mouse_ptr(
                300.0,
                200.0,
                MouseEventButtons::Primary,
            ))));
            harness.pump();
            harness.dispatch(UiEvent::untimed(UiEventData::PointerUp(make_mouse_ptr(
                300.0,
                200.0,
                MouseEventButtons::None,
            ))));
            harness.pump();
            advance_frame_and_pump(&mut harness, 0.02);

            assert!(
                harness.query("#sa-guard-popup").is_some(),
                "mode={mode:?} iteration {iter}: trailing release click must NOT dismiss freshly swipe-opened drawer"
            );

            // Next deliberate outside press (`PointerDown` + `PointerUp`) MUST dismiss 100%.
            click_at_and_pump(&mut harness, 450.0, 200.0);
            advance_frame_and_pump(&mut harness, 0.25);

            assert!(
                harness.query("#sa-guard-popup").is_none(),
                "mode={mode:?} iteration {iter}: fresh outside press after swipe-open must dismiss deterministically (W2-GAP-1)"
            );
        }
    }
}

#[component]
fn NativeSwipeAreaProgressSyncApp() -> Element {
    let physics = DrawerDragPhysics {
        velocity_threshold: 100.0,
        ..DrawerDragPhysics::ios_default()
    };
    rsx! {
        div { style: "width: 600px; height: 600px;",
            DrawerProvider {
                DrawerIndent {
                    id: "sa-sync-indent",
                    DrawerRoot {
                        id: "sa-sync-root",
                        swipe_direction: DrawerSwipeDirection::Left,
                        physics: Some(physics),
                        DrawerSwipeArea {
                            id: "sa-sync-zone",
                            style: "position: fixed; left: 0; top: 0; bottom: 0; width: 40px;",
                        }
                        DrawerPortal {
                            DrawerBackdrop {
                                id: "sa-sync-backdrop",
                                style: "position: fixed; inset: 0;",
                            }
                            DrawerViewport {
                                id: "sa-sync-viewport",
                                style: "position: fixed; inset: 0;",
                                DrawerPopup {
                                    id: "sa-sync-popup",
                                    style: "position: fixed; left: 0; top: 0; height: 240px; width: 200px;",
                                    DrawerContent {
                                        DrawerTitle { "Swipe Sync" }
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

/// `FM-W2-DR-5`, `FM-W2-DR-6`, & `W2-GAP-7`: During swipe-open drag, Backdrop
/// `--drawer-swipe-progress` moves `1 -> 0` while `DrawerIndent` `--drawer-swipe-progress`
/// moves `0 -> 1` without being overwritten to `0` by `DrawerRoot`, initially unmounted
/// popup immediately receives live `--drawer-swipe-movement-x` + `data-swiping`, and
/// overshoot past `closed_offset` applies square-root damping.
#[test]
fn test_native_drawer_swipe_area_backdrop_provider_progress_and_overshoot() {
    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut harness = mount_native_scenario(NativeSwipeAreaProgressSyncApp);

    assert!(harness.query("#sa-sync-popup").is_none());
    assert_eq!(
        harness.attr("#sa-sync-zone", "role").as_deref(),
        Some("presentation")
    );
    assert_eq!(
        harness.attr("#sa-sync-zone", "aria-hidden").as_deref(),
        Some("true")
    );
    assert_eq!(
        harness
            .attr("#sa-sync-zone", "data-swipe-direction")
            .as_deref(),
        Some("right"),
        "Left-dismiss drawer SwipeArea must default to opposite direction (right)"
    );
    let init_zone_style = harness.attr("#sa-sync-zone", "style").unwrap_or_default();
    assert!(
        init_zone_style.contains("touch-action: pan-y;"),
        "Horizontal DrawerSwipeArea must set touch-action: pan-y, got: {init_zone_style}"
    );

    // Start swipe right (`dx = 100px` = 50% of 200px popup width).
    harness.dispatch(UiEvent::untimed(UiEventData::PointerDown(make_mouse_ptr(
        10.0,
        100.0,
        MouseEventButtons::Primary,
    ))));
    harness.pump();
    harness.dispatch(UiEvent::untimed(UiEventData::PointerMove(make_mouse_ptr(
        110.0,
        100.0,
        MouseEventButtons::Primary,
    ))));
    harness.pump();
    advance_frame_and_pump(&mut harness, 0.02);

    // Popup mounted from unmounted state and received re-applied swipe movement (`FM-W2-DR-6`).
    assert!(harness.query("#sa-sync-popup").is_some());
    assert_eq!(harness.attr("#sa-sync-popup", "data-swiping").as_deref(), Some(""));
    let popup_style = harness.attr("#sa-sync-popup", "style").unwrap_or_default();
    assert!(
        popup_style.contains("--drawer-swipe-movement-x: -100px;"),
        "half-open left drawer should sit at -100px, got: {popup_style}"
    );

    // Backdrop progress = 1.0 - 0.5 = 0.5; DrawerIndent progress = 0.5 (not overwritten to 0!).
    assert_eq!(harness.attr("#sa-sync-backdrop", "data-swiping").as_deref(), Some(""));
    let backdrop_style = harness.attr("#sa-sync-backdrop", "style").unwrap_or_default();
    assert!(
        backdrop_style.contains("--drawer-swipe-progress: 0.5;"),
        "backdrop --drawer-swipe-progress should be 0.5 at 50% open, got: {backdrop_style}"
    );
    let indent_style = harness.attr("#sa-sync-indent", "style").unwrap_or_default();
    assert!(
        indent_style.contains("--drawer-swipe-progress: 0.5;"),
        "DrawerIndent --drawer-swipe-progress must stay 0.5 (W2-GAP-7), got: {indent_style}"
    );

    // Move to `dx = 150px` (75% open): backdrop moves down to 0.25 while indent moves up to 0.75.
    harness.dispatch(UiEvent::untimed(UiEventData::PointerMove(make_mouse_ptr(
        160.0,
        100.0,
        MouseEventButtons::Primary,
    ))));
    harness.pump();
    let backdrop_style_75 = harness.attr("#sa-sync-backdrop", "style").unwrap_or_default();
    let indent_style_75 = harness.attr("#sa-sync-indent", "style").unwrap_or_default();
    assert!(
        backdrop_style_75.contains("--drawer-swipe-progress: 0.25;"),
        "backdrop progress must move 1 -> 0 (0.25 at 75% open), got: {backdrop_style_75}"
    );
    assert!(
        indent_style_75.contains("--drawer-swipe-progress: 0.75;"),
        "indent progress must move 0 -> 1 (0.75 at 75% open), got: {indent_style_75}"
    );

    // Overshoot past `closed_offset` (`dx = 216px` = 200 + 16 -> sqrt(16) = 4px damped overshoot).
    harness.dispatch(UiEvent::untimed(UiEventData::PointerMove(make_mouse_ptr(
        226.0,
        100.0,
        MouseEventButtons::Primary,
    ))));
    harness.pump();
    let overshoot_style = harness.attr("#sa-sync-popup", "style").unwrap_or_default();
    assert!(
        overshoot_style.contains("--drawer-swipe-movement-x: 4px;"),
        "overshoot by 16px past 200px closed_offset must damp to sqrt(16)=4px, got: {overshoot_style}"
    );

    // Release: drawer stays open and styles/progress settle back to 0.
    harness.dispatch(UiEvent::untimed(UiEventData::PointerUp(make_mouse_ptr(
        226.0,
        100.0,
        MouseEventButtons::None,
    ))));
    harness.pump();
    assert!(harness.query("#sa-sync-popup").is_some());
    assert_eq!(harness.attr("#sa-sync-popup", "data-swiping"), None);
    let settled_popup = harness.attr("#sa-sync-popup", "style").unwrap_or_default();
    assert!(
        settled_popup.contains("--drawer-swipe-movement-x: 0px;"),
        "settled popup must reset --drawer-swipe-movement-x to 0px, got: {settled_popup}"
    );
    let settled_indent = harness.attr("#sa-sync-indent", "style").unwrap_or_default();
    assert!(
        settled_indent.contains("--drawer-swipe-progress: 0;"),
        "settled DrawerIndent must reset --drawer-swipe-progress to 0, got: {settled_indent}"
    );
}

#[component]
fn NativeSwipeAreaFallbackThresholdApp() -> Element {
    let physics = DrawerDragPhysics {
        velocity_threshold: 100.0,
        ..DrawerDragPhysics::ios_default()
    };
    rsx! {
        div { style: "width: 600px; height: 600px;",
            DrawerRoot {
                id: "sa-fb-root",
                swipe_direction: DrawerSwipeDirection::Left,
                physics: Some(physics),
                DrawerSwipeArea {
                    id: "sa-fb-zone",
                    style: "position: fixed; left: 0; top: 0; bottom: 0; width: 40px;",
                }
                // No DrawerPopup width (0px) -> exercises 40px FALLBACK_SWIPE_OPEN_THRESHOLD.
                DrawerPortal {
                    DrawerViewport {
                        DrawerPopup {
                            id: "sa-fb-popup",
                            style: "position: fixed; left: 0; top: 0; width: 0px; height: 0px;",
                            DrawerContent { DrawerTitle { "Fallback" } }
                        }
                    }
                }
            }
        }
    }
}

/// `FM-W2-DR-6`: Unmeasured (`0px`) popup falls back to `40.0px` threshold (`30px` closes
/// back; `45px` commits open).
#[test]
fn test_native_drawer_swipe_area_fallback_40px_threshold() {
    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut harness = mount_native_scenario(NativeSwipeAreaFallbackThresholdApp);

    // Drag 30px (< 40px fallback) -> closes back.
    harness.dispatch(UiEvent::untimed(UiEventData::PointerDown(make_mouse_ptr(
        10.0,
        100.0,
        MouseEventButtons::Primary,
    ))));
    harness.pump();
    harness.dispatch(UiEvent::untimed(UiEventData::PointerMove(make_mouse_ptr(
        40.0,
        100.0,
        MouseEventButtons::Primary,
    ))));
    harness.pump();
    // Wait briefly so velocity decays below 0.1 px/ms and displacement alone decides.
    std::thread::sleep(std::time::Duration::from_millis(50));
    harness.dispatch(UiEvent::untimed(UiEventData::PointerUp(make_mouse_ptr(
        40.0,
        100.0,
        MouseEventButtons::None,
    ))));
    harness.pump();
    advance_frame_and_pump(&mut harness, 0.25);
    assert!(
        harness.query("#sa-fb-popup").is_none(),
        "30px drag (< 40px fallback threshold) with stale velocity must snap closed"
    );

    // Drag 45px (>= 40px fallback) -> commits open.
    harness.dispatch(UiEvent::untimed(UiEventData::PointerDown(make_mouse_ptr(
        10.0,
        100.0,
        MouseEventButtons::Primary,
    ))));
    harness.pump();
    harness.dispatch(UiEvent::untimed(UiEventData::PointerMove(make_mouse_ptr(
        55.0,
        100.0,
        MouseEventButtons::Primary,
    ))));
    harness.pump();
    std::thread::sleep(std::time::Duration::from_millis(50));
    harness.dispatch(UiEvent::untimed(UiEventData::PointerUp(make_mouse_ptr(
        55.0,
        100.0,
        MouseEventButtons::None,
    ))));
    harness.pump();
    advance_frame_and_pump(&mut harness, 0.02);
    assert!(
        harness.query("#sa-fb-popup").is_some(),
        "45px drag (>= 40px fallback threshold) must commit drawer open"
    );
}

#[component]
fn NativeSwipeAreaMidDisableApp() -> Element {
    let mut disabled = use_signal(|| false);
    let physics = DrawerDragPhysics {
        velocity_threshold: 100.0,
        ..DrawerDragPhysics::ios_default()
    };
    rsx! {
        div { style: "width: 600px; height: 600px;",
            DrawerRoot {
                id: "sa-dis-root",
                swipe_direction: DrawerSwipeDirection::Left,
                physics: Some(physics),
                DrawerSwipeArea {
                    id: "sa-dis-zone",
                    disabled: disabled(),
                    style: "position: fixed; left: 0; top: 0; bottom: 0; width: 40px;",
                }
                DrawerPortal {
                    DrawerBackdrop {
                        id: "sa-dis-backdrop",
                        style: "position: fixed; inset: 0;",
                    }
                    DrawerViewport {
                        DrawerPopup {
                            id: "sa-dis-popup",
                            style: "position: fixed; left: 0; top: 0; bottom: 0; width: 200px;",
                            DrawerContent {
                                DrawerTitle { "Mid Disable" }
                                button {
                                    id: "sa-dis-toggle",
                                    style: "width: 100px; height: 32px;",
                                    onkeydown: move |_| disabled.set(true),
                                    "Disable SwipeArea"
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

/// `FM-W2-DR-7`: Flipping `disabled: false -> true` mid-drag synchronously clears
/// `--drawer-swipe-movement-*` and `data-swiping`, sets `pointer-events: none`, and
/// arms trailing-click protection.
#[test]
fn test_native_drawer_swipe_area_mid_gesture_disable() {
    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut harness = mount_native_scenario(NativeSwipeAreaMidDisableApp);

    // Start swipe right so popup mounts and enters swiping state.
    harness.dispatch(UiEvent::untimed(UiEventData::PointerDown(make_mouse_ptr(
        10.0,
        100.0,
        MouseEventButtons::Primary,
    ))));
    harness.pump();
    harness.dispatch(UiEvent::untimed(UiEventData::PointerMove(make_mouse_ptr(
        90.0,
        100.0,
        MouseEventButtons::Primary,
    ))));
    harness.pump();
    advance_frame_and_pump(&mut harness, 0.02);

    assert_eq!(harness.attr("#sa-dis-zone", "data-swiping").as_deref(), Some(""));
    assert_eq!(harness.attr("#sa-dis-popup", "data-swiping").as_deref(), Some(""));
    let active_popup_style = harness.attr("#sa-dis-popup", "style").unwrap_or_default();
    assert!(
        active_popup_style.contains("--drawer-swipe-movement-x: -120px;"),
        "expected -120px during mid-drag, got: {active_popup_style}"
    );

    // Flip `disabled = true` mid-drag via keyboard event (zero pointerup before disable!).
    focus_node(&mut harness, "#sa-dis-toggle");
    send_key_and_pump(&mut harness, Key::Character("d".into()), Code::KeyD);
    advance_frame_and_pump(&mut harness, 0.02);

    assert_eq!(harness.attr("#sa-dis-zone", "data-disabled").as_deref(), Some(""));
    assert_eq!(harness.attr("#sa-dis-zone", "data-swiping"), None);
    let zone_style = harness.attr("#sa-dis-zone", "style").unwrap_or_default();
    assert!(
        zone_style.contains("pointer-events: none;"),
        "disabled DrawerSwipeArea must set pointer-events: none, got: {zone_style}"
    );
    assert_eq!(harness.attr("#sa-dis-popup", "data-swiping"), None);
    let cleared_popup_style = harness.attr("#sa-dis-popup", "style").unwrap_or_default();
    assert!(
        cleared_popup_style.contains("--drawer-swipe-movement-x: 0px;"),
        "mid-gesture disable must clear swipe movement back to 0px, got: {cleared_popup_style}"
    );

    // Trailing PointerUp over backdrop after mid-gesture disable must NOT dismiss drawer.
    harness.dispatch(UiEvent::untimed(UiEventData::PointerUp(make_mouse_ptr(
        400.0,
        100.0,
        MouseEventButtons::None,
    ))));
    harness.pump();
    advance_frame_and_pump(&mut harness, 0.02);
    assert!(
        harness.query("#sa-dis-popup").is_some(),
        "trailing release after mid-gesture disable must not dismiss drawer"
    );
}

#[component]
fn NativeSwipeAreaControlledClosedApp() -> Element {
    let mut open_calls = use_signal(|| 0usize);
    let mut close_calls = use_signal(|| 0usize);
    rsx! {
        div { style: "width: 600px; height: 600px;",
            span {
                id: "sa-ctrl-counts",
                "data-opens": "{open_calls}",
                "data-closes": "{close_calls}",
            }
            DrawerRoot {
                id: "sa-ctrl-root",
                open: Some(false),
                swipe_direction: DrawerSwipeDirection::Left,
                on_open_change: move |next: bool| {
                    if next {
                        open_calls += 1;
                    } else {
                        close_calls += 1;
                    }
                },
                DrawerSwipeArea {
                    id: "sa-ctrl-zone",
                    style: "position: fixed; left: 0; top: 0; bottom: 0; width: 40px;",
                }
                DrawerPortal {
                    DrawerViewport {
                        DrawerPopup {
                            id: "sa-ctrl-popup",
                            style: "position: fixed; left: 0; top: 0; bottom: 0; width: 200px;",
                            DrawerContent { DrawerTitle { "Controlled Closed" } }
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn NativeSwipeAreaEdgeCasesApp() -> Element {
    let mut open_calls = use_signal(|| 0usize);
    let physics = DrawerDragPhysics {
        velocity_threshold: 100.0,
        ..DrawerDragPhysics::ios_default()
    };
    rsx! {
        div { style: "width: 600px; height: 600px;",
            span {
                id: "sa-edge-counts",
                "data-opens": "{open_calls}",
            }
            DrawerRoot {
                id: "sa-edge-root",
                swipe_direction: DrawerSwipeDirection::Left,
                physics: Some(physics),
                on_open_change: move |next: bool| {
                    if next {
                        open_calls += 1;
                    }
                },
                DrawerSwipeArea {
                    id: "sa-edge-zone",
                    style: "position: fixed; left: 0; top: 0; bottom: 0; width: 40px;",
                }
                DrawerPortal {
                    DrawerBackdrop {
                        id: "sa-edge-backdrop",
                        style: "position: fixed; inset: 0;",
                    }
                    DrawerViewport {
                        DrawerPopup {
                            id: "sa-edge-popup",
                            style: "position: fixed; left: 0; top: 0; bottom: 0; width: 200px;",
                            DrawerContent { DrawerTitle { "Edge Cases" } }
                        }
                    }
                }
            }
        }
    }
}

/// `FM-W2-DR-8`:
/// 1. Controlled parent keeping `open: Some(false)` never receives spurious `on_open_change(false)` on release.
/// 2. Single-move quick flick preserves press origin and commits open.
/// 3. Released-move (`buttons == 0`) followed by trailing `PointerUp` commits open cleanly once.
#[test]
fn test_native_drawer_swipe_area_edge_cases_controlled_flick_and_released_move() {
    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());

    // 1. Controlled parent keeping `open: Some(false)` does not get spurious close callback.
    {
        let mut harness = mount_native_scenario(NativeSwipeAreaControlledClosedApp);
        harness.dispatch(UiEvent::untimed(UiEventData::PointerDown(make_mouse_ptr(
            10.0,
            100.0,
            MouseEventButtons::Primary,
        ))));
        harness.pump();
        harness.dispatch(UiEvent::untimed(UiEventData::PointerMove(make_mouse_ptr(
            30.0,
            100.0,
            MouseEventButtons::Primary,
        ))));
        harness.pump();
        // Let velocity decay below 0.1 px/ms so release evaluates below threshold (`should_open = false`).
        std::thread::sleep(std::time::Duration::from_millis(50));
        harness.dispatch(UiEvent::untimed(UiEventData::PointerUp(make_mouse_ptr(
            30.0,
            100.0,
            MouseEventButtons::None,
        ))));
        harness.pump();

        assert_eq!(
            harness.attr("#sa-ctrl-counts", "data-opens").as_deref(),
            Some("1")
        );
        assert_eq!(
            harness.attr("#sa-ctrl-counts", "data-closes").as_deref(),
            Some("0"),
            "controlled parent keeping open=false must never receive spurious close callback"
        );
    }

    // 2. Single-move quick flick preserves original press origin and commits open.
    {
        let mut harness = mount_native_scenario(NativeSwipeAreaEdgeCasesApp);
        harness.dispatch(UiEvent::untimed(UiEventData::PointerDown(make_mouse_ptr(
            10.0,
            100.0,
            MouseEventButtons::Primary,
        ))));
        harness.pump();
        harness.dispatch(UiEvent::untimed(UiEventData::PointerMove(make_mouse_ptr(
            170.0,
            100.0,
            MouseEventButtons::Primary,
        ))));
        harness.pump();
        harness.dispatch(UiEvent::untimed(UiEventData::PointerUp(make_mouse_ptr(
            170.0,
            100.0,
            MouseEventButtons::None,
        ))));
        harness.pump();
        advance_frame_and_pump(&mut harness, 0.02);

        assert!(
            harness.query("#sa-edge-popup").is_some(),
            "single-move quick flick past threshold must commit open without re-baselining"
        );
    }

    // 3. Released-move (`buttons == 0`) followed by trailing `PointerUp` commits open cleanly once.
    {
        let mut harness = mount_native_scenario(NativeSwipeAreaEdgeCasesApp);
        harness.dispatch(UiEvent::untimed(UiEventData::PointerDown(make_mouse_ptr(
            10.0,
            100.0,
            MouseEventButtons::Primary,
        ))));
        harness.pump();
        harness.dispatch(UiEvent::untimed(UiEventData::PointerMove(make_mouse_ptr(
            50.0,
            100.0,
            MouseEventButtons::Primary,
        ))));
        harness.pump();
        harness.dispatch(UiEvent::untimed(UiEventData::PointerMove(make_mouse_ptr(
            170.0,
            100.0,
            MouseEventButtons::None,
        ))));
        harness.pump();
        harness.dispatch(UiEvent::untimed(UiEventData::PointerUp(make_mouse_ptr(
            170.0,
            100.0,
            MouseEventButtons::None,
        ))));
        harness.pump();
        advance_frame_and_pump(&mut harness, 0.02);

        assert!(
            harness.query("#sa-edge-popup").is_some(),
            "released-move (buttons==0) past threshold must commit open"
        );
        assert_eq!(
            harness.attr("#sa-edge-counts", "data-opens").as_deref(),
            Some("1"),
            "released-move + trailing pointerup must commit open exactly once"
        );
    }
}

#[component]
fn NativeSwipeAreaPointerEventsRestoreApp() -> Element {
    let mut area_disabled = use_signal(|| false);
    let physics = DrawerDragPhysics {
        velocity_threshold: 100.0,
        ..DrawerDragPhysics::ios_default()
    };
    rsx! {
        div { style: "width: 600px; height: 600px; position: relative;",
            button {
                id: "sa-pe-toggle-disabled",
                style: "position: fixed; left: 400px; top: 20px; width: 120px; height: 32px;",
                onclick: move |_| area_disabled.toggle(),
                "Toggle Disabled"
            }
            DrawerRoot {
                swipe_direction: DrawerSwipeDirection::Left,
                physics: Some(physics),
                DrawerSwipeArea {
                    id: "sa-pe-zone",
                    disabled: area_disabled(),
                    style: "position: fixed; left: 0; top: 0; bottom: 0; width: 40px;",
                }
                DrawerTrigger {
                    id: "sa-pe-trigger",
                    style: "position: fixed; left: 250px; top: 20px; width: 120px; height: 32px;",
                    "Open"
                }
                DrawerPortal {
                    DrawerBackdrop {
                        id: "sa-pe-backdrop",
                        style: "position: fixed; inset: 0;",
                    }
                    DrawerViewport {
                        id: "sa-pe-viewport",
                        style: "position: fixed; inset: 0;",
                        DrawerPopup {
                            id: "sa-pe-popup",
                            style: "position: fixed; left: 0; top: 0; bottom: 0; width: 200px;",
                            DrawerContent {
                                DrawerTitle { "PE Restore" }
                            }
                        }
                    }
                }
            }
        }
    }
}

/// Blocker 3: `DrawerSwipeArea` must emit explicit `pointer-events: auto;` initially,
/// `pointer-events: none;` while open or disabled, and explicitly restore
/// `pointer-events: auto;` after close and after `disabled: true -> false`.
#[test]
fn test_native_drawer_swipe_area_explicit_pointer_events_restore() {
    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut harness = mount_native_scenario(NativeSwipeAreaPointerEventsRestoreApp);

    // Initial closed & enabled state: explicit `pointer-events: auto;`.
    let init_style = harness.attr("#sa-pe-zone", "style").unwrap_or_default();
    assert!(
        init_style.contains("pointer-events: auto;")
            && !init_style.contains("pointer-events: none;")
            && init_style.contains("touch-action: pan-y;"),
        "initial DrawerSwipeArea must explicitly emit pointer-events: auto; touch-action: pan-y;, got: {init_style}"
    );

    // Open via trigger -> `pointer-events: none;`.
    click_and_pump(&mut harness, "#sa-pe-trigger");
    advance_frame_and_pump(&mut harness, 0.05);
    assert!(harness.query("#sa-pe-popup").is_some());
    let open_style = harness.attr("#sa-pe-zone", "style").unwrap_or_default();
    assert!(
        open_style.contains("pointer-events: none;")
            && !open_style.contains("pointer-events: auto;"),
        "open DrawerSwipeArea must emit pointer-events: none;, got: {open_style}"
    );

    // Close via outside click -> explicitly restores `pointer-events: auto;`.
    click_at_and_pump(&mut harness, 450.0, 200.0);
    advance_frame_and_pump(&mut harness, 0.25);
    assert!(harness.query("#sa-pe-popup").is_none());
    let closed_style = harness.attr("#sa-pe-zone", "style").unwrap_or_default();
    assert!(
        closed_style.contains("pointer-events: auto;")
            && !closed_style.contains("pointer-events: none;"),
        "closed DrawerSwipeArea must explicitly restore pointer-events: auto;, got: {closed_style}"
    );

    // Disable -> `pointer-events: none;`, then re-enable -> explicitly restores `pointer-events: auto;`.
    click_and_pump(&mut harness, "#sa-pe-toggle-disabled");
    let disabled_style = harness.attr("#sa-pe-zone", "style").unwrap_or_default();
    assert!(
        disabled_style.contains("pointer-events: none;")
            && !disabled_style.contains("pointer-events: auto;"),
        "disabled DrawerSwipeArea must emit pointer-events: none;, got: {disabled_style}"
    );

    click_and_pump(&mut harness, "#sa-pe-toggle-disabled");
    let reenabled_style = harness.attr("#sa-pe-zone", "style").unwrap_or_default();
    assert!(
        reenabled_style.contains("pointer-events: auto;")
            && !reenabled_style.contains("pointer-events: none;"),
        "re-enabled DrawerSwipeArea must explicitly restore pointer-events: auto;, got: {reenabled_style}"
    );

    // Subsequent swipe-open drag after close & disable/re-enable works end-to-end.
    harness.dispatch(UiEvent::untimed(UiEventData::PointerDown(make_mouse_ptr(
        10.0,
        200.0,
        MouseEventButtons::Primary,
    ))));
    harness.pump();
    harness.dispatch(UiEvent::untimed(UiEventData::PointerMove(make_mouse_ptr(
        160.0,
        200.0,
        MouseEventButtons::Primary,
    ))));
    harness.pump();
    harness.dispatch(UiEvent::untimed(UiEventData::PointerUp(make_mouse_ptr(
        160.0,
        200.0,
        MouseEventButtons::None,
    ))));
    harness.pump();
    advance_frame_and_pump(&mut harness, 0.05);
    assert!(
        harness.query("#sa-pe-popup").is_some(),
        "DrawerSwipeArea must remain swipeable after open->close and disabled->enabled transitions"
    );
}
