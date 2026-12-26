#![allow(unused_imports, dead_code)]

use blitz_traits::events::{BlitzPointerEvent, BlitzPointerId, BlitzWheelDelta, BlitzWheelEvent, BlitzWheelPhase, BlitzWheelSource, MouseEventButton, MouseEventButtons, Point, PointerCoords, PointerDetails, UiEvent};
use crate::common::native_fixture::*;
use crate::playground_fixtures::playground_select;
use dioxus::prelude::*;
use keyboard_types::{Code, Key, Modifiers, NamedKey};

use super::fixtures::native_helpers::*;

#[test]
fn test_native_select_wheel_scroll_alignment() {
    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());

    #[component]
    fn ScrollTestContainer() -> Element {
        rsx! {
            div {
                id: "scroll-container",
                style: "width: 500px; height: 350px; overflow-y: auto; padding: 20px;",
                div {
                    style: "height: 80px;",
                    "Top spacer"
                }
                playground_select::BasicFruitSelectSection {}
                div {
                    style: "height: 800px;",
                    "Bottom spacer"
                }
            }
        }
    }

    let mut harness = mount_native_scenario(ScrollTestContainer);

    // Initial state: trigger collapsed
    assert_eq!(
        harness.attr("#select-trigger", "aria-expanded").as_deref(),
        Some("false"),
        "Select trigger should initially be collapsed"
    );

    // Click trigger to open dropdown
    click_and_pump(&mut harness, "#select-trigger");
    advance_frame_and_pump(&mut harness, 0.02);
    advance_frame_and_pump(&mut harness, 0.02);

    assert_eq!(
        harness.attr("#select-trigger", "aria-expanded").as_deref(),
        Some("true"),
        "Select trigger should be expanded"
    );
    assert!(
        harness.query("#select-content").is_some(),
        "Select content should be mounted"
    );

    let initial_trigger_rect = harness.layout_rect("#select-trigger");
    let initial_content_rect = harness.layout_rect("#select-content");
    let initial_gap =
        initial_content_rect.y - (initial_trigger_rect.y + initial_trigger_rect.height);
    assert!(
        (initial_gap - 4.0).abs() <= 1.0,
        "Initial gap between trigger bottom and content top should be ~4.0px, got {initial_gap}"
    );

    // Dispatch mouse wheel scroll down by 50px on the scroll container
    wheel_at_and_pump(&mut harness, 200.0, 150.0, 0.0, -50.0);

    // Re-verify layout rects after scroll
    let scrolled_trigger_rect = harness.layout_rect("#select-trigger");
    let scrolled_content_rect = harness.layout_rect("#select-content");

    // Non-vacuous check: Trigger must have moved upward under wheel scroll down
    assert!(
        scrolled_trigger_rect.y < initial_trigger_rect.y - 40.0,
        "Trigger must have moved upward under wheel scroll down (initial y={}, scrolled y={})",
        initial_trigger_rect.y,
        scrolled_trigger_rect.y
    );

    // Verify container scroll offset updated directly on the overflow ancestor node
    let container_node = harness.node("#scroll-container");
    let container_scroll_y = harness
        .base()
        .get_node(container_node)
        .unwrap()
        .scroll_offset()
        .y;
    assert_eq!(
        container_scroll_y, 50.0,
        "Container scroll offset must be 50.0px after wheel scroll"
    );

    // Content must have repositioned upward to follow the trigger
    assert!(
        scrolled_content_rect.y < initial_content_rect.y - 40.0,
        "Content must have repositioned upward to follow trigger under container scroll (initial y={}, scrolled y={})",
        initial_content_rect.y,
        scrolled_content_rect.y
    );

    let scrolled_gap =
        scrolled_content_rect.y - (scrolled_trigger_rect.y + scrolled_trigger_rect.height);
    assert!(
        (scrolled_gap - 4.0).abs() <= 1.0,
        "Scrolled gap between trigger bottom and content top should remain ~4.0px, got {scrolled_gap}"
    );
}

