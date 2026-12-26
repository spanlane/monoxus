use dioxus::prelude::*;
use monoxus::foundation::date_time::{
    CalendarDate, CalendarLocale, DateValue, FieldInvalidEvent, FieldInvalidReason,
};
use monoxus_dom_datetime::{
    calendar::{CalendarSnapshot, use_calendar_context},
    date_field::DateFieldSegmentItem,
    date_picker::{
        DatePickerCalendar, DatePickerContent,
        DatePickerContentStatic, DatePickerInput, DatePickerPortal, DatePickerRoot,
        DatePickerSegment, DatePickerTrigger,
    },
};
use monoxus_dom_overlays_core::popover::PopoverContext;

use crate::common::native_fixture::*;
use crate::common::vdom::clear_active_overlay_stack;
use super::fixtures::{DatePickerMonthGrid, d};

#[component]
fn PickerWrapperStyleProbe() -> Element {
    let popover = use_context::<PopoverContext>();
    let style = popover.runtime.read().wrapper_style();
    rsx! {
        span { id: "dp-fm-wrapper-style", "{style}" }
    }
}

#[component]
fn DatePickerStage3Child(attrs: Vec<Attribute>, stage: &'static str) -> Element {
    let snap = use_calendar_context().snapshot();
    rsx! {
        div {
            "data-cb-stage": stage,
            ..attrs,
            for month in snap.months {
                DatePickerMonthGrid { month, weekdays: snap.weekdays.clone() }
            }
        }
    }
}

#[component]
fn NativeDatePickerStage3FmScenario() -> Element {
    use monoxus::foundation::date_time::{
        CalendarDateTime, CalendarTime, Granularity, HourCycle,
    };

    let mut show_content = use_signal(|| true);
    let mut cb_stage = use_signal(|| 0_u8);
    let mut swap_trigger = use_signal(|| false);

    let dt = DateValue::DateTime(CalendarDateTime::new(
        CalendarDate::new(2026, 4, 15).expect("valid date"),
        CalendarTime::from_hms(14, 35, 0).expect("valid time"),
    ));

    let child = match *cb_stage.read() {
        0 => None,
        1 => Some(Callback::new(|props: Vec<Attribute>| {
            rsx! {
                DatePickerStage3Child { attrs: props, stage: "cb1" }
            }
        })),
        _ => Some(Callback::new(|props: Vec<Attribute>| {
            rsx! {
                DatePickerStage3Child { attrs: props, stage: "cb2" }
            }
        })),
    };
    let on_key_down = match *cb_stage.read() {
        0 => None,
        1 => Some(EventHandler::new(|_evt: KeyboardEvent| {})),
        _ => Some(EventHandler::new(|_evt: KeyboardEvent| {})),
    };

    let trig_key = if *swap_trigger.read() { "t-b" } else { "t-a" };
    let trig_id = if *swap_trigger.read() {
        "dp-fm-trig-b"
    } else {
        "dp-fm-trig-a"
    };

    rsx! {
        div {
            style: "padding: 16px;",
            button {
                id: "dp-fm-swap-trigger",
                r#type: "button",
                style: "width: 80px; height: 28px;",
                onclick: move |_| swap_trigger.toggle(),
                "Swap Trigger"
            }

            // Floating picker testing FM-DT-1 (B4 z-index drop), FM-DT-2 (time preservation), FM-DT-5 (trigger swap), FM-API-4
            DatePickerRoot {
                id: "dp-fm-floating",
                locale: CalendarLocale::Iso,
                granularity: Granularity::Minute,
                hour_cycle: HourCycle::H24,
                hide_time_zone: true,
                default_value: dt,
                close_on_date_select: true,
                PickerWrapperStyleProbe {}
                div {
                    style: "display: flex; align-items: center; gap: 8px;",
                    DatePickerInput {
                        id: "dp-fm-input",
                        name: Some("fm_dt".to_string()),
                        style: "display: flex; gap: 4px;",
                        render_children: move |segments: Vec<DateFieldSegmentItem>| rsx! {
                            for seg in segments {
                                DatePickerSegment {
                                    key: "{seg.index}",
                                    id: format!("dp-fm-seg-{}", seg.index),
                                    part: seg.kind(),
                                    index: Some(seg.index),
                                    style: "display: inline-block; min-width: 24px; height: 24px;",
                                }
                            }
                        }
                    }
                    for (tkey, tid) in [(trig_key, trig_id)] {
                        DatePickerTrigger {
                            key: "{tkey}",
                            id: tid.to_string(),
                            style: "width: 80px; height: 28px;",
                            "Open"
                        }
                    }
                }
                DatePickerPortal {
                    if *show_content.read() {
                        DatePickerContent {
                            id: "dp-fm-content",
                            style: "width: 280px; z-index: 77; background: white;",
                            button {
                                id: "dp-fm-step-cb",
                                r#type: "button",
                                style: "width: 80px; height: 24px;",
                                onclick: move |_| {
                                    let next = (*cb_stage.read() + 1) % 3;
                                    cb_stage.set(next);
                                },
                                "Step CB"
                            }
                            button {
                                id: "dp-fm-toggle-content",
                                r#type: "button",
                                style: "width: 80px; height: 24px;",
                                onclick: move |_| show_content.toggle(),
                                "Unmount Content"
                            }
                            DatePickerCalendar {
                                id: "dp-fm-cal",
                                child,
                                on_key_down,
                                render_children: move |snap: CalendarSnapshot| rsx! {
                                    for month in snap.months {
                                        DatePickerMonthGrid { month, weekdays: snap.weekdays.clone() }
                                    }
                                }
                            }
                        }
                    }
                }
            }

            // Static picker testing FM-DT-1 (no floating wrapper, data-date-picker-content, Escape)
            DatePickerRoot {
                id: "dp-fm-static",
                locale: CalendarLocale::EnUs,
                default_placeholder: d(2026, 4, 15),
                DatePickerTrigger {
                    id: "dp-fm-static-trigger",
                    style: "width: 80px; height: 28px;",
                    "Static"
                }
                DatePickerContentStatic {
                    id: "dp-fm-static-content",
                    style: "width: 280px; background: white;",
                    DatePickerCalendar {
                        render_children: move |snap: CalendarSnapshot| rsx! {
                            for month in snap.months {
                                DatePickerMonthGrid { month, weekdays: snap.weekdays.clone() }
                            }
                        }
                    }
                }
            }
        }
    }
}

