#![allow(unused_imports, dead_code)]

use blitz_traits::events::{BlitzPointerEvent, BlitzPointerId, BlitzWheelDelta, BlitzWheelEvent, BlitzWheelPhase, BlitzWheelSource, MouseEventButton, MouseEventButtons, Point, PointerCoords, PointerDetails, UiEvent};
use crate::common::native_fixture::*;
use crate::playground_fixtures::playground_select;
use dioxus::prelude::*;
use keyboard_types::{Code, Key, Modifiers, NamedKey};

use super::fixtures::native_helpers::*;

#[test]
fn test_native_select_scrollable_viewport_keyboard_auto_scroll() {
    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut harness = mount_native_scenario(StyledScrollableViewportSection);

    focus_node(&mut harness, ".select-trigger-scrollable");
    send_key_and_pump(
        &mut harness,
        Key::Named(NamedKey::ArrowDown),
        Code::ArrowDown,
    );
    advance_frame_and_pump(&mut harness, 0.25);
    advance_frame_and_pump(&mut harness, 0.02);

    let viewport_selector = "[id$='list']";
    let viewport_rect = harness.layout_rect(viewport_selector);
    let viewport_node = harness.node(viewport_selector);
    assert!(
        viewport_rect.height <= 160.0,
        "Scrollable viewport height should be at most 160px, got {}",
        viewport_rect.height
    );

    focus_node(&mut harness, "[role='listbox']");
    assert_native_select_active_value(&harness, "argentina");

    for expected_value in ["canada", "denmark", "france", "germany", "japan", "korea"] {
        send_key_and_pump(
            &mut harness,
            Key::Named(NamedKey::ArrowDown),
            Code::ArrowDown,
        );
        assert_native_select_active_value(&harness, expected_value);
        assert_ne!(expected_value, "brazil");
        assert_ne!(expected_value, "egypt");
    }
    advance_frame_and_pump(&mut harness, 0.02);
    advance_frame_and_pump(&mut harness, 0.02);

    let viewport_scroll_y = harness
        .base()
        .get_node(viewport_node)
        .expect("Scrollable viewport node should exist")
        .scroll_offset()
        .y;
    assert!(
        viewport_scroll_y > 0.0,
        "Keyboard navigation to Korea should scroll the select viewport"
    );
    assert_eq!(
        harness.base().viewport_scroll().y,
        0.0,
        "Keyboard option scrolling must not scroll the root viewport"
    );

    let korea_rect = harness.layout_rect("[data-value='korea']");
    assert!(
        korea_rect.y >= viewport_rect.y - 1.0
            && korea_rect.y + korea_rect.height <= viewport_rect.y + viewport_rect.height + 1.0,
        "Korea rect {korea_rect:?} should be inside viewport {viewport_rect:?} within 1px"
    );

    send_key_and_pump(&mut harness, Key::Named(NamedKey::Home), Code::Home);
    advance_frame_and_pump(&mut harness, 0.02);
    advance_frame_and_pump(&mut harness, 0.02);
    assert_native_select_active_value(&harness, "argentina");

    let viewport_scroll_y = harness
        .base()
        .get_node(viewport_node)
        .expect("Scrollable viewport node should still exist")
        .scroll_offset()
        .y;
    assert!(
        viewport_scroll_y <= 1.0,
        "Home should restore viewport scroll to the top, got {viewport_scroll_y}"
    );

    let argentina_rect = harness.layout_rect("[data-value='argentina']");
    assert!(
        argentina_rect.y >= viewport_rect.y - 1.0
            && argentina_rect.y + argentina_rect.height
                <= viewport_rect.y + viewport_rect.height + 1.0,
        "Argentina rect {argentina_rect:?} should be inside viewport {viewport_rect:?} within 1px"
    );
}

