use dioxus::prelude::*;
use monoxus::foundation::date_time::{CalendarDate, CalendarLocale, MonthFormat, YearFormat};
use monoxus_dom_datetime::calendar::{
    CalendarCell, CalendarDay, CalendarGrid, CalendarGridBody, CalendarGridRow, CalendarHeader, CalendarHeading, CalendarMonthSelect,
    CalendarNextButton, CalendarPrevButton, CalendarRoot, CalendarSnapshot, CalendarYearSelect,
    use_calendar_context,
};

use crate::common::native_fixture::*;
#[allow(unused_imports)]
use super::fixtures::{NativeCalendarCustomSelect, d};

#[component]
fn NativeCalendarContextInsideProbe() -> Element {
    let mut ctx = use_calendar_context();
    let month_opts = ctx.month_options(MonthFormat::Short);
    let year_opts = ctx.year_options(YearFormat::Numeric);
    rsx! {
        div {
            id: "cal-ctx-probe",
            "data-month": "{ctx.current_month()}",
            "data-year": "{ctx.current_year()}",
            "data-month-opts": "{month_opts.len()}",
            "data-year-opts": "{year_opts.len()}",
            "data-default-years": "{ctx.default_years().len()}",
        }
        button {
            id: "cal-ctx-set-feb",
            r#type: "button",
            onclick: move |_| {
                ctx.set_month(2);
                ctx.set_year(2025);
            },
            "ctx_set"
        }
    }
}

#[component]
fn NativeCalendarCustomSelectControls(child_disabled: Signal<bool>) -> Element {
    let disabled = child_disabled();
    rsx! {
        CalendarMonthSelect {
            id: "cal-custom-month",
            disabled,
            child: move |props: Vec<Attribute>| rsx! {
                NativeCalendarCustomSelect { attrs: props, trigger_tag: "cal-custom-month" }
            },
        }
        CalendarYearSelect {
            id: "cal-custom-year",
            disabled,
            child: move |props: Vec<Attribute>| rsx! {
                NativeCalendarCustomSelect { attrs: props, trigger_tag: "cal-custom-year" }
            },
        }
    }
}

