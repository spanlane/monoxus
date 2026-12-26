use dioxus::prelude::*;
use monoxus::foundation::{
    compose::Slottable,
    date_time::{CalendarDate, CalendarLocale, DateRange, MonthFormat, YearFormat},
    shared::ScopeHandle,
};
use monoxus_dom_datetime::range_calendar::{
    RANGE_CALENDAR_PARTS, RangeCalendar, RangeCalendarCell, RangeCalendarDay, RangeCalendarGrid,
    RangeCalendarGridBody, RangeCalendarGridHead, RangeCalendarGridRow, RangeCalendarHeadCell,
    RangeCalendarHeader, RangeCalendarHeading, RangeCalendarMonthSelect, RangeCalendarNextButton,
    RangeCalendarPart, RangeCalendarPrevButton, RangeCalendarRelationships, RangeCalendarRoot, RangeCalendarYearSelect, use_range_calendar_context,
};
use monoxus_dom_select::select::{
    SelectList, SelectPopup, SelectPositioner, SelectItem, SelectItemData, SelectItemText, SelectPortal,
    SelectRoot, SelectTrigger, SelectValue,
};

use super::fixtures::d;

#[test]
fn range_calendar_public_contracts_and_as_child() {
    assert_eq!(
        RANGE_CALENDAR_PARTS
            .iter()
            .map(RangeCalendarPart::as_str)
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

    let scope = ScopeHandle::root("range-calendar").child("contract");
    let rels = RangeCalendarRelationships::new(scope.clone());
    assert_eq!(rels.root_id(), scope.token());
    assert_eq!(
        rels.day_id(0, d(2024, 1, 10)),
        scope.qualify("day-0-2024-01-10")
    );

    let cell = monoxus_dom_datetime::range_calendar::RangeCalendarCellAttrs::new(
        rels.cell_id(0, d(2024, 1, 10)),
        d(2024, 1, 10),
        true,
        false,
        false,
        false,
        false,
        false,
        true,
        true,
        false,
        true,
        true,
        false,
        true,
        true,
    );
    let day = monoxus_dom_datetime::range_calendar::RangeCalendarDayAttrs::from_cell(
        rels.day_id(0, d(2024, 1, 10)),
        d(2024, 1, 10),
        &CalendarLocale::EnUs,
        &cell,
        true,
    );
    let (_, proj, _) =
        monoxus::foundation::compose::project_attrs_as_child(&day, "div", Slottable::new("10"));
    assert_eq!(proj, day);
}

#[component]
fn RangeCalendarContextProbe() -> Element {
    let ctx = use_range_calendar_context();
    let snap = ctx.snapshot();
    rsx! {
        RangeCalendarHeader {
            RangeCalendarPrevButton {}
            RangeCalendarHeading {}
            RangeCalendarNextButton {}
            RangeCalendarMonthSelect {}
            RangeCalendarYearSelect {}
        }
        for (m_idx, month) in snap.months.iter().enumerate() {
            RangeCalendarGrid {
                key: "{m_idx}",
                month_idx: Some(m_idx),
                RangeCalendarGridHead {
                    RangeCalendarGridRow {
                        for (w_idx, wd) in snap.weekdays.iter().enumerate() {
                            RangeCalendarHeadCell {
                                key: "{w_idx}",
                                "{wd}"
                            }
                        }
                    }
                }
                RangeCalendarGridBody {
                    for (r_idx, week) in month.weeks.iter().enumerate() {
                        RangeCalendarGridRow {
                            key: "{r_idx}",
                            for date in week.iter().copied() {
                                RangeCalendarCell {
                                    key: "{date}",
                                    date,
                                    month: month.value,
                                    RangeCalendarDay {}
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
fn RangeCalendarVdomSmokeApp() -> Element {
    rsx! {
        RangeCalendar {
            id: "vdom-rc",
            default_placeholder: d(2024, 1, 1),
            default_value: DateRange::new(Some(d(2024, 1, 5)), Some(d(2024, 1, 10))),
            min_days: Some(2),
            max_days: Some(14),
            exclude_disabled: true,
            RangeCalendarContextProbe {}
        }
    }
}

#[test]
fn range_calendar_vdom_mounts_cleanly() {
    let mut dom = VirtualDom::new(RangeCalendarVdomSmokeApp);
    dom.rebuild_in_place();
}

#[test]
fn range_calendar_select_as_child_vdom_and_context_helpers() {
    #[component]
    fn RangeCalendarCustomSelectVdomProbe() -> Element {
        let ctx = use_range_calendar_context();
        assert_eq!(ctx.current_month(), 5);
        assert_eq!(ctx.current_year(), 2024);
        assert!(!ctx.default_years().is_empty());
        assert_eq!(ctx.month_options(MonthFormat::Long).len(), 12);
        assert_eq!(
            ctx.year_options(YearFormat::Numeric).len(),
            ctx.default_years().len()
        );

        let month_items = ctx.month_options(MonthFormat::Long);
        let month_val = ctx.current_month().to_string();
        let month_select_items: Vec<SelectItemData> = month_items
            .iter()
            .map(|o| SelectItemData::new(o.value_string(), o.label.clone(), false))
            .collect();
        let month_ctx = ctx.clone();

        rsx! {
            RangeCalendarHeader {
                RangeCalendarMonthSelect {
                    id: "vdom-rc-custom-month",
                    child: move |props: Vec<Attribute>| {
                        let is_disabled = props.iter().any(|a| a.name == "disabled");
                        assert!(!is_disabled);
                        let items = month_items.clone();
                        let select_items = month_select_items.clone();
                        let cur_val = month_val.clone();
                        let mut c = month_ctx.clone();
                        rsx! {
                            SelectRoot {
                                id: "vdom-rc-custom-month".to_string(),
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
                RangeCalendarYearSelect {
                    id: "vdom-rc-custom-year",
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
    fn RangeCalendarCustomSelectVdomApp() -> Element {
        rsx! {
            RangeCalendar {
                id: "vdom-rc-custom",
                default_placeholder: d(2024, 5, 1),
                RangeCalendarCustomSelectVdomProbe {}
            }
        }
    }

    let mut dom = VirtualDom::new(RangeCalendarCustomSelectVdomApp);
    dom.rebuild_in_place();
}


#[test]
fn range_calendar_ssr_frame0_deterministic_today_and_snapshot_locale() {
    use std::{cell::RefCell, rc::Rc};

    #[derive(Clone, Default, PartialEq, Debug)]
    struct RcSsrReport {
        unpinned_placeholder: Option<CalendarDate>,
        unpinned_today_date: Option<Option<CalendarDate>>,
        pinned_today_has_attr: bool,
        explicit_locale: Option<CalendarLocale>,
        inherited_locale: Option<CalendarLocale>,
    }

    #[component]
    fn RcUnpinnedProbe(out: Rc<RefCell<RcSsrReport>>) -> Element {
        let ctx = use_range_calendar_context();
        let snap = ctx.snapshot();
        let mut r = out.borrow_mut();
        r.unpinned_placeholder = Some(snap.placeholder);
        r.unpinned_today_date = Some(*ctx.runtime.today_date.read());
        r.explicit_locale = Some(snap.locale);
        rsx! {}
    }

    #[component]
    fn RcPinnedProbe(out: Rc<RefCell<RcSsrReport>>) -> Element {
        let ctx = use_range_calendar_context();
        let snap = ctx.snapshot();
        let cell = ctx.runtime.cell_attrs(d(2026, 5, 12), d(2026, 5, 1), None);
        let mut r = out.borrow_mut();
        r.pinned_today_has_attr = cell.data_today.is_some();
        r.inherited_locale = Some(snap.locale);
        rsx! {}
    }

    #[component]
    fn RcSsrApp(out: Rc<RefCell<RcSsrReport>>) -> Element {
        rsx! {
            RangeCalendarRoot {
                id: "rc-ssr-unpinned",
                locale: CalendarLocale::KoKr,
                RcUnpinnedProbe { out: Rc::clone(&out) }
            }
            monoxus::MonoxusConfig {
                default_locale: CalendarLocale::EnGb,
                RangeCalendarRoot {
                    id: "rc-ssr-pinned",
                    today: Some(d(2026, 5, 12)),
                    RcPinnedProbe { out: Rc::clone(&out) }
                }
            }
        }
    }

    let report = Rc::new(RefCell::new(RcSsrReport::default()));
    let mut dom = VirtualDom::new_with_props(
        RcSsrApp,
        RcSsrAppProps {
            out: Rc::clone(&report),
        },
    );
    dom.rebuild_in_place();

    let r = report.borrow();
    assert_eq!(
        r.unpinned_placeholder,
        Some(monoxus_dom_datetime::calendar::DETERMINISTIC_FALLBACK_TODAY)
    );
    assert_eq!(r.unpinned_today_date, Some(None));
    assert!(r.pinned_today_has_attr);
    assert_eq!(r.explicit_locale, Some(CalendarLocale::KoKr));
    assert_eq!(r.inherited_locale, Some(CalendarLocale::EnGb));
}