/// Manual wheel scrolling must not reassert the boundary active option's viewport position.
#[test]
fn test_native_select_manual_scroll_does_not_snap_back_to_boundary_active_item() {
    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut harness = mount_native_scenario(StyledScrollableViewportSection);

    focus_node(&mut harness, ".select-trigger-scrollable");
    send_key_and_pump(
        &mut harness,
        Key::Named(NamedKey::ArrowDown),
        Code::ArrowDown,
    );
    advance_frame_and_pump(&mut harness, 0.25);
    advance_frame_and_pump(&mut harness, 0.02);
    advance_frame_and_pump(&mut harness, 0.22);
    focus_node(&mut harness, "[role='listbox']");

    let viewport_selector = "[id$='list']";
    assert_native_select_highlighted_value(&harness, "argentina");
    assert!(
        native_select_scroll_y(&harness, viewport_selector) <= 1.0,
        "Argentina should start at the viewport's top boundary"
    );
    let viewport_rect = harness.layout_rect(viewport_selector);
    let argentina_rect = harness.layout_rect("[data-value='argentina']");
    assert!(
        (argentina_rect.y - viewport_rect.y).abs() <= 1.0,
        "Argentina should be at the viewport top (option={argentina_rect:?}, viewport={viewport_rect:?})"
    );

    let argentina_point = (
        argentina_rect.x + argentina_rect.width * 0.5,
        argentina_rect.y + argentina_rect.height * 0.5,
    );
    wheel_at_and_pump(
        &mut harness,
        argentina_point.0,
        argentina_point.1,
        0.0,
        -40.0,
    );
    for _ in 0..4 {
        advance_frame_and_pump(&mut harness, 0.016);
        assert_native_select_highlighted_value(&harness, "argentina");
        assert!(
            native_select_scroll_y(&harness, viewport_selector) > 20.0,
            "Manual downward scrolling must not snap the viewport back to Argentina"
        );
    }
    assert!(
        native_select_scroll_y(&harness, viewport_selector) > 20.0,
        "SelectList owns the item scroll offset"
    );

    send_key_and_pump(&mut harness, Key::Named(NamedKey::End), Code::End);
    for _ in 0..3 {
        advance_frame_and_pump(&mut harness, 0.016);
    }
    assert_native_select_highlighted_value(&harness, "korea");
    let bottom_scroll_y = native_select_scroll_y(&harness, viewport_selector);
    assert!(
        bottom_scroll_y > 40.0,
        "End should auto-scroll Korea to the bottom boundary"
    );

    let korea_rect = harness.layout_rect("[data-value='korea']");
    wheel_at_and_pump(
        &mut harness,
        korea_rect.x + korea_rect.width * 0.5,
        korea_rect.y + korea_rect.height * 0.5,
        0.0,
        32.0,
    );
    let upward_scroll_y = native_select_scroll_y(&harness, viewport_selector);
    assert!(
        upward_scroll_y < bottom_scroll_y - 10.0,
        "Upward wheel scrolling should move away from the bottom (before={bottom_scroll_y}, after={upward_scroll_y})"
    );
    assert_native_select_highlighted_value(&harness, "korea");

    for _ in 0..4 {
        advance_frame_and_pump(&mut harness, 0.016);
        let settled_scroll_y = native_select_scroll_y(&harness, viewport_selector);
        assert!(
            settled_scroll_y < bottom_scroll_y - 10.0,
            "Upward scrolling must not snap back to Korea at the bottom; got {settled_scroll_y}"
        );
        assert_native_select_highlighted_value(&harness, "korea");
    }
}

