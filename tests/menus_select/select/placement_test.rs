#![allow(unused_imports, dead_code)]

use blitz_traits::events::{BlitzPointerEvent, BlitzPointerId, BlitzWheelDelta, BlitzWheelEvent, BlitzWheelPhase, BlitzWheelSource, MouseEventButton, MouseEventButtons, Point, PointerCoords, PointerDetails, UiEvent};
use crate::common::native_fixture::*;
use crate::playground_fixtures::playground_select;
use dioxus::prelude::*;
use keyboard_types::{Code, Key, Modifiers, NamedKey};

use super::fixtures::native_helpers::*;

#[test]
fn test_native_select_p4_pointerdown_measuring_outline_and_highlight_contract() {
    use monoxus_dom_select::select::{SelectPopup, SelectPositioner, SelectItem, SelectItemText, SelectPortal, SelectPosition, SelectRoot, SelectTrigger, SelectValue, SelectList};

    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());

    #[component]
    fn UnselectedSelectScenario() -> Element {
        rsx! {
            div { style: "padding: 40px;",
                SelectRoot {
                    id: "p4-sel-root",
                    SelectTrigger {
                        id: "p4-sel-trigger",
                        style: "width: 180px; height: 36px; display: flex; align-items: center; padding: 0 12px;",
                        SelectValue { placeholder: "Pick fruit" }
                    }
                    SelectPortal {
                        SelectPositioner {
                            align_item_with_trigger: false,
                            SelectPopup {
                                id: "p4-sel-content",
                            style: "width: 180px; background: white;",
                            SelectList {
                                SelectItem { value: "apple", text: "Apple", style: "height: 32px;", SelectItemText { "Apple" } }
                                SelectItem { value: "banana", text: "Banana", style: "height: 32px;", SelectItemText { "Banana" } }
                                SelectItem { value: "cherry", text: "Cherry", style: "height: 32px;", SelectItemText { "Cherry" } }
                            }
                        } }
                    }
                }
            }
        }
    }

    let mut harness = mount_native_scenario(UnselectedSelectScenario);
    assert!(harness.query("#p4-sel-content").is_none());

    // 1. Mouse primary PointerDown alone opens immediately and holds Frame-0 measuring suppression + outline: none.
    let (tx, ty) = harness.center_of("#p4-sel-trigger");
    let ptr = blitz_test_harness::mouse_pointer_event(tx, ty);
    harness.dispatch(UiEvent::untimed(
        blitz_traits::events::UiEventData::PointerDown(ptr.clone()),
    ));
    drain_polls_and_resolve(&mut harness);

    assert_eq!(
        harness.attr("#p4-sel-trigger", "data-state").as_deref(),
        Some("open"),
        "Mouse primary PointerDown must open SelectTrigger immediately"
    );
    assert!(harness.query("#p4-sel-content").is_some());
    let frame0_style = harness.attr("#p4-sel-content", "style").unwrap_or_default();
    assert!(
        frame0_style.contains("outline: none;"),
        "Floating SelectPopup, SelectPositioner must include outline: none;, got: {frame0_style}"
    );
    assert!(
        frame0_style.contains("animation-name: none;"),
        "Frame-0 Measuring SelectPopup, SelectPositioner must suppress entrance animation via animation-name: none;, got: {frame0_style}"
    );

    // 2. Trailing PointerUp (which synthesizes Click) must NOT double-toggle closed.
    harness.dispatch(UiEvent::untimed(
        blitz_traits::events::UiEventData::PointerUp(ptr),
    ));
    drain_polls_and_resolve(&mut harness);
    advance_frame_and_pump(&mut harness, 0.02);
    advance_frame_and_pump(&mut harness, 0.02);

    assert_eq!(
        harness.attr("#p4-sel-trigger", "data-state").as_deref(),
        Some("open"),
        "Synthesized Click after mouse PointerDown must not double-toggle Select closed"
    );
    assert_eq!(
        harness.attr("#p4-sel-content", "data-state").as_deref(),
        Some("open")
    );
    let ready_style = harness.attr("#p4-sel-content", "style").unwrap_or_default();
    assert!(
        ready_style.contains("outline: none;") && !ready_style.contains("animation-name: none;"),
        "Ready SelectPopup, SelectPositioner must retain outline: none; and clear animation-name: none;, got: {ready_style}"
    );
    assert_eq!(
        harness.attr("#p4-sel-content", "aria-activedescendant"),
        None,
        "Mouse open on unselected Select must keep initial highlight None"
    );
    assert!(
        harness
            .query_all("[role='option'][data-highlighted='true']")
            .is_empty()
    );

    // 3. Close via Escape, open via ArrowDown -> highlights first item ("apple").
    send_key_and_pump(&mut harness, Key::Named(NamedKey::Escape), Code::Escape);
    advance_frame_and_pump(&mut harness, 0.05);
    assert!(harness.query("#p4-sel-content").is_none());

    focus_node(&mut harness, "#p4-sel-trigger");
    send_key_and_pump(
        &mut harness,
        Key::Named(NamedKey::ArrowDown),
        Code::ArrowDown,
    );
    advance_frame_and_pump(&mut harness, 0.02);
    assert_native_select_highlighted_value(&harness, "apple");

    // 4. Close via Escape, open via ArrowUp -> highlights last item ("cherry").
    send_key_and_pump(&mut harness, Key::Named(NamedKey::Escape), Code::Escape);
    advance_frame_and_pump(&mut harness, 0.05);
    focus_node(&mut harness, "#p4-sel-trigger");
    send_key_and_pump(&mut harness, Key::Named(NamedKey::ArrowUp), Code::ArrowUp);
    advance_frame_and_pump(&mut harness, 0.02);
    assert_native_select_highlighted_value(&harness, "cherry");
}

