use std::{cell::RefCell, rc::Rc};

use blitz_traits::events::{
    BlitzPointerEvent, BlitzPointerId, MouseEventButton, MouseEventButtons, PointerCoords,
    PointerDetails, UiEvent,
};
use dioxus::prelude::*;
use monoxus::foundation::shared::{Direction, Orientation};
use monoxus_dom_navigation::scroll_area::*;

use crate::common::native_fixture::*;

#[test]
fn test_native_scroll_area_corner_force_mount_renders_explicitly() {
    use crate::common::native_fixture::{NATIVE_TEST_LOCK, mount_native_scenario};

    #[component]
    fn ForceMountCornerScenario() -> Element {
        rsx! {
            ScrollAreaRoot {
                id: "fm-native-sa-root",
                r#type: ScrollAreaType::Auto,
                ScrollAreaViewport {
                    id: "fm-native-sa-vp",
                    ScrollAreaContent {
                        div { "Small non-overflowing content" }
                    }
                }
                ScrollAreaCorner {
                    id: "fm-native-sa-corner",
                    force_mount: true,
                }
            }
        }
    }

    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let harness = mount_native_scenario(ForceMountCornerScenario);
    assert!(
        harness.query("#fm-native-sa-corner").is_some(),
        "ScrollAreaCorner with force_mount: true must mount even when scrollbars are not visible"
    );
}


fn make_mouse_pointer_event(
    x: f32,
    y: f32,
    button: MouseEventButton,
    buttons: MouseEventButtons,
) -> BlitzPointerEvent {
    BlitzPointerEvent {
        id: BlitzPointerId::MOUSE,
        is_primary: true,
        coords: PointerCoords {
            page_x: x,
            page_y: y,
            screen_x: x,
            screen_y: y,
            client_x: x,
            client_y: y,
        },
        button,
        buttons,
        mods: Default::default(),
        details: PointerDetails::default(),
        element: Default::default(),
        active_pointers: Default::default(),
    }
}

#[component]
fn ScrollMetricsProbe(id: String) -> Element {
    let ctx = use_context::<ScrollAreaContext>();
    let scroll_top = ctx
        .runtime
        .viewport_metrics()
        .map(|m| m.scroll_top)
        .unwrap_or(0.0);
    let corner_w = ctx.runtime.corner_width();
    let corner_h = ctx.runtime.corner_height();
    let hide_delay = *ctx.scroll_hide_delay.read();
    rsx! {
        div {
            id: "{id}",
            "data-scroll-top": "{scroll_top}",
            "data-corner-w": "{corner_w}",
            "data-corner-h": "{corner_h}",
            "data-hide-delay": "{hide_delay}",
        }
    }
}

#[component]
fn ReactiveScrollAreaScenario() -> Element {
    let mut scroll_type = use_signal(|| ScrollAreaType::Hover);
    let mut dir = use_signal(|| Direction::Ltr);
    let mut hide_delay = use_signal(|| 600_u64);

    rsx! {
        div {
            button {
                id: "scr-set-always",
                r#type: "button",
                onclick: move |_| scroll_type.set(ScrollAreaType::Always),
                "Always"
            }
            button {
                id: "scr-set-rtl",
                r#type: "button",
                onclick: move |_| dir.set(Direction::Rtl),
                "RTL"
            }
            button {
                id: "scr-set-scroll",
                r#type: "button",
                onclick: move |_| scroll_type.set(ScrollAreaType::Scroll),
                "Scroll"
            }
            button {
                id: "scr-set-delay-150",
                r#type: "button",
                onclick: move |_| hide_delay.set(150),
                "Delay 150"
            }
            ScrollAreaRoot {
                id: "scr-react-root",
                r#type: scroll_type(),
                dir: dir(),
                scroll_hide_delay: hide_delay(),
                style: "width: 200px; height: 200px;",
                ScrollMetricsProbe { id: "scr-react-probe".to_string() }
                ScrollAreaViewport {
                    id: "scr-react-vp",
                    style: "width: 200px; height: 200px;",
                    ScrollAreaContent {
                        div {
                            style: "width: 600px; height: 600px;",
                            "Overflowing content"
                        }
                    }
                }
                ScrollAreaScrollbar {
                    id: "scr-react-sb-y",
                    orientation: Orientation::Vertical,
                    style: "width: 12px;",
                    ScrollAreaThumb { id: "scr-react-th-y" }
                }
                ScrollAreaScrollbar {
                    id: "scr-react-sb-x",
                    orientation: Orientation::Horizontal,
                    style: "height: 12px;",
                    ScrollAreaThumb { id: "scr-react-th-x" }
                }
                ScrollAreaCorner { id: "scr-react-corner" }
            }
        }
    }
}

