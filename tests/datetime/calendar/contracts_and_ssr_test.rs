use dioxus::prelude::*;
use monoxus::foundation::{
    compose::Slottable,
    date_time::{
        CalendarDate, CalendarDateTime, CalendarLocale, CalendarTime, MonthFormat, Weekday,
        WeekdayFormat, YearFormat,
    },
    shared::{Direction, ScopeHandle},
};
use monoxus_dom_datetime::calendar::{
    CALENDAR_PARTS, Calendar, CalendarCell, CalendarDay, CalendarGrid, CalendarGridBody,
    CalendarGridHead, CalendarGridRow, CalendarHeadCell, CalendarHeader, CalendarHeading,
    CalendarMode, CalendarMonthSelect, CalendarNextButton, CalendarPart, CalendarPrevButton,
    CalendarRelationships, CalendarRoot, CalendarSnapshot, CalendarYearSelect,
    build_calendar_month_options, build_calendar_year_options, resolve_selected_calendar_option,
    use_calendar_context,
};
use monoxus_dom_select::select::{
    SelectList, SelectPopup, SelectPositioner, SelectItem, SelectItemData, SelectItemText, SelectPortal,
    SelectRoot, SelectTrigger, SelectValue,
};

use super::fixtures::d;

#[test]
fn calendar_public_contracts_and_date_time_types() {
    assert_eq!(
        CALENDAR_PARTS
            .iter()
            .map(CalendarPart::as_str)
            .collect::<Vec<_>>(),
        [
            "root",
            "header",
            "heading",
            "prev-button",
            "next-button",
            "grid",
            "grid-head",
            "grid-body",
            "grid-row",
            "head-cell",
            "cell",
            "day",
            "month-select",
            "year-select",
        ]
    );

    let scope = ScopeHandle::root("calendar").child("contract");
    let rels = CalendarRelationships::new(scope.clone());
    assert_eq!(rels.root_id(), scope.token());
    assert_eq!(rels.grid_id(0), scope.qualify("grid-0"));
    assert_eq!(
        rels.day_id(0, d(2024, 1, 15)),
        scope.qualify("day-0-2024-01-15")
    );

    let dt = CalendarDateTime::new(d(2024, 2, 29), CalendarTime::new(9, 15, 0, 0).unwrap());
    assert_eq!(dt.to_iso_string(), "2024-02-29T09:15:00");
    assert_eq!(
        CalendarLocale::KoKr.cell_aria_label(d(2024, 1, 1)),
        "2024년 1월 1일 월요일"
    );

    let root_attrs = monoxus_dom_datetime::calendar::CalendarRootAttrs::new(
        rels.root_id().to_string(),
        monoxus_dom_datetime::calendar::CalendarKind::Calendar,
        String::from("Event January 2024"),
        Direction::Ltr,
        false,
        false,
        false,
    );
    let (_, proj_root, _) = monoxus::foundation::compose::project_attrs_as_child(
        &root_attrs,
        "div",
        Slottable::new("cal"),
    );
    assert_eq!(proj_root, root_attrs);
}