/// Phase 4 (`P4-DEC-02`): `SelectPosition::ItemAligned` overlays the selected option over
/// the trigger, preserves trigger min-width, clamps within viewport margins, and emits
/// `data-position="item-aligned"`.
#[test]
fn test_native_select_p4_item_aligned_positions_selected_item_over_trigger() {
    use monoxus_dom_select::select::{SelectPopup, SelectPositioner, SelectItem, SelectItemText, SelectPortal, SelectPosition, SelectRoot, SelectTrigger, SelectValue, SelectList};

    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());

    #[component]
    fn ItemAlignedSelectScenario() -> Element {
        rsx! {
            div { style: "position: relative; width: 800px; height: 600px;",
                div { style: "position: fixed; left: 160px; top: 240px; width: 180px;",
                    SelectRoot {
                        id: "p4-ia-root",
                        default_value: "cherry",
                        SelectTrigger {
                            id: "p4-ia-trigger",
                            style: "box-sizing: border-box; width: 180px; height: 36px; display: flex; align-items: center; padding: 0 12px;",
                            SelectValue { placeholder: "Pick fruit" }
                        }
                        SelectPortal {
                            SelectPositioner { SelectPopup {
                                id: "p4-ia-content",
                                style: "background: white; padding: 4px;",
                                SelectList {
                                    SelectItem { value: "apple", text: "Apple", style: "box-sizing: border-box; height: 36px; padding: 0 8px; display: flex; align-items: center;", SelectItemText { "Apple" } }
                                    SelectItem { value: "banana", text: "Banana", style: "box-sizing: border-box; height: 36px; padding: 0 8px; display: flex; align-items: center;", SelectItemText { "Banana" } }
                                    SelectItem { value: "cherry", text: "Cherry", style: "box-sizing: border-box; height: 36px; padding: 0 8px; display: flex; align-items: center;", SelectItemText { "Cherry" } }
                                    SelectItem { value: "date", text: "Date", style: "box-sizing: border-box; height: 36px; padding: 0 8px; display: flex; align-items: center;", SelectItemText { "Date" } }
                                    SelectItem { value: "elderberry", text: "Elderberry", style: "box-sizing: border-box; height: 36px; padding: 0 8px; display: flex; align-items: center;", SelectItemText { "Elderberry" } }
                                }
                            } }
                        }
                    }
                }
            }
        }
    }

    let mut harness = mount_native_scenario(ItemAlignedSelectScenario);
    let trigger_rect = harness.layout_rect("#p4-ia-trigger");

    click_and_pump(&mut harness, "#p4-ia-trigger");
    advance_frame_and_pump(&mut harness, 0.02);
    advance_frame_and_pump(&mut harness, 0.02);

    assert!(harness.query("#p4-ia-content").is_some());
    assert_eq!(
        harness.attr("#p4-ia-content", "data-state").as_deref(),
        Some("open")
    );

    let content_rect = harness.layout_rect("#p4-ia-content");
    let selected_item_rect = harness.layout_rect("[data-value='cherry']");
    let trigger_mid_y = trigger_rect.y + trigger_rect.height * 0.5;
    let item_mid_y = selected_item_rect.y + selected_item_rect.height * 0.5;

    assert!(
        (item_mid_y - trigger_mid_y).abs() <= 4.0,
        "Selected item midpoint ({item_mid_y}) must align directly over trigger midpoint ({trigger_mid_y}); trigger={trigger_rect:?}, content={content_rect:?}, item={selected_item_rect:?}"
    );
    assert!(
        content_rect.y < trigger_rect.y,
        "ItemAligned content (y={}) should extend above trigger (y={}) when middle item is selected",
        content_rect.y,
        trigger_rect.y
    );
    assert!(
        content_rect.width >= trigger_rect.width - 1.0,
        "ItemAligned content width ({}) must be >= trigger width ({})",
        content_rect.width,
        trigger_rect.width
    );
    assert!(
        content_rect.x >= 9.0 && content_rect.y >= 9.0,
        "ItemAligned content must remain clamped within viewport padding: {content_rect:?}"
    );
}


