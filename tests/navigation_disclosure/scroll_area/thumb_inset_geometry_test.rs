use dioxus::prelude::*;
use monoxus::foundation::shared::{Direction, Orientation};
use monoxus_dom_foundation::foundation::browser::{
    get_element_client_rect, set_element_scroll_position,
};
use monoxus_dom_navigation::scroll_area::*;

use crate::common::native_fixture::*;

#[component]
fn ScrollbarSizesProbe(id: String) -> Element {
    let sb = use_context::<ScrollbarContext>();
    let sizes = sb.sizes();
    let thumb_size = get_thumb_size(sizes);
    let thumb_id = sb.thumb_id.read().clone();
    let thumb_rev = *sb.thumb_mount_rev.read();
    rsx! {
        div {
            id: "{id}",
            style: "display: none;",
            "data-scrollbar-size": "{sizes.scrollbar_size}",
            "data-padding-start": "{sizes.padding.start}",
            "data-padding-end": "{sizes.padding.end}",
            "data-content": "{sizes.content}",
            "data-viewport": "{sizes.viewport}",
            "data-thumb-size": "{thumb_size}",
            "data-thumb-id": "{thumb_id}",
            "data-thumb-rev": "{thumb_rev}",
        }
    }
}

fn parse_attr_f64(harness: &blitz_test_harness::Harness<dioxus_native_dom::DioxusDocument>, sel: &str, name: &str) -> f64 {
    harness
        .attr(sel, name)
        .unwrap_or_else(|| panic!("missing attribute {name} on {sel}"))
        .parse::<f64>()
        .unwrap_or_else(|e| panic!("failed to parse {name} on {sel}: {e}"))
}

fn parse_translate3d_xy(style: &str) -> (f64, f64) {
    let marker = "translate3d(";
    let start = style
        .find(marker)
        .unwrap_or_else(|| panic!("missing translate3d in style: {style}"))
        + marker.len();
    let end = style[start..]
        .find(')')
        .unwrap_or_else(|| panic!("unterminated translate3d in style: {style}"))
        + start;
    let parts: Vec<&str> = style[start..end].split(',').map(str::trim).collect();
    assert_eq!(parts.len(), 3, "unexpected translate3d args: {parts:?}");
    let parse_px = |raw: &str| {
        raw.trim_end_matches("px")
            .trim()
            .parse::<f64>()
            .unwrap_or_else(|e| panic!("invalid translate3d component {raw:?}: {e}"))
    };
    (parse_px(parts[0]), parse_px(parts[1]))
}

#[component]
fn VerticalInsetScenario() -> Element {
    rsx! {
        ScrollAreaRoot {
            id: "sa-v-inset-root",
            r#type: ScrollAreaType::Always,
            style: "width: 240px; height: 136px; box-sizing: border-box;",
            ScrollAreaViewport {
                id: "sa-v-inset-vp",
                style: "width: 240px; height: 136px; box-sizing: border-box;",
                ScrollAreaContent {
                    div {
                        style: "width: 220px; height: 680px;",
                        "Tall vertical content"
                    }
                }
            }
            ScrollAreaScrollbar {
                id: "sa-v-inset-sb",
                orientation: Orientation::Vertical,
                style: "box-sizing: border-box; width: 10px; padding: 2px; border-top: 1px solid transparent; border-bottom: 3px solid transparent;",
                ScrollbarSizesProbe { id: "sa-v-inset-probe".to_string() }
                ScrollAreaThumb {
                    id: "sa-v-inset-th",
                    style: "margin-top: 1px; margin-bottom: 2px;",
                }
            }
        }
    }
}

