#![allow(unused_imports, dead_code)]

use blitz_traits::events::{BlitzPointerEvent, BlitzPointerId, BlitzWheelDelta, BlitzWheelEvent, BlitzWheelPhase, BlitzWheelSource, MouseEventButton, MouseEventButtons, Point, PointerCoords, PointerDetails, UiEvent};
use crate::common::native_fixture::*;
use crate::playground_fixtures::playground_select;
use dioxus::prelude::*;
use keyboard_types::{Code, Key, Modifiers, NamedKey};

use super::fixtures::native_helpers::*;

#[test]
fn test_native_select_multi_word_space_typeahead() {
    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut harness = mount_native_scenario(playground_select::BasicFruitSelectSection);

    // Open via Enter
    focus_node(&mut harness, "#select-trigger");
    send_key_and_pump(&mut harness, Key::Named(NamedKey::Enter), Code::Enter);
    assert!(harness.query("#select-content").is_some());

    // Focus content/listbox
    focus_node(&mut harness, "#select-content");

    // Type 'b' -> highlights "banana" or "blueberry"
    send_key_and_pump(&mut harness, Key::Character("b".into()), Code::KeyB);
    assert!(
        harness.query("#select-content").is_some(),
        "Select content must stay open while typing"
    );

    // Type 'l' -> highlights "blueberry"
    send_key_and_pump(&mut harness, Key::Character("l".into()), Code::KeyL);
    assert!(harness.query("#select-content").is_some());

    // Press Enter to commit highlighted item -> selection commits and dropdown closes!
    send_key_and_pump(&mut harness, Key::Named(NamedKey::Enter), Code::Enter);
    advance_frame_and_pump(&mut harness, 0.25);
    assert!(
        harness.query("#select-content").is_none(),
        "Enter must commit highlighted option and close dropdown"
    );
}

/// Test 4: Select :focus-visible restoration parity (keyboard close vs mouse item click & outside pointer dismiss)
#[test]
fn test_native_select_focus_visible_keyboard_vs_pointer_restoration() {
    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut harness = mount_native_scenario(playground_select::BasicFruitSelectSection);

    // 1. Open via keyboard (Enter) + close via Escape -> #select-trigger HAS :focus-visible=true
    focus_node(&mut harness, "#select-trigger");
    send_key_and_pump(&mut harness, Key::Named(NamedKey::Enter), Code::Enter);
    advance_frame_and_pump(&mut harness, 0.02);
    assert!(harness.query("#select-content").is_some());

    send_key_and_pump(&mut harness, Key::Named(NamedKey::Escape), Code::Escape);
    advance_frame_and_pump(&mut harness, 0.25);
    assert!(harness.query("#select-content").is_none());
    assert_native_focus_visible(&harness, "#select-trigger", true);

    // 2. Open via keyboard (Enter), then mouse-click an option ([data-value='banana'], unfocusable <div role='option'>)
    //    -> commits banana AND restores #select-trigger with :focus-visible=false
    send_key_and_pump(&mut harness, Key::Named(NamedKey::Enter), Code::Enter);
    advance_frame_and_pump(&mut harness, 0.02);
    advance_frame_and_pump(&mut harness, 0.02);
    assert!(harness.query("#select-content").is_some());

    click_and_pump(&mut harness, "[data-value='banana']");
    advance_frame_and_pump(&mut harness, 0.25);
    assert!(harness.query("#select-content").is_none());
    assert_native_focus_visible(&harness, "#select-trigger", false);

    // 3. Open via keyboard (Space), then mouse-click unfocusable outside coordinates (5.0, 5.0)
    //    -> closes dropdown AND restores #select-trigger with :focus-visible=false
    send_key_and_pump(&mut harness, Key::Character(" ".into()), Code::Space);
    advance_frame_and_pump(&mut harness, 0.02);
    advance_frame_and_pump(&mut harness, 0.02);
    assert!(harness.query("#select-content").is_some());

    click_at_and_pump(&mut harness, 5.0, 5.0);
    advance_frame_and_pump(&mut harness, 0.25);
    assert!(harness.query("#select-content").is_none());
    assert_native_focus_visible(&harness, "#select-trigger", false);
}

