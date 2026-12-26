#![allow(unused_imports, dead_code)]

use std::time::Duration;

use crate::common;
use crate::common::native_fixture::*;
use crate::playground_fixtures::playground_toast;
use dioxus::prelude::*;
use keyboard_types::{Code, Key, Modifiers, NamedKey};
use monoxus_dom_overlays::toast::*;

use super::fixtures::*;

#[cfg(feature = "native")]
#[test]
fn measured_variable_heights_publish_front_height_and_cumulative_offsets_test() {
    let mut harness = blitz_test_harness::Harness::from_component(AutoMountViewportComponent);
    harness.pump();

    let (id1, id2, id3) = {
        let _guard = dioxus::core::RuntimeGuard::new(harness.doc.vdom.runtime());
        {
            let mut store = TOAST_STORE.write();
            store.toasts.clear();
            store.toast_heights.clear();
            store.config = ToastConfig::default();
            store.set_hovered(false);
        }
        let id1 = toast::message(
            "Back card",
            Some(ToastOptions {
                duration: Some(Duration::from_secs(30)),
                ..Default::default()
            }),
        );
        let id2 = toast::success(
            "Middle card",
            Some(ToastOptions {
                duration: Some(Duration::from_secs(30)),
                ..Default::default()
            }),
        );
        let id3 = toast::warning(
            "Front card",
            Some(ToastOptions {
                duration: Some(Duration::from_secs(30)),
                ..Default::default()
            }),
        );

        let mut store = TOAST_STORE.write();
        assert!(
            !store.set_toast_height(id3, 0.0),
            "Zero height must be rejected"
        );
        assert!(store.set_toast_height(id3, 52.0));
        assert!(
            !store.set_toast_height(id3, 52.3),
            "Sub-0.5px jitter must not dirty store"
        );
        assert!(store.set_toast_height(id2, 84.0));
        assert!(store.set_toast_height(id1, 116.0));
        (id1, id2, id3)
    };
    harness.pump();

    let vp_style = harness
        .attr("#monoxus-toast-viewport", "style")
        .unwrap_or_default();
    assert!(
        vp_style.contains("--toast-frontmost-height: 52px;"),
        "Viewport must publish --toast-frontmost-height: 52px, got: {vp_style}"
    );
    assert!(
        !vp_style.contains("--front-toast-height"),
        "Default Base UI Viewport must not emit Sonner --front-toast-height, got: {vp_style}"
    );

    let front_sel = format!("#monoxus-toast-{}", id3.0);
    let mid_sel = format!("#monoxus-toast-{}", id2.0);
    let back_sel = format!("#monoxus-toast-{}", id1.0);

    // Base UI publishes raw cumulative heights (0, 52, 52+84=136) in --toast-offset-y (gap is CSS-owned)
    let s_front_col = harness.attr(&front_sel, "style").unwrap_or_default();
    let s_mid_col = harness.attr(&mid_sel, "style").unwrap_or_default();
    let s_back_col = harness.attr(&back_sel, "style").unwrap_or_default();
    assert!(
        s_front_col.contains("--toast-index: 0;")
            && s_front_col.contains("--toast-offset-y: 0px;")
            && s_front_col.contains("--toast-height: 52px;"),
        "Front collapsed style mismatch: {s_front_col}"
    );
    assert!(
        s_mid_col.contains("--toast-index: 1;")
            && s_mid_col.contains("--toast-offset-y: 52px;")
            && s_mid_col.contains("--toast-height: 84px;"),
        "Middle collapsed style mismatch: {s_mid_col}"
    );
    assert!(
        s_back_col.contains("--toast-index: 2;")
            && s_back_col.contains("--toast-offset-y: 136px;")
            && s_back_col.contains("--toast-height: 116px;"),
        "Back collapsed style mismatch: {s_back_col}"
    );

    // Expand stack and verify presence-only data-expanded="" and preserved raw cumulative offsets
    {
        let _guard = dioxus::core::RuntimeGuard::new(harness.doc.vdom.runtime());
        TOAST_STORE.write().set_hovered(true);
    }
    harness.pump();

    assert_eq!(
        harness
            .attr("#monoxus-toast-viewport", "data-expanded")
            .as_deref(),
        Some("")
    );
    let s_front_exp = harness.attr(&front_sel, "style").unwrap_or_default();
    let s_mid_exp = harness.attr(&mid_sel, "style").unwrap_or_default();
    let s_back_exp = harness.attr(&back_sel, "style").unwrap_or_default();
    assert!(
        s_front_exp.contains("--toast-offset-y: 0px;")
            && s_front_exp.contains("--toast-height: 52px;"),
        "Front expanded style mismatch: {s_front_exp}"
    );
    assert!(
        s_mid_exp.contains("--toast-offset-y: 52px;")
            && s_mid_exp.contains("--toast-height: 84px;"),
        "Middle expanded style mismatch: {s_mid_exp}"
    );
    assert!(
        s_back_exp.contains("--toast-offset-y: 136px;")
            && s_back_exp.contains("--toast-height: 116px;"),
        "Back expanded style mismatch: {s_back_exp}"
    );

    // Evicting toast must also evict its stored height entry
    {
        let _guard = dioxus::core::RuntimeGuard::new(harness.doc.vdom.runtime());
        let mut store = TOAST_STORE.write();
        assert!(store.remove_toast(id2).is_some());
        assert_eq!(store.toast_height(id2), None);
    }
}