#[component]
fn NativeCalendarCustomSelectScenario() -> Element {
    let mut child_disabled = use_signal(|| false);

    rsx! {
        div {
            style: "padding: 16px; display: flex; flex-direction: column; gap: 16px;",
            button {
                id: "cal-custom-toggle-select-disabled",
                r#type: "button",
                onclick: move |_| child_disabled.set(!child_disabled()),
                "toggle_select_disabled"
            }

            CalendarRoot {
                id: "cal-custom",
                default_placeholder: d(2024, 3, 14),
                render_children: move |snap: CalendarSnapshot| rsx! {
                    NativeCalendarContextInsideProbe {}
                    CalendarHeader {
                        CalendarPrevButton { id: "cal-custom-prev", "Prev" }
                        CalendarHeading { id: "cal-custom-heading" }
                        CalendarNextButton { id: "cal-custom-next", "Next" }
                        NativeCalendarCustomSelectControls { child_disabled }
                    }
                    CalendarGrid {
                        id: "cal-custom-grid",
                        CalendarGridBody {
                            for (r_idx, week) in snap.months[0].weeks.iter().enumerate() {
                                CalendarGridRow {
                                    key: "{r_idx}",
                                    for date in week.iter().copied() {
                                        CalendarCell {
                                            key: "{date}",
                                            date,
                                            month: snap.months[0].value,
                                            CalendarDay {
                                                id: "cal-custom-day-{date}",
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }

            CalendarRoot {
                id: "cal-custom-dis",
                default_placeholder: d(2024, 3, 14),
                disabled: true,
                render_children: move |_snap: CalendarSnapshot| rsx! {
                    CalendarHeader {
                        CalendarHeading { id: "cal-custom-dis-heading" }
                        CalendarMonthSelect {
                            id: "cal-custom-dis-month",
                            child: move |props: Vec<Attribute>| rsx! {
                                NativeCalendarCustomSelect { attrs: props, trigger_tag: "cal-custom-dis-month" }
                            },
                        }
                        CalendarYearSelect {
                            id: "cal-custom-dis-year",
                            child: move |props: Vec<Attribute>| rsx! {
                                NativeCalendarCustomSelect { attrs: props, trigger_tag: "cal-custom-dis-year" }
                            },
                        }
                    }
                }
            }
        }
    }
}

#[test]
fn native_calendar_custom_month_year_select_as_child_and_disabled_sync() {
    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut harness = mount_native_scenario(NativeCalendarCustomSelectScenario);

    let month_trigger = "[data-select-slot='cal-custom-month'] [role='combobox']";
    let month_value =
        "[data-select-slot='cal-custom-month'] [role='combobox'] [id$='-value']";
    let year_trigger = "[data-select-slot='cal-custom-year'] [role='combobox']";
    let year_value =
        "[data-select-slot='cal-custom-year'] [role='combobox'] [id$='-value']";
    let dis_month_trigger = "[data-select-slot='cal-custom-dis-month'] [role='combobox']";
    let dis_year_trigger = "[data-select-slot='cal-custom-dis-year'] [role='combobox']";

    // Initial SelectValue & context probe
    assert_eq!(harness.text_content("#cal-custom-heading"), "March 2024");
    assert_eq!(harness.text_content(month_value), "March");
    assert_eq!(harness.text_content(year_value), "2024");
    assert_eq!(
        harness.attr("#cal-ctx-probe", "data-month").as_deref(),
        Some("3")
    );
    assert_eq!(
        harness.attr("#cal-ctx-probe", "data-year").as_deref(),
        Some("2024")
    );
    assert_eq!(
        harness.attr("#cal-ctx-probe", "data-month-opts").as_deref(),
        Some("12")
    );
    assert_eq!(
        harness.attr("#cal-ctx-probe", "data-year-opts").as_deref(),
        harness
            .attr("#cal-ctx-probe", "data-default-years")
            .as_deref()
    );

    // Click custom month SelectTrigger -> click June (6)
    click_and_pump(&mut harness, month_trigger);
    advance_frame_and_pump(&mut harness, 0.02);
    assert!(harness.query("[role='listbox']").is_some());
    click_and_pump(
        &mut harness,
        "[role='listbox'] [role='option'][data-value='6']",
    );
    advance_frame_and_pump(&mut harness, 0.02);
    advance_frame_and_pump(&mut harness, 0.25);

    assert_eq!(harness.text_content("#cal-custom-heading"), "June 2024");
    assert_eq!(harness.text_content(month_value), "June");
    assert!(harness.query("#cal-custom-day-2024-06-15").is_some());

    // Click custom year SelectTrigger -> click 2023 (visible above 2024 in scrollable 111-year viewport)
    click_and_pump(&mut harness, year_trigger);
    advance_frame_and_pump(&mut harness, 0.02);
    assert!(harness.query("[role='listbox']").is_some());
    click_and_pump(
        &mut harness,
        "[role='listbox'] [role='option'][data-value='2023']",
    );
    advance_frame_and_pump(&mut harness, 0.02);
    advance_frame_and_pump(&mut harness, 0.25);

    assert_eq!(harness.text_content("#cal-custom-heading"), "June 2023");
    assert_eq!(harness.text_content(year_value), "2023");
    assert!(harness.query("#cal-custom-day-2023-06-15").is_some());

    // Select December (12), then click NextButton -> rolls over to January 2024 & syncs BOTH SelectValues
    click_and_pump(&mut harness, month_trigger);
    advance_frame_and_pump(&mut harness, 0.02);
    click_and_pump(
        &mut harness,
        "[role='listbox'] [role='option'][data-value='12']",
    );
    advance_frame_and_pump(&mut harness, 0.02);
    advance_frame_and_pump(&mut harness, 0.25);
    assert_eq!(harness.text_content("#cal-custom-heading"), "December 2023");

    click_and_pump(&mut harness, "#cal-custom-next");
    advance_frame_and_pump(&mut harness, 0.02);
    assert_eq!(harness.text_content("#cal-custom-heading"), "January 2024");
    assert_eq!(harness.text_content(month_value), "January");
    assert_eq!(harness.text_content(year_value), "2024");

    click_and_pump(&mut harness, "#cal-custom-prev");
    advance_frame_and_pump(&mut harness, 0.02);
    assert_eq!(harness.text_content("#cal-custom-heading"), "December 2023");
    assert_eq!(harness.text_content(month_value), "December");
    assert_eq!(harness.text_content(year_value), "2023");

    // on_select callback works when enabled
    click_and_pump(&mut harness, "#cal-custom-month-probe-on-select");
    advance_frame_and_pump(&mut harness, 0.02);
    assert_eq!(
        harness.text_content("#cal-custom-heading"),
        "September 2023"
    );

    // Context set_month / set_year convenience methods update calendar & SelectValues
    click_and_pump(&mut harness, "#cal-ctx-set-feb");
    advance_frame_and_pump(&mut harness, 0.02);
    assert_eq!(harness.text_content("#cal-custom-heading"), "February 2025");
    assert_eq!(harness.text_content(month_value), "February");

    // Toggle child disabled on CalendarMonthSelect / CalendarYearSelect -> sets SelectTrigger disabled & blocks callbacks
    click_and_pump(&mut harness, "#cal-custom-toggle-select-disabled");
    advance_frame_and_pump(&mut harness, 0.02);
    assert_eq!(
        harness.attr(month_trigger, "aria-disabled").as_deref(),
        Some("true")
    );
    assert_eq!(
        harness.attr(month_trigger, "data-disabled").as_deref(),
        Some("")
    );
    click_and_pump(&mut harness, "#cal-custom-month-probe-on-select");
    click_and_pump(&mut harness, "#cal-custom-month-probe-on-value-change");
    click_and_pump(&mut harness, "#cal-custom-year-probe-on-select");
    click_and_pump(&mut harness, "#cal-custom-year-probe-on-value-change");
    assert_eq!(harness.text_content("#cal-custom-heading"), "February 2025");

    // Root-level disabled propagates to SelectTrigger & blocks on_value_change / on_select
    assert_eq!(
        harness.attr(dis_month_trigger, "aria-disabled").as_deref(),
        Some("true")
    );
    assert_eq!(
        harness.attr(dis_year_trigger, "aria-disabled").as_deref(),
        Some("true")
    );
    click_and_pump(&mut harness, dis_month_trigger);
    assert!(harness.query("[role='listbox']").is_none());
    click_and_pump(&mut harness, "#cal-custom-dis-month-probe-on-value-change");
    click_and_pump(&mut harness, "#cal-custom-dis-year-probe-on-select");
    assert_eq!(
        harness.text_content("#cal-custom-dis-heading"),
        "March 2024"
    );
}

#[component]
fn NativeCalendarReactivePredicateScenario() -> Element {
    let mut pred_stage = use_signal(|| 0_u8);
    let stage = *pred_stage.read();
    let is_date_disabled = if stage == 0 {
        Some(Callback::new(|date: CalendarDate| date == d(2024, 1, 10)))
    } else {
        Some(Callback::new(|date: CalendarDate| date == d(2024, 1, 15)))
    };
    let is_date_unavailable = if stage == 0 {
        Some(Callback::new(|date: CalendarDate| date == d(2024, 1, 12)))
    } else {
        Some(Callback::new(|date: CalendarDate| date == d(2024, 1, 16)))
    };

    rsx! {
        div {
            style: "padding: 16px;",
            button {
                id: "cal-pred-swap",
                r#type: "button",
                style: "width: 80px; height: 28px;",
                onclick: move |_| {
                    let next = 1 - *pred_stage.read();
                    pred_stage.set(next);
                },
                "Swap"
            }
            CalendarRoot {
                id: "cal-pred",
                default_placeholder: d(2024, 1, 15),
                is_date_disabled,
                is_date_unavailable,
                render_children: move |snap: CalendarSnapshot| rsx! {
                    CalendarGrid {
                        CalendarGridBody {
                            for (r_idx, week) in snap.months[0].weeks.iter().enumerate() {
                                CalendarGridRow {
                                    key: "{r_idx}",
                                    for date in week.iter().copied() {
                                        CalendarCell {
                                            key: "{date}",
                                            id: "cal-pred-cell-{date}",
                                            date,
                                            month: snap.months[0].value,
                                            CalendarDay {
                                                id: "cal-pred-day-{date}",
                                                style: "display: inline-block; width: 28px; height: 28px;",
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

#[test]
fn native_calendar_reactive_predicate_swap_updates_cells_and_click_guard() {
    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut harness = mount_native_scenario(NativeCalendarReactivePredicateScenario);

    // Initial predicates: Jan 10 disabled, Jan 12 unavailable; Jan 15 & Jan 16 active
    assert_eq!(
        harness
            .attr("#cal-pred-cell-2024-01-10", "data-disabled")
            .as_deref(),
        Some("")
    );
    assert_eq!(
        harness
            .attr("#cal-pred-day-2024-01-10", "aria-disabled")
            .as_deref(),
        Some("true")
    );
    assert_eq!(harness.attr("#cal-pred-day-2024-01-10", "tabindex"), None);
    assert_eq!(
        harness
            .attr("#cal-pred-cell-2024-01-12", "data-unavailable")
            .as_deref(),
        Some("")
    );
    assert_eq!(
        harness
            .attr("#cal-pred-day-2024-01-12", "aria-disabled")
            .as_deref(),
        Some("true")
    );
    assert_eq!(
        harness.attr("#cal-pred-day-2024-01-15", "data-disabled"),
        None
    );
    assert_eq!(
        harness
            .attr("#cal-pred-day-2024-01-15", "tabindex")
            .as_deref(),
        Some("0")
    );
    assert_eq!(
        harness.attr("#cal-pred-day-2024-01-16", "data-unavailable"),
        None
    );

    // Swap predicates without changing value/placeholder: Jan 15 disabled, Jan 16 unavailable
    click_and_pump(&mut harness, "#cal-pred-swap");

    assert_eq!(
        harness.attr("#cal-pred-cell-2024-01-10", "data-disabled"),
        None
    );
    assert_eq!(
        harness
            .attr("#cal-pred-day-2024-01-10", "aria-disabled")
            .as_deref(),
        Some("false")
    );
    assert!(
        harness
            .attr("#cal-pred-day-2024-01-10", "tabindex")
            .is_some()
    );
    assert_eq!(
        harness.attr("#cal-pred-cell-2024-01-12", "data-unavailable"),
        None
    );
    assert_eq!(
        harness
            .attr("#cal-pred-day-2024-01-12", "aria-disabled")
            .as_deref(),
        Some("false")
    );

    assert_eq!(
        harness
            .attr("#cal-pred-cell-2024-01-15", "data-disabled")
            .as_deref(),
        Some("")
    );
    assert_eq!(
        harness
            .attr("#cal-pred-day-2024-01-15", "data-disabled")
            .as_deref(),
        Some("")
    );
    assert_eq!(
        harness
            .attr("#cal-pred-day-2024-01-15", "aria-disabled")
            .as_deref(),
        Some("true")
    );
    assert_eq!(harness.attr("#cal-pred-day-2024-01-15", "tabindex"), None);
    assert_eq!(
        harness
            .attr("#cal-pred-cell-2024-01-16", "data-unavailable")
            .as_deref(),
        Some("")
    );
    assert_eq!(
        harness
            .attr("#cal-pred-day-2024-01-16", "aria-disabled")
            .as_deref(),
        Some("true")
    );

    // Click guards reflect updated predicates immediately
    click_and_pump(&mut harness, "#cal-pred-day-2024-01-15");
    assert_eq!(
        harness.attr("#cal-pred-day-2024-01-15", "data-selected"),
        None
    );
    click_and_pump(&mut harness, "#cal-pred-day-2024-01-16");
    assert_eq!(
        harness.attr("#cal-pred-day-2024-01-16", "data-selected"),
        None
    );
    click_and_pump(&mut harness, "#cal-pred-day-2024-01-10");
    assert_eq!(
        harness
            .attr("#cal-pred-day-2024-01-10", "data-selected")
            .as_deref(),
        Some("")
    );
}

#[test]
fn native_calendar_unpinned_today_hydrates_post_mount_and_sets_data_today() {
    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let expected_today = monoxus_dom_datetime::calendar::local_today();
    let pinned_day = d(2026, 5, 12);

    #[component]
    fn HydrateTodayApp() -> Element {
        #[component]
        fn FieldPhProbe(id: String) -> Element {
            let rt = monoxus_dom_datetime::date_field::use_date_field_context();
            let ph = rt.state.read().placeholder().to_string();
            rsx! { div { id: "{id}", "data-ph": "{ph}" } }
        }

        #[component]
        fn RangeFieldPhProbe(id: String) -> Element {
            let rt = monoxus_dom_datetime::date_range_field::use_date_range_field_context();
            let ph = rt.state.read().placeholder().to_string();
            rsx! { div { id: "{id}", "data-ph": "{ph}" } }
        }

        #[component]
        fn PickerPhProbe(id: String) -> Element {
            let rt = monoxus_dom_datetime::date_picker::use_date_picker_context();
            let ph = (rt.placeholder)().to_string();
            let state_ph = rt.state.read().placeholder().to_string();
            rsx! { div { id: "{id}", "data-ph": "{ph}", "data-state-ph": "{state_ph}" } }
        }

        #[component]
        fn RangePickerPhProbe(id: String) -> Element {
            let rt = monoxus_dom_datetime::date_range_picker::use_date_range_picker_context();
            let ph = (rt.placeholder)().to_string();
            let state_ph = rt.state.read().placeholder().to_string();
            rsx! { div { id: "{id}", "data-ph": "{ph}", "data-state-ph": "{state_ph}" } }
        }

        rsx! {
            div {
                // 1. Unpinned CalendarRoot hydrates placeholder & data-today to host local_today()
                CalendarRoot {
                    id: "cal-hydrate",
                    render_children: move |snap: CalendarSnapshot| rsx! {
                        div {
                            id: "cal-hydrate-meta",
                            "data-placeholder": "{snap.placeholder}",
                            "data-locale": "{snap.locale:?}",
                        }
                        CalendarGrid {
                            CalendarGridBody {
                                for (r_idx, week) in snap.months[0].weeks.iter().enumerate() {
                                    CalendarGridRow {
                                        key: "{r_idx}",
                                        for date in week.iter().copied() {
                                            CalendarCell {
                                                key: "{date}",
                                                id: format!("cal-hydrate-cell-{date}"),
                                                date,
                                                month: snap.months[0].value,
                                                CalendarDay {
                                                    id: format!("cal-hydrate-day-{date}"),
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }

                // 2. Pinned CalendarRoot uses explicit today deterministically
                CalendarRoot {
                    id: "cal-pinned",
                    today: Some(d(2026, 5, 12)),
                    locale: CalendarLocale::KoKr,
                    render_children: move |snap: CalendarSnapshot| rsx! {
                        div {
                            id: "cal-pinned-meta",
                            "data-placeholder": "{snap.placeholder}",
                            "data-locale": "{snap.locale:?}",
                        }
                        CalendarGrid {
                            CalendarGridBody {
                                for (r_idx, week) in snap.months[0].weeks.iter().enumerate() {
                                    CalendarGridRow {
                                        key: "{r_idx}",
                                        for date in week.iter().copied() {
                                            CalendarCell {
                                                key: "{date}",
                                                id: format!("cal-pinned-cell-{date}"),
                                                date,
                                                month: snap.months[0].value,
                                                CalendarDay {
                                                    id: format!("cal-pinned-day-{date}"),
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }

                // 3. Unpinned DateField / DateRangeField / DatePicker / DateRangePicker hydrate post-mount
                monoxus_dom_datetime::date_field::DateFieldRoot {
                    id: "df-hydrate",
                    FieldPhProbe { id: "df-hydrate-probe".to_string() }
                }
                monoxus_dom_datetime::date_range_field::DateRangeFieldRoot {
                    id: "drf-hydrate",
                    RangeFieldPhProbe { id: "drf-hydrate-probe".to_string() }
                }
                monoxus_dom_datetime::date_picker::DatePickerRoot {
                    id: "dp-hydrate",
                    PickerPhProbe { id: "dp-hydrate-probe".to_string() }
                }
                monoxus_dom_datetime::date_range_picker::DateRangePickerRoot {
                    id: "drp-hydrate",
                    RangePickerPhProbe { id: "drp-hydrate-probe".to_string() }
                }
            }
        }
    }

    let mut harness = mount_native_scenario(HydrateTodayApp);
    // Drain remaining mount-effect cycles for all 6 independent roots in this scene.
    drain_polls_and_resolve(&mut harness);

    // Unpinned calendar hydrated to real local_today()
    assert_eq!(
        harness
            .attr("#cal-hydrate-meta", "data-placeholder")
            .as_deref(),
        Some(expected_today.to_string().as_str())
    );
    assert_eq!(
        harness
            .attr(&format!("#cal-hydrate-day-{expected_today}"), "data-today")
            .as_deref(),
        Some("")
    );

    // Pinned calendar stays pinned to 2026-05-12 and exposes resolved KoKr locale on snapshot
    assert_eq!(
        harness
            .attr("#cal-pinned-meta", "data-placeholder")
            .as_deref(),
        Some(pinned_day.to_string().as_str())
    );
    assert_eq!(
        harness.attr("#cal-pinned-meta", "data-locale").as_deref(),
        Some("KoKr")
    );
    assert_eq!(
        harness
            .attr("#cal-pinned-day-2026-05-12", "data-today")
            .as_deref(),
        Some("")
    );
    assert_eq!(
        harness.attr("#cal-pinned-day-2026-05-13", "data-today"),
        None
    );

    // Unpinned date-time roots hydrated their placeholders to local_today() post-mount
    let expected_str = expected_today.to_string();
    assert_eq!(
        harness.attr("#df-hydrate-probe", "data-ph").as_deref(),
        Some(expected_str.as_str())
    );
    assert_eq!(
        harness.attr("#drf-hydrate-probe", "data-ph").as_deref(),
        Some(expected_str.as_str())
    );
    assert_eq!(
        harness.attr("#dp-hydrate-probe", "data-ph").as_deref(),
        Some(expected_str.as_str())
    );
    assert_eq!(
        harness.attr("#drp-hydrate-probe", "data-ph").as_deref(),
        Some(expected_str.as_str())
    );
}
