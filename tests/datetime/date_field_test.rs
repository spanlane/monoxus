use dioxus::prelude::*;
use monoxus::foundation::{
        date_time::{
            CalendarDate, CalendarDateTime, CalendarLocale, CalendarTime, DateValue,
            EditableSegmentKind, Granularity, HourCycle,
        },
        shared::ScopeHandle,
    };
use monoxus_dom_datetime::date_field::{
        DATE_FIELD_PARTS, DateField, DateFieldInput, DateFieldLabel, DateFieldPart,
        DateFieldRelationships, DateFieldRoot, DateFieldSegment, DateFieldSegmentItem,
        use_date_field_context,
    };

fn d(y: i32, m: u8, day: u8) -> DateValue {
    DateValue::Date(CalendarDate::new(y, m, day).expect("valid date"))
}

#[test]
fn date_field_public_contracts_and_vdom_smoke() {
    assert_eq!(
        DATE_FIELD_PARTS
            .iter()
            .map(DateFieldPart::as_str)
            .collect::<Vec<_>>(),
        ["input", "label", "segment"]
    );
    let scope = ScopeHandle::root("date-field").child("contract");
    let rels = DateFieldRelationships::new(scope.clone());
    assert_eq!(rels.input_id(), scope.qualify("input"));
    assert_eq!(rels.label_id(), scope.qualify("label"));

    #[component]
    fn DateFieldVdomProbe() -> Element {
        let ctx = use_date_field_context();
        let segs = ctx.segments();
        assert_eq!(segs.len(), 5);
        rsx! {
            DateFieldLabel { "Birthday" }
            DateFieldInput {
                name: Some("birthday".to_string()),
                for seg in segs {
                    DateFieldSegment {
                        key: "{seg.index}",
                        part: seg.kind(),
                        index: Some(seg.index),
                    }
                }
            }
        }
    }

    #[component]
    fn DateFieldVdomApp() -> Element {
        rsx! {
            DateField {
                id: "vdom-df",
                default_value: d(2026, 4, 15),
                DateFieldVdomProbe {}
            }
        }
    }

    let mut dom = VirtualDom::new(DateFieldVdomApp);
    dom.rebuild_in_place();

    #[component]
    fn DateTimeRenderChildrenApp() -> Element {
        let dt = DateValue::DateTime(CalendarDateTime::new(
            CalendarDate::new(2026, 4, 15).unwrap(),
            CalendarTime::from_hms(14, 30, 0).unwrap(),
        ));
        rsx! {
            DateFieldRoot {
                id: "vdom-dtf",
                default_value: dt,
                granularity: Granularity::Minute,
                hour_cycle: HourCycle::H24,
                locale: CalendarLocale::Iso,
                DateFieldLabel { "Appointment" }
                DateFieldInput {
                    name: Some("appt".to_string()),
                    render_children: move |segments: Vec<DateFieldSegmentItem>| rsx! {
                        for seg in segments {
                            DateFieldSegment {
                                key: "{seg.index}",
                                part: seg.kind(),
                                index: Some(seg.index),
                            }
                        }
                    }
                }
            }
        }
    }

    let mut dt_dom = VirtualDom::new(DateTimeRenderChildrenApp);
    dt_dom.rebuild_in_place();
}

#[test]
fn date_value_fm_dt5_clamp_preserves_date_vs_datetime_variant() {
    let day = CalendarDate::new(2026, 4, 10).unwrap();
    let date_only = DateValue::Date(day);
    let midnight_dt = DateValue::DateTime(CalendarDateTime::new(
        day,
        CalendarTime::from_hms(0, 0, 0).unwrap(),
    ));

    // Equal chronologically -> preserves original Date vs DateTime(00:00:00) variant via compare_chronological.
    assert_eq!(date_only.clamp(Some(midnight_dt), None), date_only);
    assert!(matches!(
        date_only.clamp(Some(midnight_dt), None),
        DateValue::Date(_)
    ));
    assert_eq!(midnight_dt.clamp(None, Some(date_only)), midnight_dt);
    assert!(matches!(
        midnight_dt.clamp(None, Some(date_only)),
        DateValue::DateTime(_)
    ));

    // Strictly out-of-bounds clamps to min/max.
    assert_eq!(d(2026, 4, 1).clamp(Some(date_only), None), date_only);
    assert_eq!(d(2026, 4, 25).clamp(None, Some(date_only)), date_only);
}