#[cfg(feature = "native")]
#[test]
fn fm_t4_blitz_mount_starting_style_measures_height_and_transitions_after_next_frame_test() {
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

    const MOUNT_CSS: &str = r#"
        #monoxus-toast-viewport { position: fixed; right: 24px; bottom: 24px; width: 320px; }
        #monoxus-toast-viewport [role="dialog"] { width: 100%; padding: 14px 16px; box-sizing: border-box; }
    "#;

    #[component]
    fn MountLifecycleScenario() -> Element {
        rsx! {
            style { "{MOUNT_CSS}" }
            ToastViewport {}
        }
    }

    let mut harness = mount_native_scenario(MountLifecycleScenario);
    harness.set_viewport_size(800, 600);
    harness.pump();

    let id = {
        let _guard = dioxus::core::RuntimeGuard::new(harness.doc.vdom.runtime());
        TOAST_STORE.write().toasts.clear();
        TOAST_STORE.write().toast_heights.clear();
        toast::message(
            "Mount lifecycle toast",
            Some(ToastOptions {
                duration: Some(Duration::from_secs(30)),
                ..Default::default()
            }),
        )
    };

    // Frame 0: initial mount renders data-starting-style=""
    harness.pump();
    let sel = format!("#monoxus-toast-{}", id.0);
    assert_eq!(
        harness.attr(&sel, "data-starting-style").as_deref(),
        Some(""),
        "FM-T4: Frame 0 mount must render data-starting-style=\"\""
    );

    // Advance one animation frame -> next_frame().await resolves, transitioning Starting -> Active
    advance_frame(&mut harness, 0.02);
    advance_frame(&mut harness, 0.02);

    assert_eq!(
        harness.attr(&sel, "data-starting-style").as_deref(),
        None,
        "FM-T4: data-starting-style must clear after next_frame() transition"
    );
    let measured_h = {
        let _guard = dioxus::core::RuntimeGuard::new(harness.doc.vdom.runtime());
        TOAST_STORE.peek().toast_height(id)
    };
    assert!(
        measured_h.is_some_and(|h| h > 0.0),
        "FM-T4: onmounted must measure non-zero border-box height, got {measured_h:?}"
    );
    let style = harness.attr(&sel, "style").unwrap_or_default();
    assert!(
        style.contains("--toast-height:"),
        "FM-T4: ToastRoot style must publish measured --toast-height, got: {style}"
    );
}