/// Scrolling an overflow ancestor must preserve both floating placement and the inner viewport.
#[test]
fn test_native_select_outer_page_scroll_preserves_inner_viewport_scroll() {
    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());

    #[component]
    fn OuterScrollableSelectScenario() -> Element {
        rsx! {
            style { "{playground_select::SELECT_PLAYGROUND_CSS}" }
            div {
                id: "select-outer-scroll",
                style: "width: 600px; height: 450px; overflow-y: auto; padding: 20px;",
                div { style: "height: 20px;", "Top spacer" }
                playground_select::ScrollableViewportSection {}
                div { style: "height: 800px;", "Bottom spacer" }
            }
        }
    }

    let mut harness = mount_native_scenario(OuterScrollableSelectScenario);
    focus_node(&mut harness, ".select-trigger-scrollable");
    send_key_and_pump(
        &mut harness,
        Key::Named(NamedKey::ArrowDown),
        Code::ArrowDown,
    );
    advance_frame_and_pump(&mut harness, 0.25);
    advance_frame_and_pump(&mut harness, 0.02);
    advance_frame_and_pump(&mut harness, 0.22);
    focus_node(&mut harness, "[role='listbox']");

    let viewport_selector = "[id$='list']";
    let argentina_rect = harness.layout_rect("[data-value='argentina']");
    wheel_at_and_pump(
        &mut harness,
        argentina_rect.x + argentina_rect.width * 0.5,
        argentina_rect.y + argentina_rect.height * 0.5,
        0.0,
        -36.0,
    );
    advance_frame_and_pump(&mut harness, 0.016);
    let inner_scroll_before = native_select_scroll_y(&harness, viewport_selector);
    assert!(
        inner_scroll_before > argentina_rect.height as f64,
        "The Section 3 viewport should be manually scrolled before outer scrolling"
    );

    let trigger_before = harness.layout_rect(".select-trigger-scrollable");
    let content_before = harness.layout_rect("[role='listbox']");
    let relative_before = (
        content_before.x - trigger_before.x,
        content_before.y - (trigger_before.y + trigger_before.height),
    );

    let outer_rect = harness.layout_rect("#select-outer-scroll");
    wheel_at_and_pump(
        &mut harness,
        outer_rect.x + outer_rect.width - 8.0,
        outer_rect.y + outer_rect.height * 0.5,
        0.0,
        -48.0,
    );
    for _ in 0..3 {
        advance_frame_and_pump(&mut harness, 0.016);
    }

    let outer_scroll_after = native_select_scroll_y(&harness, "#select-outer-scroll");
    assert!(
        outer_scroll_after > 20.0,
        "Wheel input outside the select column should scroll the outer container"
    );
    let trigger_after = harness.layout_rect(".select-trigger-scrollable");
    let content_after = harness.layout_rect("[role='listbox']");
    let relative_after = (
        content_after.x - trigger_after.x,
        content_after.y - (trigger_after.y + trigger_after.height),
    );
    assert!(
        trigger_after.y < trigger_before.y - 20.0,
        "Outer scroll should move the trigger in the document (before={}, after={})",
        trigger_before.y,
        trigger_after.y
    );
    assert!(
        (relative_after.0 - relative_before.0).abs() <= 2.0
            && (relative_after.1 - relative_before.1).abs() <= 2.0,
        "Floating content should remain anchored to the trigger (before={relative_before:?}, after={relative_after:?})"
    );
    let inner_scroll_after = native_select_scroll_y(&harness, viewport_selector);
    assert!(
        (inner_scroll_after - inner_scroll_before).abs() <= 1.0,
        "Outer scrolling must not reset the inner viewport (before={inner_scroll_before}, after={inner_scroll_after})"
    );
    assert_native_select_highlighted_value(&harness, "argentina");
}