#[test]
fn test_native_scroll_area_vertical_insets_prevent_bottom_protrusion_at_max_scroll() {
    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut harness = mount_native_scenario(VerticalInsetScenario);
    advance_frame_and_pump(&mut harness, 0.02);
    advance_frame_and_pump(&mut harness, 0.02);

    // Expected physical vertical insets:
    // start = border_top(1) + padding_top(2) + margin_top(1) = 4.0
    // end   = border_bottom(3) + padding_bottom(2) + margin_bottom(2) = 7.0
    let sb_size = parse_attr_f64(&harness, "#sa-v-inset-probe", "data-scrollbar-size");
    let pad_start = parse_attr_f64(&harness, "#sa-v-inset-probe", "data-padding-start");
    let pad_end = parse_attr_f64(&harness, "#sa-v-inset-probe", "data-padding-end");
    let thumb_size = parse_attr_f64(&harness, "#sa-v-inset-probe", "data-thumb-size");

    assert!(
        (sb_size - 136.0).abs() <= 0.5,
        "expected vertical scrollbar track size ~136px, got {sb_size}"
    );
    assert!(
        (pad_start - 4.0).abs() <= 0.01,
        "expected vertical padding.start == 4.0 (1+2+1), got {pad_start}"
    );
    assert!(
        (pad_end - 7.0).abs() <= 0.01,
        "expected vertical padding.end == 7.0 (3+2+2), got {pad_end}"
    );

    // Scroll viewport to max bottom scroll
    assert!(set_element_scroll_position("sa-v-inset-vp", 0.0, 1000.0));
    drain_polls_and_resolve(&mut harness);
    advance_frame_and_pump(&mut harness, 0.02);
    drain_polls_and_resolve(&mut harness);

    let th_style = harness.attr("#sa-v-inset-th", "style").unwrap_or_default();
    let (_, translate_y) = parse_translate3d_xy(&th_style);

    assert!(
        pad_start + translate_y + thumb_size + pad_end <= sb_size + 0.5,
        "thumb exceeded track bounds: pad_start({pad_start}) + translate_y({translate_y}) + thumb_size({thumb_size}) + pad_end({pad_end}) > sb_size({sb_size})"
    );

    let track_rect = get_element_client_rect("sa-v-inset-sb").expect("track client rect");
    let thumb_rect = get_element_client_rect("sa-v-inset-th").expect("thumb client rect");
    let expected_max_bottom = track_rect.bottom() - pad_end;
    assert!(
        thumb_rect.bottom() <= expected_max_bottom + 0.5,
        "thumb bottom ({}) protruded past inner track bottom ({}) [track={track_rect:?}, thumb={thumb_rect:?}]",
        thumb_rect.bottom(),
        expected_max_bottom
    );
}

#[component]
fn VerticalP05StoryEquivalentScenario() -> Element {
    rsx! {
        ScrollAreaRoot {
            id: "sa-p05-root",
            r#type: ScrollAreaType::Always,
            style: "width: 384px; height: 136px; box-sizing: border-box;",
            ScrollAreaViewport {
                id: "sa-p05-vp",
                style: "width: 384px; height: 136px; box-sizing: border-box;",
                ScrollAreaContent {
                    div {
                        style: "width: 340px; height: 544px;",
                        "Story-equivalent p-0.5 scroll content"
                    }
                }
            }
            ScrollAreaScrollbar {
                id: "sa-p05-sb",
                orientation: Orientation::Vertical,
                style: "box-sizing: border-box; width: 8px; padding: 2px;",
                ScrollbarSizesProbe { id: "sa-p05-probe".to_string() }
                ScrollAreaThumb { id: "sa-p05-th" }
            }
        }
    }
}

#[test]
fn test_native_scroll_area_p05_vertical_zero_protrusion_at_max_scroll() {
    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut harness = mount_native_scenario(VerticalP05StoryEquivalentScenario);
    advance_frame_and_pump(&mut harness, 0.02);
    advance_frame_and_pump(&mut harness, 0.02);

    let sb_size = parse_attr_f64(&harness, "#sa-p05-probe", "data-scrollbar-size");
    let pad_start = parse_attr_f64(&harness, "#sa-p05-probe", "data-padding-start");
    let pad_end = parse_attr_f64(&harness, "#sa-p05-probe", "data-padding-end");
    let thumb_size = parse_attr_f64(&harness, "#sa-p05-probe", "data-thumb-size");

    assert!((sb_size - 136.0).abs() <= 0.5, "sb_size={sb_size}");
    assert!((pad_start - 2.0).abs() <= 0.01, "pad_start={pad_start}");
    assert!((pad_end - 2.0).abs() <= 0.01, "pad_end={pad_end}");

    assert!(set_element_scroll_position("sa-p05-vp", 0.0, 1000.0));
    drain_polls_and_resolve(&mut harness);
    advance_frame_and_pump(&mut harness, 0.02);
    drain_polls_and_resolve(&mut harness);

    let th_style = harness.attr("#sa-p05-th", "style").unwrap_or_default();
    let (_, translate_y) = parse_translate3d_xy(&th_style);

    assert!(
        translate_y + thumb_size + pad_end <= sb_size + 0.5,
        "p-0.5 thumb offset({translate_y}) + size({thumb_size}) + pad_end({pad_end}) > 136.0"
    );
    let track_rect = get_element_client_rect("sa-p05-sb").expect("track client rect");
    let thumb_rect = get_element_client_rect("sa-p05-th").expect("thumb client rect");
    assert!(
        thumb_rect.bottom() <= track_rect.bottom() - 2.0 + 0.5,
        "p-0.5 live thumb bottom ({}) protruded past track bottom - 2.0 ({}) [track={track_rect:?}, thumb={thumb_rect:?}]",
        thumb_rect.bottom(),
        track_rect.bottom() - 2.0
    );
}