#[cfg(feature = "native")]
#[test]
fn base_ui_toast_root_context_subparts_and_toast_content_behind_attrs_test() {
    use crate::common::native_fixture::{NATIVE_TEST_LOCK, advance_frame_and_pump as advance_frame, click_and_pump, mount_native_scenario};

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
    fn CustomSubpartsScenario() -> Element {
        let manager = use_toast_manager();
        let toasts = manager.toasts();
        rsx! {
            ToastViewport {
                for item in toasts {
                    ToastRoot {
                        key: "{item.id.0}",
                        id: item.id,
                        toast_type: item.toast_type,
                        phase: item.phase,
                        ToastContent {
                            id: format!("content-{}", item.id.0),
                            ToastTitle {}
                            ToastDescription {}
                            ToastAction {}
                            ToastClose {}
                        }
                    }
                }
            }
        }
    }

    #[component]
    fn WrappedSubpartsApp() -> Element {
        rsx! {
            ToastProvider {
                toast_manager: ToastManager::global(),
                CustomSubpartsScenario {}
            }
        }
    }

    let mut harness = mount_native_scenario(WrappedSubpartsApp);
    advance_frame(&mut harness, 0.02);

    let (id_back, id_front) = {
        let _guard = dioxus::core::RuntimeGuard::new(harness.doc.vdom.runtime());
        TOAST_STORE.write().toasts.clear();
        TOAST_STORE.write().toast_heights.clear();
        let back = toast::info(
            "Back Title",
            Some(ToastOptions {
                duration: Some(Duration::from_secs(30)),
                ..Default::default()
            }),
        );
        let front = toast::success(
            "Front Title",
            Some(ToastOptions {
                description: Some("Front Description".to_string()),
                duration: Some(Duration::from_secs(30)),
                action: Some(ToastActionData::with_label("Retry")),
                ..Default::default()
            }),
        );
        (back, front)
    };
    advance_frame(&mut harness, 0.02);
    advance_frame(&mut harness, 0.02);

    let front_sel = format!("#monoxus-toast-{}", id_front.0);
    let back_sel = format!("#monoxus-toast-{}", id_back.0);

    // Front toast: ToastTitle (h2) and ToastDescription (p) fall back to store text and bind ARIA IDs
    let title_id = harness
        .attr(&format!("{front_sel} h2[data-title]"), "id")
        .expect("ToastTitle must render <h2> with deterministic id");
    let desc_id = harness
        .attr(&format!("{front_sel} p[data-description]"), "id")
        .expect("ToastDescription must render <p> with deterministic id");
    assert_eq!(
        harness.attr(&front_sel, "aria-labelledby").as_deref(),
        Some(title_id.as_str())
    );
    assert_eq!(
        harness.attr(&front_sel, "aria-describedby").as_deref(),
        Some(desc_id.as_str())
    );
    assert_eq!(
        harness
            .attr(&format!("{front_sel} h2[data-title]"), "data-type")
            .as_deref(),
        Some("success")
    );

    // Back toast has no description -> ToastDescription suppresses DOM render and omits aria-describedby
    assert!(
        harness
            .query(&format!("{back_sel} p[data-description]"))
            .is_none(),
        "Empty ToastDescription must suppress DOM render"
    );
    assert_eq!(harness.attr(&back_sel, "aria-describedby"), None);

    // ToastContent emits data-behind="" strictly on non-front toast (visible_index > 0)
    assert_eq!(
        harness
            .attr(&format!("#content-{}", id_front.0), "data-behind")
            .as_deref(),
        None
    );
    assert_eq!(
        harness
            .attr(&format!("#content-{}", id_back.0), "data-behind")
            .as_deref(),
        Some("")
    );

    // Collapsed unfocused ToastClose must emit aria-hidden="true" before hover/expand
    let close_sel = format!("{front_sel} button[data-close-button]");
    assert_eq!(
        harness.attr(&close_sel, "aria-hidden").as_deref(),
        Some("true"),
        "Collapsed unfocused ToastClose must emit aria-hidden=\"true\""
    );

    // ToastAction inherits label from ToastRootContext and defaults to auto_dismiss: false (G-D1)
    let action_sel = format!("{front_sel} button[data-button]");
    assert!(harness.query(&action_sel).is_some());
    click_and_pump(&mut harness, &action_sel);
    advance_frame(&mut harness, 0.02);
    assert_eq!(
        harness.attr(&front_sel, "data-ending-style"),
        None,
        "Base UI ToastAction must default auto_dismiss=false (clicking does not auto-dismiss)"
    );

    // Clicking inside viewport expanded stack via hover -> ToastClose aria-hidden clears
    assert_eq!(
        harness.attr(&close_sel, "aria-hidden"),
        None,
        "Expanded ToastClose must omit aria-hidden"
    );

    // ToastClose inherits toast_id from ToastRootContext and dismisses on click
    click_and_pump(&mut harness, &close_sel);
    advance_frame(&mut harness, 0.02);
    assert_eq!(
        harness.attr(&front_sel, "data-ending-style").as_deref(),
        Some(""),
        "ToastClose inheriting toast_id from ToastRootContext must dismiss toast on click"
    );
}