/// Stationary pointer events caused by wheel ticks must not retarget the active option.
#[test]
fn test_native_select_stationary_pointer_scroll_preserves_active_item() {
    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut harness = mount_native_scenario(StyledScrollableViewportSection);

    click_and_pump(&mut harness, ".select-trigger-scrollable");
    advance_frame_and_pump(&mut harness, 0.25);
    advance_frame_and_pump(&mut harness, 0.02);
    advance_frame_and_pump(&mut harness, 0.22);

    let target_rect = harness.layout_rect("[data-value='denmark']");
    let pointer_x = target_rect.x + target_rect.width * 0.5;
    let pointer_y = target_rect.y + target_rect.height * 0.5;
    let dispatch_pointer_move =
        |harness: &mut blitz_test_harness::Harness<dioxus_native_dom::DioxusDocument>,
         x: f32,
         y: f32| {
            harness.dispatch(UiEvent::untimed(blitz_traits::events::UiEventData::PointerMove(BlitzPointerEvent {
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
                button: MouseEventButton::Main,
                buttons: MouseEventButtons::empty(),
                mods: Default::default(),
                details: PointerDetails::default(),
                element: Point::default(),
                active_pointers: Default::default(),
            })));
            harness.pump();
        };
    let dispatch_wheel_tick =
        |harness: &mut blitz_test_harness::Harness<dioxus_native_dom::DioxusDocument>,
         x: f32,
         y: f32,
         delta_y: f64| {
            harness.dispatch(UiEvent::untimed(blitz_traits::events::UiEventData::Wheel(BlitzWheelEvent {
                delta: BlitzWheelDelta::Pixels(0.0, delta_y),
                phase: BlitzWheelPhase::Moved,
                source: BlitzWheelSource::Wheel,
                coords: PointerCoords {
                    page_x: x,
                    page_y: y,
                    screen_x: x,
                    screen_y: y,
                    client_x: x,
                    client_y: y,
                },
                buttons: MouseEventButtons::empty(),
                mods: Default::default(),
                element: Point::default(),
            })));
            harness.pump();
        };

    dispatch_pointer_move(&mut harness, pointer_x, pointer_y);
    assert_native_select_highlighted_value(&harness, "denmark");
    let active_descendant_before = harness.attr("[role='listbox']", "aria-activedescendant");

    for _ in 0..8 {
        dispatch_wheel_tick(&mut harness, pointer_x, pointer_y, -8.0);
        advance_frame_and_pump(&mut harness, 0.016);
        dispatch_pointer_move(&mut harness, pointer_x, pointer_y);
        assert_eq!(
            harness.attr("[role='listbox']", "aria-activedescendant"),
            active_descendant_before,
            "A stationary PointerMove interleaved with wheel ticks must keep the active descendant"
        );
        assert_native_select_highlighted_value(&harness, "denmark");
    }
    assert!(
        native_select_scroll_y(&harness, "[id$='list']") > 40.0,
        "Wheel ticks must actually scroll the viewport for this regression to be non-vacuous"
    );
}