#[test]
fn test_native_select_position_method_and_item_aligned_active_fixed() {
    use monoxus::Select;
    use monoxus::foundation::overlay::FloatingPositionMethod;

    #[component]
    fn SelectPositionMethodScenario() -> Element {
        rsx! {
            div { style: "padding: 180px 40px;",
                Select {
                    default_open: true,
                    default_value: "cherry".to_string(),
                    Select::Trigger {
                        id: "s3-ia-trigger",
                        style: "width: 180px; height: 36px;",
                        Select::Value { placeholder: "Fruit" }
                    }
                    Select::Positioner {
                        id: "s3-ia-content-wrapper",
                        position_method: Some(FloatingPositionMethod::Absolute),
    Select::Popup {
                        id: "s3-ia-content",
                        Select::List {
                            Select::Item { value: "apple", style: "height: 32px;", Select::ItemText { "Apple" } }
                            Select::Item { value: "banana", style: "height: 32px;", Select::ItemText { "Banana" } }
                            Select::Item { value: "cherry", style: "height: 32px;", Select::ItemText { "Cherry" } }
                            Select::Item { value: "date", style: "height: 32px;", Select::ItemText { "Date" } }
                        }
                    }
}
                }
            }
        }
    }

    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut harness = mount_native_scenario(SelectPositionMethodScenario);
    advance_frame_and_pump(&mut harness, 0.05);
    advance_frame_and_pump(&mut harness, 0.05);

    let wrapper_style = harness
        .attr("#s3-ia-content-wrapper", "style")
        .unwrap_or_default();
    assert!(
        wrapper_style.starts_with("position: fixed;"),
        "Active SelectPosition::ItemAligned wrapper must remain pinned to position: fixed, got: {wrapper_style}"
    );
}