#[test]
fn native_date_picker_fm_dt1_dt2_dt5_and_api4() {
    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    clear_active_overlay_stack();
    let mut harness = mount_native_scenario(NativeDatePickerStage3FmScenario);

    // FM-DT-5: keyed trigger swap does not clobber trailing_trigger_id
    click_and_pump(&mut harness, "#dp-fm-swap-trigger");
    focus_node(&mut harness, "#dp-fm-seg-8");
    send_key_and_pump(
        &mut harness,
        Key::Named(NamedKey::ArrowRight),
        Code::ArrowRight,
    );
    assert_native_focus_id(&harness, "dp-fm-trig-b");

    // Open floating picker -> verify FM-API-4 (`DatePickerCalendar` callback toggling None -> Some(cb1) -> Some(cb2))
    click_and_pump(&mut harness, "#dp-fm-trig-b");
    assert_eq!(
        harness.attr("#dp-fm-content", "data-state").as_deref(),
        Some("open")
    );
    assert_eq!(
        harness
            .attr("#dp-fm-content", "data-date-picker-content")
            .as_deref(),
        Some("")
    );
    click_and_pump(&mut harness, "#dp-fm-step-cb");
    assert_eq!(
        harness.attr("#dp-fm-cal", "data-cb-stage").as_deref(),
        Some("cb1")
    );
    click_and_pump(&mut harness, "#dp-fm-step-cb");
    assert_eq!(
        harness.attr("#dp-fm-cal", "data-cb-stage").as_deref(),
        Some("cb2")
    );

    // FM-DT-2: selecting calendar day preserves wall-clock CalendarTime (14:35:00) and closes
    click_and_pump(&mut harness, "[data-calendar-day][data-value='2026-04-20']");
    assert_eq!(
        harness.attr("input[name='fm_dt']", "value").as_deref(),
        Some("2026-04-20T14:35:00")
    );
    assert_eq!(
        harness.attr("#dp-fm-trig-b", "aria-expanded").as_deref(),
        Some("false")
    );

    // FM-DT-1 (B4): unmounting DatePickerContent clears hoisted z-index on PopoverRuntime
    click_and_pump(&mut harness, "#dp-fm-trig-b");
    assert_eq!(
        harness.attr("#dp-fm-content", "data-state").as_deref(),
        Some("open")
    );
    click_and_pump(&mut harness, "#dp-fm-toggle-content");
    assert!(
        !harness
            .text_content("#dp-fm-wrapper-style")
            .contains("z-index: 77"),
        "DatePickerContent unmount must clear hoisted z-index"
    );

    // FM-DT-1: DatePickerContentStatic renders without floating wrapper, emits data-date-picker-content, honors Escape
    click_and_pump(&mut harness, "#dp-fm-static-trigger");
    assert_eq!(
        harness
            .attr("#dp-fm-static-content", "data-date-picker-content")
            .as_deref(),
        Some("")
    );
    assert!(harness.query("#dp-fm-static-content-wrapper").is_none());
    send_key_and_pump(&mut harness, Key::Named(NamedKey::Escape), Code::Escape);
    assert_eq!(
        harness
            .attr("#dp-fm-static-trigger", "aria-expanded")
            .as_deref(),
        Some("false")
    );

    clear_active_overlay_stack();
}