/// Pointer highlighting a clipped option must not move the viewport; keyboard navigation still must.
#[test]
fn test_native_select_pointer_highlight_does_not_force_viewport_scroll() {
    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut harness = mount_native_scenario(StyledScrollableViewportSection);

    click_and_pump(&mut harness, ".select-trigger-scrollable");
    advance_frame_and_pump(&mut harness, 0.25);
    advance_frame_and_pump(&mut harness, 0.02);
    advance_frame_and_pump(&mut harness, 0.22);
    focus_node(&mut harness, "[role='listbox']");

    let viewport_selector = "[id$='list']";
    let argentina_rect = harness.layout_rect("[data-value='argentina']");
    wheel_at_and_pump(
        &mut harness,
        argentina_rect.x + argentina_rect.width * 0.5,
        argentina_rect.y + argentina_rect.height * 0.5,
        0.0,
        -24.0,
    );
    advance_frame_and_pump(&mut harness, 0.016);
    let pointer_scroll_before = native_select_scroll_y(&harness, viewport_selector);
    assert!(
        pointer_scroll_before > 10.0,
        "The viewport should be manually scrolled before pointer highlighting"
    );

    let enabled_values = [
        "argentina",
        "canada",
        "denmark",
        "france",
        "germany",
        "japan",
        "korea",
    ];
    let viewport_rect = harness.layout_rect(viewport_selector);
    let pointer_target = enabled_values
        .windows(2)
        .rev()
        .find_map(|pair| {
            let target_rect = harness.layout_rect(&format!("[data-value='{}']", pair[0]));
            let next_rect = harness.layout_rect(&format!("[data-value='{}']", pair[1]));
            let visible_top = target_rect.y.max(viewport_rect.y);
            let visible_bottom =
                (target_rect.y + target_rect.height).min(viewport_rect.y + viewport_rect.height);
            if visible_bottom - visible_top >= 4.0
                && next_rect.y + next_rect.height > viewport_rect.y + viewport_rect.height
            {
                Some((
                    pair[0],
                    pair[1],
                    target_rect.x + target_rect.width * 0.5,
                    (visible_top + visible_bottom) * 0.5,
                ))
            } else {
                None
            }
        })
        .expect("Expected a partially visible lower option followed by an offscreen option");
    let (target_value, next_value, pointer_x, pointer_y) = pointer_target;

    harness.move_mouse_to(pointer_x, pointer_y);
    harness.pump();
    assert_native_select_highlighted_value(&harness, target_value);
    let pointer_scroll_after = native_select_scroll_y(&harness, viewport_selector);
    assert!(
        (pointer_scroll_after - pointer_scroll_before).abs() <= 1.0,
        "Pointer highlighting must not force a viewport scroll (before={pointer_scroll_before}, after={pointer_scroll_after})"
    );

    let next_rect_before = harness.layout_rect(&format!("[data-value='{next_value}']"));

    send_key_and_pump(
        &mut harness,
        Key::Named(NamedKey::ArrowDown),
        Code::ArrowDown,
    );
    for _ in 0..6 {
        advance_frame_and_pump(&mut harness, 0.016);
    }
    assert_native_select_highlighted_value(&harness, next_value);
    let keyboard_scroll_after = native_select_scroll_y(&harness, viewport_selector);
    assert!(
        keyboard_scroll_after > pointer_scroll_after + 1.0,
        "ArrowDown should auto-scroll the next option into view (pointer={pointer_scroll_after}, keyboard={keyboard_scroll_after})"
    );
    let next_rect_after = harness.layout_rect(&format!("[data-value='{next_value}']"));
    assert!(
        next_rect_after.y < next_rect_before.y - 1.0,
        "ArrowDown should scroll {next_value} toward the viewport (before={next_rect_before:?}, after={next_rect_after:?})"
    );
    assert!(
        native_select_scroll_y(&harness, viewport_selector) > pointer_scroll_after + 1.0,
        "Keyboard option scrolling must remain owned by SelectList"
    );

    send_key_and_pump(&mut harness, Key::Named(NamedKey::Home), Code::Home);
    for _ in 0..3 {
        advance_frame_and_pump(&mut harness, 0.016);
    }
    assert_native_select_highlighted_value(&harness, "argentina");
    assert!(
        native_select_scroll_y(&harness, viewport_selector) <= 1.0,
        "Home should auto-scroll the first option to the top"
    );
}

