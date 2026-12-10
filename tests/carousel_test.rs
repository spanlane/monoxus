use dioxus::prelude::*;
use monoxus::carousel::{
    CAROUSEL_PARTS, CarouselAlign, CarouselApi, CarouselContent, CarouselIndicator,
    CarouselIndicatorGroup, CarouselItem, CarouselKeyIntent, CarouselNext, CarouselOptions,
    CarouselOrientation, CarouselPart, CarouselPauseCause, CarouselPlayToggle, CarouselPrevious,
    CarouselRelationships, CarouselRoot, CarouselSlidesPerMove, CarouselState, CarouselViewport,
    track_translate_percent, try_use_carousel, use_carousel,
};
use monoxus::foundation::shared::{Direction, ScopeHandle};

#[cfg(feature = "native")]
use crate::common;

#[test]
fn test_carousel_parts_relationships_and_state_exports() {
    assert_eq!(
        CAROUSEL_PARTS
            .iter()
            .map(CarouselPart::as_str)
            .collect::<Vec<_>>(),
        [
            "root",
            "viewport",
            "content",
            "item",
            "previous",
            "next",
            "indicator-group",
            "indicator",
            "play-toggle",
        ]
    );

    let scope = ScopeHandle::root("carousel").child("contract");
    let rel = CarouselRelationships::new(scope.clone());
    assert_eq!(rel.root_id(), scope.token());
    assert_eq!(rel.viewport_id(), scope.qualify("viewport"));
    assert_eq!(rel.content_id(), scope.qualify("content"));
    assert_eq!(rel.slide_id(0), scope.qualify("slide-0"));
    assert_eq!(rel.indicator_id(2), scope.qualify("indicator-2"));

    assert_eq!(
        track_translate_percent(2, CarouselOrientation::Horizontal, Direction::Ltr),
        (-200.0, 0.0)
    );
    assert_eq!(
        track_translate_percent(2, CarouselOrientation::Horizontal, Direction::Rtl),
        (200.0, 0.0)
    );
    assert_eq!(
        track_translate_percent(2, CarouselOrientation::Vertical, Direction::Ltr),
        (0.0, -200.0)
    );

    assert_eq!(
        CarouselKeyIntent::from_key("ArrowRight", CarouselOrientation::Horizontal, Direction::Ltr),
        Some(CarouselKeyIntent::Next)
    );
    assert_eq!(
        CarouselKeyIntent::from_key("ArrowDown", CarouselOrientation::Vertical, Direction::Ltr),
        Some(CarouselKeyIntent::Next)
    );

    let mut state = CarouselState::new(3, CarouselOptions::new());
    assert_eq!(state.selected_scroll_snap(), 0);
    assert!(!state.can_scroll_prev());
    assert!(state.can_scroll_next());
    let transition = state.scroll_next();
    assert!(transition.changed);
    assert_eq!(state.selected_scroll_snap(), 1);
    assert_eq!(state.progress(), 0.5);
}

#[component]
fn CarouselContextProbe() -> Element {
    let api = use_carousel();
    let has_ctx = try_use_carousel().is_some();
    let (tx, ty) = api.track_translate_percent();
    rsx! {
        div {
            id: "car-probe",
            "data-has-ctx": "{has_ctx}",
            "data-count": "{api.slide_count()}",
            "data-snap": "{api.selected_scroll_snap()}",
            "data-can-prev": "{api.can_scroll_prev()}",
            "data-can-next": "{api.can_scroll_next()}",
            "data-snaps": "{api.scroll_snap_list().len()}",
            "data-tx": "{tx}",
            "data-ty": "{ty}",
        }
    }
}

#[test]
fn test_carousel_vdom_mounts_auto_registration_and_as_child() {
    #[component]
    fn BasicCarouselApp() -> Element {
        let mut api_sig = use_signal(|| None::<CarouselApi>);
        let mut set_api_calls = use_signal(|| 0usize);
        rsx! {
            CarouselRoot {
                id: "vdom-car-root",
                set_api: move |api: CarouselApi| {
                    api_sig.set(Some(api));
                    set_api_calls += 1;
                },
                CarouselContent {
                    id: "vdom-car-content",
                    CarouselItem { id: "vdom-slide-0", "Slide 1" }
                    CarouselItem { id: "vdom-slide-1", "Slide 2" }
                    CarouselItem { id: "vdom-slide-2", "Slide 3" }
                }
                CarouselPrevious { id: "vdom-prev", "Prev" }
                CarouselNext { id: "vdom-next", "Next" }
                CarouselIndicatorGroup {
                    CarouselIndicator { index: 0, "1" }
                    CarouselIndicator { index: 1, "2" }
                    CarouselIndicator { index: 2, "3" }
                }
                CarouselContextProbe {}
            }
        }
    }

    let mut dom = VirtualDom::new(BasicCarouselApp);
    dom.rebuild_in_place();
    dom.render_immediate(&mut dioxus::core::NoOpMutations);

    #[component]
    fn ExplicitViewportAndAsChildApp() -> Element {
        rsx! {
            CarouselRoot {
                id: "vdom-as-child-root",
                child: move |props: Vec<Attribute>| rsx! {
                    section {
                        ..props,
                        CarouselViewport {
                            id: "vdom-explicit-vp",
                            CarouselContent {
                                CarouselItem { "Only slide" }
                            }
                        }
                    }
                },
            }
        }
    }

    let mut as_child_dom = VirtualDom::new(ExplicitViewportAndAsChildApp);
    as_child_dom.rebuild_in_place();
    as_child_dom.render_immediate(&mut dioxus::core::NoOpMutations);
}