#[component]
fn NativeDatePickerReactivePredicateScenario() -> Element {
    let mut pred_stage = use_signal(|| 0_u8);
    let mut last_invalid_reason = use_signal(|| Option::<FieldInvalidReason>::None);
    let stage = *pred_stage.read();
    let is_date_unavailable = if stage == 0 {
        Some(Callback::new(|date: CalendarDate| date.day == 10))
    } else {
        Some(Callback::new(|date: CalendarDate| date.day == 20))
    };

    rsx! {
        div {
            style: "padding: 16px;",
            button {
                id: "dp-pred-swap",
                r#type: "button",
                style: "width: 80px; height: 28px;",
                onclick: move |_| {
                    let next = 1 - *pred_stage.read();
                    pred_stage.set(next);
                },
                "Swap"
            }
            DatePickerRoot {
                id: "dp-pred-root",
                locale: CalendarLocale::EnUs,
                default_placeholder: d(2026, 4, 15),
                is_date_unavailable,
                on_invalid: move |evt: FieldInvalidEvent| {
                    last_invalid_reason.set(Some(evt.reason));
                },
                div {
                    style: "display: flex; align-items: center; gap: 8px;",
                    DatePickerInput {
                        id: "dp-pred-input",
                        name: Some("pred_date".to_string()),
                        style: "display: flex; gap: 4px;",
                        render_children: move |segments: Vec<DateFieldSegmentItem>| rsx! {
                            for seg in segments {
                                DatePickerSegment {
                                    key: "{seg.index}",
                                    id: format!("dp-pred-seg-{}", seg.index),
                                    part: seg.kind(),
                                    index: Some(seg.index),
                                    style: "display: inline-block; min-width: 24px; height: 24px;",
                                }
                            }
                        }
                    }
                    DatePickerTrigger {
                        id: "dp-pred-trigger",
                        style: "width: 80px; height: 28px;",
                        "Open"
                    }
                }
                DatePickerPortal {
                    DatePickerContent {
                        id: "dp-pred-content",
                        style: "width: 280px; padding: 8px; background: white;",
                        DatePickerCalendar {
                            render_children: move |snap: CalendarSnapshot| rsx! {
                                for month in snap.months {
                                    DatePickerMonthGrid { month, weekdays: snap.weekdays.clone() }
                                }
                            }
                        }
                    }
                }
            }
            span {
                id: "dp-pred-invalid-reason",
                "{last_invalid_reason.read():?}"
            }
        }
    }
}

#[test]
fn native_date_picker_reactive_predicate_swap_updates_field_invalid_from_none() {
    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    clear_active_overlay_stack();
    let mut harness = mount_native_scenario(NativeDatePickerReactivePredicateScenario);

    // Mounted with value: None -> initially valid
    assert_eq!(
        harness.attr("input[name='pred_date']", "value").as_deref(),
        Some("")
    );
    assert_eq!(harness.attr("#dp-pred-input", "data-invalid"), None);

    // Enter 2026-04-20 into segments (valid under cb1 which blocks day 10)
    focus_node(&mut harness, "#dp-pred-seg-0");
    send_key_and_pump(&mut harness, Key::Character("4".to_string()), Code::Digit4);
    send_key_and_pump(&mut harness, Key::Character("2".to_string()), Code::Digit2);
    send_key_and_pump(&mut harness, Key::Character("0".to_string()), Code::Digit0);
    send_key_and_pump(&mut harness, Key::Character("2".to_string()), Code::Digit2);
    send_key_and_pump(&mut harness, Key::Character("0".to_string()), Code::Digit0);
    send_key_and_pump(&mut harness, Key::Character("2".to_string()), Code::Digit2);
    send_key_and_pump(&mut harness, Key::Character("6".to_string()), Code::Digit6);
    assert_eq!(
        harness.attr("input[name='pred_date']", "value").as_deref(),
        Some("2026-04-20")
    );
    assert_eq!(harness.attr("#dp-pred-input", "data-invalid"), None);

    // Swap is_date_unavailable Some(cb1) -> Some(cb2) (blocks day 20) without changing value/placeholder
    click_and_pump(&mut harness, "#dp-pred-swap");
    assert_eq!(
        harness.attr("#dp-pred-input", "data-invalid").as_deref(),
        Some("")
    );
    assert_eq!(
        harness.text_content("#dp-pred-invalid-reason"),
        "Some(Unavailable)"
    );

    // Calendar popup also reflects updated predicate
    click_and_pump(&mut harness, "#dp-pred-trigger");
    assert_eq!(
        harness
            .attr(
                "[data-calendar-day][data-value='2026-04-20']",
                "data-unavailable"
            )
            .as_deref(),
        Some("")
    );
    assert_eq!(
        harness.attr(
            "[data-calendar-day][data-value='2026-04-10']",
            "data-unavailable"
        ),
        None
    );
    send_key_and_pump(&mut harness, Key::Named(NamedKey::Escape), Code::Escape);

    // Swap back Some(cb2) -> Some(cb1) -> field data-invalid clears immediately
    click_and_pump(&mut harness, "#dp-pred-swap");
    assert_eq!(harness.attr("#dp-pred-input", "data-invalid"), None);

    clear_active_overlay_stack();
}