#[test]
fn test_native_select_scroll_arrows_overlay_style_override_and_hide_native_scrollbar() {
    use monoxus::Select;

    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());

    #[component]
    fn OverlayArrowsScenario() -> Element {
        let items: Vec<String> = (0..12).map(|i| format!("opt-{i:02}")).collect();
        rsx! {
            div { style: "padding: 24px;",
                Select {
                    id: Some("b6-sel-overlay".to_string()),
                    Select::Trigger {
                        id: Some("b6-sel-overlay-trigger".to_string()),
                        style: Some("width: 180px; height: 32px;".to_string()),
                        "Pick"
                    }
                    Select::Positioner {
                        id: Some("b6-sel-overlay-pos".to_string()),
                        align_item_with_trigger: false,
                        Select::Popup {
                            id: Some("b6-sel-overlay-popup".to_string()),
                            style: Some("width: 180px; height: 120px;".to_string()),
                            Select::ScrollUpArrow {
                                id: Some("b6-sel-overlay-up".to_string()),
                                style: Some("height: 20px; z-index: 9;".to_string()),
                                "UP"
                            }
                            Select::List {
                                id: Some("b6-sel-overlay-list".to_string()),
                                for val in items {
                                    Select::Item {
                                        key: "{val}",
                                        value: val.clone(),
                                        style: Some("height: 30px;".to_string()),
                                        "{val}"
                                    }
                                }
                            }
                            Select::ScrollDownArrow {
                                id: Some("b6-sel-overlay-down".to_string()),
                                style: Some("height: 20px;".to_string()),
                                "DOWN"
                            }
                        }
                    }
                }
            }
        }
    }

    let mut harness = mount_native_scenario(OverlayArrowsScenario);
    click_and_pump(&mut harness, "#b6-sel-overlay-trigger");
    for _ in 0..6 {
        advance_frame_and_pump(&mut harness, 0.02);
    }

    // SelectPopup must carry `position: relative;` for absolute overlay arrows.
    let popup_style = harness.attr("#b6-sel-overlay-popup", "style").unwrap_or_default();
    assert!(
        popup_style.contains("position: relative"),
        "SelectPopup must have position: relative, got: {popup_style}"
    );

    // At scrollTop == 0, ScrollUpArrow returns empty, ScrollDownArrow is visible and overlaid.
    assert!(harness.query("#b6-sel-overlay-up").is_none());
    let down_style = harness.attr("#b6-sel-overlay-down", "style").unwrap_or_default();
    assert!(
        down_style.contains("position: absolute")
            && down_style.contains("bottom: 0")
            && down_style.contains("left: 0")
            && down_style.contains("right: 0")
            && down_style.contains("z-index: 1"),
        "SelectScrollDownArrow must have absolute bottom overlay base style, got: {down_style}"
    );

    // SelectList hides native scrollbar because scroll arrows are registered even when Up is hidden.
    assert!(
        harness
            .attr("#b6-sel-overlay-list", "data-monoxus-select-hide-scrollbar")
            .is_some(),
        "SelectList must set data-monoxus-select-hide-scrollbar when scroll arrows are mounted"
    );
    let list_style = harness.attr("#b6-sel-overlay-list", "style").unwrap_or_default();
    assert!(
        list_style.contains("scrollbar-width: none"),
        "SelectList must include scrollbar-width: none, got: {list_style}"
    );

    // Record SelectList rect before scrolling, then scroll down so ScrollUpArrow mounts.
    let list_rect_before = harness.layout_rect("#b6-sel-overlay-list");
    wheel_at_and_pump(
        &mut harness,
        list_rect_before.x + list_rect_before.width * 0.5,
        list_rect_before.y + list_rect_before.height * 0.5,
        0.0,
        -60.0,
    );
    for _ in 0..4 {
        advance_frame_and_pump(&mut harness, 0.02);
    }

    assert!(
        harness.query("#b6-sel-overlay-up").is_some(),
        "ScrollUpArrow should become visible after scrolling down"
    );
    let up_style = harness.attr("#b6-sel-overlay-up", "style").unwrap_or_default();
    assert!(
        up_style.contains("position: absolute")
            && up_style.contains("top: 0")
            && up_style.contains("left: 0")
            && up_style.contains("right: 0")
            && up_style.contains("z-index: 9"),
        "SelectScrollUpArrow must have absolute top overlay base style and allow user z-index override, got: {up_style}"
    );

    // Mounting ScrollUpArrow must not shift SelectList's y or height.
    let list_rect_after = harness.layout_rect("#b6-sel-overlay-list");
    assert!(
        (list_rect_after.y - list_rect_before.y).abs() <= 0.5
            && (list_rect_after.height - list_rect_before.height).abs() <= 0.5,
        "Overlay scroll arrows must not shift SelectList layout (before={list_rect_before:?}, after={list_rect_after:?})"
    );
}