#[cfg(feature = "native")]
mod native_tests {
    use super::*;
    use common::native_fixture::*;
    use keyboard_types::{Code, Key, Modifiers, NamedKey};

    #[component]
    fn NativeHorizontalCarouselApp() -> Element {
        let mut selected_log = use_signal(Vec::<usize>::new);
        let mut api_sig = use_signal(|| None::<CarouselApi>);
        let mut set_api_count = use_signal(|| 0usize);

        let snap_readout = api_sig()
            .map(|api| {
                format!(
                    "{}:{}:{}:{}:{}",
                    api.selected_scroll_snap(),
                    api.slide_count(),
                    api.can_scroll_prev(),
                    api.can_scroll_next(),
                    api.scroll_snap_list().len()
                )
            })
            .unwrap_or_default();

        rsx! {
            div { style: "width: 400px; padding: 16px;",
                div {
                    id: "car-status",
                    "data-snap": "{snap_readout}",
                    "data-selected-log": "{selected_log.read().iter().map(|i| i.to_string()).collect::<Vec<_>>().join(\",\")}",
                    "data-api-calls": "{set_api_count}",
                }
                CarouselRoot {
                    id: "car-root",
                    tabindex: "0",
                    set_api: move |api: CarouselApi| {
                        api_sig.set(Some(api));
                        set_api_count += 1;
                    },
                    on_select: move |idx: usize| {
                        selected_log.write().push(idx);
                    },
                    CarouselContent {
                        id: "car-content",
                        CarouselItem { id: "car-slide-0", style: "width: 300px; height: 80px; flex: 0 0 100%;", "Slide 1" }
                        CarouselItem { id: "car-slide-1", style: "width: 300px; height: 80px; flex: 0 0 100%;", "Slide 2" }
                        CarouselItem { id: "car-slide-2", style: "width: 300px; height: 80px; flex: 0 0 100%;", "Slide 3" }
                    }
                    div { style: "display: flex; gap: 8px; margin-top: 8px;",
                        CarouselPrevious { id: "car-prev", style: "width: 60px; height: 32px;", "Prev" }
                        CarouselNext { id: "car-next", style: "width: 60px; height: 32px;", "Next" }
                    }
                    CarouselIndicatorGroup {
                        id: "car-indicators",
                        style: "display: flex; gap: 4px; margin-top: 8px;",
                        CarouselIndicator { id: "car-ind-0", index: 0, style: "width: 24px; height: 24px;", "1" }
                        CarouselIndicator { id: "car-ind-1", index: 1, style: "width: 24px; height: 24px;", "2" }
                        CarouselIndicator { id: "car-ind-2", index: 2, style: "width: 24px; height: 24px;", "3" }
                    }
                }
            }
        }
    }

    #[test]
    fn test_native_carousel_initial_render_click_navigation_and_transform() {
        let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let mut harness = mount_native_scenario(NativeHorizontalCarouselApp);
        advance_frame_and_pump(&mut harness, 0.02);

        let track_w = harness.layout_rect("#car-content").width.round() as i32;
        assert!(track_w > 0, "expected positive track width, got {track_w}");

        // Root ARIA contract & single set_api emission.
        assert_eq!(harness.attr("#car-root", "role").as_deref(), Some("region"));
        assert_eq!(
            harness.attr("#car-root", "aria-roledescription").as_deref(),
            Some("carousel")
        );
        assert_eq!(
            harness.attr("#car-root", "data-orientation").as_deref(),
            Some("horizontal")
        );
        assert_eq!(
            harness.attr("#car-status", "data-api-calls").as_deref(),
            Some("1")
        );
        assert_eq!(
            harness.attr("#car-status", "data-snap").as_deref(),
            Some("0:3:false:true:3")
        );

        // Slide 0 is active; prev disabled, next enabled; track at measured translate3d(0px, 0px, 0).
        assert_eq!(
            harness.attr("#car-slide-0", "role").as_deref(),
            Some("group")
        );
        assert_eq!(
            harness.attr("#car-slide-0", "aria-roledescription").as_deref(),
            Some("slide")
        );
        assert_eq!(
            harness.attr("#car-slide-0", "aria-label").as_deref(),
            Some("1 of 3")
        );
        assert_eq!(
            harness.attr("#car-slide-0", "data-active").as_deref(),
            Some("")
        );
        assert_eq!(harness.attr("#car-slide-1", "data-active"), None);
        assert!(harness.attr("#car-prev", "disabled").is_none());
        assert_eq!(
            harness.attr("#car-prev", "aria-disabled").as_deref(),
            Some("true")
        );
        assert_eq!(
            harness.attr("#car-prev", "data-disabled").as_deref(),
            Some("")
        );
        assert!(harness.attr("#car-next", "disabled").is_none());
        assert_eq!(harness.attr("#car-next", "aria-disabled"), None);
        let style0 = harness.attr("#car-content", "style").unwrap_or_default();
        assert!(
            style0.contains("translate3d(0px, 0px, 0)"),
            "expected translate3d(0px, 0px, 0), got: {style0}"
        );

        // Click Next -> index 1.
        click_and_pump(&mut harness, "#car-next");
        assert_eq!(
            harness.attr("#car-status", "data-snap").as_deref(),
            Some("1:3:true:true:3")
        );
        assert_eq!(
            harness.attr("#car-status", "data-selected-log").as_deref(),
            Some("1")
        );
        assert_eq!(
            harness.attr("#car-slide-1", "data-active").as_deref(),
            Some("")
        );
        assert_eq!(harness.attr("#car-prev", "aria-disabled"), None);
        assert_eq!(harness.attr("#car-prev", "data-disabled"), None);
        let style1 = harness.attr("#car-content", "style").unwrap_or_default();
        let expected_style1 = format!("translate3d(-{track_w}px, 0px, 0)");
        assert!(
            style1.contains(&expected_style1),
            "expected {expected_style1}, got: {style1}"
        );

        // Click indicator 2 -> index 2 (boundary end -> Next aria-disabled, no native disabled).
        click_and_pump(&mut harness, "#car-ind-2");
        assert_eq!(
            harness.attr("#car-status", "data-snap").as_deref(),
            Some("2:3:true:false:3")
        );
        assert_eq!(
            harness.attr("#car-status", "data-selected-log").as_deref(),
            Some("1,2")
        );
        assert!(harness.attr("#car-next", "disabled").is_none());
        assert_eq!(
            harness.attr("#car-next", "aria-disabled").as_deref(),
            Some("true")
        );
        assert_eq!(
            harness.attr("#car-next", "data-disabled").as_deref(),
            Some("")
        );
        let style2 = harness.attr("#car-content", "style").unwrap_or_default();
        let expected_style2 = format!("translate3d(-{}px, 0px, 0)", track_w * 2);
        assert!(
            style2.contains(&expected_style2),
            "expected {expected_style2}, got: {style2}"
        );

        // Clicking aria-disabled Next is a no-op.
        click_and_pump(&mut harness, "#car-next");
        assert_eq!(
            harness.attr("#car-status", "data-snap").as_deref(),
            Some("2:3:true:false:3")
        );

        // Click Prev -> index 1.
        click_and_pump(&mut harness, "#car-prev");
        assert_eq!(
            harness.attr("#car-status", "data-snap").as_deref(),
            Some("1:3:true:true:3")
        );
    }

