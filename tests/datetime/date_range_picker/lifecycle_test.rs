use dioxus::prelude::*;
use monoxus::foundation::date_time::{
    CalendarDate, CalendarLocale, FieldInvalidEvent,
    FieldInvalidReason,
};
use monoxus_dom_datetime::{
    date_field::DateFieldSegmentItem,
    date_range_field::RangeFieldInputKind,
    date_range_picker::{
        DateRangePickerCalendar,
        DateRangePickerContent, DateRangePickerContentStatic, DateRangePickerInput, DateRangePickerPortal, DateRangePickerRoot, DateRangePickerSegment,
        DateRangePickerTrigger,
    },
    range_calendar::RangeCalendarSnapshot,
};

use crate::common::native_fixture::*;
use crate::common::vdom::clear_active_overlay_stack;
use super::fixtures::{DateRangePickerMonthGrid, d};

#[component]
fn NativeDateRangePickerConstrainedStayOpenScenario() -> Element {
    rsx! {
        div {
            style: "padding: 16px;",
            DateRangePickerRoot {
                id: "drp-constrained",
                locale: CalendarLocale::EnUs,
                default_placeholder: d(2026, 4, 15),
                close_on_range_select: false,
                min_days: Some(3),
                max_days: Some(5),
                exclude_disabled: true,
                is_date_disabled: move |date: CalendarDate| date.day == 15,
                div {
                    style: "display: flex; align-items: center; gap: 8px;",
                    DateRangePickerInput {
                        kind: RangeFieldInputKind::Start,
                        id: "drp-con-start",
                        name: Some("con_start".to_string()),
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
                        id: "drp-con-end",
                        name: Some("con_end".to_string()),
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
                        id: "drp-con-trigger",
                        style: "width: 80px; height: 28px;",
                        "Calendar"
                    }
                }
                DateRangePickerPortal {
                    DateRangePickerContent {
                        id: "drp-con-content",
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
fn native_date_range_picker_close_on_range_select_false_and_constraints() {
    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    clear_active_overlay_stack();
    let mut harness = mount_native_scenario(NativeDateRangePickerConstrainedStayOpenScenario);

    click_and_pump(&mut harness, "#drp-con-trigger");
    assert_eq!(
        harness.attr("#drp-con-content", "data-state").as_deref(),
        Some("open")
    );

    // min_days: 3 rejects 2-day span (Apr 10 -> Apr 11); anchor resets to Apr 11
    click_and_pump(
        &mut harness,
        "[data-range-calendar-day][data-value='2026-04-10']",
    );
    click_and_pump(
        &mut harness,
        "[data-range-calendar-day][data-value='2026-04-11']",
    );
    assert_eq!(
        harness.attr("input[name='con_end']", "value").as_deref(),
        Some("")
    );

    // max_days: 5 rejects 7-day span (Apr 11 -> Apr 17); anchor resets to Apr 17
    click_and_pump(
        &mut harness,
        "[data-range-calendar-day][data-value='2026-04-17']",
    );
    assert_eq!(
        harness.attr("input[name='con_end']", "value").as_deref(),
        Some("")
    );

    // exclude_disabled: true rejects 4-day span crossing disabled Apr 15 (Apr 17 -> Apr 14); anchor resets to Apr 14
    click_and_pump(
        &mut harness,
        "[data-range-calendar-day][data-value='2026-04-14']",
    );
    assert_eq!(
        harness.attr("input[name='con_end']", "value").as_deref(),
        Some("")
    );

    // Valid 5-day span without disabled dates (Apr 14 -> Apr 10) completes range AND stays open (close_on_range_select: false)
    click_and_pump(
        &mut harness,
        "[data-range-calendar-day][data-value='2026-04-10']",
    );
    assert_eq!(
        harness.attr("input[name='con_start']", "value").as_deref(),
        Some("2026-04-10")
    );
    assert_eq!(
        harness.attr("input[name='con_end']", "value").as_deref(),
        Some("2026-04-14")
    );
    assert_eq!(
        harness.attr("#drp-con-content", "data-state").as_deref(),
        Some("open")
    );
    assert_eq!(
        harness.attr("#drp-con-trigger", "aria-expanded").as_deref(),
        Some("true")
    );

    clear_active_overlay_stack();
}

#[component]
fn NativeDateRangePickerStaticAndOpenFocusScenario() -> Element {
    rsx! {
        div {
            style: "padding: 16px;",
            DateRangePickerRoot {
                id: "drp-fm-static-root",
                locale: CalendarLocale::EnUs,
                default_placeholder: d(2026, 4, 15),
                close_on_range_select: true,
                div {
                    style: "display: flex; align-items: center; gap: 8px;",
                    DateRangePickerInput {
                        kind: RangeFieldInputKind::Start,
                        id: "drp-fm-static-start",
                        name: Some("fm_static_start".to_string()),
                        style: "display: flex; gap: 4px;",
                        render_children: move |segments: Vec<DateFieldSegmentItem>| rsx! {
                            for seg in segments {
                                DateRangePickerSegment {
                                    key: "{seg.index}",
                                    part: seg.kind(),
                                    index: Some(seg.index),
                                }
                            }
                        }
                    }
                    DateRangePickerInput {
                        kind: RangeFieldInputKind::End,
                        id: "drp-fm-static-end",
                        name: Some("fm_static_end".to_string()),
                        style: "display: flex; gap: 4px;",
                        render_children: move |segments: Vec<DateFieldSegmentItem>| rsx! {
                            for seg in segments {
                                DateRangePickerSegment {
                                    key: "{seg.index}",
                                    part: seg.kind(),
                                    index: Some(seg.index),
                                }
                            }
                        }
                    }
                    DateRangePickerTrigger {
                        id: "drp-fm-static-trigger",
                        style: "width: 80px; height: 28px;",
                        "Static Range"
                    }
                }
                DateRangePickerContentStatic {
                    id: "drp-fm-static-content",
                    style: "width: 280px; padding: 8px; background: white;",
                    on_open_auto_focus: move |evt: monoxus_dom_datetime::date_range_picker::OpenAutoFocusEvent| {
                        evt.prevent_default();
                    },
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

#[test]
fn native_date_range_picker_fm_dt1_static_and_fm_dt2_open_focus_and_complete_close() {
    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    clear_active_overlay_stack();
    let mut harness = mount_native_scenario(NativeDateRangePickerStaticAndOpenFocusScenario);

    // FM-DT-1 + FM-DT-2 (bits#2219): static content has no floating wrapper, emits data-date-range-picker-content,
    // and honors on_open_auto_focus.prevent_default()
    crate::common::native_fixture::focus_node(&mut harness, "#drp-fm-static-trigger");
    click_and_pump(&mut harness, "#drp-fm-static-trigger");
    assert_eq!(
        harness
            .attr("#drp-fm-static-content", "data-date-range-picker-content")
            .as_deref(),
        Some("")
    );
    assert!(harness.query("#drp-fm-static-content-wrapper").is_none());
    assert_native_focus_id(&harness, "drp-fm-static-trigger");

    // Partial range selection leaves popover open; 1st Escape clears partial start, 2nd Escape closes
    click_and_pump(
        &mut harness,
        "[data-range-calendar-day][data-value='2026-04-10']",
    );
    assert_eq!(
        harness
            .attr("#drp-fm-static-content", "data-state")
            .as_deref(),
        Some("open")
    );
    send_key_and_pump(&mut harness, Key::Named(NamedKey::Escape), Code::Escape);
    assert_eq!(
        harness
            .attr("#drp-fm-static-content", "data-state")
            .as_deref(),
        Some("open")
    );
    send_key_and_pump(&mut harness, Key::Named(NamedKey::Escape), Code::Escape);
    assert_eq!(
        harness
            .attr("#drp-fm-static-trigger", "aria-expanded")
            .as_deref(),
        Some("false")
    );

    // Complete range closes popover when close_on_range_select = true
    click_and_pump(&mut harness, "#drp-fm-static-trigger");
    click_and_pump(
        &mut harness,
        "[data-range-calendar-day][data-value='2026-04-10']",
    );
    click_and_pump(
        &mut harness,
        "[data-range-calendar-day][data-value='2026-04-14']",
    );
    assert_eq!(
        harness
            .attr("input[name='fm_static_start']", "value")
            .as_deref(),
        Some("2026-04-10")
    );
    assert_eq!(
        harness
            .attr("input[name='fm_static_end']", "value")
            .as_deref(),
        Some("2026-04-14")
    );
    assert_eq!(
        harness
            .attr("#drp-fm-static-trigger", "aria-expanded")
            .as_deref(),
        Some("false")
    );

    clear_active_overlay_stack();
}

#[component]
fn NativeDateRangePickerReactivePredicateScenario() -> Element {
    let mut pred_stage = use_signal(|| 0_u8);
    let mut last_invalid_reason = use_signal(|| Option::<FieldInvalidReason>::None);
    let stage = *pred_stage.read();
    let is_date_unavailable = if stage == 0 {
        Some(Callback::new(|date: CalendarDate| date.day == 10))
    } else {
        Some(Callback::new(|date: CalendarDate| date.day == 22))
    };

    rsx! {
        div {
            style: "padding: 16px;",
            button {
                id: "drp-pred-swap",
                r#type: "button",
                style: "width: 80px; height: 28px;",
                onclick: move |_| {
                    let next = 1 - *pred_stage.read();
                    pred_stage.set(next);
                },
                "Swap"
            }
            DateRangePickerRoot {
                id: "drp-pred-root",
                locale: CalendarLocale::EnUs,
                default_placeholder: d(2026, 4, 15),
                is_date_unavailable,
                on_invalid: move |evt: FieldInvalidEvent| {
                    last_invalid_reason.set(Some(evt.reason));
                },
                div {
                    style: "display: flex; align-items: center; gap: 8px;",
                    DateRangePickerInput {
                        kind: RangeFieldInputKind::Start,
                        id: "drp-pred-start-input",
                        name: Some("drp_pred_start".to_string()),
                        style: "display: flex; gap: 4px;",
                        render_children: move |segments: Vec<DateFieldSegmentItem>| rsx! {
                            for seg in segments {
                                DateRangePickerSegment {
                                    key: "{seg.index}",
                                    id: format!("drp-pred-start-seg-{}", seg.index),
                                    part: seg.kind(),
                                    index: Some(seg.index),
                                    style: "display: inline-block; min-width: 24px; height: 24px;",
                                }
                            }
                        }
                    }
                    DateRangePickerInput {
                        kind: RangeFieldInputKind::End,
                        id: "drp-pred-end-input",
                        name: Some("drp_pred_end".to_string()),
                        style: "display: flex; gap: 4px;",
                        render_children: move |segments: Vec<DateFieldSegmentItem>| rsx! {
                            for seg in segments {
                                DateRangePickerSegment {
                                    key: "{seg.index}",
                                    id: format!("drp-pred-end-seg-{}", seg.index),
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
                id: "drp-pred-invalid-reason",
                "{last_invalid_reason.read():?}"
            }
        }
    }
}

#[test]
fn native_date_range_picker_reactive_predicate_swap_updates_field_invalid_from_none() {
    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    clear_active_overlay_stack();
    let mut harness = mount_native_scenario(NativeDateRangePickerReactivePredicateScenario);

    // Mounted with empty range -> enter 2026-04-22 into Start (valid under cb1 which blocks day 10)
    crate::common::native_fixture::focus_node(&mut harness, "#drp-pred-start-seg-0");
    send_key_and_pump(&mut harness, Key::Character("4".to_string()), Code::Digit4);
    send_key_and_pump(&mut harness, Key::Character("2".to_string()), Code::Digit2);
    send_key_and_pump(&mut harness, Key::Character("2".to_string()), Code::Digit2);
    send_key_and_pump(&mut harness, Key::Character("2".to_string()), Code::Digit2);
    send_key_and_pump(&mut harness, Key::Character("0".to_string()), Code::Digit0);
    send_key_and_pump(&mut harness, Key::Character("2".to_string()), Code::Digit2);
    send_key_and_pump(&mut harness, Key::Character("6".to_string()), Code::Digit6);

    assert_eq!(
        harness
            .attr("input[name='drp_pred_start']", "value")
            .as_deref(),
        Some("2026-04-22")
    );
    assert_eq!(
        harness.attr("[data-date-range-field-root]", "data-invalid"),
        None
    );
    assert_eq!(harness.attr("#drp-pred-start-input", "data-invalid"), None);

    // Swap is_date_unavailable Some(cb1) -> Some(cb2) (blocks day 22) without changing value/placeholder
    click_and_pump(&mut harness, "#drp-pred-swap");
    assert_eq!(
        harness
            .attr("[data-date-range-field-root]", "data-invalid")
            .as_deref(),
        Some("")
    );
    assert_eq!(
        harness
            .attr("#drp-pred-start-input", "data-invalid")
            .as_deref(),
        Some("")
    );
    assert_eq!(harness.attr("#drp-pred-end-input", "data-invalid"), None);
    assert_eq!(
        harness.text_content("#drp-pred-invalid-reason"),
        "Some(Unavailable)"
    );

    // Swap back Some(cb2) -> Some(cb1) -> invalid state clears immediately
    click_and_pump(&mut harness, "#drp-pred-swap");
    assert_eq!(
        harness.attr("[data-date-range-field-root]", "data-invalid"),
        None
    );
    assert_eq!(harness.attr("#drp-pred-start-input", "data-invalid"), None);

    clear_active_overlay_stack();
}