#[test]
fn test_native_toast_stack_collapsed_clamp_hover_expand_gap_bridge_and_timer_pause() {
    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());

    let mut harness = mount_native_scenario(playground_toast::ToastPage);
    harness.set_viewport_size(800, 1400);
    harness.pump();

    {
        let _guard = dioxus::core::RuntimeGuard::new(harness.doc.vdom.runtime());
        toast::dismiss(None);
        let mut store = TOAST_STORE.write();
        store.toasts.clear();
        store.toast_heights.clear();
        store.config = monoxus_dom_overlays::toast::ToastConfig::default();
    }
    harness.pump();

    // Dispatch 3 stacked toasts of varying line counts via #dispatch-stack-3
    click_and_pump(&mut harness, "#dispatch-stack-3");
    advance_frame_and_pump(&mut harness, 0.4);

    let (id0, id1, id2) = {
        let _guard = dioxus::core::RuntimeGuard::new(harness.doc.vdom.runtime());
        let store = TOAST_STORE.read();
        (store.toasts[0].id, store.toasts[1].id, store.toasts[2].id)
    };
    let sel0 = format!("#monoxus-toast-{}", id0.0);
    let sel1 = format!("#monoxus-toast-{}", id1.0);
    let sel2 = format!("#monoxus-toast-{}", id2.0);

    assert!(harness.query(&sel0).is_some(), "Front toast must mount");
    assert!(harness.query(&sel1).is_some(), "Middle toast must mount");
    assert!(harness.query(&sel2).is_some(), "Back toast must mount");

    // Verify default [data-close-button] has visible 24x24 clickable geometry
    let close_rect = harness.layout_rect(&format!("{sel0} [data-close-button]"));
    assert!(
        (close_rect.width - 24.0).abs() <= 1.0 && (close_rect.height - 24.0).abs() <= 1.0,
        "Default [data-close-button] must render at 24x24px, got {}x{}",
        close_rect.width,
        close_rect.height
    );

    // Verify --toast-frontmost-height published on Base UI viewport
    let vp_style = harness
        .attr("#monoxus-toast-viewport", "style")
        .unwrap_or_default();
    assert!(
        vp_style.contains("--toast-frontmost-height:"),
        "Viewport must publish --toast-frontmost-height after mount measurement, got: {vp_style}"
    );

    // Verify collapsed back cards are clamped to --toast-frontmost-height and scaled by (1 - 0.05 * idx)
    let r0_col = harness.layout_rect(&sel0);
    let r1_col = harness.layout_rect(&sel1);
    let r2_col = harness.layout_rect(&sel2);
    assert!(
        r0_col.height > 30.0,
        "Front card must have real measured height"
    );
    assert!(
        (r1_col.height - r0_col.height * 0.95).abs() <= 1.5
            && (r2_col.height - r0_col.height * 0.90).abs() <= 1.5,
        "Collapsed back cards must clamp to --toast-frontmost-height ({}) with stack scale (0.95 / 0.90): got r1={}, r2={}",
        r0_col.height,
        r1_col.height,
        r2_col.height
    );

    // Record remaining duration before hover
    let rem_before_hover = {
        let _guard = dioxus::core::RuntimeGuard::new(harness.doc.vdom.runtime());
        TOAST_STORE.read().toasts[0].remaining_duration
    };

    // Hover over front toast to expand stack and pause timers
    let (cx, cy) = r0_col.center();
    harness.move_mouse_to(cx, cy);
    harness.pump();
    advance_frame_and_pump(&mut harness, 0.45);

    assert_eq!(
        harness
            .attr("#monoxus-toast-viewport", "data-expanded")
            .as_deref(),
        Some(""),
        "Hovering toast stack must set presence-only data-expanded"
    );
    {
        let _guard = dioxus::core::RuntimeGuard::new(harness.doc.vdom.runtime());
        let store = TOAST_STORE.read();
        assert!(store.expanded, "Store must be expanded while hovered");
        assert!(store.paused, "Timers must be paused while hovered");
    }

    // Advance 0.5s while hovered -> remaining duration must stay frozen
    advance_frame_and_pump(&mut harness, 0.5);
    {
        let _guard = dioxus::core::RuntimeGuard::new(harness.doc.vdom.runtime());
        let rem_during_hover = TOAST_STORE.read().toasts[0].remaining_duration;
        let drift = rem_before_hover.abs_diff(rem_during_hover);
        assert!(
            drift <= Duration::from_millis(50),
            "Remaining duration must stay paused while hovered (before={rem_before_hover:?}, during={rem_during_hover:?})"
        );
    }

    // Verify expanded cards have non-overlapping visual screen intervals separated by ~14px gap
    let (top0, bot0) = visual_y_bounds(&harness, &sel0);
    let (top1, bot1) = visual_y_bounds(&harness, &sel1);
    let (top2, bot2) = visual_y_bounds(&harness, &sel2);

    assert!(
        bot1 <= top0 + 1.0,
        "Expanded middle card [{top1}, {bot1}] must not overlap front card [{top0}, {bot0}]"
    );
    assert!(
        bot2 <= top1 + 1.0,
        "Expanded back card [{top2}, {bot2}] must not overlap middle card [{top1}, {bot1}]"
    );
    let gap_0_1 = top0 - bot1;
    let gap_1_2 = top1 - bot2;
    assert!(
        (gap_0_1 - 14.0).abs() <= 2.5 && (gap_1_2 - 14.0).abs() <= 2.5,
        "Inter-card expanded gaps must match --gap (14px), got gap_0_1={gap_0_1}, gap_1_2={gap_1_2}"
    );

    // Move pointer into the middle of the 14px gap between card 0 and card 1 ->
    // ::after gap-bridge must hit-test as card 0 and keep hover active so stack does NOT collapse
    let gap_mid_y = (top0 + bot1) * 0.5;
    let card0_node = harness.node(&sel0);
    assert_eq!(
        harness.base().element_from_point(cx, gap_mid_y),
        Some(card0_node),
        "Blitz Stylo/Taffy ::after pseudo-element gap-bridge must hit-test to front toast root at gap midpoint ({cx}, {gap_mid_y})"
    );
    harness.move_mouse_to(cx, gap_mid_y);
    harness.pump();
    advance_frame_and_pump(&mut harness, 0.05);

    assert_eq!(
        harness
            .attr("#monoxus-toast-viewport", "data-expanded")
            .as_deref(),
        Some(""),
        "Expanded ::after gap-bridge must keep stack expanded when pointer traverses inter-card gap (y={gap_mid_y})"
    );

    // Move pointer outside viewport -> stack collapses and timers resume
    harness.move_mouse_to(20.0, 20.0);
    harness.pump();
    advance_frame_and_pump(&mut harness, 0.05);

    assert_eq!(
        harness
            .attr("#monoxus-toast-viewport", "data-expanded")
            .as_deref(),
        None,
        "Moving pointer outside viewport must collapse stack"
    );
    {
        let _guard = dioxus::core::RuntimeGuard::new(harness.doc.vdom.runtime());
        assert!(
            !TOAST_STORE.read().paused,
            "Timers must resume after mouseleave"
        );
    }

    // Also verify opposite height polarity: TALL back card (4 lines) behind SHORT front card (1 line)
    // clamps down to short --front-toast-height when collapsed, then expands to full intrinsic height on hover.
    let (tall_back_id, short_front_id) = {
        let _guard = dioxus::core::RuntimeGuard::new(harness.doc.vdom.runtime());
        let mut store = TOAST_STORE.write();
        store.toasts.clear();
        store.toast_heights.clear();
        drop(store);
        let tall_back = toast::warning(
            "Multi-line tall background card",
            Some(ToastOptions {
                description: Some(
                    "Line one of lengthy diagnostic payload that wraps across several rows inside the 356px card width so its intrinsic height substantially exceeds a one-line front toast.".to_string(),
                ),
                duration: Some(Duration::from_secs(60)),
                ..Default::default()
            }),
        );
        let short_front = toast::success(
            "Short front",
            Some(ToastOptions {
                duration: Some(Duration::from_secs(60)),
                ..Default::default()
            }),
        );
        (tall_back, short_front)
    };
    harness.pump();
    advance_frame_and_pump(&mut harness, 0.05);
    advance_frame_and_pump(&mut harness, 0.05);

    let short_sel = format!("#monoxus-toast-{}", short_front_id.0);
    let tall_sel = format!("#monoxus-toast-{}", tall_back_id.0);
    let short_col = harness.layout_rect(&short_sel);
    let tall_col = harness.layout_rect(&tall_sel);
    assert!(
        (tall_col.height - short_col.height * 0.95).abs() <= 1.5,
        "Tall back card must clamp down to short front card --front-toast-height ({} * 0.95) when collapsed, got {}",
        short_col.height,
        tall_col.height
    );

    let (scx, scy) = short_col.center();
    harness.move_mouse_to(scx, scy);
    harness.pump();
    advance_frame_and_pump(&mut harness, 0.45);

    let short_exp = harness.layout_rect(&short_sel);
    let tall_exp = harness.layout_rect(&tall_sel);
    assert!(
        tall_exp.height > short_exp.height + 20.0,
        "Tall back card must restore full unclamped intrinsic height on hover expand (short={}, tall={})",
        short_exp.height,
        tall_exp.height
    );
    let (s_top, _) = visual_y_bounds(&harness, &short_sel);
    let (_, t_bot) = visual_y_bounds(&harness, &tall_sel);
    assert!(
        ((s_top - t_bot) - 14.0).abs() <= 2.5,
        "Tall expanded back card must sit ~14px above short front card, got gap={}",
        s_top - t_bot
    );
}