#[component]
fn HorizontalAsymmetricInsetScenario() -> Element {
    rsx! {
        ScrollAreaRoot {
            id: "sa-h-inset-root",
            r#type: ScrollAreaType::Always,
            style: "width: 200px; height: 120px; box-sizing: border-box;",
            ScrollAreaViewport {
                id: "sa-h-inset-vp",
                style: "width: 200px; height: 120px; box-sizing: border-box;",
                ScrollAreaContent {
                    div {
                        style: "width: 800px; height: 100px;",
                        "Wide horizontal content"
                    }
                }
            }
            ScrollAreaScrollbar {
                id: "sa-h-inset-sb",
                orientation: Orientation::Horizontal,
                style: "box-sizing: border-box; height: 12px; padding-left: 3px; padding-right: 5px; border-left: 2px solid transparent; border-right: 4px solid transparent;",
                ScrollbarSizesProbe { id: "sa-h-inset-probe".to_string() }
                ScrollAreaThumb {
                    id: "sa-h-inset-th",
                    style: "margin-left: 1px; margin-right: 2px;",
                }
            }
        }
    }
}

#[test]
fn test_native_scroll_area_horizontal_asymmetric_insets_stay_within_inner_track_bounds() {
    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut harness = mount_native_scenario(HorizontalAsymmetricInsetScenario);
    advance_frame_and_pump(&mut harness, 0.02);
    advance_frame_and_pump(&mut harness, 0.02);

    // Expected physical horizontal insets:
    // start (left)  = border_left(2) + padding_left(3) + margin_left(1) = 6.0
    // end   (right) = border_right(4) + padding_right(5) + margin_right(2) = 11.0
    let sb_size = parse_attr_f64(&harness, "#sa-h-inset-probe", "data-scrollbar-size");
    let pad_start = parse_attr_f64(&harness, "#sa-h-inset-probe", "data-padding-start");
    let pad_end = parse_attr_f64(&harness, "#sa-h-inset-probe", "data-padding-end");
    let thumb_size = parse_attr_f64(&harness, "#sa-h-inset-probe", "data-thumb-size");

    assert!((sb_size - 200.0).abs() <= 0.5, "sb_size={sb_size}");
    assert!((pad_start - 6.0).abs() <= 0.01, "pad_start={pad_start}");
    assert!((pad_end - 11.0).abs() <= 0.01, "pad_end={pad_end}");

    assert!(set_element_scroll_position("sa-h-inset-vp", 1000.0, 0.0));
    drain_polls_and_resolve(&mut harness);
    advance_frame_and_pump(&mut harness, 0.02);
    drain_polls_and_resolve(&mut harness);

    let th_style = harness.attr("#sa-h-inset-th", "style").unwrap_or_default();
    let (translate_x, _) = parse_translate3d_xy(&th_style);

    assert!(
        pad_start + translate_x + thumb_size + pad_end <= sb_size + 0.5,
        "horizontal thumb exceeded track bounds: pad_start({pad_start}) + translate_x({translate_x}) + thumb_size({thumb_size}) + pad_end({pad_end}) > sb_size({sb_size})"
    );
    let track_rect = get_element_client_rect("sa-h-inset-sb").expect("horizontal track rect");
    let thumb_rect = get_element_client_rect("sa-h-inset-th").expect("horizontal thumb rect");
    let expected_max_right = track_rect.right() - pad_end;
    assert!(
        thumb_rect.right() <= expected_max_right + 0.5,
        "horizontal thumb right ({}) protruded past inner track right ({}) [track={track_rect:?}, thumb={thumb_rect:?}]",
        thumb_rect.right(),
        expected_max_right
    );
}