#[test]
fn test_native_select_no_list_popup_hides_scrollbar_and_touch_open_keeps_native_scrollbar() {
    use monoxus::Select;

    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());

    #[component]
    fn NoListPopupScenario() -> Element {
        let items: Vec<String> = (0..12).map(|i| format!("nl-{i:02}")).collect();
        rsx! {
            div { style: "padding: 24px;",
                Select {
                    id: Some("b6-sel-nolist".to_string()),
                    Select::Trigger {
                        id: Some("b6-sel-nolist-trigger".to_string()),
                        style: Some("width: 180px; height: 32px;".to_string()),
                        "Pick"
                    }
                    Select::Positioner {
                        id: Some("b6-sel-nolist-pos".to_string()),
                        align_item_with_trigger: false,
                        Select::Popup {
                            id: Some("b6-sel-nolist-popup".to_string()),
                            style: Some("width: 180px; height: 120px;".to_string()),
                            Select::ScrollUpArrow {
                                id: Some("b6-sel-nolist-up".to_string()),
                                "UP"
                            }
                            for val in items {
                                Select::Item {
                                    key: "{val}",
                                    value: val.clone(),
                                    style: Some("height: 30px;".to_string()),
                                    "{val}"
                                }
                            }
                            Select::ScrollDownArrow {
                                id: Some("b6-sel-nolist-down".to_string()),
                                "DOWN"
                            }
                        }
                    }
                }
            }
        }
    }

    let mut harness = mount_native_scenario(NoListPopupScenario);

    // Pointer open -> `!has_list` SelectPopup hides native scrollbar and emits sibling `<style>`.
    click_and_pump(&mut harness, "#b6-sel-nolist-trigger");
    for _ in 0..6 {
        advance_frame_and_pump(&mut harness, 0.02);
    }
    assert!(
        harness
            .attr("#b6-sel-nolist-popup", "data-monoxus-select-hide-scrollbar")
            .is_some(),
        "!has_list SelectPopup must hide native scrollbar on pointer open"
    );
    let popup_style = harness.attr("#b6-sel-nolist-popup", "style").unwrap_or_default();
    assert!(
        popup_style.contains("scrollbar-width: none"),
        "!has_list SelectPopup must include scrollbar-width: none on pointer open, got: {popup_style}"
    );
    assert!(
        harness.query("#b6-sel-nolist-popup > style").is_none(),
        "scoped <style> must be emitted as a sibling fragment, NOT inside SelectPopup"
    );
    assert!(
        harness.query("#b6-sel-nolist-pos > style").is_some(),
        "scoped <style> sibling must be present under SelectPositioner"
    );

    // Close and reopen via touch pointer -> native scrollbar must NOT be hidden.
    send_key_and_pump(&mut harness, Key::Named(NamedKey::Escape), Code::Escape);
    for _ in 0..4 {
        advance_frame_and_pump(&mut harness, 0.02);
    }
    let trig_rect = harness.layout_rect("#b6-sel-nolist-trigger");
    let tx = trig_rect.x + trig_rect.width * 0.5;
    let ty = trig_rect.y + trig_rect.height * 0.5;
    let coords = PointerCoords {
        page_x: tx,
        page_y: ty,
        screen_x: tx,
        screen_y: ty,
        client_x: tx,
        client_y: ty,
    };
    harness.dispatch(UiEvent::untimed(
        blitz_traits::events::UiEventData::PointerDown(BlitzPointerEvent {
            id: BlitzPointerId::finger(1),
            is_primary: true,
            coords,
            button: MouseEventButton::Main,
            buttons: MouseEventButtons::Primary,
            mods: Default::default(),
            details: PointerDetails::default(),
            element: Point::default(),
            active_pointers: Default::default(),
        }),
    ));
    harness.pump();
    harness.dispatch(UiEvent::untimed(
        blitz_traits::events::UiEventData::PointerUp(BlitzPointerEvent {
            id: BlitzPointerId::finger(1),
            is_primary: true,
            coords,
            button: MouseEventButton::Main,
            buttons: MouseEventButtons::empty(),
            mods: Default::default(),
            details: PointerDetails::default(),
            element: Point::default(),
            active_pointers: Default::default(),
        }),
    ));
    harness.pump();
    for _ in 0..6 {
        advance_frame_and_pump(&mut harness, 0.02);
    }
    assert!(
        harness.query("#b6-sel-nolist-popup").is_some(),
        "touch open should mount SelectPopup"
    );
    assert!(
        harness
            .attr("#b6-sel-nolist-popup", "data-monoxus-select-hide-scrollbar")
            .is_none(),
        "touch open (last_open_was_touch == true) must NOT hide native scrollbar"
    );
    let touch_popup_style = harness.attr("#b6-sel-nolist-popup", "style").unwrap_or_default();
    assert!(
        !touch_popup_style.contains("scrollbar-width: none"),
        "touch open must not apply scrollbar-width: none, got: {touch_popup_style}"
    );
}