#[cfg(feature = "native")]
mod native_tests {
    use blitz_traits::SmolStr;
    use blitz_traits::events::{BlitzKeyEvent, KeyState, UiEvent, UiEventData};
    use keyboard_types::{Code, Key, Location, Modifiers, NamedKey};

    use super::*;
    use crate::common::native_fixture::{
        NATIVE_TEST_LOCK, assert_native_focus_id, click_and_pump, drain_polls_and_resolve,
        focus_node, mount_native_scenario, send_key_and_pump,
    };

    fn send_key_without_frame_tick(
        harness: &mut blitz_test_harness::Harness<dioxus_native_dom::DioxusDocument>,
        key: Key,
        code: Code,
    ) {
        let text = match &key {
            Key::Character(t) => Some(SmolStr::new(t)),
            _ => None,
        };
        let down = BlitzKeyEvent {
            key: key.clone(),
            code,
            modifiers: Modifiers::default(),
            location: Location::Standard,
            is_auto_repeating: false,
            is_composing: false,
            state: KeyState::Pressed,
            text,
        };
        let up = BlitzKeyEvent {
            key,
            code,
            modifiers: Modifiers::default(),
            location: Location::Standard,
            is_auto_repeating: false,
            is_composing: false,
            state: KeyState::Released,
            text: None,
        };
        harness.dispatch(UiEvent::untimed(UiEventData::KeyDown(down)));
        harness.dispatch(UiEvent::untimed(UiEventData::KeyUp(up)));
        drain_polls_and_resolve(harness);
    }

