#![allow(unused_imports, dead_code)]

use blitz_traits::events::{BlitzPointerEvent, BlitzPointerId, BlitzWheelDelta, BlitzWheelEvent, BlitzWheelPhase, BlitzWheelSource, MouseEventButton, MouseEventButtons, Point, PointerCoords, PointerDetails, UiEvent};
use crate::common::native_fixture::*;
use crate::playground_fixtures::playground_select;
use dioxus::prelude::*;
use keyboard_types::{Code, Key, Modifiers, NamedKey};

use super::fixtures::native_helpers::*;

#[test]
fn test_native_select_click_immediate_ready_without_wheel_scroll() {
    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut harness = mount_native_scenario(playground_select::BasicFruitSelectSection);

    // Initial state: trigger exists, content not mounted
    assert_rect_non_empty(&harness, "#select-trigger");
    assert!(
        harness.query("#select-content").is_none(),
        "Select content should not be mounted initially"
    );

    // Click #select-trigger with ZERO scroll or wheel events
    click_and_pump(&mut harness, "#select-trigger");

    // Content should mount immediately in native DOM
    assert!(
        harness.query("#select-content").is_some(),
        "Select content should be mounted after click"
    );
    assert_rect_non_empty(&harness, "#select-content");

    let content_rect = harness.layout_rect("#select-content");
    assert!(
        content_rect.width > 0.0 && content_rect.height > 0.0,
        "Select content must have non-zero geometry: width={}, height={}",
        content_rect.width,
        content_rect.height
    );

    // Verify open state and relative placement below trigger
    let data_state = harness.attr("#select-content", "data-state");
    assert_eq!(
        data_state.as_deref(),
        Some("open"),
        "Select content must be data-state='open'"
    );

    // Verify relative placement below trigger
    assert_relative_below(&harness, "#select-trigger", "#select-content", 10.0);
}

/// Test 2: SelectTrigger Space and Enter Zero Double-Fire
#[test]
fn test_native_select_trigger_zero_double_fire() {
    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut harness = mount_native_scenario(playground_select::BasicFruitSelectSection);

    // Initial state: closed
    assert_eq!(
        harness.attr("#select-trigger", "data-state").as_deref(),
        Some("closed")
    );
    assert!(harness.query("#select-content").is_none());

    // 1. Focus trigger and press Space -> opens dropdown once (zero double-fire)
    focus_node(&mut harness, "#select-trigger");
    send_key_and_pump(&mut harness, Key::Character(" ".into()), Code::Space);

    assert_eq!(
        harness.attr("#select-trigger", "data-state").as_deref(),
        Some("open"),
        "Select trigger must remain open after Space (no double-fire close)"
    );
    assert!(
        harness.query("#select-content").is_some(),
        "Select content must mount upon Space on trigger"
    );

    // 2. Escape closes dropdown (wait past 200ms `monoxus-select-exit-bottom` exit animation)
    send_key_and_pump(&mut harness, Key::Named(NamedKey::Escape), Code::Escape);
    advance_frame_and_pump(&mut harness, 0.25);
    assert_eq!(
        harness.attr("#select-trigger", "data-state").as_deref(),
        Some("closed")
    );
    assert!(harness.query("#select-content").is_none());

    // 3. Focus trigger and press Enter -> opens dropdown once (zero double-fire)
    focus_node(&mut harness, "#select-trigger");
    send_key_and_pump(&mut harness, Key::Named(NamedKey::Enter), Code::Enter);

    assert_eq!(
        harness.attr("#select-trigger", "data-state").as_deref(),
        Some("open"),
        "Select trigger must remain open after Enter (no double-fire close)"
    );
    assert!(
        harness.query("#select-content").is_some(),
        "Select content must mount upon Enter on trigger"
    );
}

/// Test 3: Select Content Multi-Word Typeahead with Space

