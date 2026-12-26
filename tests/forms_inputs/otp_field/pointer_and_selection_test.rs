#[allow(unused_imports)]
use blitz_traits::SmolStr;
#[allow(unused_imports)]
use blitz_traits::events::{
    BlitzKeyEvent, BlitzPointerEvent, BlitzPointerId, KeyState, MouseEventButton,
    MouseEventButtons, PointerCoords, PointerDetails, UiEvent,
};
use crate::common::native_fixture::*;
use dioxus::prelude::*;
#[allow(unused_imports)]
use keyboard_types::{Code, Key, Location, Modifiers, NamedKey};
#[allow(unused_imports)]
use monoxus::foundation::form::collect_form_data;
#[allow(unused_imports)]
use monoxus_dom_forms::button::{Button, ButtonType};
use monoxus_dom_forms::otp_field::*;

fn send_char_and_pump<D: blitz_dom::Document>(
    harness: &mut blitz_test_harness::Harness<D>,
    ch: &str,
) {
    send_key_and_pump(harness, Key::Character(ch.to_string()), Code::Unidentified);
}

fn send_paste_and_pump<D: blitz_dom::Document>(
    harness: &mut blitz_test_harness::Harness<D>,
    text: &str,
) {
    harness.dispatch(UiEvent::untimed(blitz_traits::events::UiEventData::Paste(text.to_string())));
    drain_polls_and_resolve(harness);
    oxidase::frame::tick(std::time::Duration::from_millis(16));
    drain_polls_and_resolve(harness);
    harness.tick(0.01);
}


#[component]
fn NativeOtpFieldPointerApp() -> Element {
    let mut val = use_signal(|| String::from("1234"));
    let mut partial_val = use_signal(|| String::from("12"));

    rsx! {
        div {
            style: "padding: 16px; width: 400px; height: 220px; display: flex; flex-direction: column; gap: 16px;",
            div {
                id: "ptr-probe",
                "data-value": "{val}",
                "data-partial-value": "{partial_val}",
            }
            OtpFieldRoot {
                id: "ptr-pin-root",
                input_id: "ptr-otp-field",
                default_value: "1234".to_string(),
                max_length: 6,
                pattern: OtpFieldPattern::Digits,
                style: "display: flex; gap: 8px; width: 280px; height: 40px;",
                on_value_change: move |next: String| val.set(next),
                render_children: move |snap: OtpFieldSnapshot| rsx! {
                    for cell in snap.cells.iter() {
                        OtpFieldInput {
                            key: "{cell.index}",
                            id: "ptr-cell-{cell.index}",
                            style: "width: 36px; height: 36px;",
                            "data-char": cell.char.map(|c| c.to_string()).unwrap_or_default(),
                            "data-fake-caret": if cell.has_fake_caret { "true" } else { "false" },
                            index: cell.index,
                        }
                    }
                }
            }
            OtpFieldRoot {
                id: "ptr2-pin-root",
                input_id: "ptr2-otp-field",
                default_value: "12".to_string(),
                max_length: 6,
                pattern: OtpFieldPattern::Digits,
                style: "display: flex; gap: 8px; width: 280px; height: 40px;",
                on_value_change: move |next: String| partial_val.set(next),
                render_children: move |snap: OtpFieldSnapshot| rsx! {
                    for cell in snap.cells.iter() {
                        OtpFieldInput {
                            key: "{cell.index}",
                            id: "ptr2-cell-{cell.index}",
                            style: "width: 36px; height: 36px;",
                            "data-char": cell.char.map(|c| c.to_string()).unwrap_or_default(),
                            "data-fake-caret": if cell.has_fake_caret { "true" } else { "false" },
                            index: cell.index,
                        }
                    }
                }
            }
        }
    }
}