/// Test 10: Swipe immunity for `ToastType::Loading` and `dismissible: Some(false)`.

#[test]
fn test_native_toast_three_card_distinct_heights_collapsed_clamp_and_hover_expand() {
    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());

    let mut harness = mount_native_scenario(playground_toast::ToastPage);
    harness.set_viewport_size(800, 1400);
    harness.pump();

    let (id_tall, id_mid, id_short) = {
        let _guard = dioxus::core::RuntimeGuard::new(harness.doc.vdom.runtime());
        toast::dismiss(None);
        let mut store = TOAST_STORE.write();
        store.toasts.clear();
        store.toast_heights.clear();
        store.config = monoxus_dom_overlays::toast::ToastConfig::default();
        drop(store);

        let tall = toast::error(
            "Back card with extended multi-line diagnostic summary",
            Some(ToastOptions {
                description: Some(
                    "First diagnostic sentence detailing background replication state. Second sentence adding replica lag context across regions. Third sentence describing automatic retry backoff and recovery.".to_string(),
                ),
                duration: Some(Duration::from_secs(60)),
                ..Default::default()
            }),
        );
        let mid = toast::info(
            "Middle card moderate summary",
            Some(ToastOptions {
                description: Some(
                    "Two-line supporting description that makes this card taller than a one-line toast.".to_string(),
                ),
                duration: Some(Duration::from_secs(60)),
                ..Default::default()
            }),
        );
        let short = toast::success(
            "Short front",
            Some(ToastOptions {
                duration: Some(Duration::from_secs(60)),
                ..Default::default()
            }),
        );
        (tall, mid, short)
    };
    harness.pump();
    advance_frame_and_pump(&mut harness, 0.05);
    advance_frame_and_pump(&mut harness, 0.40);

    let sel_short = format!("#monoxus-toast-{}", id_short.0);
    let sel_mid = format!("#monoxus-toast-{}", id_mid.0);
    let sel_tall = format!("#monoxus-toast-{}", id_tall.0);

    for sel in [&sel_short, &sel_mid, &sel_tall] {
        assert_eq!(
            harness.attr(sel, "data-starting-style").as_deref(),
            None,
            "{sel} must clear data-starting-style after mount frame"
        );
        let style = harness.attr(sel, "style").unwrap_or_default();
        assert!(
            style.contains("--toast-swipe-movement-x: 0px;")
                && style.contains("--toast-swipe-movement-y: 0px;"),
            "{sel} must unconditionally publish zeroed Base UI swipe CSS variables, got: {style}"
        );
    }

    let (h_short, h_mid, h_tall) = {
        let _guard = dioxus::core::RuntimeGuard::new(harness.doc.vdom.runtime());
        let store = TOAST_STORE.read();
        (
            store.toast_height(id_short).expect("front height recorded"),
            store.toast_height(id_mid).expect("middle height recorded"),
            store.toast_height(id_tall).expect("back height recorded"),
        )
    };
    assert!(
        h_mid > h_short + 12.0 && h_tall > h_mid + 12.0,
        "Document::measure_auto_height must record 3 distinct natural heights even while collapsed: short={h_short}, mid={h_mid}, tall={h_tall}"
    );

    let r_short_col = harness.layout_rect(&sel_short);
    let r_mid_col = harness.layout_rect(&sel_mid);
    let r_tall_col = harness.layout_rect(&sel_tall);
    assert!(
        (r_mid_col.height - r_short_col.height * 0.95).abs() <= 1.5
            && (r_tall_col.height - r_short_col.height * 0.90).abs() <= 1.5,
        "Collapsed background cards must clamp to --front-toast-height ({}) with stack scale (0.95 / 0.90): mid={}, tall={}",
        r_short_col.height,
        r_mid_col.height,
        r_tall_col.height
    );

    // Hover front toast -> stack expands and each card restores its distinct natural --height
    let (cx, cy) = r_short_col.center();
    harness.move_mouse_to(cx, cy);
    harness.pump();
    advance_frame_and_pump(&mut harness, 0.45);

    let r_short_exp = harness.layout_rect(&sel_short);
    let r_mid_exp = harness.layout_rect(&sel_mid);
    let r_tall_exp = harness.layout_rect(&sel_tall);
    assert!(
        (r_short_exp.height - h_short as f32).abs() <= 1.5
            && (r_mid_exp.height - h_mid as f32).abs() <= 1.5
            && (r_tall_exp.height - h_tall as f32).abs() <= 1.5,
        "Expanded layout rects must match measured natural heights: rects=({}, {}, {}), measured=({h_short}, {h_mid}, {h_tall})",
        r_short_exp.height,
        r_mid_exp.height,
        r_tall_exp.height
    );

    let (top0, _) = visual_y_bounds(&harness, &sel_short);
    let (top1, bot1) = visual_y_bounds(&harness, &sel_mid);
    let (_, bot2) = visual_y_bounds(&harness, &sel_tall);
    assert!(
        ((top0 - bot1) - 14.0).abs() <= 2.5 && ((top1 - bot2) - 14.0).abs() <= 2.5,
        "Expanded distinct-height cards must maintain 14px inter-card gaps: gap01={}, gap12={}",
        top0 - bot1,
        top1 - bot2
    );
}