#[component]
fn RtlInsetScenario() -> Element {
    rsx! {
        ScrollAreaRoot {
            id: "sa-rtl-inset-root",
            r#type: ScrollAreaType::Always,
            dir: Direction::Rtl,
            style: "width: 200px; height: 150px; box-sizing: border-box;",
            ScrollAreaViewport {
                id: "sa-rtl-inset-vp",
                style: "width: 200px; height: 150px; box-sizing: border-box;",
                ScrollAreaContent {
                    div {
                        style: "width: 600px; height: 600px;",
                        "RTL both-axis overflowing content"
                    }
                }
            }
            ScrollAreaScrollbar {
                id: "sa-rtl-sb-y",
                orientation: Orientation::Vertical,
                style: "box-sizing: border-box; width: 10px; padding-top: 2px; padding-bottom: 4px;",
                ScrollbarSizesProbe { id: "sa-rtl-probe-y".to_string() }
                ScrollAreaThumb {
                    id: "sa-rtl-th-y",
                    style: "margin-top: 1px; margin-bottom: 3px;",
                }
            }
            ScrollAreaScrollbar {
                id: "sa-rtl-sb-x",
                orientation: Orientation::Horizontal,
                style: "box-sizing: border-box; height: 10px; padding-left: 3px; padding-right: 6px; border-left: 1px solid transparent; border-right: 2px solid transparent;",
                ScrollbarSizesProbe { id: "sa-rtl-probe-x".to_string() }
                ScrollAreaThumb {
                    id: "sa-rtl-th-x",
                    style: "margin-left: 2px; margin-right: 1px;",
                }
            }
        }
    }
}

#[test]
fn test_native_scroll_area_rtl_uses_physical_insets_on_both_axes() {
    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut harness = mount_native_scenario(RtlInsetScenario);
    advance_frame_and_pump(&mut harness, 0.02);
    advance_frame_and_pump(&mut harness, 0.02);
    drain_polls_and_resolve(&mut harness);

    // Vertical in RTL: physical top (2+1=3), physical bottom (4+3=7)
    let y_pad_start = parse_attr_f64(&harness, "#sa-rtl-probe-y", "data-padding-start");
    let y_pad_end = parse_attr_f64(&harness, "#sa-rtl-probe-y", "data-padding-end");
    let y_sb_size = parse_attr_f64(&harness, "#sa-rtl-probe-y", "data-scrollbar-size");
    let y_thumb_size = parse_attr_f64(&harness, "#sa-rtl-probe-y", "data-thumb-size");
    assert!((y_pad_start - 3.0).abs() <= 0.01, "y_pad_start={y_pad_start}");
    assert!((y_pad_end - 7.0).abs() <= 0.01, "y_pad_end={y_pad_end}");

    // Horizontal in RTL: ALWAYS physical left (1+3+2=6) and physical right (2+6+1=9)
    let x_pad_start = parse_attr_f64(&harness, "#sa-rtl-probe-x", "data-padding-start");
    let x_pad_end = parse_attr_f64(&harness, "#sa-rtl-probe-x", "data-padding-end");
    let x_sb_size = parse_attr_f64(&harness, "#sa-rtl-probe-x", "data-scrollbar-size");
    let x_thumb_size = parse_attr_f64(&harness, "#sa-rtl-probe-x", "data-thumb-size");
    let x_content = parse_attr_f64(&harness, "#sa-rtl-probe-x", "data-content");
    let x_viewport = parse_attr_f64(&harness, "#sa-rtl-probe-x", "data-viewport");
    let sb_x_insets = monoxus_dom_foundation::foundation::browser::get_element_computed_box_insets("sa-rtl-sb-x");
    let th_x_insets = monoxus_dom_foundation::foundation::browser::get_element_computed_box_insets("sa-rtl-th-x");
    let th_x_mounted = harness.query("#sa-rtl-th-x").is_some();
    let probe_tid = harness.attr("#sa-rtl-probe-x", "data-thumb-id");
    let probe_rev = harness.attr("#sa-rtl-probe-x", "data-thumb-rev");
    assert!(
        (x_pad_start - 6.0).abs() <= 0.01,
        "x_pad_start={x_pad_start}, x_pad_end={x_pad_end}, x_content={x_content}, x_viewport={x_viewport}, th_x_mounted={th_x_mounted}, probe_tid={probe_tid:?}, probe_rev={probe_rev:?}, sb_x_insets={sb_x_insets:?}, th_x_insets={th_x_insets:?}"
    );
    assert!((x_pad_end - 9.0).abs() <= 0.01, "x_pad_end={x_pad_end}");

    // Max vertical scroll in RTL stays inside physical bottom bound
    assert!(set_element_scroll_position("sa-rtl-inset-vp", 0.0, 1000.0));
    drain_polls_and_resolve(&mut harness);
    advance_frame_and_pump(&mut harness, 0.02);
    drain_polls_and_resolve(&mut harness);

    let y_style = harness.attr("#sa-rtl-th-y", "style").unwrap_or_default();
    let (_, y_translate) = parse_translate3d_xy(&y_style);
    assert!(
        y_translate >= 0.0 && y_pad_start + y_translate + y_thumb_size + y_pad_end <= y_sb_size + 0.5,
        "RTL vertical thumb out of bounds: y_translate={y_translate}, y_thumb_size={y_thumb_size}, y_sb_size={y_sb_size}"
    );
    let y_track_rect = get_element_client_rect("sa-rtl-sb-y").expect("rtl y track rect");
    let y_thumb_rect = get_element_client_rect("sa-rtl-th-y").expect("rtl y thumb rect");
    assert!(
        y_thumb_rect.bottom() <= y_track_rect.bottom() - y_pad_end + 0.5,
        "RTL vertical thumb protruded: bottom={} > {}",
        y_thumb_rect.bottom(),
        y_track_rect.bottom() - y_pad_end
    );

    // RTL horizontal thumb math stays within usable track (x_sb_size - x_pad_start - x_pad_end)
    let rtl_sizes = ScrollAreaSizes::new(600.0, 200.0, x_sb_size, ScrollbarPadding::new(x_pad_start, x_pad_end));
    let rtl_max_offset = get_thumb_offset_from_scroll_for_orientation(
        -400.0,
        rtl_sizes,
        Orientation::Horizontal,
        Direction::Rtl,
    );
    assert!(
        rtl_max_offset <= 0.0
            && rtl_max_offset.abs() + x_thumb_size + x_pad_start + x_pad_end <= x_sb_size + 0.5,
        "RTL horizontal thumb offset exceeded usable track: rtl_max_offset={rtl_max_offset}, x_thumb_size={x_thumb_size}, x_sb_size={x_sb_size}"
    );
}