#[test]
fn test_native_scroll_area_root_reactive_type_and_dir_propagation() {
    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut harness = mount_native_scenario(ReactiveScrollAreaScenario);
    advance_frame_and_pump(&mut harness, 0.02);

    // Initial: Hover (not hovered) + LTR -> scrollbar not rendered
    assert_eq!(
        harness.attr("#scr-react-root", "dir").as_deref(),
        Some("ltr")
    );
    assert!(
        harness.query("#scr-react-sb-y").is_none(),
        "FM-W2-SCR: Hover mode scrollbar must start hidden before pointer enter"
    );

    // Post-mount r#type: Hover -> Always propagates to scrollbars & corner
    click_and_pump(&mut harness, "#scr-set-always");
    advance_frame_and_pump(&mut harness, 0.02);
    assert!(
        harness.query("#scr-react-sb-y").is_some(),
        "FM-W2-SCR: post-mount ScrollAreaType::Always must mount vertical scrollbar"
    );
    assert!(
        harness.query("#scr-react-corner").is_some(),
        "FM-W2-SCR: post-mount ScrollAreaType::Always with both scrollbars must mount corner"
    );
    let sb_style_ltr = harness.attr("#scr-react-sb-y", "style").unwrap_or_default();
    assert!(
        sb_style_ltr.contains("right: 0;") && sb_style_ltr.contains("left: auto;"),
        "FM-W2-SCR: LTR vertical scrollbar must align right: 0; left: auto;, got {sb_style_ltr}"
    );
    let corner_style_ltr = harness
        .attr("#scr-react-corner", "style")
        .unwrap_or_default();
    assert!(
        corner_style_ltr.contains("right: 0;") && corner_style_ltr.contains("left: auto;"),
        "FM-W2-SCR: LTR corner must align right: 0; left: auto;, got {corner_style_ltr}"
    );

    // Post-mount dir: Ltr -> Rtl propagates to scrollbar & corner styles
    click_and_pump(&mut harness, "#scr-set-rtl");
    assert_eq!(
        harness.attr("#scr-react-root", "dir").as_deref(),
        Some("rtl")
    );
    let sb_style_rtl = harness.attr("#scr-react-sb-y", "style").unwrap_or_default();
    assert!(
        sb_style_rtl.contains("right: auto;") && sb_style_rtl.contains("left: 0;"),
        "FM-W2-SCR: RTL vertical scrollbar must flip to right: auto; left: 0;, got {sb_style_rtl}"
    );
    let corner_style_rtl = harness
        .attr("#scr-react-corner", "style")
        .unwrap_or_default();
    assert!(
        corner_style_rtl.contains("right: auto;") && corner_style_rtl.contains("left: 0;"),
        "FM-W2-SCR: RTL corner must flip to right: auto; left: 0;, got {corner_style_rtl}"
    );

    // Post-mount r#type: Always -> Scroll hides corner (has_corner returns false for Scroll)
    click_and_pump(&mut harness, "#scr-set-scroll");
    assert!(
        harness.query("#scr-react-corner").is_none(),
        "FM-W2-SCR: post-mount ScrollAreaType::Scroll must hide corner"
    );

    // Post-mount scroll_hide_delay mutation propagates reactively through ScrollAreaContext
    assert_eq!(
        harness
            .attr("#scr-react-probe", "data-hide-delay")
            .as_deref(),
        Some("600"),
        "FM-W2-SCR: initial scroll_hide_delay must be 600ms"
    );
    click_and_pump(&mut harness, "#scr-set-delay-150");
    assert_eq!(
        harness
            .attr("#scr-react-probe", "data-hide-delay")
            .as_deref(),
        Some("150"),
        "FM-W2-SCR: post-mount scroll_hide_delay mutation must propagate reactively"
    );
}

