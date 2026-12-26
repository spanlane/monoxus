#![allow(unused_imports)]

use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use dioxus::prelude::*;
use monoxus_dom_overlays::toast::*;

use super::fixtures::*;

#[test]
fn wave2_toast_positioner_arrow_exports_and_options_roundtrip_test() {
    use monoxus::foundation::overlay::{FloatingCollisionAvoidance, FloatingPositionMethod, PlacementAlign, PlacementSide};

    // Export surface checks (monoxus_dom_overlays::toast::*)
    let _ = ToastPositioner;
    let _ = ToastArrow;
    let _ = Positioner;
    let _ = Arrow;
    let _ctx_ty: Option<ToastPositionerContext> = None;
    assert_eq!(TOAST_PARTS.len(), 11);
    assert!(TOAST_PARTS.contains(&ToastPart::Positioner));
    assert!(TOAST_PARTS.contains(&ToastPart::Arrow));
    assert_eq!(ToastPart::Positioner.as_str(), "positioner");
    assert_eq!(ToastPart::Arrow.as_str(), "arrow");

    let cfg1 = ToastPositionerConfig::new()
        .with_anchor("anchor-1")
        .with_position_method(FloatingPositionMethod::Fixed)
        .with_side(PlacementSide::Bottom)
        .with_align(PlacementAlign::Start)
        .with_side_offset(12.0)
        .with_align_offset(4.0)
        .with_collision_boundary("bounds-1")
        .with_collision_padding(10.0)
        .with_arrow_padding(8.0)
        .with_sticky(true)
        .with_disable_anchor_tracking(true)
        .with_collision_avoidance(FloatingCollisionAvoidance::popup());

    let opts = ToastOptions::new().with_positioner_props(cfg1.clone());
    assert_eq!(opts.positioner_props, Some(cfg1.clone()));

    let mut store = ToastStore::new();
    let id = store.add_toast(ToastItem::new(
        ToastId(0),
        ToastType::Default,
        "Anchored",
        Duration::from_secs(5),
        opts,
    ));
    assert_eq!(store.toasts[0].meta.positioner_props, Some(cfg1.clone()));

    let cfg2 = ToastPositionerConfig::new()
        .with_anchor("anchor-2")
        .with_side(PlacementSide::Right)
        .with_side_offset(6.0);
    let outcome = store.update(id, ToastUpdate::new().with_positioner_props(cfg2.clone()));
    assert!(outcome.updated);
    assert_eq!(store.toasts[0].meta.positioner_props, Some(cfg2.clone()));

    let from_opts_patch =
        ToastUpdate::new().with_options(ToastOptions::new().with_positioner_props(cfg1.clone()));
    assert_eq!(from_opts_patch.positioner_props, Some(Some(cfg1.clone())));
    let outcome = store.update(id, from_opts_patch);
    assert!(outcome.updated);
    assert_eq!(store.toasts[0].meta.positioner_props, Some(cfg1.clone()));

    let cleared = store.update(id, ToastUpdate::new().clear_positioner_props());
    assert!(cleared.updated);
    assert_eq!(store.toasts[0].meta.positioner_props, None);

    // ToastManager::{add, update, update_with, promise_options} propagation
    let mut dom = VirtualDom::new(AutoMountViewportComponent);
    dom.rebuild_in_place();
    let manager = create_toast_manager();
    dom.in_runtime(|| {
        let added = manager.add(
            "Managed Anchored",
            Some(ToastOptions::new().with_positioner_props(cfg1.clone())),
        );
        assert_eq!(manager.toasts()[0].options.positioner_props, Some(cfg1.clone()));

        assert!(manager.update_with(added, |prev| {
            assert_eq!(prev.options.positioner_props, Some(cfg1.clone()));
            ToastUpdate::new().with_positioner_props(cfg2.clone())
        }));
        assert_eq!(manager.toasts()[0].options.positioner_props, Some(cfg2.clone()));

        block_on(async {
            let mgr = manager.clone();
            let cfg_loading = cfg1.clone();
            let cfg_success = cfg2.clone();
            let res = manager
                .promise_options(
                    async move {
                        let loading_item = mgr
                            .toasts()
                            .into_iter()
                            .find(|t| t.toast_type == ToastType::Loading)
                            .expect("loading toast present");
                        assert_eq!(
                            loading_item.options.positioner_props,
                            Some(cfg_loading.clone())
                        );
                        Ok::<&str, &str>("ok")
                    },
                    ToastPromiseState::new()
                        .with_title("Loading")
                        .with_positioner_props(cfg1.clone()),
                    move |_| {
                        ToastPromiseState::new()
                            .with_title("Done")
                            .with_positioner_props(cfg_success.clone())
                    },
                    |_| ToastPromiseState::new().with_title("Err"),
                )
                .await;
            assert_eq!(res, Ok("ok"));
        });

        let resolved_item = manager
            .toasts()
            .into_iter()
            .find(|t| t.title == "Done")
            .expect("resolved promise toast present");
        assert_eq!(resolved_item.options.positioner_props, Some(cfg2.clone()));
    });
}