#[test]
fn test_native_select_reopen_deterministic_highlight_across_unmounts() {
    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());

    assert_native_select_reopen_highlight(
        playground_select::StaticContentSection,
        ".select-trigger-static",
        "fast",
    );
    assert_native_select_reopen_highlight(
        playground_select::GroupedSelectSection,
        ".select-trigger-grouped",
        "carrot",
    );
    // Unselected ScrollableViewportSection: mouse open keeps highlight None; keyboard ArrowDown
    // deterministically highlights "argentina" across repeated unmounts.
    {
        let mut harness = mount_native_scenario(playground_select::ScrollableViewportSection);
        click_and_pump(&mut harness, ".select-trigger-scrollable");
        advance_frame_and_pump(&mut harness, 0.02);
        advance_frame_and_pump(&mut harness, 0.02);
        assert!(harness.query("[role='listbox']").is_some());
        assert_eq!(
            harness.attr("[role='listbox']", "aria-activedescendant"),
            None,
            "Unselected select opened by mouse click must not auto-highlight an item"
        );
        assert!(
            harness
                .query_all("[role='option'][data-highlighted='true']")
                .is_empty(),
            "Unselected select opened by mouse click must have zero highlighted options"
        );
        send_key_and_pump(&mut harness, Key::Named(NamedKey::Escape), Code::Escape);
        advance_frame_and_pump(&mut harness, 0.30);

        for cycle in 1..=3 {
            focus_node(&mut harness, ".select-trigger-scrollable");
            send_key_and_pump(
                &mut harness,
                Key::Named(NamedKey::ArrowDown),
                Code::ArrowDown,
            );
            advance_frame_and_pump(&mut harness, 0.02);
            advance_frame_and_pump(&mut harness, 0.02);
            assert!(
                harness.query("[role='listbox']").is_some(),
                "Listbox should mount on keyboard reopen cycle {cycle}"
            );
            assert_native_select_highlighted_value(&harness, "argentina");
            send_key_and_pump(&mut harness, Key::Named(NamedKey::Escape), Code::Escape);
            advance_frame_and_pump(&mut harness, 0.30);
            assert!(
                harness.query("[role='listbox']").is_none(),
                "Listbox should unmount after Escape on keyboard reopen cycle {cycle}"
            );
        }
    }
}

/// Phase 4 (`P4-DEC-02`): Mouse primary pointerdown opens immediately without double-toggle,
/// floating SelectPopup, SelectPositioner sets `outline: none;` + Frame-0 `animation-name: none;`,
/// unselected mouse open keeps highlight `None`, and keyboard ArrowDown/ArrowUp open highlights first/last.

#[test]
fn test_native_select_outside_click_dismissal() {
    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut harness = mount_native_scenario(playground_select::BasicFruitSelectSection);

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

    // Assert open state
    assert_eq!(
        harness.attr("#select-trigger", "aria-expanded").as_deref(),
        Some("true"),
        "Select trigger should be expanded when open"
    );
    assert!(
        harness.query("#select-content").is_some(),
        "Select content should mount when open"
    );

    // Interaction: Click outside dropdown at blank canvas coordinates (500.0, 500.0)
    click_at_and_pump(&mut harness, 500.0, 500.0);

    // Assert immediate trigger collapse
    assert_eq!(
        harness.attr("#select-trigger", "aria-expanded").as_deref(),
        Some("false"),
        "Select trigger should collapse immediately on outside click"
    );

    // Advance frame past exit animation (0.25s)
    advance_frame_and_pump(&mut harness, 0.25);

    // Assert content is fully unmounted
    assert!(
        harness.query("#select-content").is_none(),
        "Select content should be unmounted after outside click dismissal"
    );
}

/// Select Escape keydown dismissal lifecycle
///
/// Verifies that pressing Escape while Select is open and focused dismisses the dropdown:
/// trigger aria-expanded collapses to "false", exit presence transition runs,
/// and content unmounts completely from the DOM without panicking.
#[test]
fn test_native_select_escape_dismissal() {
    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut harness = mount_native_scenario(playground_select::BasicFruitSelectSection);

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

    // Assert open state
    assert_eq!(
        harness.attr("#select-trigger", "aria-expanded").as_deref(),
        Some("true"),
        "Select trigger should be expanded when open"
    );
    assert!(
        harness.query("#select-content").is_some(),
        "Select content should mount when open"
    );

    // Focus content to receive key events
    focus_node(&mut harness, "#select-content");

    // Send Escape key
    send_key_and_pump(&mut harness, Key::Named(NamedKey::Escape), Code::Escape);
    advance_frame_and_pump(&mut harness, 0.02);

    // Assert immediate trigger collapse
    assert_eq!(
        harness.attr("#select-trigger", "aria-expanded").as_deref(),
        Some("false"),
        "Select trigger should collapse immediately on Escape key"
    );

    // Advance frame past exit animation (0.25s)
    advance_frame_and_pump(&mut harness, 0.25);

    // Assert content is fully unmounted
    assert!(
        harness.query("#select-content").is_none(),
        "Select content should be unmounted after Escape dismissal"
    );
}