#[component]
fn ThumbRightClickScenario() -> Element {
    rsx! {
        div {
            style: "padding: 20px;",
            ScrollAreaRoot {
                id: "scr-rc-root",
                r#type: ScrollAreaType::Always,
                style: "width: 200px; height: 200px;",
                ScrollMetricsProbe { id: "scr-rc-probe".to_string() }
                ScrollAreaViewport {
                    id: "scr-rc-vp",
                    style: "width: 200px; height: 200px;",
                    ScrollAreaContent {
                        div {
                            style: "width: 180px; height: 1000px;",
                            "Tall scrollable content"
                        }
                    }
                }
                ScrollAreaScrollbar {
                    id: "scr-rc-sb-y",
                    orientation: Orientation::Vertical,
                    style: "width: 16px; height: 200px;",
                    ScrollAreaThumb {
                        id: "scr-rc-th-y",
                        style: "background-color: #888;",
                    }
                }
            }
        }
    }
}

#[test]
fn test_native_scroll_area_thumb_right_click_does_not_swallow_primary_track_click() {
    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut harness = mount_native_scenario(ThumbRightClickScenario);
    advance_frame_and_pump(&mut harness, 0.02);
    advance_frame_and_pump(&mut harness, 0.02);

    let sb_rect = harness.layout_rect("#scr-rc-sb-y");
    let (thumb_x, thumb_y) = harness.center_of("#scr-rc-th-y");

    // 1. Right-click (Secondary mouse button) on the thumb
    harness.dispatch(UiEvent::untimed(blitz_traits::events::UiEventData::PointerDown(make_mouse_pointer_event(
        thumb_x,
        thumb_y,
        MouseEventButton::Secondary,
        MouseEventButtons::Secondary,
    ))));
    drain_polls_and_resolve(&mut harness);
    harness.dispatch(UiEvent::untimed(blitz_traits::events::UiEventData::PointerUp(make_mouse_pointer_event(
        thumb_x,
        thumb_y,
        MouseEventButton::Secondary,
        MouseEventButtons::empty(),
    ))));
    drain_polls_and_resolve(&mut harness);

    let scroll_after_right_click: f64 = harness
        .attr("#scr-rc-probe", "data-scroll-top")
        .unwrap_or_default()
        .parse()
        .unwrap_or(-1.0);
    assert_eq!(
        scroll_after_right_click, 0.0,
        "FM-W2-SCR: right-clicking thumb must not scroll viewport"
    );

    // 2. Next primary click on lower scrollbar track must scroll viewport (must NOT be swallowed)
    let track_x = sb_rect.x + sb_rect.width * 0.5;
    let track_y = sb_rect.y + sb_rect.height * 0.80;
    click_at_and_pump(&mut harness, track_x, track_y);

    let scroll_after_track_click: f64 = harness
        .attr("#scr-rc-probe", "data-scroll-top")
        .unwrap_or_default()
        .parse()
        .unwrap_or(0.0);
    assert!(
        scroll_after_track_click > 100.0,
        "FM-W2-SCR: primary track click after thumb right-click must scroll viewport, got scroll_top={scroll_after_track_click}"
    );
}

type StaleCornerControls = Rc<RefCell<Option<(Signal<ScrollAreaType>, Signal<bool>)>>>;

#[derive(Clone, PartialEq, Props)]
struct StaleCornerScenarioProps {
    controls: StaleCornerControls,
}

#[component]
fn StaleCornerScenario(props: StaleCornerScenarioProps) -> Element {
    let scroll_type = use_signal(|| ScrollAreaType::Always);
    let mount_sb = use_signal(|| true);
    *props.controls.borrow_mut() = Some((scroll_type, mount_sb));

    rsx! {
        ScrollAreaRoot {
            id: "scr-stale-root",
            r#type: scroll_type(),
            style: "width: 200px; height: 200px;",
            ScrollMetricsProbe { id: "scr-stale-probe".to_string() }
            ScrollAreaViewport {
                id: "scr-stale-vp",
                style: "width: 200px; height: 200px;",
                ScrollAreaContent {
                    div {
                        style: "width: 180px; height: 1000px;",
                        "Tall content"
                    }
                }
            }
            if mount_sb() {
                ScrollAreaScrollbar {
                    id: "scr-stale-sb-y",
                    orientation: Orientation::Vertical,
                    style: "width: 14px; height: 200px;",
                    ScrollAreaThumb { id: "scr-stale-th-y" }
                }
            }
        }
    }
}

