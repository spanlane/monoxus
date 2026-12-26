use dioxus::prelude::*;
use monoxus::foundation::date_time::{
    CalendarDate, CalendarLocale, DateValueRange, FieldInvalidEvent,
    FieldInvalidReason, MonthFormat,
};
use monoxus_dom_datetime::{
    date_field::DateFieldSegmentItem,
    date_range_field::RangeFieldInputKind,
    date_range_picker::{
        DateRangePickerCalendar,
        DateRangePickerContent, DateRangePickerHeader,
        DateRangePickerHeading, DateRangePickerInput, DateRangePickerLabel,
        DateRangePickerMonthSelect, DateRangePickerPortal, DateRangePickerRoot, DateRangePickerSegment,
        DateRangePickerTrigger,
    },
    range_calendar::{RangeCalendarSnapshot, use_range_calendar_context},
};
use monoxus_dom_select::select::{
    SelectList, SelectPopup, SelectPositioner, SelectItem, SelectItemData, SelectPortal, SelectRoot, SelectTrigger,
    SelectValue,
};

use crate::common::native_fixture::*;
use crate::common::vdom::clear_active_overlay_stack;
use super::fixtures::{DateRangePickerMonthGrid, d};

#[component]
fn NativeDateRangePickerScenario() -> Element {
    rsx! {
        div {
            style: "padding: 16px;",
            DateRangePickerRoot {
                id: "native-drp",
                locale: CalendarLocale::EnUs,
                default_placeholder: d(2026, 4, 15),
                close_on_range_select: true,
                DateRangePickerLabel {
                    id: "drp-label",
                    style: "display: block; width: 120px; height: 24px;",
                    "Booking Dates"
                }
                div {
                    style: "display: flex; align-items: center; gap: 8px;",
                    DateRangePickerInput {
                        kind: RangeFieldInputKind::Start,
                        id: "drp-start-input",
                        name: Some("start_date".to_string()),
                        style: "display: flex; gap: 4px;",
                        render_children: move |segments: Vec<DateFieldSegmentItem>| rsx! {
                            for seg in segments {
                                DateRangePickerSegment {
                                    key: "{seg.index}",
                                    id: format!("drp-start-seg-{}", seg.index),
                                    part: seg.kind(),
                                    index: Some(seg.index),
                                    style: "display: inline-block; min-width: 24px; height: 24px;",
                                }
                            }
                        }
                    }
                    DateRangePickerInput {
                        kind: RangeFieldInputKind::End,
                        id: "drp-end-input",
                        name: Some("end_date".to_string()),
                        style: "display: flex; gap: 4px;",
                        render_children: move |segments: Vec<DateFieldSegmentItem>| rsx! {
                            for seg in segments {
                                DateRangePickerSegment {
                                    key: "{seg.index}",
                                    id: format!("drp-end-seg-{}", seg.index),
                                    part: seg.kind(),
                                    index: Some(seg.index),
                                    style: "display: inline-block; min-width: 24px; height: 24px;",
                                }
                            }
                        }
                    }
                    DateRangePickerTrigger {
                        style: "width: 80px; height: 28px;",
                        "Calendar"
                    }
                }
                DateRangePickerPortal {
                    DateRangePickerContent {
                        id: "native-drp-custom-content".to_string(),
                        style: "width: 280px; padding: 8px; background: white;",
                        DateRangePickerCalendar {
                            render_children: move |snap: RangeCalendarSnapshot| rsx! {
                                DateRangePickerHeader {
                                    DateRangePickerHeading {}
                                }
                                for month in snap.months {
                                    DateRangePickerMonthGrid { month, weekdays: snap.weekdays.clone() }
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
fn native_date_range_picker_partial_escape_keeps_open_and_complete_range_closes_and_syncs() {
    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    clear_active_overlay_stack();
    let mut harness = mount_native_scenario(NativeDateRangePickerScenario);

    let trigger_id = harness
        .attr("[data-segment='trigger']", "id")
        .expect("trigger must have an id");

    // Open DateRangePicker popover
    click_and_pump(&mut harness, "[data-segment='trigger']");
    assert_eq!(
        harness
            .attr("[data-date-range-picker-content]", "data-state")
            .as_deref(),
        Some("open")
    );

    // Click partial start date (2026-04-10) -> popover stays OPEN!
    click_and_pump(
        &mut harness,
        "[data-range-calendar-day][data-value='2026-04-10']",
    );
    assert_eq!(
        harness
            .attr("[data-date-range-picker-content]", "data-state")
            .as_deref(),
        Some("open")
    );
    assert_eq!(
        harness
            .attr(
                "[data-range-calendar-day][data-value='2026-04-10']",
                "data-selection-start"
            )
            .as_deref(),
        Some("")
    );

    // First Escape clears partial selection while keeping DateRangePickerContent OPEN!
    send_key_and_pump(&mut harness, Key::Named(NamedKey::Escape), Code::Escape);
    assert_eq!(
        harness
            .attr("[data-date-range-picker-content]", "data-state")
            .as_deref(),
        Some("open")
    );
    assert_eq!(
        harness.attr(
            "[data-range-calendar-day][data-value='2026-04-10']",
            "data-selection-start"
        ),
        None
    );

    // Second Escape closes the popover and restores focus to DateRangePickerTrigger!
    send_key_and_pump(&mut harness, Key::Named(NamedKey::Escape), Code::Escape);
    assert_eq!(
        harness
            .attr("[data-segment='trigger']", "aria-expanded")
            .as_deref(),
        Some("false")
    );
    assert_native_focus_id(&harness, &trigger_id);

    // Re-open and select complete range: 2026-04-10 -> 2026-04-16
    click_and_pump(&mut harness, "[data-segment='trigger']");
    click_and_pump(
        &mut harness,
        "[data-range-calendar-day][data-value='2026-04-10']",
    );
    assert_eq!(
        harness
            .attr("[data-date-range-picker-content]", "data-state")
            .as_deref(),
        Some("open")
    );
    click_and_pump(
        &mut harness,
        "[data-range-calendar-day][data-value='2026-04-16']",
    );

    // Complete range closes popover, syncs Start & End fields + hidden inputs, restores focus
    assert_eq!(
        harness
            .attr("[data-segment='trigger']", "aria-expanded")
            .as_deref(),
        Some("false")
    );
    assert_eq!(
        harness.attr("input[name='start_date']", "value").as_deref(),
        Some("2026-04-10")
    );
    assert_eq!(
        harness.attr("input[name='end_date']", "value").as_deref(),
        Some("2026-04-16")
    );
    assert_eq!(harness.text_content("#drp-start-seg-0"), "04");
    assert_eq!(harness.text_content("#drp-start-seg-2"), "10");
    assert_eq!(harness.text_content("#drp-end-seg-0"), "04");
    assert_eq!(harness.text_content("#drp-end-seg-2"), "16");
    assert_native_focus_id(&harness, &trigger_id);

    clear_active_overlay_stack();
}

#[component]
fn NativeDateRangePickerRemediationScenario() -> Element {
    rsx! {
        div {
            style: "padding: 280px 16px 16px 16px;",
            form {
                id: "drp-remediation-form",
                DateRangePickerRoot {
                    id: "drp-remediation",
                    locale: CalendarLocale::EnUs,
                    default_value: DateValueRange::new(Some(d(2026, 4, 10)), Some(d(2026, 4, 15))),
                    default_placeholder: d(2026, 4, 10),
                    is_date_unavailable: move |date: CalendarDate| date.day == 22,
                    div {
                        style: "display: flex; align-items: center; gap: 8px;",
                        DateRangePickerInput {
                            kind: RangeFieldInputKind::Start,
                            id: "drp-rem-start-input",
                            name: Some("rem_start".to_string()),
                            style: "display: flex; gap: 4px;",
                            render_children: move |segments: Vec<DateFieldSegmentItem>| rsx! {
                                for seg in segments {
                                    DateRangePickerSegment {
                                        key: "{seg.index}",
                                        id: format!("drp-rem-start-seg-{}", seg.index),
                                        part: seg.kind(),
                                        index: Some(seg.index),
                                        style: "display: inline-block; min-width: 24px; height: 24px;",
                                    }
                                }
                            }
                        }
                        DateRangePickerInput {
                            kind: RangeFieldInputKind::End,
                            id: "drp-rem-end-input",
                            name: Some("rem_end".to_string()),
                            style: "display: flex; gap: 4px;",
                            render_children: move |segments: Vec<DateFieldSegmentItem>| rsx! {
                                for seg in segments {
                                    DateRangePickerSegment {
                                        key: "{seg.index}",
                                        id: format!("drp-rem-end-seg-{}", seg.index),
                                        part: seg.kind(),
                                        index: Some(seg.index),
                                        style: "display: inline-block; min-width: 24px; height: 24px;",
                                    }
                                }
                            }
                        }
                        DateRangePickerTrigger {
                            id: "drp-rem-trigger",
                            style: "width: 80px; height: 38px;",
                            "Open"
                        }
                        button {
                            id: "drp-rem-reset",
                            r#type: "reset",
                            style: "width: 60px; height: 30px;",
                            "Reset"
                        }
                    }
                    DateRangePickerPortal {
                        DateRangePickerContent {
                            id: "drp-rem-content",
                            collision_padding: 8.0,
                            avoid_collisions: true,
                            style: "width: 280px; height: 340px; max-height: var(--monoxus-popover-content-available-height); box-sizing: border-box; overflow: auto; padding: 8px; background: white;",
                            DateRangePickerCalendar {
                                render_children: move |snap: RangeCalendarSnapshot| rsx! {
                                    for month in snap.months {
                                        DateRangePickerMonthGrid { month, weekdays: snap.weekdays.clone() }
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

#[test]
fn native_date_range_picker_clamps_viewport_validates_unavailable_and_resets_form() {
    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    clear_active_overlay_stack();
    let mut harness = mount_native_scenario(NativeDateRangePickerRemediationScenario);

    // 1. Open mid-viewport (y=280) 340px-tall DateRangePickerContent on 800x600 -> clamped y >= 0.0 (DEF-5C-04)
    click_and_pump(&mut harness, "#drp-rem-trigger");
    assert_eq!(
        harness.attr("#drp-rem-content", "data-state").as_deref(),
        Some("open")
    );
    let content_rect = harness.layout_rect("#drp-rem-content");
    assert!(
        content_rect.y >= 0.0 && content_rect.y + content_rect.height <= 600.0,
        "DateRangePickerContent must clamp inside 800x600 viewport, got rect={content_rect:?}"
    );
    send_key_and_pump(&mut harness, Key::Named(NamedKey::Escape), Code::Escape);

    // 2. Typing an unavailable end date (day 22) marks DateRangeFieldRoot invalid (DEF-5C-11)
    crate::common::native_fixture::focus_node(&mut harness, "#drp-rem-end-seg-2");
    send_key_and_pump(&mut harness, Key::Character("2".to_string()), Code::Digit2);
    send_key_and_pump(&mut harness, Key::Character("2".to_string()), Code::Digit2);
    assert_eq!(
        harness.attr("input[name='rem_end']", "value").as_deref(),
        Some("2026-04-22")
    );
    assert_eq!(
        harness
            .attr("[data-date-range-field-root]", "data-invalid")
            .as_deref(),
        Some("")
    );

    // 3. Native <form> reset restores default_value (2026-04-10..2026-04-15) (DEF-5C-08)
    click_and_pump(&mut harness, "#drp-rem-reset");
    assert_eq!(
        harness.attr("input[name='rem_start']", "value").as_deref(),
        Some("2026-04-10")
    );
    assert_eq!(
        harness.attr("input[name='rem_end']", "value").as_deref(),
        Some("2026-04-15")
    );
    assert_eq!(
        harness.attr("[data-date-range-field-root]", "data-invalid"),
        None
    );

    clear_active_overlay_stack();
}

#[component]
fn NativeDateRangePickerPartialUnavailableScenario() -> Element {
    let mut last_invalid_reason = use_signal(|| Option::<FieldInvalidReason>::None);

    rsx! {
        div {
            style: "padding: 16px;",
            DateRangePickerRoot {
                id: "drp-partial-unavail",
                locale: CalendarLocale::EnUs,
                default_placeholder: d(2026, 4, 15),
                is_date_unavailable: move |date: CalendarDate| date.day == 22,
                on_invalid: move |evt: FieldInvalidEvent| {
                    last_invalid_reason.set(Some(evt.reason));
                },
                div {
                    style: "display: flex; align-items: center; gap: 8px;",
                    DateRangePickerInput {
                        kind: RangeFieldInputKind::Start,
                        id: "drp-pu-start-input",
                        name: Some("pu_start".to_string()),
                        style: "display: flex; gap: 4px;",
                        render_children: move |segments: Vec<DateFieldSegmentItem>| rsx! {
                            for seg in segments {
                                DateRangePickerSegment {
                                    key: "{seg.index}",
                                    id: format!("drp-pu-start-seg-{}", seg.index),
                                    part: seg.kind(),
                                    index: Some(seg.index),
                                    style: "display: inline-block; min-width: 24px; height: 24px;",
                                }
                            }
                        }
                    }
                    DateRangePickerInput {
                        kind: RangeFieldInputKind::End,
                        id: "drp-pu-end-input",
                        name: Some("pu_end".to_string()),
                        style: "display: flex; gap: 4px;",
                        render_children: move |segments: Vec<DateFieldSegmentItem>| rsx! {
                            for seg in segments {
                                DateRangePickerSegment {
                                    key: "{seg.index}",
                                    id: format!("drp-pu-end-seg-{}", seg.index),
                                    part: seg.kind(),
                                    index: Some(seg.index),
                                    style: "display: inline-block; min-width: 24px; height: 24px;",
                                }
                            }
                        }
                    }
                }
            }
            span {
                id: "drp-pu-invalid-reason",
                "{last_invalid_reason.read():?}"
            }
        }
    }
}

#[test]
fn native_date_range_picker_partial_unavailable_start_emits_unavailable() {
    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    clear_active_overlay_stack();
    let mut harness = mount_native_scenario(NativeDateRangePickerPartialUnavailableScenario);

    // Type unavailable date 2026-04-22 into Start while End remains empty
    crate::common::native_fixture::focus_node(&mut harness, "#drp-pu-start-seg-0");
    send_key_and_pump(&mut harness, Key::Character("4".to_string()), Code::Digit4);
    send_key_and_pump(&mut harness, Key::Character("2".to_string()), Code::Digit2);
    send_key_and_pump(&mut harness, Key::Character("2".to_string()), Code::Digit2);
    send_key_and_pump(&mut harness, Key::Character("2".to_string()), Code::Digit2);
    send_key_and_pump(&mut harness, Key::Character("0".to_string()), Code::Digit0);
    send_key_and_pump(&mut harness, Key::Character("2".to_string()), Code::Digit2);
    send_key_and_pump(&mut harness, Key::Character("6".to_string()), Code::Digit6);

    assert_eq!(
        harness.attr("input[name='pu_start']", "value").as_deref(),
        Some("2026-04-22")
    );
    assert_eq!(
        harness.attr("input[name='pu_end']", "value").as_deref(),
        Some("")
    );
    assert_eq!(
        harness
            .attr("[data-date-range-field-root]", "data-invalid")
            .as_deref(),
        Some("")
    );
    assert_eq!(
        harness
            .attr("#drp-pu-start-input", "data-invalid")
            .as_deref(),
        Some("")
    );
    assert_eq!(harness.attr("#drp-pu-end-input", "data-invalid"), None);
    assert_eq!(
        harness.text_content("#drp-pu-invalid-reason"),
        "Some(Unavailable)"
    );

    clear_active_overlay_stack();
}

#[component]
fn NativeDateRangePickerThreeStageEscapeScenario() -> Element {
    rsx! {
        div {
            style: "padding: 16px;",
            DateRangePickerRoot {
                id: "drp-3esc",
                locale: CalendarLocale::EnUs,
                default_placeholder: d(2026, 4, 15),
                close_on_range_select: true,
                div {
                    style: "display: flex; align-items: center; gap: 8px;",
                    DateRangePickerInput {
                        kind: RangeFieldInputKind::Start,
                        id: "drp-3esc-start",
                        name: Some("esc3_start".to_string()),
                        style: "display: flex; gap: 4px;",
                        render_children: move |segments: Vec<DateFieldSegmentItem>| rsx! {
                            for seg in segments {
                                DateRangePickerSegment {
                                    key: "{seg.index}",
                                    part: seg.kind(),
                                    index: Some(seg.index),
                                    style: "display: inline-block; min-width: 24px; height: 24px;",
                                }
                            }
                        }
                    }
                    DateRangePickerInput {
                        kind: RangeFieldInputKind::End,
                        id: "drp-3esc-end",
                        name: Some("esc3_end".to_string()),
                        style: "display: flex; gap: 4px;",
                        render_children: move |segments: Vec<DateFieldSegmentItem>| rsx! {
                            for seg in segments {
                                DateRangePickerSegment {
                                    key: "{seg.index}",
                                    part: seg.kind(),
                                    index: Some(seg.index),
                                    style: "display: inline-block; min-width: 24px; height: 24px;",
                                }
                            }
                        }
                    }
                    DateRangePickerTrigger {
                        id: "drp-3esc-trigger",
                        style: "width: 80px; height: 28px;",
                        "Calendar"
                    }
                }
                DateRangePickerPortal {
                    DateRangePickerContent {
                        id: "drp-3esc-content",
                        style: "width: 280px; padding: 8px; background: white;",
                        DateRangePickerCalendar {
                            render_children: move |snap: RangeCalendarSnapshot| rsx! {
                                DateRangePickerHeader {
                                    style: "display: flex; gap: 4px; margin-bottom: 8px;",
                                    DateRangePickerMonthSelect {
                                        child: move |_props: Vec<Attribute>| rsx! {
                                            DateRangePickerCustomMonthSelect {}
                                        },
                                    }
                                    DateRangePickerHeading {}
                                }
                                for month in snap.months {
                                    DateRangePickerMonthGrid { month, weekdays: snap.weekdays.clone() }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn DateRangePickerCustomMonthSelect() -> Element {
    let mut ctx = use_range_calendar_context();
    let current_val = ctx.current_month().to_string();
    let month_opts = ctx.month_options(MonthFormat::Long);
    let items: Vec<SelectItemData> = month_opts
        .iter()
        .map(|o| SelectItemData::new(o.value_string(), o.label.clone(), false))
        .collect();
    let selected_label = month_opts
        .iter()
        .find(|o| o.value_string() == current_val)
        .map(|o| o.label.clone())
        .unwrap_or_default();
    rsx! {
        SelectRoot {
            id: "drp-3esc-month-select",
            value: Some(current_val),
            items: Some(items),
            on_value_change: move |next: Option<String>| {
                if let Some(s) = next
                    && let Ok(m) = s.parse::<u8>()
                {
                    ctx.set_month(m);
                }
            },
            SelectTrigger {
                style: "width: 100px; height: 28px;",
                SelectValue { placeholder: selected_label }
            }
            SelectPortal {
                SelectPositioner {
                    SelectPopup {
                    style: "width: 120px; background: white;",
                    for opt in month_opts {
                        SelectItem {
                            key: "{opt.value}",
                            value: opt.value_string(),
                            style: "display: block; height: 24px;",
                            "{opt.label}"
                        }
                    }
                }
                }
            }
        }
    }
}

#[test]
fn native_date_range_picker_three_stage_escape_with_nested_month_select() {
    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    clear_active_overlay_stack();
    let mut harness = mount_native_scenario(NativeDateRangePickerThreeStageEscapeScenario);

    // Open picker -> pick partial start (2026-04-10) -> open MonthSelect
    click_and_pump(&mut harness, "#drp-3esc-trigger");
    assert_eq!(
        harness.attr("#drp-3esc-content", "data-state").as_deref(),
        Some("open")
    );
    click_and_pump(
        &mut harness,
        "[data-range-calendar-day][data-value='2026-04-10']",
    );
    assert_eq!(
        harness
            .attr(
                "[data-range-calendar-day][data-value='2026-04-10']",
                "data-selection-start"
            )
            .as_deref(),
        Some("")
    );
    click_and_pump(&mut harness, "[role='combobox']");
    assert_eq!(
        harness.attr("[role='listbox']", "data-state").as_deref(),
        Some("open")
    );

    // 1st Escape: closes MonthSelect ONLY (picker open, partial start intact)
    send_key_and_pump(&mut harness, Key::Named(NamedKey::Escape), Code::Escape);
    assert_eq!(
        harness
            .attr("[role='combobox']", "aria-expanded")
            .as_deref(),
        Some("false")
    );
    assert_eq!(
        harness.attr("#drp-3esc-content", "data-state").as_deref(),
        Some("open")
    );
    assert_eq!(
        harness
            .attr(
                "[data-range-calendar-day][data-value='2026-04-10']",
                "data-selection-start"
            )
            .as_deref(),
        Some("")
    );

    // 2nd Escape: clears partial start (picker still open)
    send_key_and_pump(&mut harness, Key::Named(NamedKey::Escape), Code::Escape);
    assert_eq!(
        harness.attr("#drp-3esc-content", "data-state").as_deref(),
        Some("open")
    );
    assert_eq!(
        harness.attr(
            "[data-range-calendar-day][data-value='2026-04-10']",
            "data-selection-start"
        ),
        None
    );

    // 3rd Escape: closes picker and restores focus to trigger
    send_key_and_pump(&mut harness, Key::Named(NamedKey::Escape), Code::Escape);
    assert_eq!(
        harness
            .attr("#drp-3esc-trigger", "aria-expanded")
            .as_deref(),
        Some("false")
    );
    assert_native_focus_id(&harness, "drp-3esc-trigger");

    clear_active_overlay_stack();
}

#[component]
fn NativeDateRangePickerCancelableOpenDetailsScenario() -> Element {
    use monoxus::kernel::ChangeEvent;

    let mut block_close = use_signal(|| true);
    let mut last_reason = use_signal(|| String::from("none"));

    rsx! {
        div {
            style: "padding: 40px;",
            button {
                id: "drp-det-outside",
                style: "width: 120px; height: 28px; margin-bottom: 12px;",
                "Outside"
            }
            button {
                id: "drp-det-allow-close",
                style: "width: 120px; height: 28px; margin-bottom: 12px;",
                onclick: move |_| block_close.set(false),
                "Allow Close"
            }
            span { id: "drp-det-reason", "{last_reason}" }
            DateRangePickerRoot {
                id: "drp-det",
                default_placeholder: d(2026, 5, 14),
                today: Some(d(2026, 5, 14).date()),
                on_open_change_details: move |evt: ChangeEvent<bool>| {
                    last_reason.set(format!("{:?}", evt.reason()));
                    if !*evt.value() && *block_close.peek() {
                        evt.cancel();
                    }
                },
                DateRangePickerTrigger {
                    id: "drp-det-trigger",
                    style: "width: 80px; height: 28px;",
                    "Range"
                }
                DateRangePickerPortal {
                    DateRangePickerContent {
                        id: "drp-det-content",
                        style: "width: 280px; padding: 8px; background: white;",
                        DateRangePickerCalendar {
                            render_children: move |snap: RangeCalendarSnapshot| rsx! {
                                for month in snap.months {
                                    DateRangePickerMonthGrid { month, weekdays: snap.weekdays.clone() }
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
fn native_date_range_picker_open_change_details_reason_and_cancel_prevents_close() {
    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    clear_active_overlay_stack();
    let mut harness = mount_native_scenario(NativeDateRangePickerCancelableOpenDetailsScenario);

    click_and_pump(&mut harness, "#drp-det-trigger");
    assert_eq!(
        harness.attr("#drp-det-content", "data-state").as_deref(),
        Some("open")
    );

    send_key_and_pump(&mut harness, Key::Named(NamedKey::Escape), Code::Escape);
    assert_eq!(harness.text_content("#drp-det-reason"), "EscapeKey");
    assert_eq!(
        harness.attr("#drp-det-content", "data-state").as_deref(),
        Some("open")
    );

    click_and_pump(&mut harness, "#drp-det-outside");
    assert_eq!(harness.text_content("#drp-det-reason"), "OutsidePress");
    assert_eq!(
        harness.attr("#drp-det-content", "data-state").as_deref(),
        Some("open")
    );

    click_and_pump(&mut harness, "#drp-det-allow-close");
    send_key_and_pump(&mut harness, Key::Named(NamedKey::Escape), Code::Escape);
    assert_eq!(harness.text_content("#drp-det-reason"), "EscapeKey");
    assert_eq!(
        harness.attr("#drp-det-trigger", "aria-expanded").as_deref(),
        Some("false")
    );

    clear_active_overlay_stack();
}

#[test]
fn date_range_picker_ssr_hydration_today_and_calendar_today_context() {
    use std::{cell::RefCell, rc::Rc};

    use monoxus::RangeCalendar;
    use monoxus::foundation::date_time::{CalendarDate, DateValue};

    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    clear_active_overlay_stack();

    #[component]
    fn ProbeDateRangePickerFrame0(out: Rc<RefCell<Option<DateValue>>>) -> Element {
        let rt = monoxus_dom_datetime::date_range_picker::use_date_range_picker_context();
        *out.borrow_mut() = Some(*rt.placeholder.read());
        rsx! {}
    }

    #[component]
    fn ProbeRangeTodayContext(out: Rc<RefCell<Option<CalendarDate>>>) -> Element {
        *out.borrow_mut() = monoxus_dom_datetime::calendar::use_today_context(None);
        rsx! {}
    }

    #[component]
    fn DateRangePickerSsrFrame0App(
        unpinned_ph: Rc<RefCell<Option<DateValue>>>,
        nested_today: Rc<RefCell<Option<CalendarDate>>>,
    ) -> Element {
        rsx! {
            DateRangePickerRoot {
                id: "drp-ssr-unpinned",
                ProbeDateRangePickerFrame0 { out: unpinned_ph }
            }
            DateRangePickerRoot {
                id: "drp-ssr-pinned",
                today: Some(d(2026, 5, 14).date()),
                ProbeRangeTodayContext { out: nested_today }
            }
        }
    }

    #[component]
    fn UnpinnedAndPinnedDateRangePickerNativeApp() -> Element {
        rsx! {
            DateRangePickerRoot {
                id: "drp-hydrate",
                DateRangePickerInput {
                    id: "drp-hydrate-start",
                    kind: RangeFieldInputKind::Start,
                    render_children: move |segments: Vec<DateFieldSegmentItem>| rsx! {
                        for seg in segments {
                            DateRangePickerSegment {
                                key: "{seg.index}",
                                id: format!("drp-hydrate-start-seg-{}", seg.index),
                                part: seg.kind(),
                                index: Some(seg.index),
                            }
                        }
                    }
                }
            }
            DateRangePickerRoot {
                id: "drp-today-ctx",
                today: Some(d(2026, 5, 14).date()),
                // Nested standalone RangeCalendar inherits CalendarTodayContext from DateRangePickerRoot.
                RangeCalendar {
                    id: "drp-nested-rc",
                    render_children: move |snap: RangeCalendarSnapshot| rsx! {
                        RangeCalendar::Grid {
                            RangeCalendar::GridBody {
                                for (r_idx, week) in snap.months[0].weeks.iter().enumerate() {
                                    RangeCalendar::GridRow {
                                        key: "{r_idx}",
                                        for date in week.iter().copied() {
                                            RangeCalendar::Cell {
                                                key: "{date}",
                                                date,
                                                month: snap.months[0].value,
                                                RangeCalendar::Day {
                                                    id: format!("drp-nested-day-{date}"),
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
    }

    let unpinned_ph = Rc::new(RefCell::new(None));
    let nested_today = Rc::new(RefCell::new(None));
    let mut vdom = VirtualDom::new_with_props(
        DateRangePickerSsrFrame0App,
        DateRangePickerSsrFrame0AppProps {
            unpinned_ph: Rc::clone(&unpinned_ph),
            nested_today: Rc::clone(&nested_today),
        },
    );
    vdom.rebuild_in_place();
    assert_eq!(
        *unpinned_ph.borrow(),
        Some(DateValue::Date(
            monoxus_dom_datetime::calendar::DETERMINISTIC_FALLBACK_TODAY
        ))
    );
    assert_eq!(*nested_today.borrow(), Some(d(2026, 5, 14).date()));
    drop(vdom);
    clear_active_overlay_stack();

    let expected_year = monoxus_dom_datetime::calendar::local_today().year.to_string();
    let mut harness = mount_native_scenario(UnpinnedAndPinnedDateRangePickerNativeApp);
    focus_node(&mut harness, "#drp-hydrate-start-seg-4");
    send_key_and_pump(&mut harness, Key::Named(NamedKey::ArrowUp), Code::ArrowUp);
    assert_eq!(
        harness.text_content("#drp-hydrate-start-seg-4"),
        expected_year
    );
    assert_eq!(
        harness
            .attr("#drp-nested-day-2026-05-14", "data-today")
            .as_deref(),
        Some("")
    );

    clear_active_overlay_stack();
}