    #[component]
    fn NativeLoopAndVerticalCarouselApp() -> Element {
        let mut h_idx = use_signal(|| 0usize);
        let mut v_idx = use_signal(|| 0usize);
        rsx! {
            div { style: "width: 400px; padding: 16px;",
                div { id: "loop-h-status", "data-idx": "{h_idx}" }
                CarouselRoot {
                    id: "loop-h-root",
                    tabindex: "0",
                    opts: CarouselOptions::new().with_loop(true),
                    on_select: move |idx: usize| h_idx.set(idx),
                    CarouselContent {
                        id: "loop-h-content",
                        CarouselItem { style: "flex: 0 0 100%; height: 40px;", "H1" }
                        CarouselItem { style: "flex: 0 0 100%; height: 40px;", "H2" }
                        CarouselItem { style: "flex: 0 0 100%; height: 40px;", "H3" }
                    }
                    CarouselNext { id: "loop-h-next", style: "width: 60px; height: 28px;", "Next" }
                }

                div { id: "vert-status", "data-idx": "{v_idx}" }
                CarouselRoot {
                    id: "vert-root",
                    tabindex: "0",
                    orientation: CarouselOrientation::Vertical,
                    on_select: move |idx: usize| v_idx.set(idx),
                    CarouselContent {
                        id: "vert-content",
                        style: "height: 40px;",
                        CarouselItem { style: "width: 300px; height: 40px; flex-shrink: 0;", "V1" }
                        CarouselItem { style: "width: 300px; height: 40px; flex-shrink: 0;", "V2" }
                    }
                    CarouselNext { id: "vert-next", style: "width: 60px; height: 28px;", "Next" }
                }
            }
        }
    }

    #[test]
    fn test_native_carousel_keyboard_loop_and_vertical() {
        let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let mut harness = mount_native_scenario(NativeLoopAndVerticalCarouselApp);
        advance_frame_and_pump(&mut harness, 0.02);

        // Focus horizontal loop carousel by clicking its Next button -> index 1.
        click_and_pump(&mut harness, "#loop-h-next");
        assert_eq!(
            harness.attr("#loop-h-status", "data-idx").as_deref(),
            Some("1")
        );

        // ArrowRight -> 2, ArrowRight -> wraps to 0, ArrowLeft -> wraps to 2, Home -> 0, End -> 2.
        send_key_and_pump(&mut harness, Key::Named(NamedKey::ArrowRight), Code::ArrowRight);
        assert_eq!(
            harness.attr("#loop-h-status", "data-idx").as_deref(),
            Some("2")
        );
        send_key_and_pump(&mut harness, Key::Named(NamedKey::ArrowRight), Code::ArrowRight);
        assert_eq!(
            harness.attr("#loop-h-status", "data-idx").as_deref(),
            Some("0")
        );
        send_key_and_pump(&mut harness, Key::Named(NamedKey::ArrowLeft), Code::ArrowLeft);
        assert_eq!(
            harness.attr("#loop-h-status", "data-idx").as_deref(),
            Some("2")
        );
        send_key_and_pump(&mut harness, Key::Named(NamedKey::Home), Code::Home);
        assert_eq!(
            harness.attr("#loop-h-status", "data-idx").as_deref(),
            Some("0")
        );
        send_key_and_pump(&mut harness, Key::Named(NamedKey::End), Code::End);
        assert_eq!(
            harness.attr("#loop-h-status", "data-idx").as_deref(),
            Some("2")
        );

        // Vertical carousel: click Next -> 1, ArrowUp -> 0, ArrowDown -> 1, measured transform translate3d(0px, -40px, 0).
        click_and_pump(&mut harness, "#vert-next");
        assert_eq!(
            harness.attr("#vert-status", "data-idx").as_deref(),
            Some("1")
        );
        let vert_style = harness.attr("#vert-content", "style").unwrap_or_default();
        assert!(
            vert_style.contains("translate3d(0px, -40px, 0)"),
            "expected vertical translate3d(0px, -40px, 0), got: {vert_style}"
        );
        // `#vert-next` is now disabled at the last slide, so focus `#vert-root` before keyboard navigation.
        click_and_pump(&mut harness, "#vert-root");
        send_key_and_pump(&mut harness, Key::Named(NamedKey::ArrowUp), Code::ArrowUp);
        assert_eq!(
            harness.attr("#vert-status", "data-idx").as_deref(),
            Some("0")
        );
        send_key_and_pump(&mut harness, Key::Named(NamedKey::ArrowDown), Code::ArrowDown);
        assert_eq!(
            harness.attr("#vert-status", "data-idx").as_deref(),
            Some("1")
        );
    }