#[test]
fn test_native_scroll_area_hiding_or_unmounting_scrollbar_cancels_stale_corner_write() {
    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());

    // Case 1: Hide scrollbar (Always -> Hover) before next_frame resolves
    {
        let controls = Rc::new(RefCell::new(None));
        let mut harness = mount_native_scenario_with_props(
            StaleCornerScenario,
            StaleCornerScenarioProps {
                controls: Rc::clone(&controls),
            },
        );
        let (mut scroll_type, _) = controls.borrow().expect("controls captured");
        harness.doc.vdom.in_scope(ScopeId::APP, || {
            scroll_type.set(ScrollAreaType::Hover);
        });
        drain_polls_and_resolve(&mut harness);
        assert_eq!(
            harness.attr("#scr-stale-sb-y", "data-state").as_deref(),
            Some("hidden"),
            "FM-W2-SCR: switching Always -> Hover must transition scrollbar to hidden state"
        );

        // Flush presence exit frame + pending next_frame().await spawned during mount
        advance_frame_and_pump(&mut harness, 0.02);
        advance_frame_and_pump(&mut harness, 0.02);
        assert!(
            harness.query("#scr-stale-sb-y").is_none(),
            "FM-W2-SCR: hidden scrollbar without exit animation must unmount after presence frame"
        );
        let corner_w: f64 = harness
            .attr("#scr-stale-probe", "data-corner-w")
            .unwrap_or_default()
            .parse()
            .unwrap_or(-1.0);
        assert_eq!(
            corner_w, 0.0,
            "FM-W2-SCR: hiding scrollbar before next_frame must keep corner_width at 0.0"
        );
    }

    // Case 2: Unmount scrollbar before next_frame resolves (must not panic or write corner_width)
    {
        let controls = Rc::new(RefCell::new(None));
        let mut harness = mount_native_scenario_with_props(
            StaleCornerScenario,
            StaleCornerScenarioProps {
                controls: Rc::clone(&controls),
            },
        );
        let (_, mut mount_sb) = controls.borrow().expect("controls captured");
        harness.doc.vdom.in_scope(ScopeId::APP, || {
            mount_sb.set(false);
        });
        drain_polls_and_resolve(&mut harness);
        assert!(harness.query("#scr-stale-sb-y").is_none());

        // Flush pending next_frame().await -> must not panic or write stale corner width
        advance_frame_and_pump(&mut harness, 0.02);
        let corner_w: f64 = harness
            .attr("#scr-stale-probe", "data-corner-w")
            .unwrap_or_default()
            .parse()
            .unwrap_or(-1.0);
        assert_eq!(
            corner_w, 0.0,
            "FM-W2-SCR: unmounting scrollbar before next_frame must cancel stale corner write without panic"
        );
    }
}

#[component]
fn HoverDragRtlScenario() -> Element {
    rsx! {
        div {
            style: "width: 500px; height: 400px; padding: 20px;",
            ScrollAreaRoot {
                id: "scr-hd-root",
                r#type: ScrollAreaType::Hover,
                dir: Direction::Rtl,
                scroll_hide_delay: 10,
                style: "width: 200px; height: 200px;",
                ScrollMetricsProbe { id: "scr-hd-probe".to_string() }
                ScrollAreaViewport {
                    id: "scr-hd-vp",
                    style: "width: 200px; height: 200px;",
                    ScrollAreaContent {
                        div {
                            style: "width: 180px; height: 1000px;",
                            "RTL tall scrollable content"
                        }
                    }
                }
                ScrollAreaScrollbar {
                    id: "scr-hd-sb-y",
                    orientation: Orientation::Vertical,
                    style: "width: 16px; height: 200px;",
                    ScrollAreaThumb {
                        id: "scr-hd-th-y",
                        style: "background-color: #888;",
                    }
                }
            }
        }
    }
}