#[test]
fn test_native_otp_field_pointer_cell_targeting() {
    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut harness = mount_native_scenario(NativeOtpFieldPointerApp);

    // Clicking cell 0 on an unfocused OtpField ("1234") focuses and selects (0, 1) (not overwritten by handle_focus).
    click_and_pump(&mut harness, "#ptr-cell-0");
    assert_native_focus_id(&harness, "ptr-otp-field");
    assert_eq!(
        harness
            .attr("#ptr-otp-field", "data-otp-field-input-mss")
            .as_deref(),
        Some("0")
    );
    assert_eq!(
        harness
            .attr("#ptr-otp-field", "data-otp-field-input-mse")
            .as_deref(),
        Some("1")
    );
    assert_eq!(
        harness.attr("#ptr-cell-0", "data-active").as_deref(),
        Some("")
    );
    assert_eq!(
        harness.attr("#ptr-cell-3", "data-inactive").as_deref(),
        Some("")
    );

    // Blur and click cell 1 on unfocused OtpField ("1234") -> selects (1, 2), typing "9" replaces index 1 -> "1934".
    harness.base_mut().clear_focus();
    drain_polls_and_resolve(&mut harness);
    click_and_pump(&mut harness, "#ptr-cell-1");
    assert_native_focus_id(&harness, "ptr-otp-field");
    assert_eq!(
        harness
            .attr("#ptr-otp-field", "data-otp-field-input-mss")
            .as_deref(),
        Some("1")
    );
    assert_eq!(
        harness
            .attr("#ptr-otp-field", "data-otp-field-input-mse")
            .as_deref(),
        Some("2")
    );
    assert_eq!(
        harness.attr("#ptr-cell-1", "data-active").as_deref(),
        Some("")
    );

    send_char_and_pump(&mut harness, "9");
    assert_eq!(
        harness.attr("#ptr-probe", "data-value").as_deref(),
        Some("1934")
    );

    // Clicking an already-focused OtpField on cell 0 selects (0, 1) and allows immediate replacement.
    click_and_pump(&mut harness, "#ptr-cell-0");
    assert_eq!(
        harness
            .attr("#ptr-otp-field", "data-otp-field-input-mss")
            .as_deref(),
        Some("0")
    );
    assert_eq!(
        harness
            .attr("#ptr-otp-field", "data-otp-field-input-mse")
            .as_deref(),
        Some("1")
    );
    assert_eq!(
        harness.attr("#ptr-cell-0", "data-active").as_deref(),
        Some("")
    );

    // Clicking empty cell 5 when value is "12" clamps to cell 2 (2, 2) with fake caret.
    click_and_pump(&mut harness, "#ptr2-cell-5");
    assert_native_focus_id(&harness, "ptr2-otp-field");
    assert_eq!(
        harness
            .attr("#ptr2-otp-field", "data-otp-field-input-mss")
            .as_deref(),
        Some("2")
    );
    assert_eq!(
        harness
            .attr("#ptr2-otp-field", "data-otp-field-input-mse")
            .as_deref(),
        Some("2")
    );
    assert_eq!(
        harness.attr("#ptr2-cell-2", "data-active").as_deref(),
        Some("")
    );
    assert_eq!(
        harness.attr("#ptr2-cell-2", "data-fake-caret").as_deref(),
        Some("true")
    );
    assert_eq!(
        harness.attr("#ptr2-cell-5", "data-inactive").as_deref(),
        Some("")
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

fn pump_pointer_step<D: blitz_dom::Document>(harness: &mut blitz_test_harness::Harness<D>) {
    drain_polls_and_resolve(harness);
    oxidase::frame::tick(std::time::Duration::from_millis(16));
    drain_polls_and_resolve(harness);
    harness.tick(0.01);
}

fn drag_across_points<D: blitz_dom::Document>(
    harness: &mut blitz_test_harness::Harness<D>,
    points: &[(f32, f32)],
) {
    assert!(!points.is_empty());
    let (sx, sy) = points[0];
    harness.dispatch(UiEvent::untimed(blitz_traits::events::UiEventData::PointerDown(make_mouse_pointer_event(
        sx,
        sy,
        MouseEventButton::Main,
        MouseEventButtons::Primary,
    ))));
    pump_pointer_step(harness);
    for &(mx, my) in &points[1..] {
        harness.dispatch(UiEvent::untimed(blitz_traits::events::UiEventData::PointerMove(make_mouse_pointer_event(
            mx,
            my,
            MouseEventButton::Main,
            MouseEventButtons::Primary,
        ))));
        pump_pointer_step(harness);
    }
    let (ex, ey) = *points.last().unwrap();
    harness.dispatch(UiEvent::untimed(blitz_traits::events::UiEventData::PointerUp(make_mouse_pointer_event(
        ex,
        ey,
        MouseEventButton::Main,
        MouseEventButtons::empty(),
    ))));
    pump_pointer_step(harness);
}

fn assert_active_cells<D: blitz_dom::Document>(
    harness: &blitz_test_harness::Harness<D>,
    prefix: &str,
    total_cells: usize,
    expected_active: &[usize],
) {
    for idx in 0..total_cells {
        let sel = format!("#{prefix}-cell-{idx}");
        if expected_active.contains(&idx) {
            assert_eq!(
                harness.attr(&sel, "data-active").as_deref(),
                Some(""),
                "expected {sel} to be active"
            );
            assert_eq!(
                harness.attr(&sel, "data-inactive"),
                None,
                "expected {sel} not to have data-inactive"
            );
        } else {
            assert_eq!(
                harness.attr(&sel, "data-active"),
                None,
                "expected {sel} not to have data-active"
            );
            assert_eq!(
                harness.attr(&sel, "data-inactive").as_deref(),
                Some(""),
                "expected {sel} to be inactive"
            );
        }
    }
}

fn assert_input_selection<D: blitz_dom::Document>(
    harness: &blitz_test_harness::Harness<D>,
    input_sel: &str,
    expected_start: &str,
    expected_end: &str,
) {
    assert_eq!(
        harness
            .attr(input_sel, "data-otp-field-input-mss")
            .as_deref(),
        Some(expected_start),
        "unexpected mss for {input_sel}"
    );
    assert_eq!(
        harness
            .attr(input_sel, "data-otp-field-input-mse")
            .as_deref(),
        Some(expected_end),
        "unexpected mse for {input_sel}"
    );
}

#[component]
fn NativeOtpFieldMultiSelectApp() -> Element {
    let mut full_val = use_signal(|| String::from("123456"));
    let mut rtl_val = use_signal(|| String::from("123456"));
    let mut partial_val = use_signal(|| String::from("1234"));

    rsx! {
        div {
            style: "padding: 16px; width: 400px; height: 260px; display: flex; flex-direction: column; gap: 16px;",
            div {
                id: "ms-probe",
                "data-full-value": "{full_val}",
                "data-rtl-value": "{rtl_val}",
                "data-partial-value": "{partial_val}",
            }
            OtpFieldRoot {
                id: "ms-pin-root",
                input_id: "ms-otp-field",
                default_value: "123456".to_string(),
                max_length: 6,
                pattern: OtpFieldPattern::Digits,
                style: "display: flex; gap: 8px; width: 280px; height: 40px;",
                on_value_change: move |next: String| full_val.set(next),
                render_children: move |snap: OtpFieldSnapshot| rsx! {
                    for cell in snap.cells.iter() {
                        OtpFieldInput {
                            key: "{cell.index}",
                            id: "ms-cell-{cell.index}",
                            style: "width: 36px; height: 36px;",
                            "data-char": cell.char.map(|c| c.to_string()).unwrap_or_default(),
                            "data-fake-caret": if cell.has_fake_caret { "true" } else { "false" },
                            index: cell.index,
                        }
                    }
                }
            }
            OtpFieldRoot {
                id: "rtl-pin-root",
                input_id: "rtl-otp-field",
                default_value: "123456".to_string(),
                max_length: 6,
                pattern: OtpFieldPattern::Digits,
                paste_transformer: Callback::new(|s: String| s.replace('-', "")),
                style: "display: flex; gap: 8px; width: 280px; height: 40px;",
                on_value_change: move |next: String| rtl_val.set(next),
                render_children: move |snap: OtpFieldSnapshot| rsx! {
                    for cell in snap.cells.iter() {
                        OtpFieldInput {
                            key: "{cell.index}",
                            id: "rtl-cell-{cell.index}",
                            style: "width: 36px; height: 36px;",
                            "data-char": cell.char.map(|c| c.to_string()).unwrap_or_default(),
                            "data-fake-caret": if cell.has_fake_caret { "true" } else { "false" },
                            index: cell.index,
                        }
                    }
                }
            }
            OtpFieldRoot {
                id: "sa2-pin-root",
                input_id: "sa2-otp-field",
                default_value: "1234".to_string(),
                max_length: 6,
                pattern: OtpFieldPattern::Digits,
                style: "display: flex; gap: 8px; width: 280px; height: 40px;",
                on_value_change: move |next: String| partial_val.set(next),
                render_children: move |snap: OtpFieldSnapshot| rsx! {
                    for cell in snap.cells.iter() {
                        OtpFieldInput {
                            key: "{cell.index}",
                            id: "sa2-cell-{cell.index}",
                            style: "width: 36px; height: 36px;",
                            "data-char": cell.char.map(|c| c.to_string()).unwrap_or_default(),
                            "data-fake-caret": if cell.has_fake_caret { "true" } else { "false" },
                            index: cell.index,
                        }
                    }
                }
            }
        }
    }
}

#[test]
fn test_native_otp_field_single_cell_drag_select_all_and_flush_paste() {
    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut harness = mount_native_scenario(NativeOtpFieldMultiSelectApp);

    // 1. Single click on cell 1 of "123456" WITH micro PointerMove (+4px inside cell 1)
    // stays single cell [1, 2).
    let (c1x, c1y) = harness.center_of("#ms-cell-1");
    drag_across_points(&mut harness, &[(c1x, c1y), (c1x + 4.0, c1y)]);
    assert_native_focus_id(&harness, "ms-otp-field");
    assert_input_selection(&harness, "#ms-otp-field", "1", "2");
    assert_active_cells(&harness, "ms", 6, &[1]);

    // 2. Dragging mouse from cell 1 to cell 3 does NOT multi-select — stays single cell [1, 2).
    let (c2x, c2y) = harness.center_of("#ms-cell-2");
    let (c3x, c3y) = harness.center_of("#ms-cell-3");
    drag_across_points(&mut harness, &[(c1x, c1y), (c2x, c2y), (c3x, c3y)]);
    assert_input_selection(&harness, "#ms-otp-field", "1", "2");
    assert_active_cells(&harness, "ms", 6, &[1]);

    // 3. Cmd/Ctrl+A does NOT multi-select — stays single cell [1, 2).
    send_key_and_pump_with(
        &mut harness,
        Key::Character("a".into()),
        Code::KeyA,
        Modifiers::META,
    );
    assert_input_selection(&harness, "#ms-otp-field", "1", "2");
    assert_active_cells(&harness, "ms", 6, &[1]);

    send_key_and_pump_with(
        &mut harness,
        Key::Character("a".into()),
        Code::KeyA,
        Modifiers::CONTROL,
    );
    assert_input_selection(&harness, "#ms-otp-field", "1", "2");
    assert_active_cells(&harness, "ms", 6, &[1]);

    // 5. Cmd/Ctrl+Backspace clears "123456" -> "" with cell 0 active + fake caret (0, 0).
    send_key_and_pump_with(
        &mut harness,
        Key::Named(NamedKey::Backspace),
        Code::Backspace,
        Modifiers::META,
    );
    assert_eq!(
        harness.attr("#ms-probe", "data-full-value").as_deref(),
        Some("")
    );
    assert_input_selection(&harness, "#ms-otp-field", "0", "0");
    assert_active_cells(&harness, "ms", 6, &[0]);
    assert_eq!(
        harness.attr("#ms-cell-0", "data-fake-caret").as_deref(),
        Some("true")
    );

    // 6a. Flush-from-0 paste: from cell 2 on "123456", pasting invalid "abc" leaves "123456" unchanged.
    click_and_pump(&mut harness, "#rtl-cell-2");
    assert_native_focus_id(&harness, "rtl-otp-field");
    assert_input_selection(&harness, "#rtl-otp-field", "2", "3");
    send_paste_and_pump(&mut harness, "abc");
    assert_eq!(
        harness.attr("#ms-probe", "data-rtl-value").as_deref(),
        Some("123456")
    );
    assert_input_selection(&harness, "#rtl-otp-field", "2", "3");
    assert_active_cells(&harness, "rtl", 6, &[2]);

    // 6b. Flush-from-0 paste: from cell 5 on "123456", pasting "654-321" (with hyphen transformer)
    // replaces entire value -> "654321" with cell 5 active [5, 6).
    click_and_pump(&mut harness, "#rtl-cell-5");
    assert_input_selection(&harness, "#rtl-otp-field", "5", "6");
    send_paste_and_pump(&mut harness, "654-321");
    assert_eq!(
        harness.attr("#ms-probe", "data-rtl-value").as_deref(),
        Some("654321")
    );
    assert_input_selection(&harness, "#rtl-otp-field", "5", "6");
    assert_active_cells(&harness, "rtl", 6, &[5]);

    // 6c. Flush-from-0 paste: from cell 2 on "654321", pasting "89" replaces entire value -> "89"
    // with insert caret at cell 2 (2, 2).
    click_and_pump(&mut harness, "#rtl-cell-2");
    assert_input_selection(&harness, "#rtl-otp-field", "2", "3");
    send_paste_and_pump(&mut harness, "89");
    assert_eq!(
        harness.attr("#ms-probe", "data-rtl-value").as_deref(),
        Some("89")
    );
    assert_input_selection(&harness, "#rtl-otp-field", "2", "2");
    assert_active_cells(&harness, "rtl", 6, &[2]);
    assert_eq!(
        harness.attr("#rtl-cell-2", "data-fake-caret").as_deref(),
        Some("true")
    );
}

#[test]
fn test_native_otp_field_shift_arrow_filled_and_empty_cells() {
    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut harness = mount_native_scenario(NativeOtpFieldMultiSelectApp);

    // 4a. Shift+ArrowLeft / Shift+ArrowRight moves single cell (no multi-cell range) on filled cells.
    click_and_pump(&mut harness, "#ms-cell-3");
    assert_native_focus_id(&harness, "ms-otp-field");
    assert_input_selection(&harness, "#ms-otp-field", "3", "4");
    assert_active_cells(&harness, "ms", 6, &[3]);

    send_key_and_pump_with(
        &mut harness,
        Key::Named(NamedKey::ArrowLeft),
        Code::ArrowLeft,
        Modifiers::SHIFT,
    );
    assert_input_selection(&harness, "#ms-otp-field", "2", "3");
    assert_active_cells(&harness, "ms", 6, &[2]);

    send_key_and_pump_with(
        &mut harness,
        Key::Named(NamedKey::ArrowLeft),
        Code::ArrowLeft,
        Modifiers::SHIFT,
    );
    assert_input_selection(&harness, "#ms-otp-field", "1", "2");
    assert_active_cells(&harness, "ms", 6, &[1]);

    send_key_and_pump_with(
        &mut harness,
        Key::Named(NamedKey::ArrowRight),
        Code::ArrowRight,
        Modifiers::SHIFT,
    );
    assert_input_selection(&harness, "#ms-otp-field", "2", "3");
    assert_active_cells(&harness, "ms", 6, &[2]);

    send_key_and_pump_with(
        &mut harness,
        Key::Named(NamedKey::ArrowRight),
        Code::ArrowRight,
        Modifiers::SHIFT,
    );
    assert_input_selection(&harness, "#ms-otp-field", "3", "4");
    assert_active_cells(&harness, "ms", 6, &[3]);

    // 4b. Shift+ArrowLeft / Shift+ArrowRight moves single cell on empty insert caret ("1234" -> (4, 4)).
    click_and_pump(&mut harness, "#sa2-cell-4");
    assert_native_focus_id(&harness, "sa2-otp-field");
    assert_input_selection(&harness, "#sa2-otp-field", "4", "4");
    assert_active_cells(&harness, "sa2", 6, &[4]);
    assert_eq!(
        harness.attr("#sa2-cell-4", "data-fake-caret").as_deref(),
        Some("true")
    );

    send_key_and_pump_with(
        &mut harness,
        Key::Named(NamedKey::ArrowLeft),
        Code::ArrowLeft,
        Modifiers::SHIFT,
    );
    assert_input_selection(&harness, "#sa2-otp-field", "3", "4");
    assert_active_cells(&harness, "sa2", 6, &[3]);

    send_key_and_pump_with(
        &mut harness,
        Key::Named(NamedKey::ArrowLeft),
        Code::ArrowLeft,
        Modifiers::SHIFT,
    );
    assert_input_selection(&harness, "#sa2-otp-field", "2", "3");
    assert_active_cells(&harness, "sa2", 6, &[2]);

    send_key_and_pump_with(
        &mut harness,
        Key::Named(NamedKey::ArrowRight),
        Code::ArrowRight,
        Modifiers::SHIFT,
    );
    assert_input_selection(&harness, "#sa2-otp-field", "3", "4");
    assert_active_cells(&harness, "sa2", 6, &[3]);

    send_key_and_pump_with(
        &mut harness,
        Key::Named(NamedKey::ArrowRight),
        Code::ArrowRight,
        Modifiers::SHIFT,
    );
    assert_input_selection(&harness, "#sa2-otp-field", "4", "4");
    assert_active_cells(&harness, "sa2", 6, &[4]);
    assert_eq!(
        harness.attr("#sa2-cell-4", "data-fake-caret").as_deref(),
        Some("true")
    );
}