    #[component]
    fn NativeDynamicSlidesCarouselApp() -> Element {
        let mut count = use_signal(|| 3usize);
        let mut api_sig = use_signal(|| None::<CarouselApi>);
        let slide_count = api_sig().map(|a| a.slide_count()).unwrap_or(0);
        let active = api_sig().map(|a| a.selected_scroll_snap()).unwrap_or(0);

        rsx! {
            div { style: "width: 400px; padding: 16px;",
                div {
                    id: "dyn-status",
                    "data-count": "{slide_count}",
                    "data-active": "{active}",
                }
                button {
                    id: "dyn-add",
                    style: "width: 60px; height: 28px;",
                    onclick: move |_| count += 1,
                    "Add"
                }
                button {
                    id: "dyn-remove",
                    style: "width: 60px; height: 28px;",
                    onclick: move |_| {
                        if count() > 1 {
                            count -= 1;
                        }
                    },
                    "Remove"
                }
                button {
                    id: "dyn-jump-last",
                    style: "width: 60px; height: 28px;",
                    onclick: move |_| {
                        if let Some(api) = api_sig() {
                            let last = api.slide_count().saturating_sub(1);
                            api.scroll_to(last, true);
                        }
                    },
                    "Last"
                }
                CarouselRoot {
                    id: "dyn-root",
                    set_api: move |api: CarouselApi| api_sig.set(Some(api)),
                    CarouselContent {
                        for idx in 0..count() {
                            CarouselItem { key: "{idx}", style: "flex: 0 0 100%; height: 40px;", "Slide {idx}" }
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn test_native_carousel_dynamic_slide_add_remove() {
        let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let mut harness = mount_native_scenario(NativeDynamicSlidesCarouselApp);
        advance_frame_and_pump(&mut harness, 0.02);

        assert_eq!(
            harness.attr("#dyn-status", "data-count").as_deref(),
            Some("3")
        );

        click_and_pump(&mut harness, "#dyn-add");
        advance_frame_and_pump(&mut harness, 0.02);
        assert_eq!(
            harness.attr("#dyn-status", "data-count").as_deref(),
            Some("4")
        );

        // Jump to last (index 3), then remove a slide -> count 3 and active clamps to 2.
        click_and_pump(&mut harness, "#dyn-jump-last");
        assert_eq!(
            harness.attr("#dyn-status", "data-active").as_deref(),
            Some("3")
        );

        click_and_pump(&mut harness, "#dyn-remove");
        advance_frame_and_pump(&mut harness, 0.02);
        assert_eq!(
            harness.attr("#dyn-status", "data-count").as_deref(),
            Some("3")
        );
        assert_eq!(
            harness.attr("#dyn-status", "data-active").as_deref(),
            Some("2")
        );
    }

    #[component]
    fn NativePlayToggleAndPauseApp() -> Element {
        let mut api_sig = use_signal(|| None::<CarouselApi>);
        rsx! {
            div { style: "width: 400px; padding: 16px;",
                button {
                    id: "pause-hover-on",
                    style: "width: 60px; height: 28px;",
                    onclick: move |_| {
                        if let Some(api) = api_sig() {
                            api.add_pause_cause(CarouselPauseCause::Hover);
                        }
                    },
                    "Pause"
                }
                button {
                    id: "pause-hover-off",
                    style: "width: 60px; height: 28px;",
                    onclick: move |_| {
                        if let Some(api) = api_sig() {
                            api.remove_pause_cause(CarouselPauseCause::Hover);
                        }
                    },
                    "Resume"
                }
                CarouselRoot {
                    id: "play-root",
                    opts: CarouselOptions::new().with_autoplay(true).with_interval_ms(60_000),
                    set_api: move |api: CarouselApi| api_sig.set(Some(api)),
                    CarouselContent {
                        CarouselItem { style: "flex: 0 0 100%; height: 40px;", "S1" }
                        CarouselItem { style: "flex: 0 0 100%; height: 40px;", "S2" }
                    }
                    CarouselPlayToggle {
                        id: "play-toggle",
                        style: "width: 80px; height: 28px;",
                        "Toggle"
                    }
                }
            }
        }
    }

    #[test]
    fn test_native_carousel_play_toggle_and_pause_states() {
        let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let mut harness = mount_native_scenario(NativePlayToggleAndPauseApp);
        advance_frame_and_pump(&mut harness, 0.02);

        assert_eq!(
            harness.attr("#play-root", "data-playing").as_deref(),
            Some("")
        );
        assert_eq!(harness.attr("#play-root", "data-paused"), None);
        assert_eq!(
            harness.attr("#play-toggle", "data-playing").as_deref(),
            Some("")
        );
        assert_eq!(harness.attr("#play-toggle", "data-paused"), None);
        assert_eq!(
            harness.attr("#play-toggle", "type").as_deref(),
            Some("button")
        );

        // Add Hover pause cause -> data-paused appears while data-playing remains set.
        click_and_pump(&mut harness, "#pause-hover-on");
        assert_eq!(
            harness.attr("#play-root", "data-playing").as_deref(),
            Some("")
        );
        assert_eq!(
            harness.attr("#play-root", "data-paused").as_deref(),
            Some("")
        );
        assert_eq!(
            harness.attr("#play-toggle", "data-paused").as_deref(),
            Some("")
        );

        // Remove Hover pause cause -> data-paused clears.
        click_and_pump(&mut harness, "#pause-hover-off");
        assert_eq!(harness.attr("#play-root", "data-paused"), None);
        assert_eq!(harness.attr("#play-toggle", "data-paused"), None);

        // Clicking CarouselPlayToggle toggles playing off (and focusin does not double-toggle).
        click_and_pump(&mut harness, "#play-toggle");
        assert_eq!(harness.attr("#play-root", "data-playing"), None);
        assert_eq!(harness.attr("#play-toggle", "data-playing"), None);

        // Clicking CarouselPlayToggle again toggles playing back on.
        click_and_pump(&mut harness, "#play-toggle");
        assert_eq!(
            harness.attr("#play-root", "data-playing").as_deref(),
            Some("")
        );
        assert_eq!(
            harness.attr("#play-toggle", "data-playing").as_deref(),
            Some("")
        );
    }

    #[component]
    fn NativeMultiSlideIndicatorNavApp() -> Element {
        let mut active = use_signal(|| 0usize);
        rsx! {
            div { style: "width: 400px; padding: 16px;",
                div { id: "multi-status", "data-active": "{active}" }
                CarouselRoot {
                    id: "multi-root",
                    opts: CarouselOptions::new()
                        .with_slides_per_move(CarouselSlidesPerMove::Count(2)),
                    on_select: move |idx: usize| active.set(idx),
                    CarouselContent {
                        id: "multi-content",
                        CarouselItem { id: "multi-s0", style: "flex: 0 0 50%; height: 40px;", "S0" }
                        CarouselItem { id: "multi-s1", style: "flex: 0 0 50%; height: 40px;", "S1" }
                        CarouselItem { id: "multi-s2", style: "flex: 0 0 50%; height: 40px;", "S2" }
                        CarouselItem { id: "multi-s3", style: "flex: 0 0 50%; height: 40px;", "S3" }
                    }
                    CarouselIndicatorGroup {
                        id: "multi-group",
                        style: "display: flex; gap: 4px;",
                        CarouselIndicator { id: "multi-ind-0", index: 0, style: "width: 24px; height: 24px;", "P1" }
                        CarouselIndicator { id: "multi-ind-1", index: 1, style: "width: 24px; height: 24px;", "P2" }
                    }
                }
            }
        }
    }

    #[test]
    fn test_native_carousel_indicator_keyboard_and_multi_slide_controls() {
        let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let mut harness = mount_native_scenario(NativeMultiSlideIndicatorNavApp);
        advance_frame_and_pump(&mut harness, 0.02);

        let track_w = harness.layout_rect("#multi-content").width.round() as i32;
        assert!(track_w > 0, "expected positive multi track width, got {track_w}");

        // Multi-slide aria-controls lists both slides for each page.
        let controls0 = harness.attr("#multi-ind-0", "aria-controls").unwrap_or_default();
        assert_eq!(
            controls0.split_whitespace().count(),
            2,
            "expected 2 slide IDs in page 0 aria-controls, got: {controls0}"
        );
        assert!(controls0.contains("slide-0") && controls0.contains("slide-1"));

        let controls1 = harness.attr("#multi-ind-1", "aria-controls").unwrap_or_default();
        assert_eq!(
            controls1.split_whitespace().count(),
            2,
            "expected 2 slide IDs in page 1 aria-controls, got: {controls1}"
        );
        assert!(controls1.contains("slide-2") && controls1.contains("slide-3"));

        // Page 0 has slides 0 and 1 in view; slides 2 and 3 hidden/inert.
        assert_eq!(harness.attr("#multi-s0", "data-in-view").as_deref(), Some(""));
        assert_eq!(harness.attr("#multi-s1", "data-in-view").as_deref(), Some(""));
        assert_eq!(harness.attr("#multi-s2", "aria-hidden").as_deref(), Some("true"));

        // Focus indicator 0 and press ArrowRight -> page 1 (measured -track_w px translate3d).
        click_and_pump(&mut harness, "#multi-ind-0");
        send_key_and_pump(&mut harness, Key::Named(NamedKey::ArrowRight), Code::ArrowRight);
        assert_eq!(
            harness.attr("#multi-status", "data-active").as_deref(),
            Some("1")
        );
        let style1 = harness.attr("#multi-content", "style").unwrap_or_default();
        let expected_multi = format!("translate3d(-{track_w}px, 0px, 0)");
        assert!(
            style1.contains(&expected_multi),
            "expected {expected_multi} for slides_per_move=2 page 1, got: {style1}"
        );
        assert_eq!(harness.attr("#multi-s2", "data-in-view").as_deref(), Some(""));
        assert_eq!(harness.attr("#multi-s3", "data-in-view").as_deref(), Some(""));

        // Indicator navigation always wraps even when loop_slides = false.
        send_key_and_pump(&mut harness, Key::Named(NamedKey::ArrowRight), Code::ArrowRight);
        assert_eq!(
            harness.attr("#multi-status", "data-active").as_deref(),
            Some("0")
        );
    }

    #[component]
    fn NativeDisabledStyleStrippingApp() -> Element {
        rsx! {
            div { style: "width: 400px; padding: 16px;",
                CarouselRoot {
                    id: "dis-root",
                    disabled: true,
                    CarouselViewport {
                        id: "dis-vp",
                        CarouselContent {
                            id: "dis-content",
                            CarouselItem { id: "dis-s0", "Slide 1" }
                            CarouselItem { id: "dis-s1", "Slide 2" }
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn test_native_carousel_disabled_strips_inline_styles_and_aria() {
        let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let harness = mount_native_scenario(NativeDisabledStyleStrippingApp);

        assert_eq!(
            harness.attr("#dis-root", "data-disabled").as_deref(),
            Some("")
        );
        assert_eq!(harness.attr("#dis-root", "role"), None);

        let vp_style = harness.attr("#dis-vp", "style").unwrap_or_default();
        assert!(
            !vp_style.contains("overflow: hidden"),
            "expected overflow: hidden stripped when disabled, got: {vp_style}"
        );

        let content_style = harness.attr("#dis-content", "style").unwrap_or_default();
        assert!(
            !content_style.contains("translate3d") && !content_style.contains("display: flex"),
            "expected track inline styles stripped when disabled, got: {content_style}"
        );

        assert_eq!(harness.attr("#dis-s0", "role"), None);
        assert_eq!(harness.attr("#dis-s0", "aria-label"), None);
    }

    #[component]
    fn NativeModifierAndRtlCarouselApp() -> Element {
        let mut ltr_idx = use_signal(|| 0usize);
        let mut rtl_idx = use_signal(|| 0usize);
        rsx! {
            div { style: "width: 400px; padding: 16px;",
                div { id: "mod-status", "data-idx": "{ltr_idx}" }
                CarouselRoot {
                    id: "mod-root",
                    tabindex: "0",
                    on_select: move |idx: usize| ltr_idx.set(idx),
                    CarouselContent {
                        id: "mod-content",
                        CarouselItem { style: "flex: 0 0 100%; height: 40px;", "L1" }
                        CarouselItem { style: "flex: 0 0 100%; height: 40px;", "L2" }
                    }
                }

                div { id: "rtl-status", "data-idx": "{rtl_idx}" }
                CarouselRoot {
                    id: "rtl-root",
                    tabindex: "0",
                    dir: Direction::Rtl,
                    on_select: move |idx: usize| rtl_idx.set(idx),
                    CarouselContent {
                        id: "rtl-content",
                        CarouselItem { style: "flex: 0 0 100%; height: 40px;", "R1" }
                        CarouselItem { style: "flex: 0 0 100%; height: 40px;", "R2" }
                    }
                }
            }
        }
    }

    #[test]
    fn test_native_carousel_modifier_ignored_and_rtl_keys_transform() {
        let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let mut harness = mount_native_scenario(NativeModifierAndRtlCarouselApp);
        advance_frame_and_pump(&mut harness, 0.02);

        // Focus LTR carousel and send Alt+ArrowRight -> ignored.
        click_and_pump(&mut harness, "#mod-root");
        send_key_and_pump_with(
            &mut harness,
            Key::Named(NamedKey::ArrowRight),
            Code::ArrowRight,
            Modifiers::ALT,
        );
        assert_eq!(
            harness.attr("#mod-status", "data-idx").as_deref(),
            Some("0")
        );

        // Plain ArrowRight advances to 1.
        send_key_and_pump(&mut harness, Key::Named(NamedKey::ArrowRight), Code::ArrowRight);
        assert_eq!(
            harness.attr("#mod-status", "data-idx").as_deref(),
            Some("1")
        );

        // Focus RTL carousel: ArrowLeft moves to next (index 1) with positive measured px translate3d.
        let rtl_w = harness.layout_rect("#rtl-content").width.round() as i32;
        assert!(rtl_w > 0, "expected positive RTL track width, got {rtl_w}");
        click_and_pump(&mut harness, "#rtl-root");
        assert_eq!(harness.attr("#rtl-root", "dir").as_deref(), Some("rtl"));
        send_key_and_pump(&mut harness, Key::Named(NamedKey::ArrowLeft), Code::ArrowLeft);
        assert_eq!(
            harness.attr("#rtl-status", "data-idx").as_deref(),
            Some("1")
        );
        let rtl_style = harness.attr("#rtl-content", "style").unwrap_or_default();
        let expected_rtl = format!("translate3d({rtl_w}px, 0px, 0)");
        assert!(
            rtl_style.contains(&expected_rtl),
            "expected RTL {expected_rtl}, got: {rtl_style}"
        );

        // ArrowRight moves back to previous (index 0) in RTL.
        send_key_and_pump(&mut harness, Key::Named(NamedKey::ArrowRight), Code::ArrowRight);
        assert_eq!(
            harness.attr("#rtl-status", "data-idx").as_deref(),
            Some("0")
        );
    }

    #[component]
    fn NativeMeasuredLayoutCarouselApp() -> Element {
        let mut basis_third = use_signal(|| false);
        let mut h_api = use_signal(|| None::<CarouselApi>);
        let mut v_api = use_signal(|| None::<CarouselApi>);
        let mut center_api = use_signal(|| None::<CarouselApi>);
        let mut end_api = use_signal(|| None::<CarouselApi>);

        let item_style = if basis_third() {
            "flex: 0 0 100px; padding-left: 16px; height: 60px; box-sizing: border-box;"
        } else {
            "flex: 0 0 50%; padding-left: 16px; height: 60px; box-sizing: border-box;"
        };

        let h_readout = h_api()
            .map(|api| {
                let tx = api.track_translate_px().map(|(x, _)| x.round() as i32).unwrap_or(-9999);
                format!(
                    "{}:{}:{}:{}",
                    api.selected_scroll_snap(),
                    api.snap_count(),
                    api.can_scroll_next(),
                    tx
                )
            })
            .unwrap_or_default();
        let v_readout = v_api()
            .map(|api| {
                let ty = api.track_translate_px().map(|(_, y)| y.round() as i32).unwrap_or(-9999);
                format!(
                    "{}:{}:{}:{}",
                    api.selected_scroll_snap(),
                    api.snap_count(),
                    api.can_scroll_next(),
                    ty
                )
            })
            .unwrap_or_default();
        let center_readout = center_api()
            .map(|api| {
                let tx = api.track_translate_px().map(|(x, _)| x.round() as i32).unwrap_or(-9999);
                format!("{}:{}:{}", api.selected_scroll_snap(), api.snap_count(), tx)
            })
            .unwrap_or_default();
        let end_readout = end_api()
            .map(|api| {
                let tx = api.track_translate_px().map(|(x, _)| x.round() as i32).unwrap_or(-9999);
                format!("{}:{}:{}", api.selected_scroll_snap(), api.snap_count(), tx)
            })
            .unwrap_or_default();

        rsx! {
            div { style: "padding: 16px;",
                div {
                    id: "ml-status",
                    "data-h": "{h_readout}",
                    "data-v": "{v_readout}",
                    "data-center": "{center_readout}",
                    "data-end": "{end_readout}",
                }
                button {
                    id: "ml-toggle-basis",
                    style: "width: 90px; height: 24px;",
                    onclick: move |_| basis_third.toggle(),
                    "Toggle Basis"
                }
                button {
                    id: "ml-h-last",
                    style: "width: 90px; height: 24px;",
                    onclick: move |_| {
                        if let Some(api) = h_api() {
                            let last = api.snap_count().saturating_sub(1);
                            api.scroll_to(last, true);
                        }
                    },
                    "H Last"
                }
                button {
                    id: "ml-v-last",
                    style: "width: 90px; height: 24px;",
                    onclick: move |_| {
                        if let Some(api) = v_api() {
                            let last = api.snap_count().saturating_sub(1);
                            api.scroll_to(last, true);
                        }
                    },
                    "V Last"
                }
                button {
                    id: "ml-center-next",
                    style: "width: 90px; height: 24px;",
                    onclick: move |_| {
                        if let Some(api) = center_api() {
                            api.scroll_next();
                        }
                    },
                    "Center Next"
                }
                button {
                    id: "ml-end-next",
                    style: "width: 90px; height: 24px;",
                    onclick: move |_| {
                        if let Some(api) = end_api() {
                            api.scroll_next();
                        }
                    },
                    "End Next"
                }

                // 1) Fractional-basis horizontal carousel with `-ms-4` / `ps-4` gutter (284px viewport + 16px negative margin = 300px track).
                div { style: "width: 284px;",
                    CarouselRoot {
                        id: "ml-h-root",
                        opts: CarouselOptions::new().with_align(CarouselAlign::Start),
                        set_api: move |api: CarouselApi| h_api.set(Some(api)),
                        CarouselContent {
                            id: "ml-h-content",
                            style: "margin-left: -16px;",
                            for idx in 0..5usize {
                                CarouselItem {
                                    key: "{idx}",
                                    id: format!("ml-h-s{idx}"),
                                    style: "{item_style}",
                                    "H{idx}"
                                }
                            }
                        }
                    }
                }

                // 2) Vertical fractional-basis carousel (`-mt-1` / `h-[200px]` pattern).
                div { style: "width: 240px; margin-top: 8px;",
                    CarouselRoot {
                        id: "ml-v-root",
                        orientation: CarouselOrientation::Vertical,
                        opts: CarouselOptions::new().with_align(CarouselAlign::Start),
                        set_api: move |api: CarouselApi| v_api.set(Some(api)),
                        CarouselContent {
                            id: "ml-v-content",
                            style: "margin-top: -4px; height: 200px;",
                            for idx in 0..5usize {
                                CarouselItem {
                                    key: "{idx}",
                                    id: format!("ml-v-s{idx}"),
                                    style: "flex: 0 0 50%; padding-top: 4px; box-sizing: border-box;",
                                    "V{idx}"
                                }
                            }
                        }
                    }
                }

                // 3) Center-aligned fractional carousel (400px track, 5 slides of 200px).
                div { style: "width: 400px; margin-top: 8px;",
                    CarouselRoot {
                        id: "ml-center-root",
                        opts: CarouselOptions::new().with_align(CarouselAlign::Center),
                        set_api: move |api: CarouselApi| center_api.set(Some(api)),
                        CarouselContent {
                            id: "ml-center-content",
                            for idx in 0..5usize {
                                CarouselItem {
                                    key: "{idx}",
                                    style: "flex: 0 0 50%; height: 40px;",
                                    "C{idx}"
                                }
                            }
                        }
                    }
                }

                // 4) End-aligned fractional carousel (400px track, 5 slides of 200px).
                div { style: "width: 400px; margin-top: 8px;",
                    CarouselRoot {
                        id: "ml-end-root",
                        opts: CarouselOptions::new().with_align(CarouselAlign::End),
                        set_api: move |api: CarouselApi| end_api.set(Some(api)),
                        CarouselContent {
                            id: "ml-end-content",
                            for idx in 0..5usize {
                                CarouselItem {
                                    key: "{idx}",
                                    style: "flex: 0 0 50%; height: 40px;",
                                    "E{idx}"
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn test_native_carousel_measured_fractional_basis_align_vertical_and_resize() {
        let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let mut harness = mount_native_scenario(NativeMeasuredLayoutCarouselApp);
        advance_frame_and_pump(&mut harness, 0.02);

        // Horizontal basis-1/2 (300px track, 5 x 150px slides, max_scroll = 450px -> 4 snaps).
        assert_eq!(
            harness.attr("#ml-status", "data-h").as_deref(),
            Some("0:4:true:0")
        );
        // Slides 0 and 1 are in view (no inert / aria-hidden); slides 2..4 are hidden/inert.
        assert_eq!(harness.attr("#ml-h-s0", "data-in-view").as_deref(), Some(""));
        assert_eq!(harness.attr("#ml-h-s1", "data-in-view").as_deref(), Some(""));
        assert_eq!(harness.attr("#ml-h-s0", "aria-hidden"), None);
        assert_eq!(harness.attr("#ml-h-s1", "aria-hidden"), None);
        assert_eq!(harness.attr("#ml-h-s1", "inert"), None);
        assert_eq!(
            harness.attr("#ml-h-s2", "aria-hidden").as_deref(),
            Some("true")
        );
        assert!(harness.attr("#ml-h-s2", "inert").is_some());

        // Scroll to last snap (index 3) -> clamped to -450px with zero blank overscroll; slides 3 & 4 visible.
        click_and_pump(&mut harness, "#ml-h-last");
        assert_eq!(
            harness.attr("#ml-status", "data-h").as_deref(),
            Some("3:4:false:-450")
        );
        assert_eq!(harness.attr("#ml-h-s3", "data-in-view").as_deref(), Some(""));
        assert_eq!(harness.attr("#ml-h-s4", "data-in-view").as_deref(), Some(""));
        assert_eq!(harness.attr("#ml-h-s3", "aria-hidden"), None);
        assert_eq!(harness.attr("#ml-h-s4", "aria-hidden"), None);
        assert_eq!(
            harness.attr("#ml-h-s0", "aria-hidden").as_deref(),
            Some("true")
        );

        // Resize slides from 150px (basis-1/2) -> 100px (basis-1/3) while container stays 284px:
        // ResizeObserver on CarouselItem recalculates layout -> 3 snaps, active clamps 3 -> 2 at -200px, slides 2,3,4 visible.
        click_and_pump(&mut harness, "#ml-toggle-basis");
        advance_frame_and_pump(&mut harness, 0.02);
        assert_eq!(
            harness.attr("#ml-status", "data-h").as_deref(),
            Some("2:3:false:-200")
        );
        assert_eq!(harness.attr("#ml-h-s2", "data-in-view").as_deref(), Some(""));
        assert_eq!(harness.attr("#ml-h-s3", "data-in-view").as_deref(), Some(""));
        assert_eq!(harness.attr("#ml-h-s4", "data-in-view").as_deref(), Some(""));
        assert_eq!(harness.attr("#ml-h-s2", "aria-hidden"), None);
        assert_eq!(harness.attr("#ml-h-s2", "inert"), None);
        assert_eq!(
            harness.attr("#ml-h-s1", "aria-hidden").as_deref(),
            Some("true")
        );

        // Vertical basis-1/2 (200px track, 5 x 100px slides, max_scroll = 300px -> 4 snaps).
        assert_eq!(
            harness.attr("#ml-status", "data-v").as_deref(),
            Some("0:4:true:0")
        );
        assert_eq!(harness.attr("#ml-v-s0", "data-in-view").as_deref(), Some(""));
        assert_eq!(harness.attr("#ml-v-s1", "data-in-view").as_deref(), Some(""));
        assert_eq!(
            harness.attr("#ml-v-s2", "aria-hidden").as_deref(),
            Some("true")
        );
        click_and_pump(&mut harness, "#ml-v-last");
        assert_eq!(
            harness.attr("#ml-status", "data-v").as_deref(),
            Some("3:4:false:-300")
        );
        assert_eq!(harness.attr("#ml-v-s3", "data-in-view").as_deref(), Some(""));
        assert_eq!(harness.attr("#ml-v-s4", "data-in-view").as_deref(), Some(""));

        // Center alignment: 400px track, 200px slides -> page 1 centers slide 1 at -100px.
        assert_eq!(
            harness.attr("#ml-status", "data-center").as_deref(),
            Some("0:5:0")
        );
        click_and_pump(&mut harness, "#ml-center-next");
        assert_eq!(
            harness.attr("#ml-status", "data-center").as_deref(),
            Some("1:5:-100")
        );

        // End alignment: 400px track, 200px slides -> slides 0 & 1 merge at 0px (4 snaps), page 1 at -200px.
        assert_eq!(
            harness.attr("#ml-status", "data-end").as_deref(),
            Some("0:4:0")
        );
        click_and_pump(&mut harness, "#ml-end-next");
        assert_eq!(
            harness.attr("#ml-status", "data-end").as_deref(),
            Some("1:4:-200")
        );
    }
}