#[test]
fn test_native_scroll_area_hover_drag_outside_bounds_and_rtl_vertical_drag() {
    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut harness = mount_native_scenario(HoverDragRtlScenario);
    advance_frame_and_pump(&mut harness, 0.02);
    advance_frame_and_pump(&mut harness, 0.02);

    // Hover mode starts hidden before pointer enters root.
    assert!(
        harness.query("#scr-hd-sb-y").is_none(),
        "P3-DEC-02a: Hover scrollbar must start hidden before pointerenter"
    );

    // Enter root to show vertical scrollbar.
    let root_rect = harness.layout_rect("#scr-hd-root");
    harness.dispatch(UiEvent::untimed(
        blitz_traits::events::UiEventData::PointerMove(make_mouse_pointer_event(
            root_rect.x + root_rect.width * 0.5,
            root_rect.y + root_rect.height * 0.5,
            MouseEventButton::Main,
            MouseEventButtons::empty(),
        )),
    ));
    drain_polls_and_resolve(&mut harness);
    advance_frame_and_pump(&mut harness, 0.02);
    advance_frame_and_pump(&mut harness, 0.02);

    assert!(
        harness.query("#scr-hd-sb-y").is_some(),
        "P3-DEC-02a: pointerenter on Hover ScrollAreaRoot must mount scrollbar"
    );
    assert!(
        harness.query("#scr-hd-th-y").is_some(),
        "P3-DEC-02a: overflowing vertical scrollbar must mount thumb"
    );

    let sb_rect = harness.layout_rect("#scr-hd-sb-y");
    let (thumb_x, thumb_y) = harness.center_of("#scr-hd-th-y");

    // Press primary mouse button on thumb.
    harness.dispatch(UiEvent::untimed(
        blitz_traits::events::UiEventData::PointerDown(make_mouse_pointer_event(
            thumb_x,
            thumb_y,
            MouseEventButton::Main,
            MouseEventButtons::Primary,
        )),
    ));
    drain_polls_and_resolve(&mut harness);

    // Drag far outside the ScrollAreaRoot horizontally while moving vertically down.
    let outside_x = root_rect.x + root_rect.width + 80.0;
    let drag_y = sb_rect.y + sb_rect.height * 0.75;
    harness.dispatch(UiEvent::untimed(
        blitz_traits::events::UiEventData::PointerMove(make_mouse_pointer_event(
            outside_x,
            drag_y,
            MouseEventButton::Main,
            MouseEventButtons::Primary,
        )),
    ));
    drain_polls_and_resolve(&mut harness);

    // Wait past scroll_hide_delay (10ms): scrollbar MUST stay mounted while dragging.
    std::thread::sleep(std::time::Duration::from_millis(30));
    advance_frame_and_pump(&mut harness, 0.02);
    advance_frame_and_pump(&mut harness, 0.02);
    assert!(
        harness.query("#scr-hd-sb-y").is_some(),
        "P3-DEC-02a: Hover onpointerleave must NOT hide/unmount scrollbar while is_dragging"
    );

    // Document pointer stream must update vertical scrollTop positively even in dir=rtl.
    let scroll_top_after_drag: f64 = harness
        .attr("#scr-hd-probe", "data-scroll-top")
        .unwrap_or_default()
        .parse()
        .unwrap_or(-1.0);
    assert!(
        scroll_top_after_drag > 100.0,
        "P3-DEC-02a: dragging vertical thumb outside bounds in RTL must scroll positively, got scroll_top={scroll_top_after_drag}"
    );

    // Release pointer outside root: document pointerup observer ends drag and arms hover hide.
    harness.dispatch(UiEvent::untimed(
        blitz_traits::events::UiEventData::PointerUp(make_mouse_pointer_event(
            outside_x,
            drag_y,
            MouseEventButton::Main,
            MouseEventButtons::empty(),
        )),
    ));
    drain_polls_and_resolve(&mut harness);

    std::thread::sleep(std::time::Duration::from_millis(30));
    advance_frame_and_pump(&mut harness, 0.02);
    advance_frame_and_pump(&mut harness, 0.02);
    assert!(
        harness.query("#scr-hd-sb-y").is_none(),
        "P3-DEC-02a: releasing drag outside Hover root must hide/unmount scrollbar after scroll_hide_delay"
    );
}

