use dioxus::prelude::*;
use monoxus::{
    calendar::{
        CALENDAR_PARTS, Calendar, CalendarCell, CalendarDay, CalendarGrid, CalendarGridBody,
        CalendarGridHead, CalendarGridRow, CalendarHeadCell, CalendarHeader, CalendarHeading,
        CalendarMode, CalendarMonthSelect, CalendarNextButton, CalendarPart, CalendarPrevButton,
        CalendarRelationships, CalendarRoot, CalendarSnapshot, CalendarYearSelect,
        build_calendar_month_options, build_calendar_year_options,
        resolve_selected_calendar_option, use_calendar_context,
    },
    foundation::{
        compose::Slottable,
        date_time::{
            CalendarDate, CalendarDateTime, CalendarLocale, CalendarTime, MonthFormat, Weekday,
            WeekdayFormat, YearFormat,
        },
        shared::{Direction, ScopeHandle},
    },
    select::{
        SelectContent, SelectItem, SelectItemData, SelectItemIndicator, SelectItemText,
        SelectPortal, SelectRoot, SelectTrigger, SelectValue, SelectViewport,
    },
};

#[cfg(feature = "native")]
use crate::common;

fn d(y: i32, m: u8, day: u8) -> CalendarDate {
    CalendarDate::new(y, m, day).expect("valid test date")
}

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

    let root_attrs = monoxus::calendar::CalendarRootAttrs::new(
        rels.root_id().to_string(),
        monoxus::calendar::CalendarKind::Calendar,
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
                                    SelectContent {
                                        SelectViewport {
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
fn calendar_d1_day_id_override_token_and_month_crossing_preserves_custom_day_id() {
    use std::{
        cell::RefCell,
        future::Future,
        pin::Pin,
        rc::Rc,
        task::{Context, Waker},
    };
    use monoxus::{
        calendar::CalendarRuntime,
        foundation::date_time::CalendarNavKey,
    };

    struct Slot<T>(Rc<RefCell<Option<T>>>);

    impl<T> Clone for Slot<T> {
        fn clone(&self) -> Self {
            Self(Rc::clone(&self.0))
        }
    }

    impl<T> PartialEq for Slot<T> {
        fn eq(&self, other: &Self) -> bool {
            Rc::ptr_eq(&self.0, &other.0)
        }
    }

    impl<T> Slot<T> {
        fn new() -> Self {
            Self(Rc::new(RefCell::new(None)))
        }

        fn set(&self, val: T) {
            *self.0.borrow_mut() = Some(val);
        }

        fn get(&self) -> Option<T>
        where
            T: Clone,
        {
            self.0.borrow().clone()
        }
    }

    fn poll_once<F: Future>(fut: F) {
        let waker = Waker::noop();
        let mut cx = Context::from_waker(waker);
        let mut fut = std::pin::pin!(fut);
        let _ = Pin::as_mut(&mut fut).poll(&mut cx);
    }

    fn flush_vdom(dom: &mut VirtualDom) {
        for _ in 0..16 {
            poll_once(dom.wait_for_work());
            dom.render_immediate(&mut dioxus::core::NoOpMutations);
        }
    }

    #[component]
    fn CaptureRt(slot: Slot<CalendarRuntime>) -> Element {
        let ctx = use_calendar_context();
        slot.set(ctx.runtime.clone());
        rsx! {}
    }

    #[component]
    fn D1MonthCrossHost(rt_slot: Slot<CalendarRuntime>) -> Element {
        let rt_render = rt_slot.clone();
        rsx! {
            CalendarRoot {
                id: "vdom-d1-cal",
                locale: CalendarLocale::EnUs,
                default_placeholder: d(2024, 1, 31),
                render_children: move |snap: CalendarSnapshot| {
                    let rt_for_probe = rt_render.clone();
                    rsx! {
                        CaptureRt { slot: rt_for_probe }
                        for (m_idx, month) in snap.months.iter().enumerate() {
                            CalendarGrid {
                                key: "{m_idx}",
                                month_idx: Some(m_idx),
                                CalendarGridBody {
                                    for (r_idx, week) in month.weeks.iter().enumerate() {
                                        CalendarGridRow {
                                            key: "{r_idx}",
                                            for date in week.iter().copied() {
                                                CalendarCell {
                                                    key: "{date}",
                                                    date,
                                                    month: month.value,
                                                    CalendarDay {
                                                        id: "d1-day-{m_idx}-{date}",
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
    }

    let rt_slot = Slot::new();
    let mut dom = VirtualDom::new_with_props(
        D1MonthCrossHost,
        D1MonthCrossHostProps {
            rt_slot: rt_slot.clone(),
        },
    );
    dom.rebuild_in_place();
    flush_vdom(&mut dom);

    let mut rt = rt_slot.get().expect("calendar runtime captured");
    let jan31 = d(2024, 1, 31);
    let feb1 = d(2024, 2, 1);

    // Direct token-guard contract: stale row-4 drop must not remove newer row-0 entry,
    // while matching owner token removes it cleanly.
    let probe_date = d(2024, 6, 1);
    rt.base
        .register_day_id(0, probe_date, 100, String::from("stale-row4-id"));
    rt.base
        .register_day_id(0, probe_date, 101, String::from("fresh-row0-id"));
    rt.base.unregister_day_id(0, probe_date, 100);
    assert_eq!(rt.base.resolve_day_id(0, probe_date), "fresh-row0-id");
    rt.base.unregister_day_id(0, probe_date, 101);
    assert_eq!(
        rt.base.resolve_day_id(0, probe_date),
        rt.base.rels.day_id(0, probe_date)
    );

    // Live VDOM month crossing: Jan 2024 has 2024-02-01 in trailing row 4; paging to Feb 2024
    // mounts 2024-02-01 in row 0 before stale row 4 drops. Custom ID must survive.
    assert_eq!(rt.base.resolve_day_id(0, feb1), "d1-day-0-2024-02-01");
    let target = dom.in_scope(ScopeId::APP, || {
        rt.base.handle_nav_key_target(jan31, CalendarNavKey::Right)
    });
    assert_eq!(target, Some(feb1));
    flush_vdom(&mut dom);

    let active_month = dom.in_scope(ScopeId::APP, || rt.base.months.peek()[0].value.month);
    assert_eq!(active_month, 2);
    assert_eq!(rt.base.resolve_day_id(0, feb1), "d1-day-0-2024-02-01");
}

#[test]
fn calendar_d2_controlled_placeholder_month_crossing_resolves_target_day_id() {
    use std::{
        cell::RefCell,
        future::Future,
        pin::Pin,
        rc::Rc,
        task::{Context, Waker},
    };
    use monoxus::{
        calendar::CalendarRuntime,
        foundation::date_time::CalendarNavKey,
    };

    struct Slot<T>(Rc<RefCell<Option<T>>>);

    impl<T> Clone for Slot<T> {
        fn clone(&self) -> Self {
            Self(Rc::clone(&self.0))
        }
    }

    impl<T> PartialEq for Slot<T> {
        fn eq(&self, other: &Self) -> bool {
            Rc::ptr_eq(&self.0, &other.0)
        }
    }

    impl<T> Slot<T> {
        fn new() -> Self {
            Self(Rc::new(RefCell::new(None)))
        }

        fn set(&self, val: T) {
            *self.0.borrow_mut() = Some(val);
        }

        fn get(&self) -> Option<T>
        where
            T: Clone,
        {
            self.0.borrow().clone()
        }
    }

    fn poll_once<F: Future>(fut: F) {
        let waker = Waker::noop();
        let mut cx = Context::from_waker(waker);
        let mut fut = std::pin::pin!(fut);
        let _ = Pin::as_mut(&mut fut).poll(&mut cx);
    }

    fn flush_vdom(dom: &mut VirtualDom) {
        for _ in 0..16 {
            poll_once(dom.wait_for_work());
            dom.render_immediate(&mut dioxus::core::NoOpMutations);
        }
    }

    #[component]
    fn CaptureRt(slot: Slot<CalendarRuntime>) -> Element {
        let ctx = use_calendar_context();
        slot.set(ctx.runtime.clone());
        rsx! {}
    }

    #[component]
    fn ControlledPlaceholderHost(
        rt_slot: Slot<CalendarRuntime>,
        ph_slot: Slot<Signal<CalendarDate>>,
        requested_slot: Slot<CalendarDate>,
    ) -> Element {
        let placeholder = use_signal(|| d(2024, 1, 31));
        ph_slot.set(placeholder);
        let requested_cb = requested_slot.clone();
        let rt_render = rt_slot.clone();
        rsx! {
            CalendarRoot {
                id: "vdom-d2-cal",
                locale: CalendarLocale::EnUs,
                placeholder: Some(placeholder()),
                on_placeholder_change: move |next: CalendarDate| {
                    requested_cb.set(next);
                },
                render_children: move |snap: CalendarSnapshot| {
                    let rt_for_probe = rt_render.clone();
                    rsx! {
                        CaptureRt { slot: rt_for_probe }
                        for (m_idx, month) in snap.months.iter().enumerate() {
                            CalendarGrid {
                                key: "{m_idx}",
                                month_idx: Some(m_idx),
                                CalendarGridBody {
                                    for (r_idx, week) in month.weeks.iter().enumerate() {
                                        CalendarGridRow {
                                            key: "{r_idx}",
                                            for date in week.iter().copied() {
                                                CalendarCell {
                                                    key: "{date}",
                                                    date,
                                                    month: month.value,
                                                    CalendarDay {
                                                        id: "d2-ctrl-day-{m_idx}-{date}",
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
    }

    let rt_slot = Slot::new();
    let ph_slot = Slot::new();
    let requested_slot = Slot::new();
    let mut dom = VirtualDom::new_with_props(
        ControlledPlaceholderHost,
        ControlledPlaceholderHostProps {
            rt_slot: rt_slot.clone(),
            ph_slot: ph_slot.clone(),
            requested_slot: requested_slot.clone(),
        },
    );
    dom.rebuild_in_place();
    flush_vdom(&mut dom);

    let mut rt = rt_slot.get().expect("calendar runtime captured");
    let jan31 = d(2024, 1, 31);
    let feb1 = d(2024, 2, 1);

    // Frame 1: ArrowRight requests Feb 1 while parent has not updated controlled placeholder yet.
    let target = dom.in_scope(ScopeId::APP, || {
        rt.base.handle_nav_key_target(jan31, CalendarNavKey::Right)
    });
    assert_eq!(target, Some(feb1));
    assert_eq!(requested_slot.get(), Some(feb1));
    flush_vdom(&mut dom);

    let month_frame1 = dom.in_scope(ScopeId::APP, || rt.base.months.peek()[0].value.month);
    assert_eq!(month_frame1, 1);

    // Frame 2: Parent commits controlled placeholder; months rebuilds to Feb 2024 and day ID resolves.
    let mut ph_sig = ph_slot.get().expect("placeholder signal captured");
    dom.in_scope(ScopeId::APP, || ph_sig.set(feb1));
    flush_vdom(&mut dom);

    let month_frame2 = dom.in_scope(ScopeId::APP, || rt.base.months.peek()[0].value.month);
    assert_eq!(month_frame2, 2);
    assert_eq!(rt.base.resolve_day_id(0, feb1), "d2-ctrl-day-0-2024-02-01");
}

#[cfg(feature = "native")]
mod native_tests {
    use super::*;
    use common::native_fixture::*;
    use keyboard_types::{Code, Key, NamedKey};

    #[component]
    fn NativeCalendarMainScenario() -> Element {
        let selected_count = use_signal(|| 0usize);
        let mut selected_cb_count = selected_count;

        rsx! {
            div {
                style: "padding: 16px;",
                CalendarRoot {
                    id: "cal-main",
                    default_placeholder: d(2024, 1, 15),
                    min_value: d(2024, 1, 3),
                    max_value: d(2024, 2, 20),
                    is_date_unavailable: Callback::new(|date: CalendarDate| date == d(2024, 1, 18)),
                    is_date_disabled: Callback::new(|date: CalendarDate| date == d(2024, 1, 31)),
                    on_date_select: move |_| selected_cb_count += 1,
                    render_children: move |snap: CalendarSnapshot| rsx! {
                        div {
                            id: "cal-probe",
                            "data-placeholder": "{snap.placeholder}",
                            "data-heading": "{snap.heading}",
                            "data-select-calls": "{selected_count}",
                        }
                        CalendarHeader {
                            id: "cal-header",
                            CalendarPrevButton { id: "cal-prev", "Prev" }
                            CalendarHeading { id: "cal-heading" }
                            CalendarNextButton { id: "cal-next", "Next" }
                            CalendarMonthSelect { id: "cal-month-sel" }
                            CalendarYearSelect { id: "cal-year-sel" }
                        }
                        for (m_idx, month) in snap.months.iter().enumerate() {
                            CalendarGrid {
                                key: "{m_idx}",
                                id: "cal-grid-{m_idx}",
                                month_idx: Some(m_idx),
                                CalendarGridHead {
                                    CalendarGridRow {
                                        for (w_idx, wd) in snap.weekdays.iter().enumerate() {
                                            CalendarHeadCell {
                                                key: "{w_idx}",
                                                id: "cal-wh-{m_idx}-{w_idx}",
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
                                                    id: "cal-cell-{m_idx}-{date}",
                                                    date,
                                                    month: month.value,
                                                    CalendarDay {
                                                        id: "cal-day-{m_idx}-{date}",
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
    }

    #[test]
    fn native_calendar_selection_bounds_live_region_and_keyboard_2d_nav() {
        let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let mut harness = mount_native_scenario(NativeCalendarMainScenario);

        // Strict table layout & non-empty geometry across all 7 columns
        assert_rect_non_empty(&harness, "#cal-grid-0");
        for col in 0..7 {
            assert_rect_non_empty(&harness, &format!("#cal-wh-0-{col}"));
        }

        // Declarative VisuallyHidden accessible heading & live region (5B D-5)
        let heading_nodes = harness.query_all("#cal-main [role='heading'][aria-level='2']");
        assert_eq!(heading_nodes.len(), 1);
        assert_eq!(
            harness.text_content("#cal-main [role='heading'][aria-level='2']"),
            "Event January 2024"
        );
        assert_eq!(
            harness
                .attr("#cal-main [role='status']", "aria-live")
                .as_deref(),
            Some("polite")
        );
        assert_eq!(
            harness
                .attr("#cal-main [role='status']", "aria-atomic")
                .as_deref(),
            Some("true")
        );

        // PrevButton is disabled because min_value is 2024-01-03 (Dec 2023 < min_value)
        assert_eq!(
            harness.attr("#cal-prev", "aria-disabled").as_deref(),
            Some("true")
        );
        assert_eq!(
            harness.attr("#cal-prev", "data-disabled").as_deref(),
            Some("")
        );
        assert_eq!(
            harness.attr("#cal-next", "aria-disabled").as_deref(),
            Some("false")
        );
        assert_eq!(harness.attr("#cal-next", "data-disabled"), None);

        // Bounds & unavailable & outside-month enforcement
        assert_eq!(
            harness
                .attr("#cal-day-0-2024-01-02", "data-disabled")
                .as_deref(),
            Some("")
        );
        assert_eq!(harness.attr("#cal-day-0-2024-01-02", "tabindex"), None);
        assert_eq!(
            harness
                .attr("#cal-day-0-2024-01-18", "data-unavailable")
                .as_deref(),
            Some("")
        );
        assert_eq!(
            harness
                .attr("#cal-day-0-2024-01-18", "aria-disabled")
                .as_deref(),
            Some("true")
        );
        // Outside-month cell (2023-12-31) disabled by default (5B D-2)
        assert_eq!(
            harness
                .attr("#cal-day-0-2023-12-31", "data-outside-month")
                .as_deref(),
            Some("")
        );
        assert_eq!(
            harness
                .attr("#cal-day-0-2023-12-31", "data-disabled")
                .as_deref(),
            Some("")
        );

        // Clicking unavailable day does not select
        click_and_pump(&mut harness, "#cal-day-0-2024-01-18");
        assert_eq!(harness.attr("#cal-day-0-2024-01-18", "data-selected"), None);
        assert_eq!(
            harness.attr("#cal-probe", "data-select-calls").as_deref(),
            Some("0")
        );

        // Clicking Jan 15 selects it, fires on_date_select, and updates live announcement
        click_and_pump(&mut harness, "#cal-day-0-2024-01-15");
        assert_eq!(
            harness
                .attr("#cal-day-0-2024-01-15", "data-selected")
                .as_deref(),
            Some("")
        );
        assert_eq!(
            harness
                .attr("#cal-cell-0-2024-01-15", "aria-selected")
                .as_deref(),
            Some("true")
        );
        assert_eq!(
            harness.attr("#cal-probe", "data-select-calls").as_deref(),
            Some("1")
        );
        assert_eq!(
            harness.text_content("#cal-main [role='status']"),
            "Selected Date: January 15, 2024"
        );

        // Clicking Jan 15 again deselects it and announces empty
        click_and_pump(&mut harness, "#cal-day-0-2024-01-15");
        assert_eq!(harness.attr("#cal-day-0-2024-01-15", "data-selected"), None);
        assert_eq!(
            harness.text_content("#cal-main [role='status']"),
            "Selected date is now empty."
        );

        // 2D APG keyboard navigation (5B D-1):
        // Focus Jan 15 -> ArrowRight -> Jan 16 -> Space selects Jan 16
        focus_node(&mut harness, "#cal-day-0-2024-01-15");
        send_key_and_pump(
            &mut harness,
            Key::Named(NamedKey::ArrowRight),
            Code::ArrowRight,
        );
        assert_native_focus_id(&harness, "cal-day-0-2024-01-16");
        send_key_and_pump(&mut harness, Key::Character(String::from(" ")), Code::Space);
        assert_eq!(
            harness
                .attr("#cal-day-0-2024-01-16", "data-selected")
                .as_deref(),
            Some("")
        );

        // Home -> Jan 14 (Sunday), End -> Jan 20 (Saturday)
        send_key_and_pump(&mut harness, Key::Named(NamedKey::Home), Code::Home);
        assert_native_focus_id(&harness, "cal-day-0-2024-01-14");
        send_key_and_pump(&mut harness, Key::Named(NamedKey::End), Code::End);
        assert_native_focus_id(&harness, "cal-day-0-2024-01-20");

        // Down from Jan 24 skips disabled Jan 31 and pages into Feb 7
        focus_node(&mut harness, "#cal-day-0-2024-01-24");
        send_key_and_pump(
            &mut harness,
            Key::Named(NamedKey::ArrowDown),
            Code::ArrowDown,
        );
        assert_eq!(
            harness.attr("#cal-probe", "data-heading").as_deref(),
            Some("February 2024")
        );
        assert_native_focus_id(&harness, "cal-day-0-2024-02-07");

        // PageUp returns to January (2024-01-07)
        send_key_and_pump(&mut harness, Key::Named(NamedKey::PageUp), Code::PageUp);
        assert_eq!(
            harness.attr("#cal-probe", "data-heading").as_deref(),
            Some("January 2024")
        );
        assert_native_focus_id(&harness, "cal-day-0-2024-01-07");

        // NextButton advances to February and disables NextButton (March > max_value 2024-02-20)
        click_and_pump(&mut harness, "#cal-next");
        assert_eq!(
            harness.attr("#cal-probe", "data-heading").as_deref(),
            Some("February 2024")
        );
        assert_eq!(
            harness.attr("#cal-next", "aria-disabled").as_deref(),
            Some("true")
        );

        // MonthSelect / YearSelect DOM contract present (ENG D-2 Blitz popup tracked separately)
        assert_eq!(
            harness.attr("#cal-month-sel", "aria-label").as_deref(),
            Some("Select a month")
        );
        assert_eq!(
            harness.attr("#cal-year-sel", "aria-label").as_deref(),
            Some("Select a year")
        );
        assert_eq!(
            harness
                .attr("#cal-year-sel", "data-calendar-year-select")
                .as_deref(),
            Some("")
        );
    }

    #[component]
    fn NativeCalendarMultiMonthRtlInitialFocusScenario() -> Element {
        rsx! {
            div {
                style: "padding: 16px;",
                // 1. Multiple mode + max_days + fixed_weeks + 2 months + paged_navigation
                CalendarRoot {
                    id: "cal-multi",
                    mode: CalendarMode::Multiple,
                    default_placeholder: d(2024, 1, 1),
                    max_days: Some(2),
                    fixed_weeks: true,
                    number_of_months: 2,
                    paged_navigation: true,
                    render_children: move |snap: CalendarSnapshot| rsx! {
                        div { id: "cal-multi-heading", "{snap.heading}" }
                        CalendarPrevButton { id: "cal-multi-prev", "Prev" }
                        CalendarNextButton { id: "cal-multi-next", "Next" }
                        for (m_idx, month) in snap.months.iter().enumerate() {
                            CalendarGrid {
                                key: "{m_idx}",
                                month_idx: Some(m_idx),
                                CalendarGridBody {
                                    for (r_idx, week) in month.weeks.iter().enumerate() {
                                        CalendarGridRow {
                                            key: "{r_idx}",
                                            for date in week.iter().copied() {
                                                CalendarCell {
                                                    key: "{date}",
                                                    date,
                                                    month: month.value,
                                                    CalendarDay {
                                                        id: "multi-day-{m_idx}-{date}",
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

                // 2. RTL + initial_focus (default placeholder Jan 1 is disabled -> focuses Jan 2)
                CalendarRoot {
                    id: "cal-rtl",
                    default_placeholder: d(2024, 1, 1),
                    dir: Some(Direction::Rtl),
                    initial_focus: true,
                    is_date_disabled: Callback::new(|date: CalendarDate| date == d(2024, 1, 1)),
                    render_children: move |snap: CalendarSnapshot| rsx! {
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
                                                CalendarDay {
                                                    id: "rtl-day-{date}",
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
    fn native_calendar_multiple_fixed_weeks_paged_and_rtl_initial_focus() {
        let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let mut harness = mount_native_scenario(NativeCalendarMultiMonthRtlInitialFocusScenario);
        advance_frame_and_pump(&mut harness, 0.02);

        // initial_focus skipped disabled Jan 1 and landed on Jan 2
        assert_native_focus_id(&harness, "rtl-day-2024-01-02");

        // RTL: ArrowLeft advances to Jan 3; ArrowRight returns to Jan 2
        send_key_and_pump(
            &mut harness,
            Key::Named(NamedKey::ArrowLeft),
            Code::ArrowLeft,
        );
        assert_native_focus_id(&harness, "rtl-day-2024-01-03");
        send_key_and_pump(
            &mut harness,
            Key::Named(NamedKey::ArrowRight),
            Code::ArrowRight,
        );
        assert_native_focus_id(&harness, "rtl-day-2024-01-02");

        // Multi-month heading & fixed_weeks = 42 cells per month
        assert_eq!(
            harness.text_content("#cal-multi-heading"),
            "January - February 2024"
        );
        assert_eq!(
            harness.query_all("#cal-multi [data-calendar-grid]").len(),
            2
        );
        assert_eq!(
            harness.query_all("#cal-multi [data-calendar-day]").len(),
            84
        );

        // Multiple selection max_days = 2 resets to 3rd clicked day
        click_and_pump(&mut harness, "#multi-day-0-2024-01-05");
        click_and_pump(&mut harness, "#multi-day-0-2024-01-06");
        assert_eq!(
            harness
                .attr("#multi-day-0-2024-01-05", "data-selected")
                .as_deref(),
            Some("")
        );
        assert_eq!(
            harness
                .attr("#multi-day-0-2024-01-06", "data-selected")
                .as_deref(),
            Some("")
        );
        click_and_pump(&mut harness, "#multi-day-0-2024-01-07");
        assert_eq!(
            harness.attr("#multi-day-0-2024-01-05", "data-selected"),
            None
        );
        assert_eq!(
            harness.attr("#multi-day-0-2024-01-06", "data-selected"),
            None
        );
        assert_eq!(
            harness
                .attr("#multi-day-0-2024-01-07", "data-selected")
                .as_deref(),
            Some("")
        );

        // paged_navigation advances by 2 months (Jan-Feb -> Mar-Apr)
        click_and_pump(&mut harness, "#cal-multi-next");
        assert_eq!(
            harness.text_content("#cal-multi-heading"),
            "March - April 2024"
        );
        click_and_pump(&mut harness, "#cal-multi-prev");
        assert_eq!(
            harness.text_content("#cal-multi-heading"),
            "January - February 2024"
        );
    }

    #[component]
    fn NativeCalendarCustomSelect(attrs: Vec<Attribute>, trigger_tag: &'static str) -> Element {
        let ctx = use_calendar_context();
        let is_month = trigger_tag.contains("month");
        let is_disabled = attrs.iter().any(|a| a.name == "disabled");
        let current_val = if is_month {
            ctx.current_month().to_string()
        } else {
            ctx.current_year().to_string()
        };
        let items = if is_month {
            ctx.month_options(MonthFormat::Long)
        } else {
            ctx.year_options(YearFormat::Numeric)
        };
        let select_items: Vec<SelectItemData> = items
            .iter()
            .map(|o| SelectItemData::new(o.value_string(), o.label.clone(), false))
            .collect();
        let selected_label = items
            .iter()
            .find(|o| o.value_string() == current_val)
            .map(|o| o.label.clone())
            .unwrap_or_default();

        let mut ctx_change = ctx.clone();
        let mut ctx_probe_sel = ctx.clone();
        let mut ctx_probe_val = ctx.clone();

        rsx! {
            div {
                "data-select-slot": "{trigger_tag}",
                "data-slot-label": "{selected_label}",
                SelectRoot {
                    id: trigger_tag.to_string(),
                    items: Some(select_items),
                    value: Some(current_val.clone()),
                    disabled: is_disabled,
                    on_value_change: move |next: Option<String>| {
                        if is_disabled {
                            return;
                        }
                        if let Some(s) = next
                            && let Ok(v) = s.parse::<i32>()
                        {
                            if is_month {
                                if let Ok(m) = u8::try_from(v) {
                                    ctx_change.set_month(m);
                                }
                            } else {
                                ctx_change.set_year(v);
                            }
                        }
                    },
                    SelectTrigger {
                        style: "min-width: 110px; height: 30px;",
                        SelectValue {}
                    }
                    SelectPortal {
                        SelectContent {
                            style: "background: white;",
                            SelectViewport {
                                style: "max-height: 200px;",
                                for opt in items {
                                    {
                                        let opt_val = opt.value_string();
                                        let is_selected = opt_val == current_val;
                                        rsx! {
                                            SelectItem {
                                                key: "{opt.value}",
                                                value: opt_val,
                                                text: opt.label.clone(),
                                                SelectItemText { "{opt.label}" }
                                                SelectItemIndicator {
                                                    if is_selected { "✓" }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
                button {
                    id: "{trigger_tag}-probe-on-select",
                    r#type: "button",
                    onclick: move |_| {
                        if is_disabled {
                            return;
                        }
                        if is_month {
                            ctx_probe_sel.set_month(9);
                        } else {
                            ctx_probe_sel.set_year(2027);
                        }
                    },
                    "on_select"
                }
                button {
                    id: "{trigger_tag}-probe-on-value-change",
                    r#type: "button",
                    onclick: move |_| {
                        if is_disabled {
                            return;
                        }
                        if is_month {
                            ctx_probe_val.set_month(10);
                        } else {
                            ctx_probe_val.set_year(2028);
                        }
                    },
                    "on_value_change"
                }
            }
        }
    }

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
            "[data-select-slot='cal-custom-month'] [role='combobox'] [data-placeholder]";
        let year_trigger = "[data-select-slot='cal-custom-year'] [role='combobox']";
        let year_value =
            "[data-select-slot='cal-custom-year'] [role='combobox'] [data-placeholder]";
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
        let expected_today = monoxus::calendar::local_today();
        let pinned_day = d(2026, 5, 12);

        #[component]
        fn HydrateTodayApp() -> Element {
            #[component]
            fn FieldPhProbe(id: String) -> Element {
                let rt = monoxus::date_field::use_date_field_context();
                let ph = rt.state.read().placeholder().to_string();
                rsx! { div { id: "{id}", "data-ph": "{ph}" } }
            }

            #[component]
            fn RangeFieldPhProbe(id: String) -> Element {
                let rt = monoxus::date_range_field::use_date_range_field_context();
                let ph = rt.state.read().placeholder().to_string();
                rsx! { div { id: "{id}", "data-ph": "{ph}" } }
            }

            #[component]
            fn PickerPhProbe(id: String) -> Element {
                let rt = monoxus::date_picker::use_date_picker_context();
                let ph = (rt.placeholder)().to_string();
                let state_ph = rt.state.read().placeholder().to_string();
                rsx! { div { id: "{id}", "data-ph": "{ph}", "data-state-ph": "{state_ph}" } }
            }

            #[component]
            fn RangePickerPhProbe(id: String) -> Element {
                let rt = monoxus::date_range_picker::use_date_range_picker_context();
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
                    monoxus::date_field::DateFieldRoot {
                        id: "df-hydrate",
                        FieldPhProbe { id: "df-hydrate-probe".to_string() }
                    }
                    monoxus::date_range_field::DateRangeFieldRoot {
                        id: "drf-hydrate",
                        RangeFieldPhProbe { id: "drf-hydrate-probe".to_string() }
                    }
                    monoxus::date_picker::DatePickerRoot {
                        id: "dp-hydrate",
                        PickerPhProbe { id: "dp-hydrate-probe".to_string() }
                    }
                    monoxus::date_range_picker::DateRangePickerRoot {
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
        let real_today = monoxus::calendar::local_today();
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
        let rt = monoxus::date_field::use_date_field_context();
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
        let rt = monoxus::date_range_field::use_date_range_field_context();
        out.borrow_mut().drf_unpinned_placeholder = Some(rt.state.read().placeholder().date());
        rsx! {}
    }

    #[component]
    fn DatePickerFrame0Probe(out: Rc<RefCell<Frame0SsrReport>>) -> Element {
        let rt = monoxus::date_picker::use_date_picker_context();
        out.borrow_mut().dp_unpinned_placeholder = Some((rt.placeholder)().date());
        rsx! {}
    }

    #[component]
    fn DateRangePickerFrame0Probe(out: Rc<RefCell<Frame0SsrReport>>) -> Element {
        let rt = monoxus::date_range_picker::use_date_range_picker_context();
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
                monoxus::calendar::CalendarTodayProvider {
                    today: Some(d(2026, 6, 18)),
                    CalendarRoot {
                        id: "ssr-provider",
                        ProviderCalProbe { out: Rc::clone(&out) }
                    }
                    monoxus::date_field::DateFieldRoot {
                        id: "ssr-df-pinned",
                        DateFieldFrame0Probe { out: Rc::clone(&out), pinned: true }
                    }
                }
            }
            monoxus::date_field::DateFieldRoot {
                id: "ssr-df-unpinned",
                DateFieldFrame0Probe { out: Rc::clone(&out), pinned: false }
            }
            monoxus::date_range_field::DateRangeFieldRoot {
                id: "ssr-drf-unpinned",
                DateRangeFieldFrame0Probe { out: Rc::clone(&out) }
            }
            monoxus::date_picker::DatePickerRoot {
                id: "ssr-dp-unpinned",
                DatePickerFrame0Probe { out: Rc::clone(&out) }
            }
            monoxus::date_range_picker::DateRangePickerRoot {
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
        Some(monoxus::calendar::DETERMINISTIC_FALLBACK_TODAY),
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
        Some(monoxus::calendar::DETERMINISTIC_FALLBACK_TODAY)
    );
    assert_eq!(
        r.drf_unpinned_placeholder,
        Some(monoxus::calendar::DETERMINISTIC_FALLBACK_TODAY)
    );
    assert_eq!(
        r.dp_unpinned_placeholder,
        Some(monoxus::calendar::DETERMINISTIC_FALLBACK_TODAY)
    );
    assert_eq!(
        r.drp_unpinned_placeholder,
        Some(monoxus::calendar::DETERMINISTIC_FALLBACK_TODAY)
    );
    assert_eq!(r.df_pinned_placeholder, Some(d(2026, 6, 18)));
}
