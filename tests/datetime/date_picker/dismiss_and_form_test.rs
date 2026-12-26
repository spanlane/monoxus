use dioxus::prelude::*;
use monoxus::foundation::compose::FloatingContentChildProps;
use monoxus::foundation::date_time::{
    CalendarDate, CalendarLocale, FieldInvalidEvent, FieldInvalidReason,
    MonthFormat,
};
use monoxus_dom_datetime::{
    calendar::{CalendarSnapshot, use_calendar_context},
    date_field::DateFieldSegmentItem,
    date_picker::{
        DatePickerCalendar, DatePickerContent, DatePickerHeader,
        DatePickerHeading, DatePickerInput, DatePickerLabel, DatePickerMonthSelect, DatePickerPortal, DatePickerRoot,
        DatePickerSegment, DatePickerTrigger,
    },
};
use monoxus_dom_select::select::{
    SelectList, SelectPopup, SelectPositioner, SelectItem, SelectItemData, SelectPortal, SelectRoot, SelectTrigger,
    SelectValue,
};

use crate::common::native_fixture::*;
use crate::common::vdom::clear_active_overlay_stack;
use super::fixtures::{DatePickerMonthGrid, d};

#[component]
fn NativeDatePickerScenario() -> Element {
    rsx! {
        div {
            style: "padding: 16px;",
            DatePickerRoot {
                id: "native-dp",
                locale: CalendarLocale::EnUs,
                default_placeholder: d(2026, 4, 15),
                close_on_date_select: true,
                DatePickerLabel {
                    id: "dp-label",
                    style: "display: block; width: 120px; height: 24px;",
                    "Appointment"
                }
                div {
                    style: "display: flex; align-items: center; gap: 8px;",
                    DatePickerInput {
                        id: "dp-input",
                        name: Some("appt_date".to_string()),
                        style: "display: flex; gap: 4px;",
                        render_children: move |segments: Vec<DateFieldSegmentItem>| rsx! {
                            for seg in segments {
                                DatePickerSegment {
                                    key: "{seg.index}",
                                    id: format!("dp-seg-{}", seg.index),
                                    part: seg.kind(),
                                    index: Some(seg.index),
                                    style: "display: inline-block; min-width: 24px; height: 24px;",
                                }
                            }
                        }
                    }
                    DatePickerTrigger {
                        style: "width: 80px; height: 28px;",
                        "Calendar"
                    }
                }
                DatePickerPortal {
                    DatePickerContent {
                        style: "width: 280px; padding: 8px; background: white;",
                        DatePickerCalendar {
                            render_children: move |snap: CalendarSnapshot| rsx! {
                                DatePickerHeader {
                                    style: "display: flex; gap: 4px; margin-bottom: 8px;",
                                    DatePickerMonthSelect {
                                        child: move |_props: Vec<Attribute>| rsx! {
                                            DatePickerCustomMonthSelect {}
                                        },
                                    }
                                    DatePickerHeading {
                                        id: "dp-heading",
                                        style: "display: inline-block; min-width: 80px;",
                                    }
                                }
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
}

#[component]
fn DatePickerCustomMonthSelect() -> Element {
    let mut ctx = use_calendar_context();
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
            id: "dp-month-select",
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
fn native_date_picker_select_closes_restores_focus_and_supports_nested_month_select() {
    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    clear_active_overlay_stack();
    let mut harness = mount_native_scenario(NativeDatePickerScenario);

    let trigger_id = harness
        .attr("[data-segment='trigger']", "id")
        .expect("trigger must have an id");

    // ArrowRight from last field segment (year = index 4) focuses DatePickerTrigger
    focus_node(&mut harness, "#dp-seg-4");
    send_key_and_pump(
        &mut harness,
        Key::Named(NamedKey::ArrowRight),
        Code::ArrowRight,
    );
    assert_native_focus_id(&harness, &trigger_id);

    // ArrowLeft from DatePickerTrigger focuses last field segment (year = index 4)
    send_key_and_pump(
        &mut harness,
        Key::Named(NamedKey::ArrowLeft),
        Code::ArrowLeft,
    );
    assert_native_focus_id(&harness, "dp-seg-4");

    // Open DatePicker popover by clicking trigger
    click_and_pump(&mut harness, "[data-segment='trigger']");
    assert_eq!(
        harness
            .attr("[data-date-picker-content]", "data-state")
            .as_deref(),
        Some("open")
    );

    // Open nested MonthSelect (as_child with monoxus::Select) and select May (month 5)
    click_and_pump(&mut harness, "[role='combobox']");
    assert_eq!(
        harness.attr("[role='listbox']", "data-state").as_deref(),
        Some("open")
    );
    click_and_pump(&mut harness, "[role='option'][data-value='5']");

    // OVL-1: Option click updates month to May and does NOT close DatePicker popover!
    assert_eq!(
        harness
            .attr("[data-date-picker-content]", "data-state")
            .as_deref(),
        Some("open")
    );
    assert!(harness.text_content("#dp-heading").contains("May"));

    // OVL-2: Re-open nested Select, press Escape -> closes Select ONLY, keeping DatePicker open!
    click_and_pump(&mut harness, "[role='combobox']");
    assert_eq!(
        harness.attr("[role='listbox']", "data-state").as_deref(),
        Some("open")
    );
    send_key_and_pump(&mut harness, Key::Named(NamedKey::Escape), Code::Escape);
    assert_eq!(
        harness
            .attr("[role='combobox']", "aria-expanded")
            .as_deref(),
        Some("false")
    );
    assert_eq!(
        harness
            .attr("[data-date-picker-content]", "data-state")
            .as_deref(),
        Some("open")
    );

    // Select 2026-05-20 -> updates field + hidden input, closes popover, restores trigger focus!
    click_and_pump(&mut harness, "[data-calendar-day][data-value='2026-05-20']");
    assert_eq!(
        harness.attr("input[name='appt_date']", "value").as_deref(),
        Some("2026-05-20")
    );
    assert_eq!(harness.text_content("#dp-seg-0"), "05");
    assert_eq!(harness.text_content("#dp-seg-2"), "20");
    assert_eq!(harness.text_content("#dp-seg-4"), "2026");
    assert_eq!(
        harness
            .attr("[data-segment='trigger']", "aria-expanded")
            .as_deref(),
        Some("false")
    );
    assert_native_focus_id(&harness, &trigger_id);

    clear_active_overlay_stack();
}

#[component]
fn NativeDatePickerRemediationScenario() -> Element {
    let mut complete_log = use_signal(Vec::<bool>::new);
    let mut escape_blocked = use_signal(|| true);
    let mut last_invalid_reason = use_signal(|| Option::<FieldInvalidReason>::None);

    rsx! {
        div {
            style: "padding: 280px 16px 16px 16px;",
            form {
                id: "dp-remediation-form",
                DatePickerRoot {
                    id: "dp-remediation",
                    locale: CalendarLocale::EnUs,
                    default_value: d(2026, 4, 15),
                    default_placeholder: d(2026, 4, 15),
                    is_date_disabled: move |date: CalendarDate| date.day == 20,
                    on_invalid: move |evt: FieldInvalidEvent| {
                        last_invalid_reason.set(Some(evt.reason));
                    },
                    on_open_change_complete: move |open| {
                        complete_log.write().push(open);
                    },
                    div {
                        style: "display: flex; align-items: center; gap: 8px;",
                        DatePickerInput {
                            id: "dp-rem-input",
                            name: Some("rem_date".to_string()),
                            style: "display: flex; gap: 4px;",
                            render_children: move |segments: Vec<DateFieldSegmentItem>| rsx! {
                                for seg in segments {
                                    DatePickerSegment {
                                        key: "{seg.index}",
                                        id: format!("dp-rem-seg-{}", seg.index),
                                        part: seg.kind(),
                                        index: Some(seg.index),
                                        style: "display: inline-block; min-width: 24px; height: 24px;",
                                    }
                                }
                            }
                        }
                        DatePickerTrigger {
                            id: "dp-rem-trigger",
                            style: "width: 80px; height: 38px;",
                            "Open"
                        }
                        button {
                            id: "dp-rem-reset",
                            r#type: "reset",
                            style: "width: 60px; height: 30px;",
                            "Reset"
                        }
                        button {
                            id: "dp-rem-allow-esc",
                            r#type: "button",
                            style: "width: 60px; height: 30px;",
                            onclick: move |_| escape_blocked.set(false),
                            "AllowEsc"
                        }
                    }
                    DatePickerPortal {
                        DatePickerContent {
                            id: "dp-rem-content",
                            collision_padding: 8.0,
                            avoid_collisions: true,
                            on_open_auto_focus: move |evt: monoxus_dom_datetime::date_picker::OpenAutoFocusEvent| {
                                evt.prevent_default();
                            },
                            on_escape_key_down: move |evt: monoxus_dom_datetime::date_picker::EscapeKeyDownEvent| {
                                if *escape_blocked.read() {
                                    evt.prevent_default();
                                }
                            },
                            style: "width: 280px; height: 340px; max-height: var(--monoxus-popover-content-available-height); box-sizing: border-box; overflow: auto; padding: 8px; background: white;",
                            child: move |c: FloatingContentChildProps| {
                                rsx! {
                                    div {
                                        ..c.wrapper_props,
                                        section {
                                            "data-as-child-picker": "true",
                                            ..c.props,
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
                            },
                        }
                    }
                }
            }
            span {
                id: "dp-rem-complete-count",
                "{complete_log.read().len()}"
            }
            span {
                id: "dp-rem-invalid-reason",
                "{last_invalid_reason.read():?}"
            }
        }
    }
}

#[test]
fn native_date_picker_clamps_viewport_validates_disabled_resets_form_and_honors_hooks() {
    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    clear_active_overlay_stack();
    let mut harness = mount_native_scenario(NativeDatePickerRemediationScenario);

    // 1. Open mid-viewport (y=280) 340px-tall DatePickerContent on 800x600 -> clamped y >= 0.0 (DEF-5C-04)
    focus_node(&mut harness, "#dp-rem-trigger");
    click_and_pump(&mut harness, "#dp-rem-trigger");
    assert_eq!(
        harness.attr("#dp-rem-content", "data-state").as_deref(),
        Some("open")
    );
    assert_eq!(
        harness
            .attr("#dp-rem-content", "data-as-child-picker")
            .as_deref(),
        Some("true")
    );
    let content_rect = harness.layout_rect("#dp-rem-content");
    assert!(
        content_rect.y >= 0.0 && content_rect.y + content_rect.height <= 600.0,
        "DatePickerContent must clamp inside 800x600 viewport, got rect={content_rect:?}"
    );

    // 2. on_open_auto_focus.prevent_default() keeps focus on trigger instead of calendar day (DEF-5C-10)
    assert_native_focus_id(&harness, "dp-rem-trigger");

    // 3. on_escape_key_down.prevent_default() keeps popover open (DEF-5C-10)
    send_key_and_pump(&mut harness, Key::Named(NamedKey::Escape), Code::Escape);
    assert_eq!(
        harness.attr("#dp-rem-content", "data-state").as_deref(),
        Some("open")
    );

    // Allow escape: clicking outside button closes popover; reopen and verify Escape now closes
    click_and_pump(&mut harness, "#dp-rem-allow-esc");
    assert_eq!(
        harness.attr("#dp-rem-trigger", "aria-expanded").as_deref(),
        Some("false")
    );
    click_and_pump(&mut harness, "#dp-rem-trigger");
    assert_eq!(
        harness.attr("#dp-rem-trigger", "aria-expanded").as_deref(),
        Some("true")
    );
    send_key_and_pump(&mut harness, Key::Named(NamedKey::Escape), Code::Escape);
    assert_eq!(
        harness.attr("#dp-rem-trigger", "aria-expanded").as_deref(),
        Some("false")
    );

    // 4. Typing a disabled date (day 20) marks DatePickerInput invalid with FieldInvalidReason::Unavailable (DEF-5C-11)
    focus_node(&mut harness, "#dp-rem-seg-2");
    send_key_and_pump(&mut harness, Key::Character("2".to_string()), Code::Digit2);
    send_key_and_pump(&mut harness, Key::Character("0".to_string()), Code::Digit0);
    assert_eq!(
        harness.attr("input[name='rem_date']", "value").as_deref(),
        Some("2026-04-20")
    );
    assert_eq!(
        harness.attr("#dp-rem-input", "data-invalid").as_deref(),
        Some("")
    );
    assert_eq!(
        harness.text_content("#dp-rem-invalid-reason"),
        "Some(Unavailable)"
    );

    // 5. Native <form> reset restores default_value (2026-04-15) and clears invalid state (DEF-5C-08)
    click_and_pump(&mut harness, "#dp-rem-reset");
    assert_eq!(
        harness.attr("input[name='rem_date']", "value").as_deref(),
        Some("2026-04-15")
    );
    assert_eq!(harness.attr("#dp-rem-input", "data-invalid"), None);
    assert!(
        harness
            .text_content("#dp-rem-complete-count")
            .parse::<usize>()
            .unwrap_or(0)
            >= 1
    );

    clear_active_overlay_stack();
}

#[component]
fn NativeDatePickerStayOpenScenario() -> Element {
    rsx! {
        div {
            style: "padding: 16px;",
            DatePickerRoot {
                id: "dp-stay-open",
                locale: CalendarLocale::EnUs,
                default_placeholder: d(2026, 4, 15),
                close_on_date_select: false,
                div {
                    style: "display: flex; align-items: center; gap: 8px;",
                    DatePickerInput {
                        id: "dp-so-input",
                        name: Some("stay_open_date".to_string()),
                        style: "display: flex; gap: 4px;",
                        render_children: move |segments: Vec<DateFieldSegmentItem>| rsx! {
                            for seg in segments {
                                DatePickerSegment {
                                    key: "{seg.index}",
                                    id: format!("dp-so-seg-{}", seg.index),
                                    part: seg.kind(),
                                    index: Some(seg.index),
                                    style: "display: inline-block; min-width: 24px; height: 24px;",
                                }
                            }
                        }
                    }
                    DatePickerTrigger {
                        id: "dp-so-trigger",
                        style: "width: 80px; height: 28px;",
                        "Calendar"
                    }
                }
                DatePickerPortal {
                    DatePickerContent {
                        id: "dp-so-content",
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
        }
    }
}

#[test]
fn native_date_picker_close_on_date_select_false_keeps_popover_open() {
    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    clear_active_overlay_stack();
    let mut harness = mount_native_scenario(NativeDatePickerStayOpenScenario);

    click_and_pump(&mut harness, "#dp-so-trigger");
    assert_eq!(
        harness.attr("#dp-so-content", "data-state").as_deref(),
        Some("open")
    );

    // Selecting a calendar day updates value/segments AND keeps popover open
    click_and_pump(&mut harness, "[data-calendar-day][data-value='2026-04-20']");
    assert_eq!(
        harness
            .attr("input[name='stay_open_date']", "value")
            .as_deref(),
        Some("2026-04-20")
    );
    assert_eq!(harness.text_content("#dp-so-seg-0"), "04");
    assert_eq!(harness.text_content("#dp-so-seg-2"), "20");
    assert_eq!(harness.text_content("#dp-so-seg-4"), "2026");
    assert_eq!(
        harness.attr("#dp-so-content", "data-state").as_deref(),
        Some("open")
    );
    assert_eq!(
        harness.attr("#dp-so-trigger", "aria-expanded").as_deref(),
        Some("true")
    );

    clear_active_overlay_stack();
}

#[component]
fn NativeDatePickerCancelableOpenDetailsScenario() -> Element {
    use monoxus::kernel::ChangeEvent;

    let mut block_close = use_signal(|| true);
    let mut last_reason = use_signal(|| String::from("none"));

    rsx! {
        div {
            style: "padding: 40px;",
            button {
                id: "dp-det-outside",
                style: "width: 120px; height: 28px; margin-bottom: 12px;",
                "Outside"
            }
            button {
                id: "dp-det-allow-close",
                style: "width: 120px; height: 28px; margin-bottom: 12px;",
                onclick: move |_| block_close.set(false),
                "Allow Close"
            }
            span { id: "dp-det-reason", "{last_reason}" }
            DatePickerRoot {
                id: "dp-det",
                default_placeholder: d(2026, 5, 14),
                today: Some(d(2026, 5, 14).date()),
                on_open_change_details: move |evt: ChangeEvent<bool>| {
                    last_reason.set(format!("{:?}", evt.reason()));
                    if !*evt.value() && *block_close.peek() {
                        evt.cancel();
                    }
                },
                DatePickerTrigger {
                    id: "dp-det-trigger",
                    style: "width: 80px; height: 28px;",
                    "Calendar"
                }
                DatePickerPortal {
                    DatePickerContent {
                        id: "dp-det-content",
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
        }
    }
}

#[test]
fn native_date_picker_open_change_details_reason_and_cancel_prevents_close() {
    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    clear_active_overlay_stack();
    let mut harness = mount_native_scenario(NativeDatePickerCancelableOpenDetailsScenario);

    click_and_pump(&mut harness, "#dp-det-trigger");
    assert_eq!(
        harness.attr("#dp-det-content", "data-state").as_deref(),
        Some("open")
    );

    // EscapeKey fires on_open_change_details with ChangeReason::EscapeKey; evt.cancel() keeps it open.
    send_key_and_pump(&mut harness, Key::Named(NamedKey::Escape), Code::Escape);
    assert_eq!(harness.text_content("#dp-det-reason"), "EscapeKey");
    assert_eq!(
        harness.attr("#dp-det-content", "data-state").as_deref(),
        Some("open")
    );

    // OutsidePress fires on_open_change_details with ChangeReason::OutsidePress; evt.cancel() keeps it open.
    click_and_pump(&mut harness, "#dp-det-outside");
    assert_eq!(harness.text_content("#dp-det-reason"), "OutsidePress");
    assert_eq!(
        harness.attr("#dp-det-content", "data-state").as_deref(),
        Some("open")
    );

    // Once cancel is disabled, Escape closes the popover cleanly.
    click_and_pump(&mut harness, "#dp-det-allow-close");
    send_key_and_pump(&mut harness, Key::Named(NamedKey::Escape), Code::Escape);
    assert_eq!(harness.text_content("#dp-det-reason"), "EscapeKey");
    assert_eq!(
        harness.attr("#dp-det-trigger", "aria-expanded").as_deref(),
        Some("false")
    );

    clear_active_overlay_stack();
}

#[test]
fn date_picker_ssr_hydration_today_and_calendar_today_context() {
    use std::{cell::RefCell, rc::Rc};

    use monoxus::Calendar;
    use monoxus::foundation::date_time::{CalendarDate, DateValue};

    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    clear_active_overlay_stack();

    #[component]
    fn ProbeDatePickerFrame0(out: Rc<RefCell<Option<DateValue>>>) -> Element {
        let rt = monoxus_dom_datetime::date_picker::use_date_picker_context();
        *out.borrow_mut() = Some(*rt.placeholder.read());
        rsx! {}
    }

    #[component]
    fn ProbeTodayContext(out: Rc<RefCell<Option<CalendarDate>>>) -> Element {
        *out.borrow_mut() = monoxus_dom_datetime::calendar::use_today_context(None);
        rsx! {}
    }

    #[component]
    fn DatePickerSsrFrame0App(
        unpinned_ph: Rc<RefCell<Option<DateValue>>>,
        nested_today: Rc<RefCell<Option<CalendarDate>>>,
    ) -> Element {
        rsx! {
            DatePickerRoot {
                id: "dp-ssr-unpinned",
                ProbeDatePickerFrame0 { out: unpinned_ph }
            }
            DatePickerRoot {
                id: "dp-ssr-pinned",
                today: Some(d(2026, 5, 14).date()),
                ProbeTodayContext { out: nested_today }
            }
        }
    }

    #[component]
    fn UnpinnedAndPinnedDatePickerNativeApp() -> Element {
        rsx! {
            DatePickerRoot {
                id: "dp-hydrate",
                DatePickerInput {
                    id: "dp-hydrate-input",
                    render_children: move |segments: Vec<DateFieldSegmentItem>| rsx! {
                        for seg in segments {
                            DatePickerSegment {
                                key: "{seg.index}",
                                id: format!("dp-hydrate-seg-{}", seg.index),
                                part: seg.kind(),
                                index: Some(seg.index),
                            }
                        }
                    }
                }
            }
            DatePickerRoot {
                id: "dp-today-ctx",
                today: Some(d(2026, 5, 14).date()),
                // Nested standalone Calendar inherits CalendarTodayContext from DatePickerRoot.
                Calendar {
                    id: "dp-nested-cal",
                    render_children: move |snap: CalendarSnapshot| rsx! {
                        Calendar::Grid {
                            Calendar::GridBody {
                                for (r_idx, week) in snap.months[0].weeks.iter().enumerate() {
                                    Calendar::GridRow {
                                        key: "{r_idx}",
                                        for date in week.iter().copied() {
                                            Calendar::Cell {
                                                key: "{date}",
                                                date,
                                                month: snap.months[0].value,
                                                Calendar::Day {
                                                    id: format!("dp-nested-day-{date}"),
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

    // Frame-0 SSR must render deterministic 1970 placeholder for unpinned DatePicker
    // and propagate pinned today (2026-05-14) via CalendarTodayContext.
    let unpinned_ph = Rc::new(RefCell::new(None));
    let nested_today = Rc::new(RefCell::new(None));
    let mut vdom = VirtualDom::new_with_props(
        DatePickerSsrFrame0App,
        DatePickerSsrFrame0AppProps {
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

    // Post-hydration native mount updates unpinned DatePicker placeholder year to local_today().year
    // and marks 2026-05-14 with data-today on nested Calendar.
    let expected_year = monoxus_dom_datetime::calendar::local_today().year.to_string();
    let mut harness = mount_native_scenario(UnpinnedAndPinnedDatePickerNativeApp);
    focus_node(&mut harness, "#dp-hydrate-seg-4");
    send_key_and_pump(&mut harness, Key::Named(NamedKey::ArrowUp), Code::ArrowUp);
    assert_eq!(harness.text_content("#dp-hydrate-seg-4"), expected_year);
    assert_eq!(
        harness
            .attr("#dp-nested-day-2026-05-14", "data-today")
            .as_deref(),
        Some("")
    );

    clear_active_overlay_stack();
}
