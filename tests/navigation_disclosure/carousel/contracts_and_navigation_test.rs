use dioxus::prelude::*;
use monoxus_dom_navigation::carousel::{
    CAROUSEL_PARTS, CarouselApi, CarouselContent, CarouselIndicator,
    CarouselIndicatorGroup, CarouselItem, CarouselKeyIntent, CarouselNext, CarouselOptions,
    CarouselOrientation, CarouselPart, CarouselPrevious,
    CarouselRelationships, CarouselRoot, CarouselState, CarouselViewport,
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
    use keyboard_types::{Code, Key, NamedKey};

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

}