#[cfg(feature = "native")]
#[test]
fn native_w76_select_and_combobox_modal_cutout_pointer_events_auto() {
    use monoxus::{Combobox, Select};

    #[component]
    fn ModalCutoutScenario() -> Element {
        rsx! {
            div { style: "padding: 40px; display: flex; gap: 32px;",
                Select {
                    modal: true,
                    default_open: true,
                    Select::Trigger {
                        id: "w76-sel-trig",
                        style: "width: 140px; height: 32px;",
                        Select::Value { placeholder: "Pick" }
                    }
                    Select::Portal {
                        Select::Positioner {
                            Select::Popup {
                                Select::Item { value: "a", Select::ItemText { "Alpha" } }
                            }
                        }
                    }
                }
                Combobox {
                    modal: true,
                    default_open: true,
                    default_value: "a".to_string(),
                    Combobox::InputGroup {
                        id: "w76-cb-group",
                        Combobox::Input {
                            id: "w76-cb-input",
                        }
                        Combobox::Clear {
                            id: "w76-cb-clear",
                        }
                        Combobox::Trigger {
                            id: "w76-cb-trig",
                            "v"
                        }
                    }
                    Combobox::Portal {
                        Combobox::Positioner {
                            Combobox::Popup {
                                Combobox::Item { value: "a", "Alpha" }
                            }
                        }
                    }
                }
            }
        }
    }

    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut harness = mount_native_scenario(ModalCutoutScenario);
    advance_frame_and_pump(&mut harness, 0.03);

    let sel_style = harness.attr("#w76-sel-trig", "style").unwrap_or_default();
    assert!(
        sel_style.contains("pointer-events: auto;"),
        "Modal SelectTrigger must emit pointer-events: auto while open, got: {sel_style}"
    );

    for selector in ["#w76-cb-group", "#w76-cb-input", "#w76-cb-clear", "#w76-cb-trig"] {
        let style = harness.attr(selector, "style").unwrap_or_default();
        assert!(
            style.contains("pointer-events: auto;"),
            "Modal Combobox part {selector} must emit pointer-events: auto while open, got: {style}"
        );
    }
}

#[test]
fn test_native_select_bottom_collision_flips_to_top_without_wheel_scroll() {
    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());

    #[component]
    fn BottomCollisionScenario() -> Element {
        rsx! {
            div {
                id: "viewport-root",
                style: "width: 800px; height: 600px; position: relative;",
                div {
                    style: "height: 480px;",
                    "Top spacer pushing trigger to bottom of 600px viewport"
                }
                playground_select::BasicFruitSelectSection {}
            }
        }
    }

    let mut harness = mount_native_scenario(BottomCollisionScenario);

    // Initial state: trigger collapsed
    assert_eq!(
        harness.attr("#select-trigger", "aria-expanded").as_deref(),
        Some("false"),
        "Select trigger should initially be collapsed"
    );

    // Click trigger to open dropdown
    click_and_pump(&mut harness, "#select-trigger");

    // Advance frames to simulate host render frame ticks and native layout resolution
    advance_frame_and_pump(&mut harness, 0.016);
    advance_frame_and_pump(&mut harness, 0.016);

    assert_eq!(
        harness.attr("#select-trigger", "aria-expanded").as_deref(),
        Some("true"),
        "Select trigger should be expanded"
    );
    assert!(
        harness.query("#select-content").is_some(),
        "Select content should be mounted"
    );

    let trigger_rect = harness.layout_rect("#select-trigger");
    let content_rect = harness.layout_rect("#select-content");

    // Assert that the content flipped above the trigger (PlacementSide::Top)
    assert!(
        content_rect.y + content_rect.height <= trigger_rect.y + 1.0,
        "Dropdown must flip to PlacementSide::Top: content bottom ({}) should be <= trigger top ({})",
        content_rect.y + content_rect.height,
        trigger_rect.y
    );

    // Assert that side_offset (~4px) is preserved between content bottom and trigger top
    let gap = trigger_rect.y - (content_rect.y + content_rect.height);
    assert!(
        (gap - 4.0).abs() <= 1.5,
        "Gap between flipped content bottom and trigger top should be ~4.0px, got {gap}"
    );

    // Assert that data-side is flipped to "top"
    let side_attr = harness.attr("#select-content", "data-side");
    assert_eq!(
        side_attr.as_deref(),
        Some("top"),
        "Content must have data-side='top'"
    );
}