/// Test 14: In-place content updates bump `content_generation` and re-measure both a collapsed
/// background card and the frontmost card (updating `--front-toast-height`).
#[test]
fn test_native_toast_in_place_content_update_remeasures_clamped_and_front_height() {
    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());

    let mut harness = mount_native_scenario(playground_toast::ToastPage);
    harness.set_viewport_size(800, 1400);
    harness.pump();

    let id_back = monoxus_dom_overlays::toast::ToastId(9101);
    let id_front = monoxus_dom_overlays::toast::ToastId(9102);

    {
        let _guard = dioxus::core::RuntimeGuard::new(harness.doc.vdom.runtime());
        toast::dismiss(None);
        let mut store = TOAST_STORE.write();
        store.toasts.clear();
        store.toast_heights.clear();
        store.config = monoxus_dom_overlays::toast::ToastConfig::default();
        drop(store);

        toast::info(
            "Short back",
            Some(ToastOptions {
                id: Some(id_back),
                duration: Some(Duration::from_secs(60)),
                ..Default::default()
            }),
        );
        toast::success(
            "Short front",
            Some(ToastOptions {
                id: Some(id_front),
                duration: Some(Duration::from_secs(60)),
                ..Default::default()
            }),
        );
    }
    harness.pump();
    advance_frame_and_pump(&mut harness, 0.05);
    advance_frame_and_pump(&mut harness, 0.05);

    let sel_back = format!("#monoxus-toast-{}", id_back.0);
    let sel_front = format!("#monoxus-toast-{}", id_front.0);

    let (h_back_before, h_front_before) = {
        let _guard = dioxus::core::RuntimeGuard::new(harness.doc.vdom.runtime());
        let store = TOAST_STORE.read();
        (
            store.toast_height(id_back).expect("initial back height"),
            store.toast_height(id_front).expect("initial front height"),
        )
    };

    // 1. Update collapsed background toast in-place with multi-line description
    {
        let _guard = dioxus::core::RuntimeGuard::new(harness.doc.vdom.runtime());
        toast::warning(
            "Updated back card with multi-line details",
            Some(ToastOptions {
                id: Some(id_back),
                description: Some(
                    "Expanded payload appended in place while card sits collapsed behind the shorter front card so content_generation triggers auto-height re-measurement.".to_string(),
                ),
                duration: Some(Duration::from_secs(60)),
                ..Default::default()
            }),
        );
    }
    harness.pump();
    advance_frame_and_pump(&mut harness, 0.05);
    advance_frame_and_pump(&mut harness, 0.05);

    let (h_back_after, back_content_gen) = {
        let _guard = dioxus::core::RuntimeGuard::new(harness.doc.vdom.runtime());
        let store = TOAST_STORE.read();
        let cg = store
            .toasts
            .iter()
            .find(|t| t.id == id_back)
            .map(|t| t.content_generation)
            .unwrap_or(0);
        (
            store.toast_height(id_back).expect("updated back height"),
            cg,
        )
    };
    assert_eq!(
        back_content_gen, 1,
        "In-place add_toast update must bump content_generation"
    );
    assert!(
        h_back_after > h_back_before + 20.0,
        "Collapsed back card in-place update must re-measure taller auto height (before={h_back_before}, after={h_back_after})"
    );
    assert!(
        (harness.layout_rect(&sel_back).height - (h_front_before as f32) * 0.95).abs() <= 1.5,
        "Updated collapsed back card must remain visually clamped to unchanged front card height ({h_front_before} * 0.95)"
    );

    // 2. Update front toast in-place via update_toast -> re-measures and updates --front-toast-height
    {
        let _guard = dioxus::core::RuntimeGuard::new(harness.doc.vdom.runtime());
        assert!(TOAST_STORE.write().update_toast(id_front, |item| {
            item.title = "Front card expanded in place".to_string();
            item.description = Some(
                "Multi-line description added to front card in place so --front-toast-height grows automatically.".to_string(),
            );
        }));
    }
    harness.pump();
    advance_frame_and_pump(&mut harness, 0.05);
    advance_frame_and_pump(&mut harness, 0.40);

    let h_front_after = {
        let _guard = dioxus::core::RuntimeGuard::new(harness.doc.vdom.runtime());
        TOAST_STORE
            .read()
            .toast_height(id_front)
            .expect("updated front height")
    };
    assert!(
        h_front_after > h_front_before + 20.0,
        "Front card update_toast must re-measure taller auto height (before={h_front_before}, after={h_front_after})"
    );
    let vp_style = harness
        .attr("#monoxus-toast-viewport", "style")
        .unwrap_or_default();
    assert!(
        vp_style.contains(&format!("--toast-frontmost-height: {h_front_after}px;")),
        "Viewport must publish updated --toast-frontmost-height: {h_front_after}px, got: {vp_style}"
    );
    let front_rect = harness.layout_rect(&sel_front);
    let back_rect = harness.layout_rect(&sel_back);
    assert!(
        (front_rect.height - h_front_after as f32).abs() <= 1.5
            && (back_rect.height - (h_front_after as f32) * 0.95).abs() <= 1.5,
        "Front and clamped back layout heights must track updated --front-toast-height ({h_front_after}, scaled back={}, actual front={}, actual back={})",
        (h_front_after as f32) * 0.95,
        front_rect.height,
        back_rect.height
    );
}