#[component]
fn DelayedThumbMountScenario() -> Element {
    let mut show_thumb = use_signal(|| false);

    rsx! {
        div {
            button {
                id: "sa-delay-mount-thumb",
                r#type: "button",
                style: "width: 100px; height: 24px;",
                onclick: move |_| show_thumb.set(true),
                "Mount Thumb"
            }
            ScrollAreaRoot {
                id: "sa-delay-root",
                r#type: ScrollAreaType::Always,
                style: "width: 200px; height: 140px; box-sizing: border-box;",
                ScrollAreaViewport {
                    id: "sa-delay-vp",
                    style: "width: 200px; height: 140px; box-sizing: border-box;",
                    ScrollAreaContent {
                        div {
                            style: "width: 180px; height: 560px;",
                            "Delayed thumb mount content"
                        }
                    }
                }
                ScrollAreaScrollbar {
                    id: "sa-delay-sb",
                    orientation: Orientation::Vertical,
                    style: "box-sizing: border-box; width: 10px; padding: 2px;",
                    ScrollbarSizesProbe { id: "sa-delay-probe".to_string() }
                    if show_thumb() {
                        ScrollAreaThumb {
                            id: "sa-delay-th",
                            style: "margin-top: 3px; margin-bottom: 5px;",
                        }
                    }
                }
            }
        }
    }
}

#[test]
fn test_native_scroll_area_remeasures_padding_after_thumb_mount() {
    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut harness = mount_native_scenario(DelayedThumbMountScenario);
    advance_frame_and_pump(&mut harness, 0.02);
    advance_frame_and_pump(&mut harness, 0.02);

    // Before thumb mounts: only scrollbar padding (2px / 2px)
    let start_before = parse_attr_f64(&harness, "#sa-delay-probe", "data-padding-start");
    let end_before = parse_attr_f64(&harness, "#sa-delay-probe", "data-padding-end");
    assert!(
        (start_before - 2.0).abs() <= 0.01 && (end_before - 2.0).abs() <= 0.01,
        "before thumb mount expected (2.0, 2.0), got ({start_before}, {end_before})"
    );

    // Mount thumb dynamically -> thumb onmounted bumps thumb_mount_rev -> padding includes thumb margin (2+3=5, 2+5=7)
    click_and_pump(&mut harness, "#sa-delay-mount-thumb");
    advance_frame_and_pump(&mut harness, 0.02);
    advance_frame_and_pump(&mut harness, 0.02);

    let start_after = parse_attr_f64(&harness, "#sa-delay-probe", "data-padding-start");
    let end_after = parse_attr_f64(&harness, "#sa-delay-probe", "data-padding-end");
    assert!(
        (start_after - 5.0).abs() <= 0.01 && (end_after - 7.0).abs() <= 0.01,
        "after thumb mount expected (5.0, 7.0), got ({start_after}, {end_after})"
    );
}
