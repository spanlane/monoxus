#![allow(unused_imports)]

use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use dioxus::prelude::*;
use monoxus_dom_overlays::toast::*;

use super::fixtures::*;

#[cfg(feature = "native")]
#[test]
fn fm_w2_to_6_ending_preserves_toast_index_and_starting_suppresses_transition_test() {
    use crate::common::native_fixture::{NATIVE_TEST_LOCK, advance_frame_and_pump as advance_frame, mount_native_scenario};

    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    struct CleanupGuard;
    impl Drop for CleanupGuard {
        fn drop(&mut self) {
            reset_toast_watcher();
            oxidase::dom::Document::set_current(None);
        }
    }
    let _cleanup = CleanupGuard;
    reset_toast_watcher();

    #[component]
    fn IndexLifecycleApp() -> Element {
        let manager = ToastManager::global();
        let toasts = manager.toasts();
        rsx! {
            div {
                style: "position: relative; width: 800px; height: 600px;",
                div {
                    id: "idx-anchor",
                    style: "position: fixed; left: 200px; top: 200px; width: 80px; height: 30px; display: block;",
                }
                ToastProvider {
                    toast_manager: manager,
                    ToastViewport {
                        for item in toasts {
                            ToastPositioner {
                                key: "{item.id.0}",
                                id: format!("idx-pos-{}", item.id.0),
                                toast_id: item.id,
                                ToastRoot {
                                    id: item.id,
                                    style: "width: 140px; height: 40px; display: block;",
                                    ToastTitle {}
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    let mut harness = mount_native_scenario(IndexLifecycleApp);
    harness.set_viewport_size(800, 600);
    advance_frame(&mut harness, 0.02);

    let (id1, id2) = {
        let _guard = dioxus::core::RuntimeGuard::new(harness.doc.vdom.runtime());
        TOAST_STORE.write().toasts.clear();
        TOAST_STORE.write().toast_heights.clear();
        let t1 = toast::show(
            "Older",
            Some(
                ToastOptions::new()
                    .with_duration(Duration::from_secs(30))
                    .with_positioner_props(ToastPositionerConfig::new().with_anchor("idx-anchor")),
            ),
        );
        let t2 = toast::show(
            "Newer",
            Some(
                ToastOptions::new()
                    .with_duration(Duration::from_secs(30))
                    .with_positioner_props(ToastPositionerConfig::new().with_anchor("idx-anchor")),
            ),
        );
        (t1, t2)
    };
    // Pump synchronously (Frame 0, before next_frame transitions Starting -> Active)
    harness.pump();

    let pos2_sel = format!("#idx-pos-{}", id2.0);
    let pos1_sel = format!("#idx-pos-{}", id1.0);
    let frame0_style = harness.attr(&pos2_sel, "style").unwrap_or_default();
    assert!(
        frame0_style.contains("transition: none;"),
        "FM-W2-TO-6: ToastPositioner must emit transition: none; during Starting, got: {frame0_style}"
    );
    assert!(
        frame0_style.contains("--toast-index: 0;"),
        "FM-W2-TO-6: Frontmost ToastPositioner must emit --toast-index: 0;, got: {frame0_style}"
    );
    for forbidden in [
        "data-starting-style",
        "data-ending-style",
        "data-open",
        "data-closed",
    ] {
        assert_eq!(
            harness.attr(&pos2_sel, forbidden),
            None,
            "ToastPositioner must never emit {forbidden}"
        );
    }

    // Advance past Starting -> Active
    advance_frame(&mut harness, 0.02);
    advance_frame(&mut harness, 0.02);
    let active_style = harness.attr(&pos2_sel, "style").unwrap_or_default();
    assert!(
        !active_style.contains("transition: none;"),
        "ToastPositioner must clear transition: none; once Active, got: {active_style}"
    );
    assert!(
        harness
            .attr(&pos1_sel, "style")
            .unwrap_or_default()
            .contains("--toast-index: 1;")
    );

    // Dismiss id2 -> enters Ending phase (dom_index = 0, visible_index = None)
    {
        let _guard = dioxus::core::RuntimeGuard::new(harness.doc.vdom.runtime());
        toast::dismiss(Some(id2));
    }
    harness.pump();

    let ending_style2 = harness.attr(&pos2_sel, "style").unwrap_or_default();
    assert!(
        ending_style2.contains("--toast-index: 0;"),
        "FM-W2-TO-6: Ending ToastPositioner must preserve dom_index (0) in --toast-index, got: {ending_style2}"
    );
    assert!(
        !ending_style2.contains("--toast-index: -1"),
        "FM-W2-TO-6: Ending ToastPositioner must never emit --toast-index: -1, got: {ending_style2}"
    );
    assert_eq!(harness.attr(&pos2_sel, "data-ending-style"), None);

    // Remaining active toast id1 moves to visible_index = 0
    let active_style1 = harness.attr(&pos1_sel, "style").unwrap_or_default();
    assert!(
        active_style1.contains("--toast-index: 0;"),
        "Remaining active toast must shift to --toast-index: 0;, got: {active_style1}"
    );
}

#[cfg(feature = "native")]
#[test]
fn fm_w2_to_8_unanchored_fallback_dynamic_unmount_tracking_rearm_and_viewport_autowrap_test() {
    use crate::common::native_fixture::{NATIVE_TEST_LOCK, advance_frame_and_pump as advance_frame, click_and_pump, mount_native_scenario};
    use monoxus::foundation::overlay::PlacementSide;

    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    struct CleanupGuard;
    impl Drop for CleanupGuard {
        fn drop(&mut self) {
            reset_toast_watcher();
            oxidase::dom::Document::set_current(None);
        }
    }
    let _cleanup = CleanupGuard;
    reset_toast_watcher();

    #[component]
    fn Gap2Gap4UnanchoredAndAutowrapApp() -> Element {
        let mut show_dyn_anchor = use_signal(|| true);
        let custom_mgr = use_hook(create_toast_manager);
        let custom_mgr_spawn = custom_mgr.clone();
        let custom_mgr_update = custom_mgr.clone();
        let auto_mgr = use_hook(create_toast_manager);
        let auto_mgr_spawn = auto_mgr.clone();
        let mut tracked_id = use_signal(|| None::<ToastId>);
        let custom_toasts = custom_mgr.toasts();

        rsx! {
            div {
                style: "position: relative; width: 800px; height: 600px; margin: 0; padding: 0;",
                if show_dyn_anchor() {
                    div {
                        id: "dyn-anchor",
                        style: "position: fixed; left: 100px; top: 100px; width: 80px; height: 30px; display: block;",
                    }
                }
                div {
                    id: "track-anchor-a",
                    style: "position: fixed; left: 300px; top: 100px; width: 80px; height: 30px; display: block;",
                }
                div {
                    id: "track-anchor-b",
                    style: "position: fixed; left: 300px; top: 320px; width: 80px; height: 30px; display: block;",
                }
                div {
                    id: "autowrap-anchor",
                    style: "position: fixed; left: 500px; top: 140px; width: 80px; height: 30px; display: block;",
                }
                button {
                    id: "btn-spawn-cases",
                    style: "position: fixed; left: 10px; top: 10px; width: 80px; height: 24px;",
                    onclick: move |_| {
                        // 1. Unanchored fallback toast
                        custom_mgr_spawn.add(
                            "Unanchored",
                            Some(
                                ToastOptions::new()
                                    .with_duration(Duration::from_secs(30))
                                    .with_test_id("unanchored"),
                            ),
                        );
                        // 2. Dynamic anchor unmount (!sticky)
                        custom_mgr_spawn.add(
                            "Dynamic Unmount",
                            Some(
                                ToastOptions::new()
                                    .with_duration(Duration::from_secs(30))
                                    .with_test_id("dyn"),
                            ),
                        );
                        // 3. Dynamic anchor unmount (sticky: true)
                        custom_mgr_spawn.add(
                            "Dynamic Sticky",
                            Some(
                                ToastOptions::new()
                                    .with_duration(Duration::from_secs(30))
                                    .with_test_id("dyn-sticky")
                                    .with_positioner_props(
                                        ToastPositionerConfig::new()
                                            .with_anchor("dyn-anchor")
                                            .with_side(PlacementSide::Bottom)
                                            .with_sticky(true),
                                    ),
                            ),
                        );
                        // 4. disable_anchor_tracking: true toast initially at track-anchor-a
                        let tid = custom_mgr_spawn.add(
                            "Tracked Re-Arm",
                            Some(
                                ToastOptions::new()
                                    .with_duration(Duration::from_secs(30))
                                    .with_test_id("rearm")
                                    .with_positioner_props(
                                        ToastPositionerConfig::new()
                                            .with_anchor("track-anchor-a")
                                            .with_side(PlacementSide::Bottom)
                                            .with_side_offset(6.0)
                                            .with_disable_anchor_tracking(true),
                                    ),
                            ),
                        );
                        tracked_id.set(Some(tid));
                        // 5. Default ToastViewport auto-wrap: one stacked + one anchored
                        auto_mgr_spawn.add(
                            "Auto Stacked",
                            Some(
                                ToastOptions::new()
                                    .with_duration(Duration::from_secs(30))
                                    .with_test_id("auto-stacked"),
                            ),
                        );
                        auto_mgr_spawn.add(
                            "Auto Anchored",
                            Some(
                                ToastOptions::new()
                                    .with_duration(Duration::from_secs(30))
                                    .with_test_id("auto-anchored")
                                    .with_positioner_props(
                                        ToastPositionerConfig::new()
                                            .with_anchor("autowrap-anchor")
                                            .with_side(PlacementSide::Bottom),
                                    ),
                            ),
                        );
                    },
                    "Spawn"
                }
                button {
                    id: "btn-unmount-dyn-anchor",
                    style: "position: fixed; left: 100px; top: 10px; width: 80px; height: 24px;",
                    onclick: move |_| show_dyn_anchor.set(false),
                    "Unmount"
                }
                button {
                    id: "btn-update-rearm",
                    style: "position: fixed; left: 190px; top: 10px; width: 80px; height: 24px;",
                    onclick: move |_| {
                        if let Some(tid) = tracked_id() {
                            custom_mgr_update.update(
                                tid,
                                ToastUpdate::new().with_positioner_props(
                                    ToastPositionerConfig::new()
                                        .with_anchor("track-anchor-b")
                                        .with_side(PlacementSide::Bottom)
                                        .with_side_offset(6.0)
                                        .with_disable_anchor_tracking(true),
                                ),
                            );
                        }
                    },
                    "Update"
                }
                ToastProvider {
                    toast_manager: custom_mgr,
                    ToastViewport {
                        id: "vp-custom-w2",
                        for item in custom_toasts {
                            ToastPositioner {
                                key: "{item.id.0}",
                                id: match item.options.test_id.as_deref() {
                                    Some("dyn") => "pos-dyn",
                                    Some("dyn-sticky") => "pos-dyn-sticky",
                                    Some("rearm") => "pos-rearm",
                                    _ => "pos-unanchored",
                                },
                                toast_id: item.id,
                                anchor: (item.options.test_id.as_deref() == Some("dyn"))
                                    .then_some("dyn-anchor".to_string()),
                                side: (item.options.test_id.as_deref() == Some("dyn"))
                                    .then_some(PlacementSide::Bottom),
                                ToastRoot {
                                    id: item.id,
                                    style: "width: 140px; height: 36px; display: block;",
                                    ToastTitle {}
                                }
                            }
                        }
                    }
                }
                ToastProvider {
                    toast_manager: auto_mgr,
                    ToastViewport {
                        id: "vp-autowrap",
                    }
                }
            }
        }
    }

    let mut harness = mount_native_scenario(Gap2Gap4UnanchoredAndAutowrapApp);
    harness.set_viewport_size(800, 600);
    advance_frame(&mut harness, 0.02);

    click_and_pump(&mut harness, "#btn-spawn-cases");
    advance_frame(&mut harness, 0.02);
    advance_frame(&mut harness, 0.02);

    // 1. FM-W2-TO-8: Unanchored fallback renders visible with data-side="top", data-align="center", --toast-index
    assert_eq!(
        harness.attr("#pos-unanchored", "role").as_deref(),
        Some("presentation")
    );
    assert_eq!(
        harness.attr("#pos-unanchored", "data-side").as_deref(),
        Some("top")
    );
    assert_eq!(
        harness.attr("#pos-unanchored", "data-align").as_deref(),
        Some("center")
    );
    assert_eq!(harness.attr("#pos-unanchored", "data-anchor-hidden"), None);
    let unanchored_style = harness.attr("#pos-unanchored", "style").unwrap_or_default();
    assert!(
        !unanchored_style.contains("visibility: hidden"),
        "FM-W2-TO-8: Unanchored ToastPositioner must never stall in visibility: hidden, got: {unanchored_style}"
    );
    assert!(
        unanchored_style.contains("--toast-index:"),
        "FM-W2-TO-8: Unanchored ToastPositioner must emit --toast-index, got: {unanchored_style}"
    );

    // 2. W2-GAP-2: Dynamic anchor unmount sets data-anchor-hidden="" while preserving last coords
    assert_eq!(harness.attr("#pos-dyn", "data-anchor-hidden"), None);
    let before_unmount_style = harness.attr("#pos-dyn", "style").unwrap_or_default();
    let before_xy = parse_translate_xy(&before_unmount_style)
        .expect("dynamic anchor positioner must resolve coordinates before unmount");

    click_and_pump(&mut harness, "#btn-unmount-dyn-anchor");
    advance_frame(&mut harness, 0.02);
    advance_frame(&mut harness, 0.02);

    assert_eq!(
        harness.attr("#pos-dyn", "data-anchor-hidden").as_deref(),
        Some(""),
        "W2-GAP-2: Dynamically unmounting anchor (!sticky) must set data-anchor-hidden=\"\""
    );
    let after_unmount_style = harness.attr("#pos-dyn", "style").unwrap_or_default();
    let after_xy = parse_translate_xy(&after_unmount_style)
        .expect("W2-GAP-2: Positioner must preserve last resolved coordinates on anchor unmount");
    assert!(
        (before_xy.0 - after_xy.0).abs() <= 0.5 && (before_xy.1 - after_xy.1).abs() <= 0.5,
        "W2-GAP-2: Coordinates must stay preserved after anchor unmount: before={before_xy:?}, after={after_xy:?}"
    );
    assert_eq!(
        harness.attr("#pos-dyn-sticky", "data-anchor-hidden"),
        None,
        "W2-GAP-2: sticky=true ToastPositioner must NOT emit data-anchor-hidden on anchor unmount"
    );

    // 3. W2-GAP-4: disable_anchor_tracking=true re-arms and repositions on ToastManager::update
    let rearm_before_style = harness.attr("#pos-rearm", "style").unwrap_or_default();
    let (_, rearm_y_before) = parse_translate_xy(&rearm_before_style)
        .expect("rearm positioner initial coords");
    // track-anchor-a top=100, height=30, side_offset=6 => y ~ 136
    assert!(
        (rearm_y_before - 136.0).abs() <= 2.0,
        "Expected initial tracked y ~ 136.0, got {rearm_y_before}"
    );

    click_and_pump(&mut harness, "#btn-update-rearm");
    advance_frame(&mut harness, 0.02);
    advance_frame(&mut harness, 0.02);

    let rearm_after_style = harness.attr("#pos-rearm", "style").unwrap_or_default();
    let (_, rearm_y_after) = parse_translate_xy(&rearm_after_style)
        .expect("rearm positioner updated coords");
    // track-anchor-b top=320, height=30, side_offset=6 => y ~ 356
    assert!(
        (rearm_y_after - 356.0).abs() <= 2.0,
        "W2-GAP-4: ToastManager::update must re-arm disable_anchor_tracking and reposition to y ~ 356.0, got {rearm_y_after} (style: {rearm_after_style})"
    );

    // 4. W2-D4: Default ToastViewport (children: None) auto-wraps anchored items in ToastPositioner
    //    while keeping stacked unanchored items directly inside ToastViewport.
    assert!(
        harness
            .query("#vp-autowrap [role=\"presentation\"] [data-testid=\"auto-anchored\"]")
            .is_some(),
        "W2-D4: Default ToastViewport must auto-wrap anchored toast items in ToastPositioner"
    );
    assert!(
        harness
            .query("#vp-autowrap [data-testid=\"auto-stacked\"]")
            .is_some(),
        "W2-D4: Default ToastViewport must render unanchored stacked toast"
    );
    assert!(
        harness
            .query("#vp-autowrap [role=\"presentation\"] [data-testid=\"auto-stacked\"]")
            .is_none(),
        "W2-D4: Default ToastViewport must NOT wrap unanchored stacked toast in ToastPositioner"
    );
}