#[cfg(feature = "native")]
#[test]
fn fm_w2_to_2_and_to_3_precedence_and_no_double_arrow_offset_test() {
    use crate::common::native_fixture::{NATIVE_TEST_LOCK, advance_frame_and_pump as advance_frame, mount_native_scenario};
    use monoxus::foundation::overlay::{PlacementAlign, PlacementSide};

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
    fn PrecedenceAndArrowOffsetApp() -> Element {
        let manager = use_hook(create_toast_manager);
        let mgr_inherited = manager.clone();
        let mgr_override = manager.clone();
        let toasts = manager.toasts();
        rsx! {
            div {
                style: "position: relative; width: 800px; height: 600px; margin: 0; padding: 0;",
                button {
                    id: "to-anchor-1",
                    style: "position: fixed; left: 300px; top: 120px; width: 100px; height: 30px; display: block;",
                    onclick: move |_| {
                        mgr_inherited.add(
                            "Inherited Config",
                            Some(
                                ToastOptions::new()
                                    .with_duration(Duration::from_secs(30))
                                    .with_test_id("inherited")
                                    .with_positioner_props(
                                        ToastPositionerConfig::new()
                                            .with_anchor("to-anchor-1")
                                            .with_side(PlacementSide::Bottom)
                                            .with_align(PlacementAlign::Start)
                                            .with_side_offset(8.0),
                                    ),
                            ),
                        );
                    },
                    "Trigger Inherited"
                }
                button {
                    id: "to-anchor-2",
                    style: "position: fixed; left: 300px; top: 320px; width: 100px; height: 30px; display: block;",
                    onclick: move |_| {
                        mgr_override.add(
                            "Overridden Config",
                            Some(
                                ToastOptions::new()
                                    .with_duration(Duration::from_secs(30))
                                    .with_test_id("override")
                                    .with_positioner_props(
                                        ToastPositionerConfig::new()
                                            .with_anchor("to-anchor-2")
                                            .with_side(PlacementSide::Bottom)
                                            .with_align(PlacementAlign::Start)
                                            .with_side_offset(20.0),
                                    ),
                            ),
                        );
                    },
                    "Trigger Override"
                }
                ToastProvider {
                    toast_manager: manager,
                    ToastViewport {
                        for item in toasts {
                            ToastPositioner {
                                key: "{item.id.0}",
                                id: format!("pos-{}", item.options.test_id.as_deref().unwrap_or("x")),
                                toast_id: item.id,
                                side: (item.options.test_id.as_deref() == Some("override"))
                                    .then_some(PlacementSide::Top),
                                side_offset: (item.options.test_id.as_deref() == Some("override"))
                                    .then_some(12.0),
                                ToastRoot {
                                    id: item.id,
                                    style: "width: 160px; height: 40px; display: block;",
                                    ToastArrow {
                                        id: format!("arrow-{}", item.options.test_id.as_deref().unwrap_or("x")),
                                        style: "width: 12px; height: 10px; display: block;",
                                    }
                                    ToastTitle {}
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    let mut harness = mount_native_scenario(PrecedenceAndArrowOffsetApp);
    harness.set_viewport_size(800, 600);
    advance_frame(&mut harness, 0.02);

    // 1. Dispatch inherited toast: omitted ToastPositioner props must inherit toast.positioner_props
    crate::common::native_fixture::click_and_pump(&mut harness, "#to-anchor-1");
    advance_frame(&mut harness, 0.02);
    advance_frame(&mut harness, 0.02);

    let pos1_sel = "#pos-inherited";
    assert_eq!(
        harness.attr(pos1_sel, "role").as_deref(),
        Some("presentation")
    );
    assert_eq!(
        harness.attr(pos1_sel, "data-side").as_deref(),
        Some("bottom"),
        "FM-W2-TO-2: Omitted ToastPositioner.side must inherit toast.positioner_props.side"
    );
    assert_eq!(
        harness.attr(pos1_sel, "data-align").as_deref(),
        Some("start"),
        "FM-W2-TO-2: Omitted ToastPositioner.align must inherit toast.positioner_props.align"
    );

    let pos1_style = harness.attr(pos1_sel, "style").unwrap_or_default();
    assert!(
        pos1_style.contains("transform: translate("),
        "ToastPositioner must use TransformTranslate, got: {pos1_style}"
    );
    assert!(
        !pos1_style.contains("inset-inline-start"),
        "ToastPositioner must not use InsetAdaptiveOrigin, got: {pos1_style}"
    );
    assert!(
        pos1_style.contains("--available-width:")
            && pos1_style.contains("--available-height:")
            && pos1_style.contains("--anchor-width:")
            && pos1_style.contains("--anchor-height:")
            && pos1_style.contains("--transform-origin:")
            && pos1_style.contains("--toast-index:"),
        "ToastPositioner must emit unprefixed floating vars and --toast-index, got: {pos1_style}"
    );

    // FM-W2-TO-3: Measure live anchor rect; with include_arrow_height_in_offset=false,
    // translate y must equal anchor_bottom + side_offset(8) (excluding arrow height 10!).
    let anchor1_rect = harness.layout_rect("#to-anchor-1");
    let expected_y1 = anchor1_rect.y + anchor1_rect.height + 8.0;
    let (x1, y1) = parse_translate_xy(&pos1_style).expect("translate(x, y) in style");
    assert!(
        (x1 - anchor1_rect.x).abs() <= 2.0,
        "Expected BottomStart x ~ {}, got {x1} (style: {pos1_style})",
        anchor1_rect.x
    );
    assert!(
        (y1 - expected_y1).abs() <= 1.0,
        "FM-W2-TO-3: Expected y ~ {expected_y1} (anchor_bottom + side_offset 8, excluding arrow height 10), got {y1} (style: {pos1_style})"
    );

    // 2. Dispatch override toast: explicit ToastPositioner props override toast.positioner_props
    //    while omitted `align` still inherits `Start` from toast.positioner_props!
    crate::common::native_fixture::click_and_pump(&mut harness, "#to-anchor-2");
    advance_frame(&mut harness, 0.02);
    advance_frame(&mut harness, 0.02);

    let pos2_sel = "#pos-override";
    assert_eq!(
        harness.attr(pos2_sel, "data-side").as_deref(),
        Some("top"),
        "FM-W2-TO-2: Explicit ToastPositioner.side=Top must override toast.positioner_props.side=Bottom"
    );
    assert_eq!(
        harness.attr(pos2_sel, "data-align").as_deref(),
        Some("start"),
        "FM-W2-TO-2: Omitted ToastPositioner.align must still inherit toast.positioner_props.align=Start"
    );
    let pos2_style = harness.attr(pos2_sel, "style").unwrap_or_default();
    let (_x2, y2) = parse_translate_xy(&pos2_style).expect("translate(x, y) on override toast");
    // Measure live anchor2 and positioner rects; explicit side_offset=12 (NOT 20, and NOT +10 arrow height).
    let anchor2_rect = harness.layout_rect("#to-anchor-2");
    let pos2_rect = harness.layout_rect(pos2_sel);
    let expected_y2 = anchor2_rect.y - pos2_rect.height - 12.0;
    assert!(
        (y2 - expected_y2).abs() <= 1.0,
        "FM-W2-TO-2/TO-3: Expected override Top y ~ {expected_y2} (anchor_top - pos_height - 12), got {y2} (style: {pos2_style})"
    );
}

#[cfg(feature = "native")]
#[test]
fn fm_w2_to_4_arrow_uncentered_near_viewport_edge_test() {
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
    fn ArrowUncenteredApp() -> Element {
        let manager = use_hook(create_toast_manager);
        let mgr_edge = manager.clone();
        let mgr_center = manager.clone();
        let toasts = manager.toasts();
        rsx! {
            div {
                style: "position: relative; width: 800px; height: 600px; margin: 0; padding: 0;",
                button {
                    id: "edge-anchor",
                    style: "position: fixed; left: 0px; top: 200px; width: 12px; height: 24px; display: block;",
                    onclick: move |_| {
                        mgr_edge.add(
                            "Edge Toast",
                            Some(
                                ToastOptions::new()
                                    .with_duration(Duration::from_secs(30))
                                    .with_test_id("edge")
                                    .with_positioner_props(
                                        ToastPositionerConfig::new()
                                            .with_anchor("edge-anchor")
                                            .with_side(PlacementSide::Bottom)
                                            .with_collision_padding(8.0)
                                            .with_arrow_padding(12.0),
                                    ),
                            ),
                        );
                    },
                    "E"
                }
                button {
                    id: "center-anchor",
                    style: "position: fixed; left: 380px; top: 200px; width: 40px; height: 24px; display: block;",
                    onclick: move |_| {
                        mgr_center.add(
                            "Center Toast",
                            Some(
                                ToastOptions::new()
                                    .with_duration(Duration::from_secs(30))
                                    .with_test_id("center")
                                    .with_positioner_props(
                                        ToastPositionerConfig::new()
                                            .with_anchor("center-anchor")
                                            .with_side(PlacementSide::Bottom)
                                            .with_collision_padding(8.0)
                                            .with_arrow_padding(12.0),
                                    ),
                            ),
                        );
                    },
                    "Center"
                }
                ToastProvider {
                    toast_manager: manager,
                    ToastViewport {
                        for item in toasts {
                            ToastPositioner {
                                key: "{item.id.0}",
                                id: format!("arrow-pos-{}", item.options.test_id.as_deref().unwrap_or("x")),
                                toast_id: item.id,
                                ToastRoot {
                                    id: item.id,
                                    style: "width: 220px; height: 48px; display: block;",
                                    ToastArrow {
                                        id: format!("toast-arrow-{}", item.options.test_id.as_deref().unwrap_or("x")),
                                        style: "width: 16px; height: 8px; display: block;",
                                    }
                                    ToastTitle {}
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    let mut harness = mount_native_scenario(ArrowUncenteredApp);
    harness.set_viewport_size(800, 600);
    advance_frame(&mut harness, 0.02);

    click_and_pump(&mut harness, "#edge-anchor");
    click_and_pump(&mut harness, "#center-anchor");
    advance_frame(&mut harness, 0.02);
    advance_frame(&mut harness, 0.02);

    // Edge-clamped arrow must emit aria-hidden="true", data-side, data-align, position: absolute, and data-uncentered=""
    assert_eq!(
        harness.attr("#toast-arrow-edge", "aria-hidden").as_deref(),
        Some("true")
    );
    assert_eq!(
        harness.attr("#toast-arrow-edge", "data-side").as_deref(),
        Some("bottom")
    );
    assert_eq!(
        harness.attr("#toast-arrow-edge", "data-align").as_deref(),
        Some("center")
    );
    assert_eq!(
        harness.attr("#toast-arrow-edge", "data-uncentered").as_deref(),
        Some(""),
        "FM-W2-TO-4: Edge-clamped ToastArrow must emit presence-only data-uncentered=\"\""
    );
    let edge_arrow_style = harness.attr("#toast-arrow-edge", "style").unwrap_or_default();
    assert!(
        edge_arrow_style.contains("position: absolute;") && edge_arrow_style.contains("left:"),
        "ToastArrow must emit inline position: absolute and left offset, got: {edge_arrow_style}"
    );

    // Centered arrow must omit data-uncentered
    assert_eq!(
        harness.attr("#toast-arrow-center", "data-uncentered"),
        None,
        "FM-W2-TO-4: Centered ToastArrow must omit data-uncentered"
    );
}

#[cfg(feature = "native")]
#[test]
fn fm_w2_to_5_anchored_toast_disables_swipe_while_stacked_swipes_test() {
    use crate::common::native_fixture::{NATIVE_TEST_LOCK, advance_frame_and_pump as advance_frame, click_and_pump, mount_native_scenario};
    use monoxus::foundation::overlay::{PlacementAlign, PlacementSide};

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
    fn AnchoredSwipeApp() -> Element {
        let anchored_mgr = use_hook(create_toast_manager);
        let anchored_mgr_btn = anchored_mgr.clone();
        let stacked_mgr = use_hook(create_toast_manager);
        let stacked_mgr_btn = stacked_mgr.clone();
        let anchored_toasts = anchored_mgr.toasts();
        let stacked_toasts = stacked_mgr.toasts();
        rsx! {
            div {
                style: "position: relative; width: 800px; height: 600px; margin: 0; padding: 0;",
                button {
                    id: "swipe-anchor",
                    style: "position: fixed; left: 0px; top: 0px; width: 200px; height: 20px; display: block;",
                    onclick: move |_| {
                        anchored_mgr_btn.add(
                            "Anchored No-Swipe",
                            Some(
                                ToastOptions::new()
                                    .with_duration(Duration::from_secs(30))
                                    .with_positioner_props(
                                        ToastPositionerConfig::new()
                                            .with_anchor("swipe-anchor")
                                            .with_side(PlacementSide::Bottom)
                                            .with_align(PlacementAlign::Start)
                                            .with_side_offset(0.0),
                                    ),
                            ),
                        );
                    },
                    "Anchored"
                }
                button {
                    id: "dispatch-stacked",
                    style: "position: fixed; left: 500px; top: 0px; width: 140px; height: 24px; display: block;",
                    onclick: move |_| {
                        stacked_mgr_btn.add(
                            "Stacked Swipeable",
                            Some(ToastOptions::new().with_duration(Duration::from_secs(30))),
                        );
                    },
                    "Stacked"
                }
                ToastProvider {
                    toast_manager: anchored_mgr,
                    ToastViewport {
                        id: "vp-anchored",
                        for item in anchored_toasts {
                            ToastPositioner {
                                key: "{item.id.0}",
                                toast_id: item.id,
                                ToastRoot {
                                    id: item.id,
                                    dom_id: "anchored-root".to_string(),
                                    style: "width: 200px; height: 60px; display: block;",
                                    ToastTitle {}
                                }
                            }
                        }
                    }
                }
                ToastProvider {
                    toast_manager: stacked_mgr.clone(),
                    ToastViewport {
                        id: "vp-stacked",
                        style: "position: fixed; left: 300px; top: 200px; width: 220px;",
                        for item in stacked_toasts {
                            ToastRoot {
                                key: "{item.id.0}",
                                id: item.id,
                                dom_id: "stacked-root".to_string(),
                                style: "width: 200px; height: 60px; display: block;",
                                ToastTitle {}
                            }
                        }
                    }
                }
            }
        }
    }

    let mut harness = mount_native_scenario(AnchoredSwipeApp);
    harness.set_viewport_size(800, 600);
    advance_frame(&mut harness, 0.02);

    click_and_pump(&mut harness, "#swipe-anchor");
    click_and_pump(&mut harness, "#dispatch-stacked");
    advance_frame(&mut harness, 0.02);
    advance_frame(&mut harness, 0.02);

    // 1. Drag anchored ToastRoot +100px right -> must NOT swipe or dismiss
    let anchored_rect = harness.layout_rect("#anchored-root");
    harness.mouse_down_at(anchored_rect.x + 20.0, anchored_rect.y + 30.0);
    harness.move_mouse_to(anchored_rect.x + 120.0, anchored_rect.y + 30.0);
    harness.pump();

    assert_eq!(
        harness.attr("#anchored-root", "data-swiping"),
        None,
        "FM-W2-TO-5: Anchored ToastRoot must never enter data-swiping"
    );
    let anchored_style = harness.attr("#anchored-root", "style").unwrap_or_default();
    assert!(
        anchored_style.contains("--toast-swipe-movement-x: 0px;"),
        "FM-W2-TO-5: Anchored ToastRoot must keep zero swipe offset, got: {anchored_style}"
    );
    harness.mouse_up_at(anchored_rect.x + 120.0, anchored_rect.y + 30.0);
    harness.pump();
    assert_eq!(
        harness.attr("#anchored-root", "data-ending-style"),
        None,
        "FM-W2-TO-5: Anchored ToastRoot must not dismiss on pointer swipe"
    );

    // 2. Drag stacked unanchored ToastRoot +100px right -> MUST swipe and dismiss
    let stacked_rect = harness.layout_rect("#stacked-root");
    harness.mouse_down_at(stacked_rect.x + 20.0, stacked_rect.y + 20.0);
    harness.move_mouse_to(stacked_rect.x + 120.0, stacked_rect.y + 20.0);
    harness.pump();
    assert_eq!(
        harness.attr("#stacked-root", "data-swiping").as_deref(),
        Some(""),
        "Stacked unanchored ToastRoot must remain swipe-dismissible"
    );
    harness.mouse_up_at(stacked_rect.x + 120.0, stacked_rect.y + 20.0);
    harness.pump();
    assert_eq!(
        harness.attr("#stacked-root", "data-ending-style").as_deref(),
        Some(""),
        "Stacked unanchored ToastRoot must dismiss after swipe past threshold"
    );
}