/// Select dismissal and wheel anchoring survive scrollable-item keyboard auto-scroll
///
/// Mounts the scrollable-viewport Select (Section 3) and the basic Select (Section 1)
/// inside an outer `overflow-y: auto` container. Verifies that:
/// 1. ArrowDown navigation scrolls the inner viewport (non-vacuous `scroll_item_within_container`)
///    without scrolling the outer container or root viewport.
/// 2. An outer wheel scroll moves the trigger while floating content stays anchored (gap preserved).
/// 3. Escape still dismisses and unmounts Section 3 afterwards.
/// 4. Section 1 opens independently and an outside click collapses it (no cross-component contagion).
#[test]
fn test_native_select_dismiss_and_wheel_anchor_survive_scrollable_item_autoscroll() {
    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());

    #[component]
    fn AutoscrollAnchorScenario() -> Element {
        rsx! {
            style { "{playground_select::SELECT_PLAYGROUND_CSS}" }
            div {
                id: "outside-target",
                style: "width: 600px; height: 40px; background: #eeeeee;",
                "Outside target"
            }
            div {
                id: "autoscroll-container",
                style: "width: 600px; height: 450px; overflow-y: auto; padding: 20px;",
                div { style: "height: 20px;", "Top spacer" }
                playground_select::ScrollableViewportSection {}
                playground_select::BasicFruitSelectSection {}
                div { style: "height: 800px;", "Bottom spacer" }
            }
        }
    }

    let mut harness = mount_native_scenario(AutoscrollAnchorScenario);

    let s3_trigger = ".select-trigger-scrollable";
    let s3_content = "[role='listbox']";
    let s3_viewport = "[id$='list']";
    let s1_trigger = "#select-trigger";
    let s1_content = "#select-content";

    // Initial state: both selects collapsed, no content mounted
    assert_eq!(
        harness.attr(s3_trigger, "aria-expanded").as_deref(),
        Some("false")
    );
    assert_eq!(
        harness.attr(s1_trigger, "aria-expanded").as_deref(),
        Some("false")
    );
    assert!(
        harness.query(s3_content).is_none(),
        "No listbox should be mounted initially"
    );

    // Open Section 3
    click_and_pump(&mut harness, s3_trigger);
    advance_frame_and_pump(&mut harness, 0.02);
    advance_frame_and_pump(&mut harness, 0.02);
    assert_eq!(
        harness.attr(s3_trigger, "aria-expanded").as_deref(),
        Some("true"),
        "Section 3 trigger should be expanded"
    );
    assert!(
        harness.query(s3_content).is_some(),
        "Section 3 content should be mounted"
    );

    // ArrowDown through the enabled items so the inner viewport auto-scrolls
    focus_node(&mut harness, s3_content);
    for _ in 0..6 {
        send_key_and_pump(
            &mut harness,
            Key::Named(NamedKey::ArrowDown),
            Code::ArrowDown,
        );
    }
    advance_frame_and_pump(&mut harness, 0.02);
    advance_frame_and_pump(&mut harness, 0.02);

    let viewport_node = harness.node(s3_viewport);
    let viewport_scroll_y = harness
        .base()
        .get_node(viewport_node)
        .expect("Scrollable viewport node should exist")
        .scroll_offset()
        .y;
    assert!(
        viewport_scroll_y > 0.0,
        "ArrowDown navigation must scroll the inner select viewport (scroll_y={viewport_scroll_y})"
    );

    let container_node = harness.node("#autoscroll-container");
    let container_scroll_before = harness
        .base()
        .get_node(container_node)
        .unwrap()
        .scroll_offset()
        .y;
    assert_eq!(
        container_scroll_before, 0.0,
        "Item auto-scroll must not scroll the outer container"
    );
    assert_eq!(
        harness.base().viewport_scroll().y,
        0.0,
        "Item auto-scroll must not scroll the root viewport"
    );
    assert_eq!(
        harness.attr(s3_trigger, "aria-expanded").as_deref(),
        Some("true"),
        "Section 3 must remain open after keyboard auto-scroll"
    );

    let initial_trigger_rect = harness.layout_rect(s3_trigger);
    let initial_content_rect = harness.layout_rect(s3_content);
    let initial_gap =
        initial_content_rect.y - (initial_trigger_rect.y + initial_trigger_rect.height);

    // Wheel over the outer container, away from the 280px-wide trigger/content column
    wheel_at_and_pump(&mut harness, 550.0, 150.0, 0.0, -50.0);

    let scrolled_trigger_rect = harness.layout_rect(s3_trigger);
    let scrolled_content_rect = harness.layout_rect(s3_content);
    assert!(
        scrolled_trigger_rect.y < initial_trigger_rect.y - 20.0,
        "Outer wheel scroll must move the trigger upward (initial y={}, scrolled y={})",
        initial_trigger_rect.y,
        scrolled_trigger_rect.y
    );
    let container_scroll_after = harness
        .base()
        .get_node(container_node)
        .unwrap()
        .scroll_offset()
        .y;
    assert!(
        container_scroll_after > 20.0,
        "Outer container scroll offset should advance, got {container_scroll_after}"
    );

    let scrolled_gap =
        scrolled_content_rect.y - (scrolled_trigger_rect.y + scrolled_trigger_rect.height);
    assert!(
        (scrolled_gap - initial_gap).abs() <= 2.0,
        "Content must stay anchored to trigger after outer scroll (initial gap={initial_gap}, scrolled gap={scrolled_gap})"
    );
    let trigger_delta = scrolled_trigger_rect.y - initial_trigger_rect.y;
    let content_delta = scrolled_content_rect.y - initial_content_rect.y;
    assert!(
        (trigger_delta - content_delta).abs() <= 2.0,
        "Content must move with trigger (trigger delta={trigger_delta}, content delta={content_delta})"
    );

    // Escape dismisses Section 3
    send_key_and_pump(&mut harness, Key::Named(NamedKey::Escape), Code::Escape);
    assert_eq!(
        harness.attr(s3_trigger, "aria-expanded").as_deref(),
        Some("false"),
        "Section 3 trigger should collapse on Escape after autoscroll and wheel"
    );
    advance_frame_and_pump(&mut harness, 0.25);
    assert!(
        harness.query(s3_content).is_none(),
        "Section 3 content should unmount after Escape"
    );

    // Section 1 opens independently, then collapses on outside click
    click_and_pump(&mut harness, s1_trigger);
    advance_frame_and_pump(&mut harness, 0.02);
    advance_frame_and_pump(&mut harness, 0.02);
    assert_eq!(
        harness.attr(s1_trigger, "aria-expanded").as_deref(),
        Some("true"),
        "Section 1 trigger should be expanded"
    );
    assert!(
        harness.query(s1_content).is_some(),
        "Section 1 content should be mounted"
    );
    assert_eq!(
        harness.attr(s3_trigger, "aria-expanded").as_deref(),
        Some("false"),
        "Section 3 must stay closed while Section 1 is open"
    );

    click_and_pump(&mut harness, "#outside-target");
    assert_eq!(
        harness.attr(s1_trigger, "aria-expanded").as_deref(),
        Some("false"),
        "Section 1 trigger should collapse on outside click"
    );
    advance_frame_and_pump(&mut harness, 0.25);
    assert!(
        harness.query(s1_content).is_none(),
        "Section 1 content should unmount after outside click"
    );
    assert_eq!(
        harness.attr(s3_trigger, "aria-expanded").as_deref(),
        Some("false"),
        "Section 3 must remain closed after Section 1 dismissal"
    );
}