/// Verifies keyboard auto-scroll remains inside the select viewport and skips disabled options.

#[test]
fn test_native_select_static_content_keyboard_navigation() {
    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut harness = mount_native_scenario(playground_select::StaticContentSection);

    click_and_pump(&mut harness, ".select-trigger-static");
    advance_frame_and_pump(&mut harness, 0.02);
    advance_frame_and_pump(&mut harness, 0.02);
    focus_node(&mut harness, "[role='listbox']");

    assert_native_select_active_value(&harness, "fast");
    assert_eq!(
        harness
            .attr("[data-value='fast']", "data-highlighted")
            .as_deref(),
        Some("true")
    );
    assert_eq!(
        harness
            .attr("[data-value='faster']", "data-highlighted")
            .as_deref(),
        None
    );

    send_key_and_pump(
        &mut harness,
        Key::Named(NamedKey::ArrowDown),
        Code::ArrowDown,
    );
    assert_native_select_active_value(&harness, "faster");
    assert_eq!(
        harness
            .attr("[data-value='fast']", "data-highlighted")
            .as_deref(),
        None
    );
    assert_eq!(
        harness
            .attr("[data-value='faster']", "data-highlighted")
            .as_deref(),
        Some("true")
    );

    send_key_and_pump(&mut harness, Key::Named(NamedKey::ArrowUp), Code::ArrowUp);
    assert_native_select_active_value(&harness, "fast");

    send_key_and_pump(&mut harness, Key::Named(NamedKey::End), Code::End);
    assert_native_select_active_value(&harness, "faster");

    send_key_and_pump(&mut harness, Key::Named(NamedKey::Home), Code::Home);
    assert_native_select_active_value(&harness, "fast");

    send_key_and_pump(
        &mut harness,
        Key::Named(NamedKey::ArrowDown),
        Code::ArrowDown,
    );
    assert_native_select_active_value(&harness, "faster");
    send_key_and_pump(&mut harness, Key::Named(NamedKey::Enter), Code::Enter);
    advance_frame_and_pump(&mut harness, 0.30);

    assert!(
        harness
            .text_content(".select-trigger-static")
            .contains("Faster"),
        "Enter should commit the highlighted Faster option"
    );
    assert!(
        harness.query("[role='listbox']").is_none(),
        "Static select listbox should close after Enter commits Faster"
    );
}

/// Verifies deterministic initial highlights after repeated select content unmounts.

#[test]
fn test_native_select_pointer_open_with_stale_external_focus_restores_trigger_while_programmatic_open_restores_before()
{
    use monoxus::Select;

    #[component]
    fn SelectStaleFocusScenario() -> Element {
        let mut open = use_signal(|| false);
        let mut value = use_signal(|| Some("apple".to_string()));
        rsx! {
            div { style: "padding: 24px; display: flex; gap: 12px;",
                button { id: "sel-external-btn", "External" }
                button {
                    id: "sel-prog-open-btn",
                    onclick: move |_| open.set(true),
                    "ProgOpen"
                }
                Select {
                    open: open(),
                    on_open_change: move |next: bool| open.set(next),
                    value: value(),
                    on_value_change: move |next: Option<String>| value.set(next),
                    Select::Trigger {
                        id: "sel-s3-trigger",
                        Select::Value { placeholder: "Pick" }
                    }
                    Select::Positioner { Select::Popup {
                        id: "sel-s3-content",
                        Select::List {
                            Select::Item { value: "apple", Select::ItemText { "Apple" } }
                            Select::Item { value: "banana", Select::ItemText { "Banana" } }
                        }
                    } }
                }
            }
        }
    }

    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut harness = mount_native_scenario(SelectStaleFocusScenario);

    // 1. Focus an unrelated external button, pointer-click Select::Trigger (which calls
    //    evt.prevent_default() on pointerdown), then click an option -> must restore focus
    //    to #sel-s3-trigger with :focus-visible=false, NOT #sel-external-btn.
    focus_node(&mut harness, "#sel-external-btn");
    assert_native_focus_id(&harness, "sel-external-btn");

    click_and_pump(&mut harness, "#sel-s3-trigger");
    advance_frame_and_pump(&mut harness, 0.05);
    assert!(
        harness.query("#sel-s3-content").is_some(),
        "Select::Content should open on trigger pointer click"
    );

    click_and_pump(&mut harness, "[data-value='banana']");
    advance_frame_and_pump(&mut harness, 0.25);
    assert!(
        harness.query("#sel-s3-content").is_none(),
        "Select::Content should close after option click"
    );
    assert_native_focus_visible(&harness, "#sel-s3-trigger", false);

    // 2. Focus #sel-prog-open-btn and open programmatically (without mark_trigger_open)
    //    -> Escape must restore focus to #sel-prog-open-btn (`before`), NOT #sel-s3-trigger.
    focus_node(&mut harness, "#sel-prog-open-btn");
    assert_native_focus_id(&harness, "sel-prog-open-btn");
    click_and_pump(&mut harness, "#sel-prog-open-btn");
    advance_frame_and_pump(&mut harness, 0.05);
    assert!(
        harness.query("#sel-s3-content").is_some(),
        "Select::Content should open programmatically"
    );

    send_key_and_pump(&mut harness, Key::Named(NamedKey::Escape), Code::Escape);
    advance_frame_and_pump(&mut harness, 0.25);
    assert!(harness.query("#sel-s3-content").is_none());
    assert_native_focus_id(&harness, "sel-prog-open-btn");
}