#[component]
fn Wave5bParityScenario() -> Element {
    rsx! {
        div {
            style: "width: 400px; height: 400px; padding: 10px;",
            ScrollAreaRoot {
                id: "w5b-root",
                r#type: ScrollAreaType::Auto,
                overflow_edge_threshold: OverflowEdgeThreshold::all(20.0),
                style: "width: 200px; height: 200px;",
                ScrollAreaViewport {
                    id: "w5b-vp",
                    style: "width: 200px; height: 200px;",
                    ScrollAreaContent {
                        id: "w5b-content",
                        div {
                            style: "width: 180px; height: 1000px;",
                            "Wave 5B tall content"
                        }
                    }
                }
                // Omit `orientation` to verify default Orientation::Vertical
                ScrollAreaScrollbar {
                    id: "w5b-sb-y",
                    keep_mounted: true,
                    style: "width: 12px; height: 200px;",
                    ScrollAreaThumb {
                        id: "w5b-th-y",
                        style: "background-color: #666;",
                    }
                }
            }
        }
    }
}

#[test]
fn test_native_scroll_area_wave5b_base_ui_parity_attrs_styles_and_defaults() {
    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut harness = mount_native_scenario(Wave5bParityScenario);
    advance_frame_and_pump(&mut harness, 0.02);
    advance_frame_and_pump(&mut harness, 0.02);

    // Default orientation is Vertical
    assert_eq!(
        harness.attr("#w5b-sb-y", "data-orientation").as_deref(),
        Some("vertical")
    );
    assert_eq!(
        harness.attr("#w5b-th-y", "data-orientation").as_deref(),
        Some("vertical")
    );

    // Unprefixed CSS vars on Root, Scrollbar, Thumb + absence of pointer-events: auto;
    let root_style = harness.attr("#w5b-root", "style").unwrap_or_default();
    assert!(
        root_style.contains("--scroll-area-corner-width:")
            && root_style.contains("--scroll-area-corner-height:"),
        "Root must emit unprefixed --scroll-area-corner-* CSS vars, got: {root_style}"
    );

    let sb_style = harness.attr("#w5b-sb-y", "style").unwrap_or_default();
    assert!(
        !sb_style.contains("pointer-events: auto;"),
        "Scrollbar must not emit inline pointer-events: auto;, got: {sb_style}"
    );
    assert!(
        sb_style.contains("touch-action: none;") && sb_style.contains("user-select: none;"),
        "Scrollbar must emit touch-action: none; user-select: none;, got: {sb_style}"
    );
    assert!(
        sb_style.contains("--scroll-area-thumb-height:"),
        "Vertical scrollbar must emit --scroll-area-thumb-height, got: {sb_style}"
    );

    let th_style = harness.attr("#w5b-th-y", "style").unwrap_or_default();
    assert!(
        th_style.contains("var(--scroll-area-thumb-height,"),
        "Vertical thumb must read --scroll-area-thumb-height first, got: {th_style}"
    );

    // Overflow edge attributes on Root, Viewport, Content, Scrollbar (at top: y_end present, y_start absent)
    for sel in ["#w5b-root", "#w5b-vp", "#w5b-content", "#w5b-sb-y"] {
        assert_eq!(
            harness.attr(sel, "data-has-overflow-y").as_deref(),
            Some(""),
            "{sel} must emit data-has-overflow-y"
        );
        assert_eq!(
            harness.attr(sel, "data-overflow-y-end").as_deref(),
            Some(""),
            "{sel} must emit data-overflow-y-end at scrollTop=0"
        );
        assert!(
            harness.attr(sel, "data-overflow-y-start").is_none(),
            "{sel} must not emit data-overflow-y-start at scrollTop=0"
        );
    }
    assert_eq!(
        harness.attr("#w5b-vp", "tabindex").as_deref(),
        Some("0"),
        "Overflowing viewport must keep tabindex=0"
    );

    // Pointer enter on Root sets data-hovering on Scrollbar even in Auto mode
    let root_rect = harness.layout_rect("#w5b-root");
    harness.dispatch(UiEvent::untimed(
        blitz_traits::events::UiEventData::PointerMove(make_mouse_pointer_event(
            root_rect.x + root_rect.width * 0.5,
            root_rect.y + root_rect.height * 0.5,
            MouseEventButton::Main,
            MouseEventButtons::empty(),
        )),
    ));
    drain_polls_and_resolve(&mut harness);
    assert_eq!(
        harness.attr("#w5b-sb-y", "data-hovering").as_deref(),
        Some(""),
        "Scrollbar must emit data-hovering when pointer enters Root in Auto mode"
    );

    // Track click scrolls viewport past 20px threshold -> emits data-scrolling and data-overflow-y-start
    let sb_rect = harness.layout_rect("#w5b-sb-y");
    click_at_and_pump(
        &mut harness,
        sb_rect.x + sb_rect.width * 0.5,
        sb_rect.y + sb_rect.height * 0.5,
    );
    for sel in ["#w5b-root", "#w5b-vp", "#w5b-content", "#w5b-sb-y", "#w5b-th-y"] {
        assert_eq!(
            harness.attr(sel, "data-scrolling").as_deref(),
            Some(""),
            "{sel} must emit data-scrolling after vertical scroll"
        );
    }
    for sel in ["#w5b-root", "#w5b-vp", "#w5b-content", "#w5b-sb-y"] {
        assert_eq!(
            harness.attr(sel, "data-overflow-y-start").as_deref(),
            Some(""),
            "{sel} must emit data-overflow-y-start after scrolling past threshold"
        );
    }
}