#[test]
fn test_native_select_item_aligned_max_height_220_and_keep_mounted_reopen() {
    use monoxus::Select;

    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());

    #[component]
    fn MaxHeightItemAlignedScenario() -> Element {
        let items: Vec<(String, String)> = (1..=15)
            .map(|i| (format!("item-{i}"), format!("Item {i}")))
            .collect();
        rsx! {
            div { style: "position: relative; width: 800px; height: 600px;",
                div { style: "position: fixed; left: 160px; top: 260px; width: 180px;",
                    Select {
                        id: "b4-ia-root",
                        default_value: "item-8".to_string(),
                        Select::Trigger {
                            id: "b4-ia-trigger",
                            style: "box-sizing: border-box; width: 180px; height: 36px; display: flex; align-items: center; padding: 0 12px;",
                            Select::Value { placeholder: "Pick item" }
                        }
                        Select::Portal {
                            keep_mounted: true,
                            Select::Positioner {
                                id: "b4-ia-positioner",
                                align_item_with_trigger: true,
                                Select::Popup {
                                    id: "b4-ia-popup",
                                    style: "max-height: 220px; display: flex; flex-direction: column; background: white;",
                                    Select::List {
                                        style: "overflow-y: auto; flex: 1; min-height: 0;",
                                        for (val, label) in items {
                                            Select::Item {
                                                key: "{val}",
                                                value: val.clone(),
                                                text: label.clone(),
                                                style: "box-sizing: border-box; height: 36px; padding: 0 8px; display: flex; align-items: center;",
                                                Select::ItemText { "{label}" }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    let mut harness = mount_native_scenario(MaxHeightItemAlignedScenario);
    let trigger_rect = harness.layout_rect("#b4-ia-trigger");
    let trigger_mid_y = trigger_rect.y + trigger_rect.height * 0.5;

    // 1. Open -> constrained 220px popup centers over trigger without upward detachment.
    click_and_pump(&mut harness, "#b4-ia-trigger");
    advance_frame_and_pump(&mut harness, 0.02);
    advance_frame_and_pump(&mut harness, 0.02);

    assert_eq!(
        harness.attr("#b4-ia-popup", "data-state").as_deref(),
        Some("open")
    );
    let pos_rect_1 = harness.layout_rect("#b4-ia-positioner");
    assert!(
        (pos_rect_1.height - 220.0).abs() <= 4.0,
        "Constrained ItemAligned positioner must respect max-height 220px, got {pos_rect_1:?}"
    );
    assert!(
        pos_rect_1.y > 100.0 && pos_rect_1.y < trigger_rect.y && pos_rect_1.y + pos_rect_1.height > trigger_rect.y + trigger_rect.height,
        "Constrained ItemAligned popup must straddle trigger without detaching upward: trigger={trigger_rect:?}, pos={pos_rect_1:?}"
    );
    let pos_mid_1 = pos_rect_1.y + pos_rect_1.height * 0.5;
    assert!(
        (pos_mid_1 - trigger_mid_y).abs() <= 16.0,
        "Constrained ItemAligned popup midpoint ({pos_mid_1}) should center near trigger midpoint ({trigger_mid_y})"
    );

    // 2. Close (with keep_mounted: true) -> reopen -> placement cleanly resets & recomputes.
    send_key_and_pump(&mut harness, Key::Named(NamedKey::Escape), Code::Escape);
    advance_frame_and_pump(&mut harness, 0.05);
    assert_eq!(
        harness.attr("#b4-ia-trigger", "data-state").as_deref(),
        Some("closed")
    );

    click_and_pump(&mut harness, "#b4-ia-trigger");
    advance_frame_and_pump(&mut harness, 0.02);
    advance_frame_and_pump(&mut harness, 0.02);

    assert_eq!(
        harness.attr("#b4-ia-popup", "data-state").as_deref(),
        Some("open")
    );
    let pos_rect_2 = harness.layout_rect("#b4-ia-positioner");
    assert!(
        (pos_rect_2.height - 220.0).abs() <= 4.0,
        "Reopened keep_mounted ItemAligned positioner must still respect max-height 220px, got {pos_rect_2:?}"
    );
    assert!(
        (pos_rect_2.y - pos_rect_1.y).abs() <= 2.0,
        "Reopened keep_mounted ItemAligned top ({}) must match initial open ({})",
        pos_rect_2.y,
        pos_rect_1.y
    );
}

#[test]
fn test_native_select_item_aligned_scaled_popup_frame0_data_side_none_and_hides_down_chevron() {
    use monoxus::Select;

    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());

    #[component]
    fn ScaledItemAlignedSelectScenario() -> Element {
        let items: Vec<(String, String)> = (1..=7)
            .map(|i| (format!("opt-{i}"), format!("Option {i}")))
            .collect();
        rsx! {
            style {
                ".d1-scaled-popup {{ transform: scale(0.98); background: white; }}
                 .d1-avail-list {{ max-height: var(--available-height); }}"
            }
            div { style: "position: relative; width: 800px; height: 600px;",
                div { style: "position: fixed; left: 160px; top: 240px; width: 180px;",
                    Select {
                        id: "d1-ia-root",
                        default_value: "opt-4".to_string(),
                        Select::Trigger {
                            id: "d1-ia-trigger",
                            style: "box-sizing: border-box; width: 180px; height: 36px; display: flex; align-items: center; padding: 0 12px;",
                            Select::Value { placeholder: "Pick option" }
                        }
                        Select::Portal {
                            Select::Positioner {
                                id: "d1-ia-positioner",
                                align_item_with_trigger: true,
                                Select::Popup {
                                    id: "d1-ia-popup",
                                    class: "d1-scaled-popup",
                                    Select::ScrollUpArrow { id: "d1-ia-up-arrow" }
                                    Select::List {
                                        id: "d1-ia-list",
                                        class: "d1-avail-list",
                                        for (val, label) in items {
                                            Select::Item {
                                                key: "{val}",
                                                value: val.clone(),
                                                text: label.clone(),
                                                style: "box-sizing: border-box; height: 35px; padding: 0 8px; display: flex; align-items: center;",
                                                Select::ItemText { "{label}" }
                                            }
                                        }
                                    }
                                    Select::ScrollDownArrow { id: "d1-ia-down-arrow" }
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    let mut harness = mount_native_scenario(ScaledItemAlignedSelectScenario);

    // Frame 0: mouse PointerDown opens immediately with optimistic item-aligned data-side="none".
    let (tx, ty) = harness.center_of("#d1-ia-trigger");
    let ptr = blitz_test_harness::mouse_pointer_event(tx, ty);
    harness.dispatch(UiEvent::untimed(
        blitz_traits::events::UiEventData::PointerDown(ptr.clone()),
    ));
    drain_polls_and_resolve(&mut harness);

    assert_eq!(
        harness.attr("#d1-ia-positioner", "data-side").as_deref(),
        Some("none"),
        "Frame-0 item-aligned SelectPositioner must emit optimistic data-side=\"none\""
    );
    assert_eq!(
        harness.attr("#d1-ia-popup", "data-side").as_deref(),
        Some("none"),
        "Frame-0 item-aligned SelectPopup must emit optimistic data-side=\"none\""
    );
    let list_style_f0 = harness.attr("#d1-ia-list", "style").unwrap_or_default();
    assert!(
        list_style_f0.contains("max-height: 100%;"),
        "Frame-0 item-aligned SelectList must emit inline max-height: 100%; to beat --available-height class, got: {list_style_f0}"
    );

    // Complete click and settle measurement frames.
    harness.dispatch(UiEvent::untimed(
        blitz_traits::events::UiEventData::PointerUp(ptr),
    ));
    drain_polls_and_resolve(&mut harness);
    advance_frame_and_pump(&mut harness, 0.02);
    advance_frame_and_pump(&mut harness, 0.02);

    assert_eq!(
        harness.attr("#d1-ia-positioner", "data-side").as_deref(),
        Some("none")
    );
    let popup_style = harness.attr("#d1-ia-popup", "style").unwrap_or_default();
    assert!(
        popup_style.contains("height: 100%;"),
        "Post-measure item-aligned SelectPopup must emit height: 100%;, got: {popup_style}"
    );
    assert!(
        harness.query("#d1-ia-down-arrow").is_none(),
        "SelectScrollDownArrow must stay hidden when scaled(0.98) item-aligned content fits unscaled without overflow"
    );
}