#[test]
fn test_native_select_scaled_popup_respects_scroll_padding_block_insets() {
    use monoxus::Select;

    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());

    #[component]
    fn ScaledSelectScrollPaddingScenario() -> Element {
        let items: Vec<String> = (0..12).map(|i| format!("opt-{i:02}")).collect();
        rsx! {
            div { style: "padding: 24px;",
                Select {
                    id: Some("scale-sp-sel".to_string()),
                    Select::Trigger {
                        id: Some("scale-sp-sel-trigger".to_string()),
                        style: Some("width: 180px; height: 32px;".to_string()),
                        "Pick"
                    }
                    Select::Positioner {
                        id: Some("scale-sp-sel-pos".to_string()),
                        align_item_with_trigger: false,
                        Select::Popup {
                            id: Some("scale-sp-sel-popup".to_string()),
                            style: Some("width: 180px; height: 160px; scale: 0.98;".to_string()),
                            Select::List {
                                id: Some("scale-sp-sel-list".to_string()),
                                style: Some(
                                    "height: 160px; overflow-y: auto; padding: 4px; scroll-padding-block: 24px; box-sizing: border-box;"
                                        .to_string(),
                                ),
                                for val in items {
                                    Select::Item {
                                        key: "{val}",
                                        value: val.clone(),
                                        style: Some("height: 32px; box-sizing: border-box;".to_string()),
                                        "{val}"
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    let mut harness = mount_native_scenario(ScaledSelectScrollPaddingScenario);
    click_and_pump(&mut harness, "#scale-sp-sel-trigger");
    for _ in 0..6 {
        advance_frame_and_pump(&mut harness, 0.02);
    }
    focus_node(&mut harness, "#scale-sp-sel-list");

    // Navigate down from None -> opt-00 -> ... -> opt-06 (7 ArrowDown presses).
    // Unscaled opt-06 bottom = 4 + 7 * 32 = 228; visible_bottom = 160 - 24 = 136 -> scroll_top = 92.0.
    for _ in 0..7 {
        send_key_and_pump(
            &mut harness,
            Key::Named(NamedKey::ArrowDown),
            Code::ArrowDown,
        );
        advance_frame_and_pump(&mut harness, 0.02);
    }
    for _ in 0..4 {
        advance_frame_and_pump(&mut harness, 0.02);
    }
    let scroll_down = native_select_scroll_y(&harness, "#scale-sp-sel-list");
    assert!(
        (scroll_down - 92.0).abs() <= 0.5,
        "ArrowDown under scale(0.98) + scroll-padding-block(24px) must land at scroll_top 92.0, got {scroll_down}"
    );

    // Navigate up from opt-06 to opt-02 (4 ArrowUp presses).
    // Unscaled opt-02 top = 4 + 2 * 32 = 68; visible_top = 24 -> scroll_top = 68 - 24 = 44.0.
    for _ in 0..4 {
        send_key_and_pump(&mut harness, Key::Named(NamedKey::ArrowUp), Code::ArrowUp);
        advance_frame_and_pump(&mut harness, 0.02);
    }
    for _ in 0..4 {
        advance_frame_and_pump(&mut harness, 0.02);
    }
    let scroll_up = native_select_scroll_y(&harness, "#scale-sp-sel-list");
    assert!(
        (scroll_up - 44.0).abs() <= 0.5,
        "ArrowUp under scale(0.98) + scroll-padding-block(24px) must land at scroll_top 44.0, got {scroll_up}"
    );
}
