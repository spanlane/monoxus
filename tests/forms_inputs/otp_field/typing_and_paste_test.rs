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

fn send_arrow_left_and_pump<D: blitz_dom::Document>(harness: &mut blitz_test_harness::Harness<D>) {
    #[cfg(target_os = "macos")]
    {
        harness.dispatch(UiEvent::untimed(
            blitz_traits::events::UiEventData::AppleStandardKeybinding(SmolStr::new("moveLeft:")),
        ));
        let up_event = BlitzKeyEvent {
            key: Key::Named(NamedKey::ArrowLeft),
            code: Code::ArrowLeft,
            modifiers: Modifiers::default(),
            location: Location::Standard,
            is_auto_repeating: false,
            is_composing: false,
            state: KeyState::Released,
            text: None,
        };
        harness.dispatch(UiEvent::untimed(blitz_traits::events::UiEventData::KeyUp(up_event)));
        drain_polls_and_resolve(harness);
        oxidase::frame::tick(std::time::Duration::from_millis(16));
        drain_polls_and_resolve(harness);
        harness.tick(0.01);
    }
    #[cfg(not(target_os = "macos"))]
    {
        send_key_and_pump(harness, Key::Named(NamedKey::ArrowLeft), Code::ArrowLeft);
    }
}

fn send_backspace_and_pump<D: blitz_dom::Document>(harness: &mut blitz_test_harness::Harness<D>) {
    #[cfg(target_os = "macos")]
    {
        harness.dispatch(UiEvent::untimed(
            blitz_traits::events::UiEventData::AppleStandardKeybinding(SmolStr::new(
                "deleteBackward:",
            )),
        ));
        let up_event = BlitzKeyEvent {
            key: Key::Named(NamedKey::Backspace),
            code: Code::Backspace,
            modifiers: Modifiers::default(),
            location: Location::Standard,
            is_auto_repeating: false,
            is_composing: false,
            state: KeyState::Released,
            text: None,
        };
        harness.dispatch(UiEvent::untimed(blitz_traits::events::UiEventData::KeyUp(up_event)));
        drain_polls_and_resolve(harness);
        oxidase::frame::tick(std::time::Duration::from_millis(16));
        drain_polls_and_resolve(harness);
        harness.tick(0.01);
    }
    #[cfg(not(target_os = "macos"))]
    {
        send_key_and_pump(harness, Key::Named(NamedKey::Backspace), Code::Backspace);
    }
}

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
fn NativeOtpFieldTypingApp() -> Element {
    let mut val = use_signal(String::new);
    let mut complete_count = use_signal(|| 0usize);
    let mut completed_val = use_signal(String::new);

    rsx! {
        div {
            style: "padding: 16px; width: 400px; height: 120px;",
            div {
                id: "pin-probe",
                "data-value": "{val}",
                "data-complete-count": "{complete_count}",
                "data-completed-val": "{completed_val}",
            }
            OtpFieldRoot {
                id: "pin-root",
                input_id: "otp-field",
                max_length: 6,
                pattern: OtpFieldPattern::Digits,
                style: "display: flex; gap: 8px; width: 280px; height: 40px;",
                on_value_change: move |next: String| val.set(next),
                on_complete: move |full: String| {
                    complete_count += 1;
                    completed_val.set(full);
                },
                render_children: move |snap: OtpFieldSnapshot| rsx! {
                    for cell in snap.cells.iter() {
                        OtpFieldInput {
                            key: "{cell.index}",
                            id: "pin-cell-{cell.index}",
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
fn test_native_otp_field_focus_typing_pattern_and_on_complete() {
    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut harness = mount_native_scenario(NativeOtpFieldTypingApp);

    // Click root area -> hits overlaid <input> and sets focus + cell 0 active with fake caret.
    click_and_pump(&mut harness, "#pin-root");
    assert_native_focus_id(&harness, "otp-field");
    assert_eq!(
        harness.attr("#pin-cell-0", "data-active").as_deref(),
        Some("")
    );
    assert_eq!(harness.attr("#pin-cell-0", "data-inactive"), None);
    assert_eq!(
        harness.attr("#pin-cell-0", "data-fake-caret").as_deref(),
        Some("true")
    );
    assert_eq!(
        harness.attr("#pin-cell-1", "data-inactive").as_deref(),
        Some("")
    );

    // Invalid non-digit characters are rejected while Digits pattern is active.
    send_char_and_pump(&mut harness, "a");
    send_char_and_pump(&mut harness, "$");
    assert_eq!(
        harness.attr("#pin-probe", "data-value").as_deref(),
        Some("")
    );
    assert_eq!(
        harness.attr("#pin-cell-0", "data-active").as_deref(),
        Some("")
    );

    // Type 6 digits sequentially -> advances active cell and fires on_complete once.
    for (idx, digit) in ["1", "2", "3", "4", "5", "6"].iter().enumerate() {
        send_char_and_pump(&mut harness, digit);
        if idx < 5 {
            let active_sel = format!("#pin-cell-{}", idx + 1);
            assert_eq!(
                harness.attr(&active_sel, "data-active").as_deref(),
                Some("")
            );
            assert_eq!(
                harness.attr(&active_sel, "data-fake-caret").as_deref(),
                Some("true")
            );
        }
    }

    assert_eq!(
        harness.attr("#pin-probe", "data-value").as_deref(),
        Some("123456")
    );
    assert_eq!(
        harness.attr("#pin-probe", "data-complete-count").as_deref(),
        Some("1")
    );
    assert_eq!(
        harness.attr("#pin-probe", "data-completed-val").as_deref(),
        Some("123456")
    );
    assert_eq!(
        harness.attr("#pin-cell-5", "data-active").as_deref(),
        Some("")
    );
    assert_eq!(
        harness.attr("#pin-cell-5", "data-fake-caret").as_deref(),
        Some("false")
    );

    // Typing a 7th digit when full overwrites the last cell ("123456" -> "123457")
    // without re-firing edge-triggered on_complete.
    send_char_and_pump(&mut harness, "7");
    assert_eq!(
        harness.attr("#pin-probe", "data-value").as_deref(),
        Some("123457")
    );
    assert_eq!(
        harness.attr("#pin-probe", "data-complete-count").as_deref(),
        Some("1")
    );
    assert_eq!(
        harness.attr("#pin-probe", "data-completed-val").as_deref(),
        Some("123456")
    );
    assert_eq!(
        harness.attr("#pin-cell-5", "data-active").as_deref(),
        Some("")
    );
    assert_eq!(
        harness.attr("#pin-cell-5", "data-fake-caret").as_deref(),
        Some("false")
    );

    // Clicking the filled last cell while already focused preserves [5, 6) selection
    // and allows immediate consecutive overwrites ("8" -> "9").
    click_and_pump(&mut harness, "#pin-cell-5");
    assert_eq!(
        harness
            .attr("#otp-field", "data-otp-field-input-mss")
            .as_deref(),
        Some("5")
    );
    assert_eq!(
        harness
            .attr("#otp-field", "data-otp-field-input-mse")
            .as_deref(),
        Some("6")
    );
    send_char_and_pump(&mut harness, "8");
    assert_eq!(
        harness.attr("#pin-probe", "data-value").as_deref(),
        Some("123458")
    );
    send_char_and_pump(&mut harness, "9");
    assert_eq!(
        harness.attr("#pin-probe", "data-value").as_deref(),
        Some("123459")
    );
    assert_eq!(
        harness.attr("#pin-probe", "data-complete-count").as_deref(),
        Some("1")
    );

    // ArrowLeft from full input steps to cell 4 ('5') and allows replacement.
    send_arrow_left_and_pump(&mut harness);
    assert_eq!(
        harness.attr("#pin-cell-4", "data-active").as_deref(),
        Some("")
    );
    send_char_and_pump(&mut harness, "0");
    assert_eq!(
        harness.attr("#pin-probe", "data-value").as_deref(),
        Some("123409")
    );
    assert_eq!(
        harness.attr("#pin-cell-5", "data-active").as_deref(),
        Some("")
    );

    // Blur -> all cells become inactive.
    harness.base_mut().clear_focus();
    drain_polls_and_resolve(&mut harness);
    assert_eq!(
        harness.attr("#pin-cell-5", "data-inactive").as_deref(),
        Some("")
    );
    assert_eq!(harness.attr("#pin-cell-5", "data-active"), None);

    // Clicking the filled last cell from unfocused restores focus, selects [5, 6),
    // supports immediate overwrite, and Backspace returns cell 5 to insert mode with fake caret.
    click_and_pump(&mut harness, "#pin-cell-5");
    assert_native_focus_id(&harness, "otp-field");
    assert_eq!(
        harness
            .attr("#otp-field", "data-otp-field-input-mss")
            .as_deref(),
        Some("5")
    );
    assert_eq!(
        harness
            .attr("#otp-field", "data-otp-field-input-mse")
            .as_deref(),
        Some("6")
    );
    assert_eq!(
        harness.attr("#pin-cell-5", "data-active").as_deref(),
        Some("")
    );
    send_char_and_pump(&mut harness, "8");
    assert_eq!(
        harness.attr("#pin-probe", "data-value").as_deref(),
        Some("123408")
    );
    send_backspace_and_pump(&mut harness);
    assert_eq!(
        harness.attr("#pin-probe", "data-value").as_deref(),
        Some("12340")
    );
    assert_eq!(
        harness
            .attr("#otp-field", "data-otp-field-input-mss")
            .as_deref(),
        Some("5")
    );
    assert_eq!(
        harness
            .attr("#otp-field", "data-otp-field-input-mse")
            .as_deref(),
        Some("5")
    );
    assert_eq!(
        harness.attr("#pin-cell-5", "data-active").as_deref(),
        Some("")
    );
    assert_eq!(
        harness.attr("#pin-cell-5", "data-fake-caret").as_deref(),
        Some("true")
    );

    // Paste overflow still clamps strictly to max_length=6 ("123456789" -> "123456").
    let mut paste_harness = mount_native_scenario(NativeOtpFieldTypingApp);
    click_and_pump(&mut paste_harness, "#pin-root");
    send_paste_and_pump(&mut paste_harness, "123456789");
    assert_eq!(
        paste_harness.attr("#pin-probe", "data-value").as_deref(),
        Some("123456")
    );
    assert_eq!(
        paste_harness
            .attr("#pin-probe", "data-complete-count")
            .as_deref(),
        Some("1")
    );
}

#[test]
fn test_native_otp_field_mid_string_navigation_replacement_and_backspace() {
    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut harness = mount_native_scenario(NativeOtpFieldTypingApp);

    focus_node(&mut harness, "#otp-field");
    for d in ["1", "2", "3", "4"] {
        send_char_and_pump(&mut harness, d);
    }
    assert_eq!(
        harness.attr("#pin-probe", "data-value").as_deref(),
        Some("1234")
    );
    assert_eq!(
        harness.attr("#pin-cell-4", "data-active").as_deref(),
        Some("")
    );

    // Move left twice -> cell 3 ('4'), then cell 2 ('3').
    send_arrow_left_and_pump(&mut harness);
    assert_eq!(
        harness.attr("#pin-cell-3", "data-active").as_deref(),
        Some("")
    );
    send_arrow_left_and_pump(&mut harness);
    assert_eq!(
        harness.attr("#pin-cell-2", "data-active").as_deref(),
        Some("")
    );

    // Replace cell 2 with '9' -> value becomes "1294", active moves to cell 3.
    send_char_and_pump(&mut harness, "9");
    assert_eq!(
        harness.attr("#pin-probe", "data-value").as_deref(),
        Some("1294")
    );
    assert_eq!(
        harness.attr("#pin-cell-3", "data-active").as_deref(),
        Some("")
    );

    // Backspace from end of "123" deletes last digit cleanly.
    let mut bs_harness = mount_native_scenario(NativeOtpFieldTypingApp);
    focus_node(&mut bs_harness, "#otp-field");
    for d in ["1", "2", "3"] {
        send_char_and_pump(&mut bs_harness, d);
    }
    send_backspace_and_pump(&mut bs_harness);
    assert_eq!(
        bs_harness.attr("#pin-probe", "data-value").as_deref(),
        Some("12")
    );
    assert_eq!(
        bs_harness.attr("#pin-cell-2", "data-active").as_deref(),
        Some("")
    );
    assert_eq!(
        bs_harness.attr("#pin-cell-2", "data-fake-caret").as_deref(),
        Some("true")
    );
}

#[component]
fn NativeOtpFieldPasteMaskAndFormApp() -> Element {
    let mut val = use_signal(|| String::from("12"));
    let mut completed = use_signal(String::new);

    rsx! {
        div {
            style: "padding: 16px; width: 500px; height: 220px;",
            div {
                id: "form-probe",
                "data-val": "{val}",
                "data-completed": "{completed}",
            }
            form {
                id: "otp-form",
                style: "display: flex; flex-direction: column; gap: 12px;",
                OtpFieldRoot {
                    id: "otp-pin-root",
                    input_id: "otp-otp-field",
                    name: "otp".to_string(),
                    default_value: "12".to_string(),
                    max_length: 6,
                    mask: true,
                    mask_char: '*',
                    pattern: OtpFieldPattern::Digits,
                    paste_transformer: Callback::new(|s: String| s.replace('-', "")),
                    style: "display: flex; gap: 6px; width: 260px; height: 40px;",
                    on_value_change: move |next: String| val.set(next),
                    on_complete: move |full: String| completed.set(full),
                    OtpFieldInput { id: "otp-cell-0", index: 0, style: "width: 36px; height: 36px;" }
                    OtpFieldInput { id: "otp-cell-1", index: 1, style: "width: 36px; height: 36px;" }
                    OtpFieldInput { id: "otp-cell-2", index: 2, style: "width: 36px; height: 36px;" }
                    OtpFieldInput { id: "otp-cell-3", index: 3, style: "width: 36px; height: 36px;" }
                    OtpFieldInput { id: "otp-cell-4", index: 4, style: "width: 36px; height: 36px;" }
                    OtpFieldInput { id: "otp-cell-5", index: 5, style: "width: 36px; height: 36px;" }
                }
                Button {
                    id: "otp-reset-btn".to_string(),
                    r#type: ButtonType::Reset,
                    style: "width: 100px; height: 32px;".to_string(),
                    "Reset"
                }
            }
        }
    }
}

#[test]
fn test_native_otp_field_paste_mask_and_form_reset() {
    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut harness = mount_native_scenario(NativeOtpFieldPasteMaskAndFormApp);
    advance_frame_and_pump(&mut harness, 0.016);

    // Mask renders '*' inside populated cells while FormData holds raw "12".
    assert_eq!(harness.text_content("#otp-cell-0"), "*");
    assert_eq!(harness.text_content("#otp-cell-1"), "*");
    assert_eq!(harness.text_content("#otp-cell-2"), "");
    assert_eq!(
        collect_form_data("otp-form").expect("initial otp-form data"),
        vec![("otp".to_string(), "12".to_string())]
    );

    // Focus input and paste "1234-56" (flush-from-0 replaces "12" -> "123456").
    focus_node(&mut harness, "#otp-otp-field");
    send_paste_and_pump(&mut harness, "1234-56");

    assert_eq!(
        harness.attr("#form-probe", "data-val").as_deref(),
        Some("123456")
    );
    assert_eq!(
        harness.attr("#form-probe", "data-completed").as_deref(),
        Some("123456")
    );
    assert_eq!(harness.text_content("#otp-cell-5"), "*");
    assert_eq!(
        collect_form_data("otp-form").expect("pasted otp-form data"),
        vec![("otp".to_string(), "123456".to_string())]
    );

    // Trigger native <form> reset -> restores default_value "12" in state, cells, and FormData.
    click_and_pump(&mut harness, "#otp-reset-btn");
    assert_eq!(
        harness.attr("#form-probe", "data-val").as_deref(),
        Some("12")
    );
    assert_eq!(harness.text_content("#otp-cell-0"), "*");
    assert_eq!(harness.text_content("#otp-cell-1"), "*");
    assert_eq!(harness.text_content("#otp-cell-2"), "");
    assert_eq!(
        collect_form_data("otp-form").expect("post-reset otp-form data"),
        vec![("otp".to_string(), "12".to_string())]
    );
}