#[component]
fn KeepMountedAndNoOverflowScenario() -> Element {
    rsx! {
        ScrollAreaRoot {
            id: "w5b-km-root",
            r#type: ScrollAreaType::Hover,
            style: "width: 200px; height: 200px;",
            ScrollAreaViewport {
                id: "w5b-km-vp",
                style: "width: 200px; height: 200px;",
                ScrollAreaContent {
                    div {
                        style: "width: 100px; height: 100px;",
                        "Small non-overflowing content"
                    }
                }
            }
            ScrollAreaScrollbar {
                id: "w5b-km-sb-y",
                keep_mounted: true,
                style: "width: 12px; height: 200px;",
                ScrollAreaThumb { id: "w5b-km-th-y" }
            }
        }
    }
}

#[test]
fn test_native_scroll_area_keep_mounted_and_non_overflowing_tabindex() {
    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut harness = mount_native_scenario(KeepMountedAndNoOverflowScenario);
    advance_frame_and_pump(&mut harness, 0.02);
    advance_frame_and_pump(&mut harness, 0.02);

    assert!(
        harness.query("#w5b-km-sb-y").is_some(),
        "keep_mounted: true must keep scrollbar mounted even when hidden"
    );
    assert_eq!(
        harness.attr("#w5b-km-sb-y", "data-state").as_deref(),
        Some("hidden")
    );
    assert_eq!(
        harness.attr("#w5b-km-vp", "tabindex").as_deref(),
        Some("-1"),
        "Measured non-overflowing viewport must set tabindex=-1"
    );
}

#[test]
fn test_native_scroll_area_implicit_content_default_disabled_and_opt_in_false() {
    #[component]
    fn ImplicitContentDefaultScenario() -> Element {
        rsx! {
            div {
                ScrollAreaRoot {
                    id: "t2-sa-default-root",
                    style: "width: 200px; height: 200px;",
                    ScrollAreaViewport {
                        id: "t2-sa-default-vp",
                        style: "width: 200px; height: 200px;",
                        div { id: "t2-sa-default-child", "Direct child without implicit content" }
                    }
                }
                ScrollAreaRoot {
                    id: "t2-sa-optin-root",
                    style: "width: 200px; height: 200px;",
                    ScrollAreaViewport {
                        id: "t2-sa-optin-vp",
                        disable_implicit_content_element: false,
                        style: "width: 200px; height: 200px;",
                        div { id: "t2-sa-optin-child", "Wrapped by implicit content" }
                    }
                }
            }
        }
    }

    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let harness = mount_native_scenario(ImplicitContentDefaultScenario);
    assert_eq!(ScrollAreaType::default(), ScrollAreaType::Auto);
    assert!(
        harness
            .query("#t2-sa-default-vp [data-monoxus-scroll-area-content]")
            .is_none(),
        "Default ScrollAreaViewport (disable_implicit_content_element omitted) must not mount implicit ScrollAreaContent"
    );
    assert!(
        harness
            .query("#t2-sa-optin-vp [data-monoxus-scroll-area-content]")
            .is_some(),
        "ScrollAreaViewport with disable_implicit_content_element: false must mount implicit ScrollAreaContent"
    );
}