#[component]
fn CalendarContextProbe() -> Element {
    let ctx = use_calendar_context();
    let snap = ctx.snapshot();
    rsx! {
        CalendarHeader {
            CalendarPrevButton {}
            CalendarHeading {}
            CalendarNextButton {}
            CalendarMonthSelect {}
            CalendarYearSelect {}
        }
        for (m_idx, month) in snap.months.iter().enumerate() {
            CalendarGrid {
                key: "{m_idx}",
                month_idx: Some(m_idx),
                CalendarGridHead {
                    CalendarGridRow {
                        for (w_idx, wd) in snap.weekdays.iter().enumerate() {
                            CalendarHeadCell {
                                key: "{w_idx}",
                                "{wd}"
                            }
                        }
                    }
                }
                CalendarGridBody {
                    for (r_idx, week) in month.weeks.iter().enumerate() {
                        CalendarGridRow {
                            key: "{r_idx}",
                            for date in week.iter().copied() {
                                CalendarCell {
                                    key: "{date}",
                                    date,
                                    month: month.value,
                                    CalendarDay {}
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
fn CalendarVdomSmokeApp() -> Element {
    rsx! {
        Calendar {
            id: "vdom-cal",
            default_placeholder: d(2024, 1, 15),
            default_value: d(2024, 1, 10),
            fixed_weeks: true,
            number_of_months: 2,
            paged_navigation: true,
            weekday_format: WeekdayFormat::Short,
            month_format: MonthFormat::Long,
            year_format: YearFormat::Numeric,
            CalendarContextProbe {}
        }
    }
}

#[test]
fn calendar_vdom_renders_single_multiple_and_selects() {
    let mut dom = VirtualDom::new(CalendarVdomSmokeApp);
    dom.rebuild_in_place();

    #[component]
    fn MultipleRenderChildrenApp() -> Element {
        rsx! {
            CalendarRoot {
                id: "vdom-multi",
                mode: CalendarMode::Multiple,
                default_placeholder: d(2024, 3, 1),
                default_values: vec![d(2024, 3, 2), d(2024, 3, 5)],
                max_days: Some(3),
                week_starts_on: Some(Weekday::Monday),
                render_children: move |snap: CalendarSnapshot| rsx! {
                    CalendarHeader {
                        CalendarHeading {}
                    }
                    CalendarGrid {
                        CalendarGridBody {
                            for (r_idx, week) in snap.months[0].weeks.iter().enumerate() {
                                CalendarGridRow {
                                    key: "{r_idx}",
                                    for date in week.iter().copied() {
                                        CalendarCell {
                                            key: "{date}",
                                            date,
                                            month: snap.months[0].value,
                                            CalendarDay {}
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

    let mut multi_dom = VirtualDom::new(MultipleRenderChildrenApp);
    multi_dom.rebuild_in_place();
}

#[test]
fn calendar_fm_dt5_single_pass_frame1_ssr_populates_months_and_tabbable_day() {
    use std::{cell::RefCell, rc::Rc};

    #[derive(Clone, Default, PartialEq)]
    struct Frame1ProbeResult {
        months_len: usize,
        tabbable_tabindex: String,
        tabbable_focused: Option<&'static str>,
        non_tabbable_tabindex: String,
    }

    #[component]
    fn CalendarFrame1Probe(out: Rc<RefCell<Frame1ProbeResult>>) -> Element {
        let ctx = use_calendar_context();
        let snap = ctx.snapshot();
        let target = d(2024, 1, 15);
        let other = d(2024, 1, 16);
        let month_anchor = d(2024, 1, 1);
        let cell_target = ctx.runtime.cell_attrs(target, month_anchor, None);
        let day_target = ctx
            .runtime
            .day_attrs(target, month_anchor, &cell_target, None);
        let cell_other = ctx.runtime.cell_attrs(other, month_anchor, None);
        let day_other = ctx
            .runtime
            .day_attrs(other, month_anchor, &cell_other, None);
        *out.borrow_mut() = Frame1ProbeResult {
            months_len: snap.months.len(),
            tabbable_tabindex: day_target
                .tabindex
                .map(|v| v.to_string())
                .unwrap_or_default(),
            tabbable_focused: day_target.data_focused,
            non_tabbable_tabindex: day_other
                .tabindex
                .map(|v| v.to_string())
                .unwrap_or_default(),
        };
        rsx! {}
    }

    #[component]
    fn CalendarFrame1SsrApp(out: Rc<RefCell<Frame1ProbeResult>>) -> Element {
        rsx! {
            CalendarRoot {
                id: "ssr-cal",
                default_placeholder: d(2024, 1, 15),
                CalendarFrame1Probe { out }
            }
        }
    }

    let out = Rc::new(RefCell::new(Frame1ProbeResult::default()));
    let mut dom = VirtualDom::new_with_props(
        CalendarFrame1SsrApp,
        CalendarFrame1SsrAppProps { out: out.clone() },
    );
    // Single-pass SSR: rebuild_in_place without pumping effects.
    dom.rebuild_in_place();

    let res = out.borrow().clone();
    assert_eq!(res.months_len, 1);
    assert_eq!(res.tabbable_tabindex, "0");
    assert_eq!(res.tabbable_focused, Some(""));
    assert_eq!(res.non_tabbable_tabindex, "-1");
}

#[test]
fn calendar_select_as_child_vdom_and_context_helpers() {
    let months = build_calendar_month_options(None, &CalendarLocale::EnUs, MonthFormat::Long);
    assert_eq!(months.len(), 12);
    assert_eq!(months[2].value_string(), "3");
    assert_eq!(
        resolve_selected_calendar_option(&months, 3).map(|o| o.label),
        Some(String::from("March"))
    );
    let years =
        build_calendar_year_options(&[2023, 2024], &CalendarLocale::EnUs, YearFormat::Numeric);
    assert_eq!(years[1].value_string(), "2024");

    #[component]
    fn CalendarCustomSelectVdomProbe() -> Element {
        let ctx = use_calendar_context();
        assert_eq!(ctx.current_month(), 3);
        assert_eq!(ctx.current_year(), 2024);
        assert!(!ctx.default_years().is_empty());
        assert_eq!(ctx.month_options(MonthFormat::Long).len(), 12);
        assert_eq!(
            ctx.year_options(YearFormat::Numeric).len(),
            ctx.default_years().len()
        );

        let month_ctx = ctx.clone();
        let month_items = ctx.month_options(MonthFormat::Long);
        let month_val = ctx.current_month().to_string();
        let month_select_items: Vec<SelectItemData> = month_items
            .iter()
            .map(|o| SelectItemData::new(o.value_string(), o.label.clone(), false))
            .collect();

        rsx! {
            CalendarHeader {
                CalendarMonthSelect {
                    id: "vdom-custom-month",
                    child: move |props: Vec<Attribute>| {
                        let is_disabled = props.iter().any(|a| a.name == "disabled");
                        assert!(!is_disabled);
                        let items = month_items.clone();
                        let select_items = month_select_items.clone();
                        let cur_val = month_val.clone();
                        let mut c = month_ctx.clone();
                        rsx! {
                            SelectRoot {
                                id: "vdom-custom-month".to_string(),
                                items: Some(select_items),
                                value: Some(cur_val),
                                disabled: is_disabled,
                                on_value_change: move |next: Option<String>| {
                                    if let Some(s) = next
                                        && let Ok(m) = s.parse::<u8>()
                                    {
                                        c.set_month(m);
                                    }
                                },
                                SelectTrigger { SelectValue {} }
                                SelectPortal {
                                    SelectPositioner {
                    SelectPopup {
                                        SelectList {
                                            for opt in items {
                                                SelectItem {
                                                    key: "{opt.value}",
                                                    value: opt.value_string(),
                                                    text: opt.label.clone(),
                                                    SelectItemText { "{opt.label}" }
                                                }
                                            }
                                        }
                                    }
                }
                                }
                            }
                        }
                    },
                }
                CalendarYearSelect {
                    id: "vdom-custom-year",
                    disabled: true,
                    child: move |props: Vec<Attribute>| {
                        let is_disabled = props.iter().any(|a| a.name == "disabled");
                        assert!(is_disabled);
                        rsx! {
                            button {
                                r#type: "button",
                                ..props,
                                "2024"
                            }
                        }
                    },
                }
            }
        }
    }

    #[component]
    fn CalendarCustomSelectVdomApp() -> Element {
        rsx! {
            Calendar {
                id: "vdom-custom-cal",
                default_placeholder: d(2024, 3, 14),
                CalendarCustomSelectVdomProbe {}
            }
        }
    }

    let mut dom = VirtualDom::new(CalendarCustomSelectVdomApp);
    dom.rebuild_in_place();
}


#[test]
fn calendar_ssr_frame0_unpinned_today_is_deterministic_and_snapshot_exposes_locale() {
    use std::{cell::RefCell, rc::Rc};

    #[derive(Clone, Default, PartialEq, Debug)]
    struct Frame0SsrReport {
        unpinned_placeholder: Option<CalendarDate>,
        unpinned_today_date: Option<Option<CalendarDate>>,
        unpinned_real_today_has_attr: bool,
        pinned_placeholder: Option<CalendarDate>,
        pinned_today_has_attr: bool,
        provider_today_has_attr: bool,
        explicit_locale: Option<CalendarLocale>,
        inherited_locale: Option<CalendarLocale>,
        df_unpinned_placeholder: Option<CalendarDate>,
        drf_unpinned_placeholder: Option<CalendarDate>,
        dp_unpinned_placeholder: Option<CalendarDate>,
        drp_unpinned_placeholder: Option<CalendarDate>,
        df_pinned_placeholder: Option<CalendarDate>,
    }

    #[component]
    fn UnpinnedCalProbe(out: Rc<RefCell<Frame0SsrReport>>) -> Element {
        let ctx = use_calendar_context();
        let snap = ctx.snapshot();
        let real_today = monoxus_dom_datetime::calendar::local_today();
        let cell = ctx
            .runtime
            .cell_attrs(real_today, real_today.start_of_month(), None);
        let mut r = out.borrow_mut();
        r.unpinned_placeholder = Some(snap.placeholder);
        r.unpinned_today_date = Some(*ctx.runtime.today_date.read());
        r.unpinned_real_today_has_attr = cell.data_today.is_some();
        rsx! {}
    }

    #[component]
    fn PinnedCalProbe(out: Rc<RefCell<Frame0SsrReport>>) -> Element {
        let ctx = use_calendar_context();
        let snap = ctx.snapshot();
        let pinned = d(2026, 5, 12);
        let cell = ctx.runtime.cell_attrs(pinned, d(2026, 5, 1), None);
        let mut r = out.borrow_mut();
        r.pinned_placeholder = Some(snap.placeholder);
        r.pinned_today_has_attr = cell.data_today.is_some();
        r.explicit_locale = Some(snap.locale);
        rsx! {}
    }

    #[component]
    fn ProviderCalProbe(out: Rc<RefCell<Frame0SsrReport>>) -> Element {
        let ctx = use_calendar_context();
        let snap = ctx.snapshot();
        let pinned = d(2026, 6, 18);
        let cell = ctx.runtime.cell_attrs(pinned, d(2026, 6, 1), None);
        let mut r = out.borrow_mut();
        r.provider_today_has_attr = cell.data_today.is_some();
        r.inherited_locale = Some(snap.locale);
        rsx! {}
    }

    #[component]
    fn DateFieldFrame0Probe(out: Rc<RefCell<Frame0SsrReport>>, pinned: bool) -> Element {
        let rt = monoxus_dom_datetime::date_field::use_date_field_context();
        let ph = rt.state.read().placeholder().date();
        let mut r = out.borrow_mut();
        if pinned {
            r.df_pinned_placeholder = Some(ph);
        } else {
            r.df_unpinned_placeholder = Some(ph);
        }
        rsx! {}
    }

    #[component]
    fn DateRangeFieldFrame0Probe(out: Rc<RefCell<Frame0SsrReport>>) -> Element {
        let rt = monoxus_dom_datetime::date_range_field::use_date_range_field_context();
        out.borrow_mut().drf_unpinned_placeholder = Some(rt.state.read().placeholder().date());
        rsx! {}
    }

    #[component]
    fn DatePickerFrame0Probe(out: Rc<RefCell<Frame0SsrReport>>) -> Element {
        let rt = monoxus_dom_datetime::date_picker::use_date_picker_context();
        out.borrow_mut().dp_unpinned_placeholder = Some((rt.placeholder)().date());
        rsx! {}
    }

    #[component]
    fn DateRangePickerFrame0Probe(out: Rc<RefCell<Frame0SsrReport>>) -> Element {
        let rt = monoxus_dom_datetime::date_range_picker::use_date_range_picker_context();
        out.borrow_mut().drp_unpinned_placeholder = Some((rt.placeholder)().date());
        rsx! {}
    }

    #[component]
    fn SsrFrame0App(out: Rc<RefCell<Frame0SsrReport>>) -> Element {
        rsx! {
            CalendarRoot {
                id: "ssr-unpinned",
                UnpinnedCalProbe { out: Rc::clone(&out) }
            }
            CalendarRoot {
                id: "ssr-pinned",
                today: Some(d(2026, 5, 12)),
                locale: CalendarLocale::KoKr,
                PinnedCalProbe { out: Rc::clone(&out) }
            }
            monoxus::MonoxusConfig {
                default_locale: CalendarLocale::EnGb,
                monoxus_dom_datetime::calendar::CalendarTodayProvider {
                    today: Some(d(2026, 6, 18)),
                    CalendarRoot {
                        id: "ssr-provider",
                        ProviderCalProbe { out: Rc::clone(&out) }
                    }
                    monoxus_dom_datetime::date_field::DateFieldRoot {
                        id: "ssr-df-pinned",
                        DateFieldFrame0Probe { out: Rc::clone(&out), pinned: true }
                    }
                }
            }
            monoxus_dom_datetime::date_field::DateFieldRoot {
                id: "ssr-df-unpinned",
                DateFieldFrame0Probe { out: Rc::clone(&out), pinned: false }
            }
            monoxus_dom_datetime::date_range_field::DateRangeFieldRoot {
                id: "ssr-drf-unpinned",
                DateRangeFieldFrame0Probe { out: Rc::clone(&out) }
            }
            monoxus_dom_datetime::date_picker::DatePickerRoot {
                id: "ssr-dp-unpinned",
                DatePickerFrame0Probe { out: Rc::clone(&out) }
            }
            monoxus_dom_datetime::date_range_picker::DateRangePickerRoot {
                id: "ssr-drp-unpinned",
                DateRangePickerFrame0Probe { out: Rc::clone(&out) }
            }
        }
    }

    let report = Rc::new(RefCell::new(Frame0SsrReport::default()));
    let mut dom = VirtualDom::new_with_props(
        SsrFrame0App,
        SsrFrame0AppProps {
            out: Rc::clone(&report),
        },
    );
    // Single-pass SSR frame 0 (zero `use_effect` execution)
    dom.rebuild_in_place();

    let r = report.borrow();
    assert_eq!(
        r.unpinned_placeholder,
        Some(monoxus_dom_datetime::calendar::DETERMINISTIC_FALLBACK_TODAY),
        "unpinned SSR CalendarRoot must not read wall clock on frame 0"
    );
    assert_eq!(
        r.unpinned_today_date,
        Some(None),
        "unpinned SSR CalendarRoot today_date must be None on frame 0"
    );
    assert!(
        !r.unpinned_real_today_has_attr,
        "unpinned SSR CalendarRoot must not emit data-today on frame 0"
    );

    assert_eq!(r.pinned_placeholder, Some(d(2026, 5, 12)));
    assert!(r.pinned_today_has_attr);
    assert!(r.provider_today_has_attr);
    assert_eq!(r.explicit_locale, Some(CalendarLocale::KoKr));
    assert_eq!(r.inherited_locale, Some(CalendarLocale::EnGb));

    assert_eq!(
        r.df_unpinned_placeholder,
        Some(monoxus_dom_datetime::calendar::DETERMINISTIC_FALLBACK_TODAY)
    );
    assert_eq!(
        r.drf_unpinned_placeholder,
        Some(monoxus_dom_datetime::calendar::DETERMINISTIC_FALLBACK_TODAY)
    );
    assert_eq!(
        r.dp_unpinned_placeholder,
        Some(monoxus_dom_datetime::calendar::DETERMINISTIC_FALLBACK_TODAY)
    );
    assert_eq!(
        r.drp_unpinned_placeholder,
        Some(monoxus_dom_datetime::calendar::DETERMINISTIC_FALLBACK_TODAY)
    );
    assert_eq!(r.df_pinned_placeholder, Some(d(2026, 6, 18)));
}