/// Test 8: Select window/viewport scroll alignment (AC-2 Guard)
///
/// Verifies that when the window / viewport scrolls with the Select open,
/// the fixed content stays anchored to the in-flow trigger with constant side-offset gap (4.0px).
#[test]
fn test_native_select_window_viewport_scroll_alignment() {
    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());

    #[component]
    fn WindowScrollScenario() -> Element {
        rsx! {
            div {
                id: "window-scroll-root",
                style: "width: 800px; height: 1800px; padding: 30px;",
                div {
                    style: "height: 100px;",
                    "Window top spacer"
                }
                playground_select::BasicFruitSelectSection {}
                div {
                    style: "height: 1200px;",
                    "Window bottom spacer"
                }
            }
        }
    }

    let mut harness = mount_native_scenario(WindowScrollScenario);
    harness.set_viewport_size(800, 600);
    harness.pump();

    // Click trigger to open dropdown
    click_and_pump(&mut harness, "#select-trigger");
    advance_frame_and_pump(&mut harness, 0.02);
    advance_frame_and_pump(&mut harness, 0.02);

    assert_eq!(
        harness.attr("#select-trigger", "aria-expanded").as_deref(),
        Some("true"),
        "Select trigger should be expanded"
    );
    assert!(
        harness.query("#select-content").is_some(),
        "Select content should be mounted"
    );

    let parse_floating_y = |style: &str| -> Option<f32> {
        let marker = "--monoxus-select-floating-y:";
        let after = style.split(marker).nth(1)?;
        let token = after.split(';').next()?.trim();
        token.strip_suffix("px")?.trim().parse::<f32>().ok()
    };

    let initial_positioner_style = harness.attr("[id$='positioner']", "style").unwrap_or_default();
    let initial_floating_y = parse_floating_y(&initial_positioner_style).unwrap_or_else(|| {
        panic!("Missing --monoxus-select-floating-y before scroll: {initial_positioner_style}")
    });

    let initial_trigger_rect = harness.layout_rect("#select-trigger");
    let initial_content_rect = harness.layout_rect("#select-content");
    let initial_gap =
        initial_content_rect.y - (initial_trigger_rect.y + initial_trigger_rect.height);
    assert!(
        (initial_gap - 4.0).abs() <= 1.0,
        "Initial gap between trigger bottom and content top should be ~4.0px, got {initial_gap}"
    );

    // Dispatch window / viewport scroll down by 50px
    wheel_at_and_pump(&mut harness, 400.0, 300.0, 0.0, -50.0);

    let vp_scroll = harness.base().viewport_scroll();
    assert_eq!(
        vp_scroll.y, 50.0,
        "Viewport must have scrolled vertically by 50.0px"
    );

    let scrolled_trigger_rect = harness.layout_rect("#select-trigger");
    let scrolled_content_rect = harness.layout_rect("#select-content");

    // In viewport coordinates (what the user actually sees on screen):
    // 1. In-flow trigger moved upward relative to the viewport:
    let trigger_viewport_y = scrolled_trigger_rect.y - vp_scroll.y as f32;
    assert!(
        trigger_viewport_y < initial_trigger_rect.y - 40.0,
        "Trigger viewport y must have moved upward under window scroll (initial={}, viewport_y={})",
        initial_trigger_rect.y,
        trigger_viewport_y
    );

    // 2. Fixed positioner floating coordinate updated by -50.0px to stay anchored:
    let style = harness.attr("[id$='positioner']", "style").unwrap_or_default();
    let scrolled_floating_y = parse_floating_y(&style)
        .unwrap_or_else(|| panic!("Missing --monoxus-select-floating-y after scroll: {style}"));
    let floating_delta = scrolled_floating_y - initial_floating_y;
    assert!(
        (floating_delta + 50.0).abs() <= 0.05,
        "Content floating y variable must shift by -50.0px (before={initial_floating_y}, after={scrolled_floating_y}, delta={floating_delta}), style: {style}"
    );

    // 3. Maintained side-offset gap (~4.0px) in viewport coordinates:
    let viewport_gap = scrolled_floating_y - (trigger_viewport_y + scrolled_trigger_rect.height);
    assert!(
        (viewport_gap - 4.0).abs() <= 1.0,
        "Viewport gap between trigger bottom and content top must remain ~4.0px, got {viewport_gap}"
    );

    // 4. Maintained side-offset gap (~4.0px) in page coordinates:
    let page_gap =
        scrolled_content_rect.y - (scrolled_trigger_rect.y + scrolled_trigger_rect.height);
    assert!(
        (page_gap - 4.0).abs() <= 1.0,
        "Page gap between trigger bottom and content top under viewport scroll should remain ~4.0px, got {page_gap}"
    );
}