    #[component]
    fn NativeDateFieldScenario() -> Element {
        rsx! {
            div {
                style: "padding: 16px;",
                DateFieldRoot {
                    id: "native-df",
                    locale: CalendarLocale::EnUs,
                    min_value: d(2026, 1, 10),
                    max_value: d(2026, 12, 20),
                    default_placeholder: d(2026, 3, 15),
                    DateFieldLabel {
                        id: "df-label",
                        style: "display: block; width: 120px; height: 24px;",
                        "Event Date"
                    }
                    DateFieldInput {
                        id: "df-input",
                        name: Some("event_date".to_string()),
                        style: "display: flex; gap: 4px;",
                        render_children: move |segments: Vec<DateFieldSegmentItem>| rsx! {
                            for seg in segments {
                                DateFieldSegment {
                                    key: "{seg.index}",
                                    id: format!("df-seg-{}", seg.index),
                                    part: seg.kind(),
                                    index: Some(seg.index),
                                    style: "display: inline-block; min-width: 24px; height: 24px;",
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn native_date_field_digit_entry_auto_advance_validation_and_hidden_input() {
        let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let mut harness = mount_native_scenario(NativeDateFieldScenario);

        // Label click focuses first editable segment (month = index 0)
        click_and_pump(&mut harness, "#df-label");
        assert_native_focus_id(&harness, "df-seg-0");
        assert_eq!(
            harness.attr("#df-seg-0", "role").as_deref(),
            Some("spinbutton")
        );
        assert_eq!(
            harness.attr("#df-seg-0", "data-segment").as_deref(),
            Some("month")
        );
        assert_eq!(
            harness.attr("#df-seg-0", "data-placeholder").as_deref(),
            Some("")
        );

        // Type "4" in month (> 1) -> "04" and auto-advances to day (index 2)
        send_key_and_pump(&mut harness, Key::Character("4".into()), Code::Digit4);
        assert_eq!(harness.text_content("#df-seg-0"), "04");
        assert_eq!(harness.attr("#df-seg-0", "data-placeholder"), None);
        assert_native_focus_id(&harness, "df-seg-2");

        // Type "1" then "8" in day -> "18" and auto-advances to year (index 4)
        send_key_and_pump(&mut harness, Key::Character("1".into()), Code::Digit1);
        assert_native_focus_id(&harness, "df-seg-2");
        send_key_and_pump(&mut harness, Key::Character("8".into()), Code::Digit8);
        assert_eq!(harness.text_content("#df-seg-2"), "18");
        assert_native_focus_id(&harness, "df-seg-4");

        // Type "2026" in year -> commits 2026-04-18 into hidden input
        send_key_and_pump(&mut harness, Key::Character("2".into()), Code::Digit2);
        send_key_and_pump(&mut harness, Key::Character("0".into()), Code::Digit0);
        send_key_and_pump(&mut harness, Key::Character("2".into()), Code::Digit2);
        send_key_and_pump(&mut harness, Key::Character("6".into()), Code::Digit6);
        assert_eq!(harness.text_content("#df-seg-4"), "2026");
        assert_eq!(
            harness.attr("input[name='event_date']", "value").as_deref(),
            Some("2026-04-18")
        );
        assert_eq!(harness.attr("#df-input", "data-invalid"), None);

        // ArrowDown on year -> 2025 (< min_value 2026-01-10) -> data-invalid="" + aria-invalid="true"
        focus_node(&mut harness, "#df-seg-4");
        send_key_and_pump(
            &mut harness,
            Key::Named(NamedKey::ArrowDown),
            Code::ArrowDown,
        );
        assert_eq!(harness.text_content("#df-seg-4"), "2025");
        assert_eq!(
            harness.attr("#df-input", "data-invalid").as_deref(),
            Some("")
        );
        assert_eq!(
            harness.attr("#df-seg-4", "aria-invalid").as_deref(),
            Some("true")
        );

        // Declarative VisuallyHidden live region (5C D-6)
        assert_eq!(
            harness.attr("[role='status']", "aria-live").as_deref(),
            Some("polite")
        );
    }

    #[component]
    fn NativeDateFieldRemediationScenario() -> Element {
        rsx! {
            div {
                style: "padding: 16px;",
                form {
                    id: "df-rem-form",
                    DateFieldRoot {
                        id: "df-rem-default",
                        locale: CalendarLocale::EnUs,
                        default_value: d(2026, 6, 15),
                        required: true,
                        DateFieldLabel {
                            id: "df-custom-lbl",
                            style: "display: block; width: 120px; height: 24px;",
                            "Default Date"
                        }
                        DateFieldInput {
                            id: "df-rem-input",
                            name: Some("rem_default".to_string()),
                            style: "display: flex; gap: 4px;",
                            render_children: move |segments: Vec<DateFieldSegmentItem>| rsx! {
                                for seg in segments {
                                    DateFieldSegment {
                                        key: "{seg.index}",
                                        id: format!("df-rem-seg-{}", seg.index),
                                        part: seg.kind(),
                                        index: Some(seg.index),
                                        style: "display: inline-block; min-width: 24px; height: 24px;",
                                    }
                                }
                            }
                        }
                    }
                    DateFieldRoot {
                        id: "df-rem-empty",
                        locale: CalendarLocale::EnUs,
                        DateFieldLabel { id: "df-empty-lbl", "Empty Date" }
                        DateFieldInput {
                            id: "df-empty-input",
                            name: Some("rem_empty".to_string()),
                            style: "display: flex; gap: 4px;",
                            render_children: move |segments: Vec<DateFieldSegmentItem>| rsx! {
                                for seg in segments {
                                    DateFieldSegment {
                                        key: "{seg.index}",
                                        id: format!("df-empty-seg-{}", seg.index),
                                        part: seg.kind(),
                                        index: Some(seg.index),
                                        style: "display: inline-block; min-width: 24px; height: 24px;",
                                    }
                                }
                            }
                        }
                    }
                    button {
                        id: "df-rem-reset",
                        r#type: "reset",
                        style: "width: 80px; height: 28px;",
                        "Reset"
                    }
                }
                DateFieldRoot {
                    id: "df-rem-disabled",
                    locale: CalendarLocale::EnUs,
                    default_value: d(2026, 6, 15),
                    disabled: true,
                    DateFieldLabel { id: "df-dis-lbl", "Disabled Date" }
                    DateFieldInput {
                        id: "df-dis-input",
                        style: "display: flex; gap: 4px;",
                        render_children: move |segments: Vec<DateFieldSegmentItem>| rsx! {
                            for seg in segments {
                                DateFieldSegment {
                                    key: "{seg.index}",
                                    id: format!("df-dis-seg-{}", seg.index),
                                    part: seg.kind(),
                                    index: Some(seg.index),
                                    style: "display: inline-block; min-width: 24px; height: 24px;",
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn native_date_field_year_cap_custom_label_required_disabled_and_form_reset() {
        let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let mut harness = mount_native_scenario(NativeDateFieldRemediationScenario);

        // DEF-5C-07: custom label id synced to aria-labelledby
        assert_eq!(
            harness.attr("#df-rem-input", "aria-labelledby").as_deref(),
            Some("df-custom-lbl")
        );
        // DEF-5C-15: required emits aria-required="true" and data-required=""
        assert_eq!(
            harness.attr("#df-rem-input", "aria-required").as_deref(),
            Some("true")
        );
        assert_eq!(
            harness.attr("#df-rem-input", "data-required").as_deref(),
            Some("")
        );

        // DEF-5C-02: typing 6 '2's into year stays capped at "2222"
        focus_node(&mut harness, "#df-rem-seg-4");
        for _ in 0..6 {
            send_key_and_pump(&mut harness, Key::Character("2".into()), Code::Digit2);
        }
        assert_eq!(harness.text_content("#df-rem-seg-4"), "2222");
        assert_eq!(
            harness
                .attr("input[name='rem_default']", "value")
                .as_deref(),
            Some("2222-06-15")
        );

        // Type partial digit into empty field (uncommitted buffer)
        focus_node(&mut harness, "#df-empty-seg-0");
        send_key_and_pump(&mut harness, Key::Character("3".into()), Code::Digit3);
        assert_eq!(harness.text_content("#df-empty-seg-0"), "03");

        // DEF-5C-03 & DEF-5C-08: form reset restores default_value AND clears partial buffer
        click_and_pump(&mut harness, "#df-rem-reset");
        assert_eq!(harness.text_content("#df-rem-seg-4"), "2026");
        assert_eq!(
            harness
                .attr("input[name='rem_default']", "value")
                .as_deref(),
            Some("2026-06-15")
        );
        assert_eq!(harness.text_content("#df-empty-seg-0"), "mm");
        assert_eq!(
            harness
                .attr("#df-empty-seg-0", "data-placeholder")
                .as_deref(),
            Some("")
        );

        // DEF-5C-12: disabled segment has no tabindex and ignores keydown mutations
        assert_eq!(harness.attr("#df-dis-seg-0", "tabindex"), None);
        assert_eq!(
            harness.attr("#df-dis-seg-0", "data-disabled").as_deref(),
            Some("")
        );
    }

    #[component]
    fn NativeDateFieldReadOnlyScenario() -> Element {
        rsx! {
            div {
                style: "padding: 16px;",
                DateFieldRoot {
                    id: "df-ro-all",
                    locale: CalendarLocale::EnUs,
                    default_value: d(2026, 6, 15),
                    read_only: true,
                    DateFieldLabel { id: "df-ro-lbl", "ReadOnly Date" }
                    DateFieldInput {
                        id: "df-ro-input",
                        name: Some("ro_date".to_string()),
                        style: "display: flex; gap: 4px;",
                        render_children: move |segments: Vec<DateFieldSegmentItem>| rsx! {
                            for seg in segments {
                                DateFieldSegment {
                                    key: "{seg.index}",
                                    id: format!("df-ro-seg-{}", seg.index),
                                    part: seg.kind(),
                                    index: Some(seg.index),
                                    style: "display: inline-block; min-width: 24px; height: 24px;",
                                }
                            }
                        }
                    }
                }
                DateFieldRoot {
                    id: "df-ro-partial",
                    locale: CalendarLocale::EnUs,
                    default_value: d(2026, 6, 15),
                    read_only_segments: vec![EditableSegmentKind::Year],
                    DateFieldLabel { id: "df-roseg-lbl", "Partial ReadOnly Date" }
                    DateFieldInput {
                        id: "df-roseg-input",
                        name: Some("roseg_date".to_string()),
                        style: "display: flex; gap: 4px;",
                        render_children: move |segments: Vec<DateFieldSegmentItem>| rsx! {
                            for seg in segments {
                                DateFieldSegment {
                                    key: "{seg.index}",
                                    id: format!("df-roseg-seg-{}", seg.index),
                                    part: seg.kind(),
                                    index: Some(seg.index),
                                    style: "display: inline-block; min-width: 24px; height: 24px;",
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn native_date_field_read_only_and_readonly_segments() {
        let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let mut harness = mount_native_scenario(NativeDateFieldReadOnlyScenario);

        // Whole-field read_only: true marks editable segments readonly and blocks mutations
        assert_eq!(
            harness.attr("#df-ro-seg-0", "aria-readonly").as_deref(),
            Some("true")
        );
        assert_eq!(
            harness.attr("#df-ro-seg-0", "data-readonly").as_deref(),
            Some("")
        );
        focus_node(&mut harness, "#df-ro-seg-0");
        send_key_and_pump(&mut harness, Key::Named(NamedKey::ArrowUp), Code::ArrowUp);
        send_key_and_pump(&mut harness, Key::Character("9".into()), Code::Digit9);
        assert_eq!(harness.text_content("#df-ro-seg-0"), "06");
        assert_eq!(
            harness.attr("input[name='ro_date']", "value").as_deref(),
            Some("2026-06-15")
        );

        // readonly_segments: [Year] locks Year only while keeping Month/Day editable
        assert_eq!(
            harness.attr("#df-roseg-seg-4", "aria-readonly").as_deref(),
            Some("true")
        );
        assert_eq!(
            harness.attr("#df-roseg-seg-4", "data-readonly").as_deref(),
            Some("")
        );
        assert_eq!(
            harness.attr("#df-roseg-seg-2", "aria-readonly").as_deref(),
            Some("false")
        );
        assert_eq!(harness.attr("#df-roseg-seg-2", "data-readonly"), None);

        // Year ignores edits
        focus_node(&mut harness, "#df-roseg-seg-4");
        send_key_and_pump(&mut harness, Key::Named(NamedKey::ArrowUp), Code::ArrowUp);
        send_key_and_pump(&mut harness, Key::Character("1".into()), Code::Digit1);
        assert_eq!(harness.text_content("#df-roseg-seg-4"), "2026");
        assert_eq!(
            harness.attr("input[name='roseg_date']", "value").as_deref(),
            Some("2026-06-15")
        );

        // Day remains editable
        focus_node(&mut harness, "#df-roseg-seg-2");
        send_key_and_pump(&mut harness, Key::Named(NamedKey::ArrowUp), Code::ArrowUp);
        assert_eq!(harness.text_content("#df-roseg-seg-2"), "16");
        assert_eq!(
            harness.attr("input[name='roseg_date']", "value").as_deref(),
            Some("2026-06-16")
        );
    }

    #[component]
    fn NativeDateFieldKeyedLabelSwapScenario() -> Element {
        let mut swap = use_signal(|| false);
        let label_key = if *swap.read() { "lbl-b" } else { "lbl-a" };
        let label_id = if *swap.read() {
            "df-swap-lbl-b"
        } else {
            "df-swap-lbl-a"
        };

        rsx! {
            div {
                style: "padding: 16px;",
                button {
                    id: "df-swap-label-btn",
                    r#type: "button",
                    style: "width: 80px; height: 28px;",
                    onclick: move |_| swap.toggle(),
                    "Swap Label"
                }
                DateFieldRoot {
                    id: "df-swap-root",
                    locale: CalendarLocale::EnUs,
                    default_value: d(2026, 6, 15),
                    for (lkey, lid) in [(label_key, label_id)] {
                        DateFieldLabel {
                            key: "{lkey}",
                            id: lid.to_string(),
                            "Label"
                        }
                    }
                    DateFieldInput {
                        id: "df-swap-input",
                        render_children: move |segments: Vec<DateFieldSegmentItem>| rsx! {
                            for seg in segments {
                                DateFieldSegment {
                                    key: "{seg.index}",
                                    part: seg.kind(),
                                    index: Some(seg.index),
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn native_date_field_fm_dt5_keyed_label_swap_preserves_replacement_id() {
        let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let mut harness = mount_native_scenario(NativeDateFieldKeyedLabelSwapScenario);

        assert_eq!(
            harness.attr("#df-swap-input", "aria-labelledby").as_deref(),
            Some("df-swap-lbl-a")
        );
        click_and_pump(&mut harness, "#df-swap-label-btn");
        assert_eq!(
            harness.attr("#df-swap-input", "aria-labelledby").as_deref(),
            Some("df-swap-lbl-b")
        );
    }

    #[test]
    fn native_date_field_rapid_digit_entry_advances_focus_synchronously_without_frame_drop() {
        let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let mut harness = mount_native_scenario(NativeDateFieldScenario);

        // Focus month segment, then rapidly type "4" -> "1" -> "8" -> "2026" with zero intermediate
        // animation frame ticks so any 1-frame deferred focus timer would drop/misroute digits.
        focus_node(&mut harness, "#df-seg-0");
        assert_native_focus_id(&harness, "df-seg-0");

        send_key_without_frame_tick(&mut harness, Key::Character("4".into()), Code::Digit4);
        assert_eq!(harness.text_content("#df-seg-0"), "04");
        assert_native_focus_id(&harness, "df-seg-2");

        send_key_without_frame_tick(&mut harness, Key::Character("1".into()), Code::Digit1);
        assert_native_focus_id(&harness, "df-seg-2");
        send_key_without_frame_tick(&mut harness, Key::Character("8".into()), Code::Digit8);
        assert_eq!(harness.text_content("#df-seg-2"), "18");
        assert_native_focus_id(&harness, "df-seg-4");

        send_key_without_frame_tick(&mut harness, Key::Character("2".into()), Code::Digit2);
        send_key_without_frame_tick(&mut harness, Key::Character("0".into()), Code::Digit0);
        send_key_without_frame_tick(&mut harness, Key::Character("2".into()), Code::Digit2);
        send_key_without_frame_tick(&mut harness, Key::Character("6".into()), Code::Digit6);
        assert_eq!(harness.text_content("#df-seg-4"), "2026");
        assert_eq!(
            harness.attr("input[name='event_date']", "value").as_deref(),
            Some("2026-04-18")
        );
    }

    #[component]
    fn NativeDateFieldEnclosingFieldLabelScenario() -> Element {
        use monoxus::Field;

        let mut show_internal = use_signal(|| false);

        rsx! {
            div {
                button {
                    id: "df-fld-toggle-internal",
                    onclick: move |_| show_internal.toggle(),
                    "Toggle Internal Label"
                }
                Field {
                    id: "df-fld-root",
                    Field::Label {
                        id: "df-fld-outer-label",
                        "Outer Birth Date"
                    }
                    DateField {
                        id: "df-fld-field",
                        default_placeholder: d(2026, 5, 14),
                        if show_internal() {
                            DateFieldLabel {
                                id: "df-fld-inner-label",
                                "Inner Birth Date"
                            }
                        }
                        DateFieldInput {
                            id: "df-fld-input",
                            render_children: move |segments: Vec<DateFieldSegmentItem>| rsx! {
                                for seg in segments {
                                    DateFieldSegment {
                                        key: "{seg.index}",
                                        part: seg.kind(),
                                        index: Some(seg.index),
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn native_date_field_enclosing_field_label_and_internal_label_override() {
        let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let mut harness = mount_native_scenario(NativeDateFieldEnclosingFieldLabelScenario);

        // Without internal DateField::Label, aria-labelledby resolves to enclosing Field::Label.
        assert_eq!(
            harness.attr("#df-fld-input", "aria-labelledby").as_deref(),
            Some("df-fld-outer-label")
        );

        // Mounting internal DateField::Label takes precedence.
        click_and_pump(&mut harness, "#df-fld-toggle-internal");
        assert_eq!(
            harness.attr("#df-fld-input", "aria-labelledby").as_deref(),
            Some("df-fld-inner-label")
        );

        // Unmounting internal DateField::Label restores enclosing Field::Label.
        click_and_pump(&mut harness, "#df-fld-toggle-internal");
        assert_eq!(
            harness.attr("#df-fld-input", "aria-labelledby").as_deref(),
            Some("df-fld-outer-label")
        );
    }

    #[test]
    fn date_field_ssr_frame0_deterministic_and_post_hydration_today() {
        use std::{cell::RefCell, rc::Rc};

        let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());

        #[component]
        fn ProbeDateFieldPlaceholder(out: Rc<RefCell<Option<DateValue>>>) -> Element {
            let rt = monoxus_dom_datetime::date_field::use_date_field_context();
            *out.borrow_mut() = Some(rt.state.read().placeholder());
            rsx! {}
        }

        #[component]
        fn UnpinnedDateFieldSsrApp(out: Rc<RefCell<Option<DateValue>>>) -> Element {
            rsx! {
                DateField {
                    id: "df-ssr-frame0",
                    ProbeDateFieldPlaceholder { out }
                }
            }
        }

        #[component]
        fn UnpinnedDateFieldNativeApp() -> Element {
            rsx! {
                DateField {
                    id: "df-hydrate",
                    DateFieldInput {
                        id: "df-hydrate-input",
                        render_children: move |segments: Vec<DateFieldSegmentItem>| rsx! {
                            for seg in segments {
                                DateFieldSegment {
                                    key: "{seg.index}",
                                    id: format!("df-hydrate-seg-{}", seg.index),
                                    part: seg.kind(),
                                    index: Some(seg.index),
                                }
                            }
                        }
                    }
                }
            }
        }

        // Frame-0 SSR must use deterministic fallback (1970-01-01) without reading wall clock.
        let frame0_ph = Rc::new(RefCell::new(None));
        let mut vdom = VirtualDom::new_with_props(
            UnpinnedDateFieldSsrApp,
            UnpinnedDateFieldSsrAppProps {
                out: Rc::clone(&frame0_ph),
            },
        );
        vdom.rebuild_in_place();
        assert_eq!(
            *frame0_ph.borrow(),
            Some(DateValue::Date(
                monoxus_dom_datetime::calendar::DETERMINISTIC_FALLBACK_TODAY
            )),
            "expected deterministic frame-0 SSR fallback 1970-01-01"
        );

        // Post-hydration native mount updates unpinned placeholder year to local_today().year.
        // Pressing ArrowUp on an empty year segment commits the hydrated placeholder year.
        let expected_year = monoxus_dom_datetime::calendar::local_today().year.to_string();
        let mut harness = mount_native_scenario(UnpinnedDateFieldNativeApp);
        focus_node(&mut harness, "#df-hydrate-seg-4");
        send_key_and_pump(&mut harness, Key::Named(NamedKey::ArrowUp), Code::ArrowUp);
        assert_eq!(harness.text_content("#df-hydrate-seg-4"), expected_year);
    }

    #[test]
    fn native_date_field_on_invalid_fires_on_consecutive_invalid_values_and_dedupes_noop() {
        use monoxus::foundation::date_time::{FieldInvalidEvent, FieldInvalidReason};

        let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());

        #[component]
        fn DateFieldConsecutiveInvalidScenario() -> Element {
            let mut invalid_log = use_signal(Vec::<FieldInvalidReason>::new);
            let mut veto_log = use_signal(Vec::<FieldInvalidReason>::new);
            let mut rerender_tick = use_signal(|| 0_u32);

            rsx! {
                div {
                    button {
                        id: "df-inv-rerender",
                        onclick: move |_| rerender_tick += 1,
                        "Tick {rerender_tick}"
                    }
                    span { id: "df-inv-count", "{invalid_log.read().len()}" }
                    span { id: "df-veto-count", "{veto_log.read().len()}" }
                    DateFieldRoot {
                        id: "df-inv-uncontrolled",
                        locale: CalendarLocale::EnUs,
                        default_value: d(2026, 4, 14),
                        max_value: d(2026, 4, 20),
                        on_invalid: move |ev: FieldInvalidEvent| invalid_log.write().push(ev.reason),
                        DateFieldInput {
                            id: "df-inv-input",
                            render_children: move |segments: Vec<DateFieldSegmentItem>| rsx! {
                                for seg in segments {
                                    DateFieldSegment {
                                        key: "{seg.index}",
                                        id: format!("df-inv-seg-{}", seg.index),
                                        part: seg.kind(),
                                        index: Some(seg.index),
                                    }
                                }
                            }
                        }
                    }
                    DateFieldRoot {
                        id: "df-inv-controlled-veto",
                        locale: CalendarLocale::EnUs,
                        value: Some(d(2026, 5, 14)),
                        max_value: d(2026, 4, 20),
                        on_value_change: move |_: Option<DateValue>| {},
                        on_invalid: move |ev: FieldInvalidEvent| veto_log.write().push(ev.reason),
                        DateFieldInput {
                            id: "df-veto-input",
                            render_children: move |segments: Vec<DateFieldSegmentItem>| rsx! {
                                for seg in segments {
                                    DateFieldSegment {
                                        key: "{seg.index}",
                                        id: format!("df-veto-seg-{}", seg.index),
                                        part: seg.kind(),
                                        index: Some(seg.index),
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }

        let mut harness = mount_native_scenario(DateFieldConsecutiveInvalidScenario);
        assert_eq!(harness.text_content("#df-inv-count"), "0");
        assert_eq!(harness.text_content("#df-veto-count"), "1");

        // 1st invalid edit: 04/14 -> 05/14 (AboveMax) => count = 1.
        focus_node(&mut harness, "#df-inv-seg-0");
        send_key_and_pump(&mut harness, Key::Named(NamedKey::ArrowUp), Code::ArrowUp);
        assert_eq!(harness.text_content("#df-inv-seg-0"), "05");
        assert_eq!(harness.text_content("#df-inv-count"), "1");

        // 2nd consecutive invalid edit with same AboveMax reason: 05/14 -> 06/14 => count = 2.
        send_key_and_pump(&mut harness, Key::Named(NamedKey::ArrowUp), Code::ArrowUp);
        assert_eq!(harness.text_content("#df-inv-seg-0"), "06");
        assert_eq!(harness.text_content("#df-inv-count"), "2");

        // Unrelated no-op re-render must NOT fire on_invalid again => still 2.
        click_and_pump(&mut harness, "#df-inv-rerender");
        assert_eq!(harness.text_content("#df-inv-count"), "2");

        // Controlled veto keeps value fixed at 05/14 => no spurious on_invalid call (still 1).
        focus_node(&mut harness, "#df-veto-seg-0");
        send_key_and_pump(&mut harness, Key::Named(NamedKey::ArrowUp), Code::ArrowUp);
        assert_eq!(harness.text_content("#df-veto-seg-0"), "05");
        assert_eq!(harness.text_content("#df-veto-count"), "1");
    }
}