/// Test 1: Select document order, roving focus, and synchronous/closed typeahead
///
/// Verifies initial closed state, trigger mounting, opening via click,
/// content mounting and relative placement below trigger, roving focus across
/// items in true document order via arrow keys, selection commit closing the dropdown,
/// synchronous multi-character typeahead ('b' -> banana, 'bl' -> blueberry), and
/// closed-state typeahead commit ('p' -> pineapple).
#[test]
fn test_native_select_document_order_and_roving_focus() {
    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut harness = mount_native_scenario(playground_select::BasicFruitSelectSection);

    // Initial state: trigger exists with valid non-empty rect, content is unmounted
    assert_rect_non_empty(&harness, "#select-trigger");
    assert_eq!(
        harness.attr("#select-trigger", "aria-expanded").as_deref(),
        Some("false"),
        "Select trigger should initially be collapsed"
    );
    assert!(
        harness.query("#select-content").is_none(),
        "Select content should not be mounted initially"
    );

    // Interaction 1: Click trigger to open select dropdown
    click_and_pump(&mut harness, "#select-trigger");
    advance_frame_and_pump(&mut harness, 0.02);
    advance_frame_and_pump(&mut harness, 0.02);

    // Open state assertions: content mounts and has non-empty layout rect
    assert!(
        harness.query("#select-content").is_some(),
        "Select content should mount when open"
    );
    assert_rect_non_empty(&harness, "#select-content");
    assert_relative_below(&harness, "#select-trigger", "#select-content", 10.0);

    // Focus content to drive keyboard roving focus
    focus_node(&mut harness, "#select-content");

    // Initial item highlighted corresponds to pre-selected value "apple"
    let initial_descendant = harness.attr("[role='listbox']", "aria-activedescendant");
    assert!(
        initial_descendant
            .as_deref()
            .unwrap_or("")
            .contains("apple"),
        "Initial active descendant should be apple, got {initial_descendant:?}"
    );

    // Send ArrowDown: roving focus advances to next item in document tree order ("banana")
    send_key_and_pump(
        &mut harness,
        Key::Named(NamedKey::ArrowDown),
        Code::ArrowDown,
    );
    let after_down1 = harness.attr("[role='listbox']", "aria-activedescendant");
    assert!(
        after_down1.as_deref().unwrap_or("").contains("banana"),
        "Roving focus should advance to banana after ArrowDown, got {after_down1:?}"
    );

    // Send ArrowDown again: roving focus advances to "blueberry"
    send_key_and_pump(
        &mut harness,
        Key::Named(NamedKey::ArrowDown),
        Code::ArrowDown,
    );
    let after_down2 = harness.attr("[role='listbox']", "aria-activedescendant");
    assert!(
        after_down2.as_deref().unwrap_or("").contains("blueberry"),
        "Roving focus should advance to blueberry after second ArrowDown, got {after_down2:?}"
    );

    // Send ArrowUp: roving focus steps backward to "banana"
    send_key_and_pump(&mut harness, Key::Named(NamedKey::ArrowUp), Code::ArrowUp);
    let after_up = harness.attr("[role='listbox']", "aria-activedescendant");
    assert!(
        after_up.as_deref().unwrap_or("").contains("banana"),
        "Roving focus should move back to banana after ArrowUp, got {after_up:?}"
    );

    // Interaction 2: Send Enter to commit selection of "banana" and close dropdown
    send_key_and_pump(&mut harness, Key::Named(NamedKey::Enter), Code::Enter);

    // Closed state assertions: trigger is collapsed
    assert_eq!(
        harness.attr("#select-trigger", "aria-expanded").as_deref(),
        Some("false"),
        "Select trigger should be collapsed after selection commit"
    );

    // Wait for exit presence animation/transition to unmount content
    advance_frame_and_pump(&mut harness, 0.25);

    assert!(
        harness.query("#select-content").is_none(),
        "Select content should unmount after committing selection"
    );

    // =========================================================================
    // Explicit order-sensitive typeahead verification:
    // a. Open dropdown on `#select-trigger`, focus `#select-content`.
    // =========================================================================
    click_and_pump(&mut harness, "#select-trigger");
    advance_frame_and_pump(&mut harness, 0.02);
    advance_frame_and_pump(&mut harness, 0.02);

    assert!(
        harness.query("#select-content").is_some(),
        "Select content should mount for typeahead testing"
    );
    focus_node(&mut harness, "#select-content");
    let after_reopen = harness.attr("[role='listbox']", "aria-activedescendant");
    assert!(
        after_reopen.as_deref().unwrap_or("").contains("banana"),
        "Reopened select should restore active banana, got {after_reopen:?}"
    );

    // b. Dispatch character 'b' key event.
    // Assert aria-activedescendant matches "banana" and option text matches.
    send_key_and_pump_with(
        &mut harness,
        Key::Character("b".into()),
        Code::KeyB,
        Modifiers::default(),
    );
    let descendant_b = harness.attr("[role='listbox']", "aria-activedescendant");
    assert!(
        descendant_b.as_deref().unwrap_or("").contains("banana"),
        "Typeahead 'b' should highlight banana, got {descendant_b:?}"
    );
    let content_text = harness.text_content("#select-content");
    println!("DEBUG: content_text={:?}", content_text);
    assert!(
        content_text.contains("Banana"),
        "Option text for highlighted item should match banana"
    );

    // c. Dispatch character 'l' key event immediately.
    // Assert aria-activedescendant advances to "blueberry".
    send_key_and_pump_with(
        &mut harness,
        Key::Character("l".into()),
        Code::KeyL,
        Modifiers::default(),
    );
    let descendant_bl = harness.attr("[role='listbox']", "aria-activedescendant");
    assert!(
        descendant_bl.as_deref().unwrap_or("").contains("blueberry"),
        "Typeahead 'bl' should advance to blueberry, got {descendant_bl:?}"
    );

    // d. Press Enter to commit "blueberry" and close dropdown.
    send_key_and_pump(&mut harness, Key::Named(NamedKey::Enter), Code::Enter);
    assert_eq!(
        harness.attr("#select-trigger", "aria-expanded").as_deref(),
        Some("false"),
        "Dropdown should close after Enter commit"
    );
    advance_frame_and_pump(&mut harness, 0.25);
    assert!(
        harness.query("#select-content").is_none(),
        "Content should unmount after committing blueberry"
    );

    // e. Now with dropdown closed, focus `#select-trigger`.
    focus_node(&mut harness, "#select-trigger");

    // f. Dispatch character 'p' key event.
    send_key_and_pump_with(
        &mut harness,
        Key::Character("p".into()),
        Code::KeyP,
        Modifiers::default(),
    );

    // g. Assert closed-state typeahead updates selected value and commits to trigger text ("pineapple").
    let trigger_text = harness.text_content("#select-trigger");
    assert!(
        trigger_text.to_lowercase().contains("pineapple"),
        "Closed-state typeahead with 'p' should commit pineapple to trigger text, got {trigger_text}"
    );
}
