use dioxus::prelude::*;
use monoxus::{
    foundation::{
        compose::Slottable,
        date_time::{CalendarDate, CalendarLocale, DateRange, MonthFormat, YearFormat},
        shared::ScopeHandle,
    },
    range_calendar::{
        RANGE_CALENDAR_PARTS, RangeCalendar, RangeCalendarCell, RangeCalendarDay,
        RangeCalendarGrid, RangeCalendarGridBody, RangeCalendarGridHead, RangeCalendarGridRow,
        RangeCalendarHeadCell, RangeCalendarHeader, RangeCalendarHeading, RangeCalendarMonthSelect,
        RangeCalendarNextButton, RangeCalendarPart, RangeCalendarPrevButton,
        RangeCalendarRelationships, RangeCalendarRoot, RangeCalendarSnapshot,
        RangeCalendarYearSelect, use_range_calendar_context,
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

    let cell = monoxus::range_calendar::RangeCalendarCellAttrs::new(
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
    let day = monoxus::range_calendar::RangeCalendarDayAttrs::from_cell(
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

mod d4_performance_tests {
    use std::{
        cell::RefCell,
        collections::BTreeMap,
        rc::Rc,
        sync::{
            Arc,
            atomic::{AtomicUsize, Ordering},
        },
    };

    use dioxus::core::{AttributeValue, NoOpMutations};
    use dioxus::prelude::*;
    use monoxus::{
        foundation::date_time::{CalendarDate, DateRange},
        range_calendar::{
            RangeCalendar, RangeCalendarCell, RangeCalendarDay, RangeCalendarGrid,
            RangeCalendarGridBody, RangeCalendarGridRow, RangeCalendarRuntime,
            use_range_calendar_context,
        },
    };

    use super::d;

    #[derive(Clone)]
    struct PropHandle<T>(T);

    impl<T> PartialEq for PropHandle<T> {
        fn eq(&self, _other: &Self) -> bool {
            true
        }
    }

    type DayAttrMap = Rc<RefCell<BTreeMap<String, BTreeMap<String, String>>>>;
    type RuntimeSlot = PropHandle<Rc<RefCell<Option<RangeCalendarRuntime>>>>;
    type CounterHandle = PropHandle<Arc<AtomicUsize>>;
    type DateOptSigSlot = PropHandle<Rc<RefCell<Option<Signal<Option<CalendarDate>>>>>>;

    fn record_day_attrs(store: &DayAttrMap, attrs: &[Attribute]) {
        let mut map = BTreeMap::new();
        for attr in attrs {
            let val = match &attr.value {
                AttributeValue::Text(s) => s.clone(),
                AttributeValue::Bool(b) => b.to_string(),
                AttributeValue::Int(i) => i.to_string(),
                AttributeValue::Float(f) => f.to_string(),
                _ => String::new(),
            };
            map.insert(attr.name.to_string(), val);
        }
        if let Some(date_val) = map.get("data-value").cloned() {
            store.borrow_mut().insert(date_val, map);
        }
    }

    #[component]
    fn D4GridCapture(
        runtime_slot: RuntimeSlot,
        day_attrs: DayAttrMap,
        #[props(default = false)] positional_keys: bool,
    ) -> Element {
        let ctx = use_range_calendar_context();
        *runtime_slot.0.borrow_mut() = Some(ctx.runtime.clone());
        let months = ctx.months();

        rsx! {
            for (m_idx, month) in months.iter().enumerate() {
                RangeCalendarGrid {
                    key: "{m_idx}",
                    month_idx: Some(m_idx),
                    RangeCalendarGridBody {
                        for (r_idx, week) in month.weeks.iter().enumerate() {
                            RangeCalendarGridRow {
                                key: "{r_idx}",
                                for (c_idx, date) in week.iter().copied().enumerate() {
                                    {
                                        let cell_key = if positional_keys {
                                            format!("{r_idx}-{c_idx}")
                                        } else {
                                            date.to_iso_string()
                                        };
                                        let store = Rc::clone(&day_attrs);
                                        rsx! {
                                            RangeCalendarCell {
                                                key: "{cell_key}",
                                                date,
                                                month: month.value,
                                                RangeCalendarDay {
                                                    child: move |props: Vec<Attribute>| {
                                                        record_day_attrs(&store, &props);
                                                        rsx! { div { ..props } }
                                                    },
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
    fn fm_d4_1_wide_span_hover_fastpath_and_memo_single_pass() {
        // (a) Unconstrained 10+ year hover fast-path (no callbacks, normal `children` path)
        {
            #[derive(Clone, PartialEq, Props)]
            struct WideProps {
                runtime_slot: RuntimeSlot,
                day_attrs: DayAttrMap,
            }

            #[component]
            fn WideApp(props: WideProps) -> Element {
                rsx! {
                    RangeCalendar {
                        id: "d4-wide",
                        default_placeholder: d(2020, 1, 1),
                        D4GridCapture {
                            runtime_slot: props.runtime_slot,
                            day_attrs: props.day_attrs,
                        }
                    }
                }
            }

            let runtime_slot = Rc::new(RefCell::new(None));
            let day_attrs: DayAttrMap = Rc::new(RefCell::new(BTreeMap::new()));
            let mut dom = VirtualDom::new_with_props(
                WideApp,
                WideProps {
                    runtime_slot: PropHandle(Rc::clone(&runtime_slot)),
                    day_attrs: Rc::clone(&day_attrs),
                },
            );
            dom.rebuild_in_place();

            let start = d(2020, 1, 1);
            let far = d(2031, 6, 15);
            assert!(far.days_since_epoch() - start.days_since_epoch() >= 3650);

            dom.in_runtime(|| {
                let mut rt = runtime_slot.borrow().clone().expect("runtime mounted");
                rt.activate_date(start, false);
                rt.set_focused_value(Some(far));
            });
            dom.render_immediate(&mut NoOpMutations);

            let highlighted = dom.in_runtime(|| {
                runtime_slot
                    .borrow()
                    .clone()
                    .expect("runtime")
                    .highlighted_range()
            });
            assert_eq!(highlighted, Some((start, far)));
            let attrs = day_attrs.borrow();
            assert!(
                attrs
                    .get("2020-01-15")
                    .is_some_and(|m| m.contains_key("data-highlighted")),
                "visible day inside 10+ year wide span must have data-highlighted"
            );
        }

        // (b) Custom `is_date_unavailable` callback with AtomicUsize counter:
        // 0 span scans when no partial anchor is active, and single-pass O(D) (NOT C * D) when anchored.
        {
            #[derive(Clone, PartialEq, Props)]
            struct CounterProps {
                runtime_slot: RuntimeSlot,
                day_attrs: DayAttrMap,
                counter: CounterHandle,
            }

            #[component]
            fn CounterApp(props: CounterProps) -> Element {
                let counter = Arc::clone(&props.counter.0);
                rsx! {
                    RangeCalendar {
                        id: "d4-counter",
                        default_placeholder: d(2020, 1, 1),
                        is_date_unavailable: Callback::new(move |_date: CalendarDate| {
                            counter.fetch_add(1, Ordering::Relaxed);
                            false
                        }),
                        D4GridCapture {
                            runtime_slot: props.runtime_slot,
                            day_attrs: props.day_attrs,
                        }
                    }
                }
            }

            let runtime_slot = Rc::new(RefCell::new(None));
            let day_attrs: DayAttrMap = Rc::new(RefCell::new(BTreeMap::new()));
            let counter = Arc::new(AtomicUsize::new(0));
            let mut dom = VirtualDom::new_with_props(
                CounterApp,
                CounterProps {
                    runtime_slot: PropHandle(Rc::clone(&runtime_slot)),
                    day_attrs: Rc::clone(&day_attrs),
                    counter: PropHandle(Arc::clone(&counter)),
                },
            );
            dom.rebuild_in_place();

            // Hover with no partial anchor -> 0 callback invocations
            counter.store(0, Ordering::SeqCst);
            dom.in_runtime(|| {
                let mut rt = runtime_slot.borrow().clone().expect("runtime");
                rt.set_focused_value(Some(d(2020, 1, 20)));
            });
            dom.render_immediate(&mut NoOpMutations);
            dom.in_runtime(|| {
                let mut rt = runtime_slot.borrow().clone().expect("runtime");
                rt.set_focused_value(Some(d(2031, 6, 15)));
            });
            dom.render_immediate(&mut NoOpMutations);
            assert_eq!(
                counter.load(Ordering::SeqCst),
                0,
                "hovering with no partial anchor must invoke 0 span scans"
            );

            // Anchor partial start = 2020-01-01, then hover 2020-07-01 (182 days apart, 181 intermediate)
            let anchor = d(2020, 1, 1);
            let hover_target = d(2020, 7, 1);
            let intermediate_days = (hover_target.days_since_epoch() - anchor.days_since_epoch() - 1) as usize;
            dom.in_runtime(|| {
                let mut rt = runtime_slot.borrow().clone().expect("runtime");
                rt.set_focused_value(None);
                rt.activate_date(anchor, false);
            });
            dom.render_immediate(&mut NoOpMutations);

            counter.store(0, Ordering::SeqCst);
            dom.in_runtime(|| {
                let mut rt = runtime_slot.borrow().clone().expect("runtime");
                rt.set_focused_value(Some(hover_target));
            });
            dom.render_immediate(&mut NoOpMutations);

            let calls = counter.load(Ordering::SeqCst);
            let highlighted = dom.in_runtime(|| {
                runtime_slot
                    .borrow()
                    .clone()
                    .expect("runtime")
                    .highlighted_range()
            });
            assert_eq!(highlighted, Some((anchor, hover_target)));
            // Single span pass (intermediate_days) + at most 1 check per visible cell (<= 42 cells).
            // Unmemoized O(C * D) would be ~85 * 181 > 15,000 calls.
            assert!(
                calls >= intermediate_days && calls <= intermediate_days + 50,
                "expected single-pass O(D) + visible cells (~{intermediate_days}..={}), got {calls}",
                intermediate_days + 50
            );
            assert!(
                day_attrs
                    .borrow()
                    .get("2020-01-15")
                    .is_some_and(|m| m.contains_key("data-highlighted"))
            );
        }
    }

    #[test]
    fn fm_d4_2_exclude_disabled_wide_span_click_and_reconcile() {
        #[derive(Clone, PartialEq, Props)]
        struct ReconcileProps {
            runtime_slot: RuntimeSlot,
            day_attrs: DayAttrMap,
            max_sig_slot: DateOptSigSlot,
            min_sig_slot: DateOptSigSlot,
        }

        #[component]
        fn ReconcileApp(props: ReconcileProps) -> Element {
            let min_val = use_signal(|| Some(d(2020, 1, 1)));
            let max_val = use_signal(|| Some(d(2035, 12, 31)));
            *props.min_sig_slot.0.borrow_mut() = Some(min_val);
            *props.max_sig_slot.0.borrow_mut() = Some(max_val);

            rsx! {
                RangeCalendar {
                    id: "d4-reconcile",
                    default_placeholder: d(2020, 1, 1),
                    exclude_disabled: true,
                    min_value: *min_val.read(),
                    max_value: *max_val.read(),
                    D4GridCapture {
                        runtime_slot: props.runtime_slot,
                        day_attrs: props.day_attrs,
                    }
                }
            }
        }

        let runtime_slot = Rc::new(RefCell::new(None));
        let day_attrs: DayAttrMap = Rc::new(RefCell::new(BTreeMap::new()));
        let max_sig_slot = Rc::new(RefCell::new(None));
        let min_sig_slot = Rc::new(RefCell::new(None));
        let mut dom = VirtualDom::new_with_props(
            ReconcileApp,
            ReconcileProps {
                runtime_slot: PropHandle(Rc::clone(&runtime_slot)),
                day_attrs: Rc::clone(&day_attrs),
                max_sig_slot: PropHandle(Rc::clone(&max_sig_slot)),
                min_sig_slot: PropHandle(Rc::clone(&min_sig_slot)),
            },
        );
        dom.rebuild_in_place();

        let start = d(2020, 1, 1);
        let end = d(2031, 6, 15);
        assert!(end.days_since_epoch() - start.days_since_epoch() >= 3650);

        // Commit 11+ year span with exclude_disabled=true and no custom callback (O(1) fast-path)
        dom.in_runtime(|| {
            let mut rt = runtime_slot.borrow().clone().expect("runtime");
            rt.activate_date(start, false);
            rt.activate_date(end, false);
        });
        dom.render_immediate(&mut NoOpMutations);

        let committed = dom.in_runtime(|| {
            let rt = runtime_slot.borrow().clone().expect("runtime");
            (*rt.start_value.peek(), *rt.end_value.peek())
        });
        assert_eq!(committed, (Some(start), Some(end)));

        // Shrink max_value into the middle of the wide span -> reconcile clears range in O(1)
        dom.in_runtime(|| {
            let mut max_sig = max_sig_slot.borrow().expect("max_sig");
            max_sig.set(Some(d(2025, 1, 1)));
        });
        dom.render_immediate(&mut NoOpMutations);
        dom.render_immediate(&mut NoOpMutations);

        let after_reconcile = dom.in_runtime(|| {
            let rt = runtime_slot.borrow().clone().expect("runtime");
            (*rt.start_value.peek(), *rt.end_value.peek())
        });
        assert_eq!(after_reconcile, (None, None));

        // Now raise min_value to 2020-01-05 while forcing a partial start at 2020-01-01,
        // then click 2024-06-15 -> exclude_disabled O(1) detects 2020-01-01 < min_value and resets start.
        dom.in_runtime(|| {
            let mut min_sig = min_sig_slot.borrow().expect("min_sig");
            min_sig.set(Some(d(2020, 1, 5)));
        });
        dom.render_immediate(&mut NoOpMutations);
        dom.render_immediate(&mut NoOpMutations);
        dom.in_runtime(|| {
            let mut rt = runtime_slot.borrow().clone().expect("runtime");
            rt.start_value.set(Some(d(2020, 1, 1)));
            rt.end_value.set(None);
            rt.value.set(DateRange::new(Some(d(2020, 1, 1)), None));
            rt.activate_date(d(2024, 6, 15), false);
        });
        dom.render_immediate(&mut NoOpMutations);

        let after_reject = dom.in_runtime(|| {
            let rt = runtime_slot.borrow().clone().expect("runtime");
            (*rt.start_value.peek(), *rt.end_value.peek())
        });
        assert_eq!(after_reject, (Some(d(2024, 6, 15)), None));
    }

    #[test]
    fn fm_d4_3_reactive_unavailable_signal_invalidation_and_month_reuse() {
        #[derive(Clone, PartialEq, Props)]
        struct ReactiveProps {
            runtime_slot: RuntimeSlot,
            day_attrs: DayAttrMap,
            blocked_slot: DateOptSigSlot,
        }

        #[component]
        fn ReactiveApp(props: ReactiveProps) -> Element {
            let blocked = use_signal(|| None::<CalendarDate>);
            *props.blocked_slot.0.borrow_mut() = Some(blocked);

            rsx! {
                RangeCalendar {
                    id: "d4-reactive",
                    default_placeholder: d(2024, 1, 1),
                    is_date_unavailable: Callback::new(move |date: CalendarDate| {
                        blocked.read().is_some_and(|b| b == date)
                    }),
                    D4GridCapture {
                        runtime_slot: props.runtime_slot,
                        day_attrs: props.day_attrs,
                        positional_keys: true,
                    }
                }
            }
        }

        let runtime_slot = Rc::new(RefCell::new(None));
        let day_attrs: DayAttrMap = Rc::new(RefCell::new(BTreeMap::new()));
        let blocked_slot = Rc::new(RefCell::new(None));
        let mut dom = VirtualDom::new_with_props(
            ReactiveApp,
            ReactiveProps {
                runtime_slot: PropHandle(Rc::clone(&runtime_slot)),
                day_attrs: Rc::clone(&day_attrs),
                blocked_slot: PropHandle(Rc::clone(&blocked_slot)),
            },
        );
        dom.rebuild_in_place();

        // Anchor Jan 5 and focus Jan 15 -> highlighted_range == Some((Jan 5, Jan 15))
        dom.in_runtime(|| {
            let mut rt = runtime_slot.borrow().clone().expect("runtime");
            rt.activate_date(d(2024, 1, 5), false);
            rt.set_focused_value(Some(d(2024, 1, 15)));
        });
        dom.render_immediate(&mut NoOpMutations);

        assert_eq!(
            dom.in_runtime(|| runtime_slot
                .borrow()
                .clone()
                .expect("runtime")
                .highlighted_range()),
            Some((d(2024, 1, 5), d(2024, 1, 15)))
        );
        assert!(
            day_attrs
                .borrow()
                .get("2024-01-10")
                .is_some_and(|m| m.contains_key("data-highlighted"))
        );

        // Mutate reactive signal captured inside `is_date_unavailable` -> invalidates Memo & updates Day
        dom.in_runtime(|| {
            let mut blocked = blocked_slot.borrow().expect("blocked_sig");
            blocked.set(Some(d(2024, 1, 10)));
        });
        dom.render_immediate(&mut NoOpMutations);

        assert_eq!(
            dom.in_runtime(|| runtime_slot
                .borrow()
                .clone()
                .expect("runtime")
                .highlighted_range()),
            None
        );
        {
            let attrs = day_attrs.borrow();
            let jan10 = attrs.get("2024-01-10").expect("jan 10 rendered");
            assert!(
                !jan10.contains_key("data-highlighted"),
                "blocking intermediate day must clear data-highlighted on Day"
            );
            assert!(
                jan10.contains_key("data-unavailable"),
                "blocked day must have data-unavailable"
            );
            let jan8 = attrs.get("2024-01-08").expect("jan 8 rendered");
            assert!(
                !jan8.contains_key("data-highlighted"),
                "other days in invalidated span must clear data-highlighted"
            );
        }

        // Unblock -> Memo recomputes and restores data-highlighted
        dom.in_runtime(|| {
            let mut blocked = blocked_slot.borrow().expect("blocked_sig");
            blocked.set(None);
        });
        dom.render_immediate(&mut NoOpMutations);

        assert_eq!(
            dom.in_runtime(|| runtime_slot
                .borrow()
                .clone()
                .expect("runtime")
                .highlighted_range()),
            Some((d(2024, 1, 5), d(2024, 1, 15)))
        );
        assert!(
            day_attrs
                .borrow()
                .get("2024-01-10")
                .is_some_and(|m| m.contains_key("data-highlighted"))
        );

        // Month navigation with positional keys (reusing Cell & Day VNodes):
        // Navigate Jan -> Feb -> Mar -> Feb and verify fresh attrs with zero staleness.
        day_attrs.borrow_mut().clear();
        dom.in_runtime(|| {
            let mut rt = runtime_slot.borrow().clone().expect("runtime");
            rt.next_page(); // Feb 2024
            rt.set_focused_value(Some(d(2024, 2, 10)));
        });
        dom.render_immediate(&mut NoOpMutations);
        {
            let attrs = day_attrs.borrow();
            let feb10 = attrs.get("2024-02-10").expect("feb 10 rendered");
            assert!(feb10.contains_key("data-highlighted"));
            assert!(!feb10.contains_key("data-outside-month"));
            assert!(!feb10.contains_key("data-selection-start"));
            let feb20 = attrs.get("2024-02-20").expect("feb 20 rendered");
            assert!(!feb20.contains_key("data-highlighted"));
            assert!(!feb20.contains_key("data-outside-month"));
        }

        day_attrs.borrow_mut().clear();
        dom.in_runtime(|| {
            let mut rt = runtime_slot.borrow().clone().expect("runtime");
            rt.next_page(); // Mar 2024
        });
        dom.render_immediate(&mut NoOpMutations);
        {
            let attrs = day_attrs.borrow();
            let mar15 = attrs.get("2024-03-15").expect("mar 15 rendered");
            assert!(!mar15.contains_key("data-highlighted"));
            assert!(!mar15.contains_key("data-outside-month"));
        }

        day_attrs.borrow_mut().clear();
        dom.in_runtime(|| {
            let mut rt = runtime_slot.borrow().clone().expect("runtime");
            rt.prev_page(); // Back to Feb 2024
        });
        dom.render_immediate(&mut NoOpMutations);
        {
            let attrs = day_attrs.borrow();
            let feb05 = attrs.get("2024-02-05").expect("feb 5 rendered");
            assert!(feb05.contains_key("data-highlighted"));
            assert!(!feb05.contains_key("data-outside-month"));
        }
    }
}

#[cfg(feature = "native")]
mod native_tests {
    use super::*;
    use common::native_fixture::*;
    use keyboard_types::{Code, Key, NamedKey};

    #[component]
    fn NativeRangeCalendarScenario() -> Element {
        let range_commits = use_signal(|| 0usize);
        let mut commits_sig = range_commits;

        rsx! {
            div {
                style: "padding: 16px;",
                RangeCalendarRoot {
                    id: "rc-main",
                    default_placeholder: d(2024, 1, 1),
                    on_range_select: move |_| commits_sig += 1,
                    render_children: move |snap: RangeCalendarSnapshot| rsx! {
                        div {
                            id: "rc-probe",
                            "data-start": snap.start_value.map(|x| x.to_iso_string()).unwrap_or_default(),
                            "data-end": snap.end_value.map(|x| x.to_iso_string()).unwrap_or_default(),
                            "data-commits": "{range_commits}",
                        }
                        RangeCalendarHeader {
                            id: "rc-header",
                            RangeCalendarPrevButton { id: "rc-prev", "Prev" }
                            RangeCalendarHeading { id: "rc-heading" }
                            RangeCalendarNextButton { id: "rc-next", "Next" }
                            RangeCalendarMonthSelect { id: "rc-month-sel" }
                        }
                        RangeCalendarGrid {
                            id: "rc-grid",
                            RangeCalendarGridHead {
                                RangeCalendarGridRow {
                                    for (w_idx, wd) in snap.weekdays.iter().enumerate() {
                                        RangeCalendarHeadCell { key: "{w_idx}", "{wd}" }
                                    }
                                }
                            }
                            RangeCalendarGridBody {
                                for (r_idx, week) in snap.months[0].weeks.iter().enumerate() {
                                    RangeCalendarGridRow {
                                        key: "{r_idx}",
                                        for date in week.iter().copied() {
                                            RangeCalendarCell {
                                                key: "{date}",
                                                id: "rc-cell-{date}",
                                                date,
                                                month: snap.months[0].value,
                                                RangeCalendarDay {
                                                    id: "rc-day-{date}",
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }

                // Constrained + readonly scenario
                RangeCalendarRoot {
                    id: "rc-constrained",
                    default_placeholder: d(2024, 1, 1),
                    min_days: Some(3),
                    max_days: Some(5),
                    exclude_disabled: true,
                    is_date_disabled: Callback::new(|date: CalendarDate| date == d(2024, 1, 15)),
                    render_children: move |snap: RangeCalendarSnapshot| rsx! {
                        div {
                            id: "rc-const-probe",
                            "data-start": snap.start_value.map(|x| x.to_iso_string()).unwrap_or_default(),
                            "data-end": snap.end_value.map(|x| x.to_iso_string()).unwrap_or_default(),
                        }
                        RangeCalendarGrid {
                            RangeCalendarGridBody {
                                for (r_idx, week) in snap.months[0].weeks.iter().enumerate() {
                                    RangeCalendarGridRow {
                                        key: "{r_idx}",
                                        for date in week.iter().copied() {
                                            RangeCalendarCell {
                                                key: "{date}",
                                                date,
                                                month: snap.months[0].value,
                                                RangeCalendarDay {
                                                    id: "rc2-day-{date}",
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }

                RangeCalendarRoot {
                    id: "rc-readonly",
                    default_placeholder: d(2024, 1, 1),
                    default_value: DateRange::new(Some(d(2024, 1, 5)), Some(d(2024, 1, 8))),
                    read_only: true,
                    render_children: move |snap: RangeCalendarSnapshot| rsx! {
                        div {
                            id: "rc-ro-probe",
                            "data-start": snap.start_value.map(|x| x.to_iso_string()).unwrap_or_default(),
                            "data-end": snap.end_value.map(|x| x.to_iso_string()).unwrap_or_default(),
                        }
                        RangeCalendarGrid {
                            RangeCalendarGridBody {
                                for (r_idx, week) in snap.months[0].weeks.iter().enumerate() {
                                    RangeCalendarGridRow {
                                        key: "{r_idx}",
                                        for date in week.iter().copied() {
                                            RangeCalendarCell {
                                                key: "{date}",
                                                date,
                                                month: snap.months[0].value,
                                                RangeCalendarDay {
                                                    id: "rc-ro-day-{date}",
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
    fn native_range_calendar_selection_highlight_constraints_escape_and_readonly() {
        let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let mut harness = mount_native_scenario(NativeRangeCalendarScenario);

        // Shared parts emit data-range-calendar-* attributes
        assert_eq!(
            harness
                .attr("#rc-header", "data-range-calendar-header")
                .as_deref(),
            Some("")
        );
        assert_eq!(harness.attr("#rc-header", "data-calendar-header"), None);
        assert_eq!(
            harness
                .attr("#rc-month-sel", "data-range-calendar-month-select")
                .as_deref(),
            Some("")
        );

        // Click Jan 10 -> start set, focus Jan 6 -> backward highlighted preview (Jan 6..Jan 10)
        click_and_pump(&mut harness, "#rc-day-2024-01-10");
        assert_eq!(
            harness.attr("#rc-probe", "data-start").as_deref(),
            Some("2024-01-10")
        );
        assert_eq!(
            harness.text_content("#rc-main [role='status']"),
            "Selected Date: January 10, 2024"
        );

        focus_node(&mut harness, "#rc-day-2024-01-06");
        for day in 6..=10 {
            let sel = format!("#rc-day-2024-01-{day:02}");
            assert_eq!(harness.attr(&sel, "data-highlighted").as_deref(), Some(""));
        }
        assert_eq!(harness.attr("#rc-day-2024-01-05", "data-highlighted"), None);

        // Escape clears partial start selection (5B D-1)
        send_key_and_pump(&mut harness, Key::Named(NamedKey::Escape), Code::Escape);
        assert_eq!(harness.attr("#rc-probe", "data-start").as_deref(), Some(""));
        assert_eq!(
            harness.text_content("#rc-main [role='status']"),
            "Selected date is now empty."
        );

        // Backward selection commits ordered range (Jan 10 -> Jan 6 => 2024-01-06..2024-01-10)
        click_and_pump(&mut harness, "#rc-day-2024-01-10");
        click_and_pump(&mut harness, "#rc-day-2024-01-06");
        assert_eq!(
            harness.attr("#rc-probe", "data-start").as_deref(),
            Some("2024-01-06")
        );
        assert_eq!(
            harness.attr("#rc-probe", "data-end").as_deref(),
            Some("2024-01-10")
        );
        assert_eq!(
            harness.attr("#rc-probe", "data-commits").as_deref(),
            Some("1")
        );
        assert_eq!(
            harness
                .attr("#rc-day-2024-01-06", "data-selection-start")
                .as_deref(),
            Some("")
        );
        assert_eq!(
            harness
                .attr("#rc-day-2024-01-08", "data-range-middle")
                .as_deref(),
            Some("")
        );
        assert_eq!(
            harness
                .attr("#rc-day-2024-01-10", "data-selection-end")
                .as_deref(),
            Some("")
        );
        assert_eq!(
            harness.text_content("#rc-main [role='status']"),
            "Selected Dates: January 6, 2024 to January 10, 2024"
        );

        // Constrained calendar: min_days=3, max_days=5, exclude_disabled (Jan 15 disabled)
        click_and_pump(&mut harness, "#rc2-day-2024-01-05");
        // Jan 6 is only 2 days -> violates min_days=3, resets start to Jan 6
        click_and_pump(&mut harness, "#rc2-day-2024-01-06");
        assert_eq!(
            harness.attr("#rc-const-probe", "data-start").as_deref(),
            Some("2024-01-06")
        );
        assert_eq!(
            harness.attr("#rc-const-probe", "data-end").as_deref(),
            Some("")
        );
        // Jan 12 is 7 days -> violates max_days=5, resets start to Jan 12
        click_and_pump(&mut harness, "#rc2-day-2024-01-12");
        assert_eq!(
            harness.attr("#rc-const-probe", "data-start").as_deref(),
            Some("2024-01-12")
        );
        // Jan 16 spans disabled Jan 15 with exclude_disabled=true -> resets start to Jan 16
        click_and_pump(&mut harness, "#rc2-day-2024-01-16");
        assert_eq!(
            harness.attr("#rc-const-probe", "data-start").as_deref(),
            Some("2024-01-16")
        );
        assert_eq!(
            harness.attr("#rc-const-probe", "data-end").as_deref(),
            Some("")
        );
        // Jan 18 (3 days: 16,17,18) is valid!
        click_and_pump(&mut harness, "#rc2-day-2024-01-18");
        assert_eq!(
            harness.attr("#rc-const-probe", "data-start").as_deref(),
            Some("2024-01-16")
        );
        assert_eq!(
            harness.attr("#rc-const-probe", "data-end").as_deref(),
            Some("2024-01-18")
        );

        // Read-only guard (5B D-3): click & keyboard Enter do not mutate range, while ArrowRight moves focus
        click_and_pump(&mut harness, "#rc-ro-day-2024-01-12");
        assert_eq!(
            harness.attr("#rc-ro-probe", "data-start").as_deref(),
            Some("2024-01-05")
        );
        assert_eq!(
            harness.attr("#rc-ro-probe", "data-end").as_deref(),
            Some("2024-01-08")
        );
        focus_node(&mut harness, "#rc-ro-day-2024-01-05");
        send_key_and_pump(
            &mut harness,
            Key::Named(NamedKey::ArrowRight),
            Code::ArrowRight,
        );
        assert_native_focus_id(&harness, "rc-ro-day-2024-01-06");
        send_key_and_pump(&mut harness, Key::Named(NamedKey::Enter), Code::Enter);
        assert_eq!(
            harness.attr("#rc-ro-probe", "data-start").as_deref(),
            Some("2024-01-05")
        );
        assert_eq!(
            harness.attr("#rc-ro-probe", "data-end").as_deref(),
            Some("2024-01-08")
        );
    }

    #[component]
    fn NativeRangeCustomSelect(attrs: Vec<Attribute>, trigger_tag: &'static str) -> Element {
        let ctx = use_range_calendar_context();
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

        let mut ctx_change = ctx.clone();
        let mut ctx_probe_sel = ctx.clone();
        let mut ctx_probe_val = ctx.clone();

        rsx! {
            div {
                "data-range-select-slot": "{trigger_tag}",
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
                            ctx_probe_sel.set_month(4);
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
                            ctx_probe_val.set_month(7);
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
    fn NativeRangeContextProbe() -> Element {
        let mut ctx = use_range_calendar_context();
        rsx! {
            div {
                id: "rc-ctx-probe",
                "data-month": "{ctx.current_month()}",
                "data-year": "{ctx.current_year()}",
                "data-month-opts": "{ctx.month_options(MonthFormat::Long).len()}",
                "data-year-opts": "{ctx.year_options(YearFormat::Numeric).len()}",
                "data-default-years": "{ctx.default_years().len()}",
            }
            button {
                id: "rc-ctx-set-oct",
                r#type: "button",
                onclick: move |_| {
                    ctx.set_month(10);
                    ctx.set_year(2025);
                },
                "ctx_set"
            }
        }
    }

    #[component]
    fn NativeRangeCustomSelectScenario() -> Element {
        rsx! {
            div {
                style: "padding: 16px; display: flex; flex-direction: column; gap: 16px;",
                RangeCalendarRoot {
                    id: "rc-custom",
                    default_placeholder: d(2024, 5, 1),
                    render_children: move |snap: RangeCalendarSnapshot| rsx! {
                        NativeRangeContextProbe {}
                        RangeCalendarHeader {
                            RangeCalendarPrevButton { id: "rc-custom-prev", "Prev" }
                            RangeCalendarHeading { id: "rc-custom-heading" }
                            RangeCalendarNextButton { id: "rc-custom-next", "Next" }
                            RangeCalendarMonthSelect {
                                id: "rc-custom-month",
                                child: move |props: Vec<Attribute>| rsx! {
                                    NativeRangeCustomSelect { attrs: props, trigger_tag: "rc-custom-month" }
                                },
                            }
                            RangeCalendarYearSelect {
                                id: "rc-custom-year",
                                child: move |props: Vec<Attribute>| rsx! {
                                    NativeRangeCustomSelect { attrs: props, trigger_tag: "rc-custom-year" }
                                },
                            }
                        }
                        RangeCalendarGrid {
                            RangeCalendarGridBody {
                                for (r_idx, week) in snap.months[0].weeks.iter().enumerate() {
                                    RangeCalendarGridRow {
                                        key: "{r_idx}",
                                        for date in week.iter().copied() {
                                            RangeCalendarCell {
                                                key: "{date}",
                                                date,
                                                month: snap.months[0].value,
                                                RangeCalendarDay {
                                                    id: "rc-custom-day-{date}",
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }

                RangeCalendarRoot {
                    id: "rc-custom-dis",
                    default_placeholder: d(2024, 5, 1),
                    disabled: true,
                    render_children: move |_snap: RangeCalendarSnapshot| rsx! {
                        RangeCalendarHeader {
                            RangeCalendarHeading { id: "rc-custom-dis-heading" }
                            RangeCalendarMonthSelect {
                                id: "rc-custom-dis-month",
                                child: move |props: Vec<Attribute>| rsx! {
                                    NativeRangeCustomSelect { attrs: props, trigger_tag: "rc-custom-dis-month" }
                                },
                            }
                            RangeCalendarYearSelect {
                                id: "rc-custom-dis-year",
                                child: move |props: Vec<Attribute>| rsx! {
                                    NativeRangeCustomSelect { attrs: props, trigger_tag: "rc-custom-dis-year" }
                                },
                            }
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn native_range_calendar_custom_month_year_select_as_child_and_disabled() {
        let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let mut harness = mount_native_scenario(NativeRangeCustomSelectScenario);

        let month_trigger = "[data-range-select-slot='rc-custom-month'] [role='combobox']";
        let month_value =
            "[data-range-select-slot='rc-custom-month'] [role='combobox'] [data-placeholder]";
        let year_trigger = "[data-range-select-slot='rc-custom-year'] [role='combobox']";
        let year_value =
            "[data-range-select-slot='rc-custom-year'] [role='combobox'] [data-placeholder]";
        let dis_month_trigger = "[data-range-select-slot='rc-custom-dis-month'] [role='combobox']";
        let dis_year_trigger = "[data-range-select-slot='rc-custom-dis-year'] [role='combobox']";

        assert_eq!(harness.text_content("#rc-custom-heading"), "May 2024");
        assert_eq!(harness.text_content(month_value), "May");
        assert_eq!(harness.text_content(year_value), "2024");
        assert_eq!(
            harness.attr("#rc-ctx-probe", "data-month").as_deref(),
            Some("5")
        );
        assert_eq!(
            harness.attr("#rc-ctx-probe", "data-year").as_deref(),
            Some("2024")
        );
        assert_eq!(
            harness.attr("#rc-ctx-probe", "data-month-opts").as_deref(),
            Some("12")
        );
        assert_eq!(
            harness.attr("#rc-ctx-probe", "data-year-opts").as_deref(),
            harness
                .attr("#rc-ctx-probe", "data-default-years")
                .as_deref()
        );

        // Select August (8)
        click_and_pump(&mut harness, month_trigger);
        advance_frame_and_pump(&mut harness, 0.02);
        click_and_pump(
            &mut harness,
            "[role='listbox'] [role='option'][data-value='8']",
        );
        advance_frame_and_pump(&mut harness, 0.02);
        advance_frame_and_pump(&mut harness, 0.25);
        assert_eq!(harness.text_content("#rc-custom-heading"), "August 2024");
        assert_eq!(harness.text_content(month_value), "August");
        assert!(harness.query("#rc-custom-day-2024-08-10").is_some());

        // Select 2023 (visible above 2024 in scrollable 111-year viewport)
        click_and_pump(&mut harness, year_trigger);
        advance_frame_and_pump(&mut harness, 0.02);
        click_and_pump(
            &mut harness,
            "[role='listbox'] [role='option'][data-value='2023']",
        );
        advance_frame_and_pump(&mut harness, 0.02);
        advance_frame_and_pump(&mut harness, 0.25);
        assert_eq!(harness.text_content("#rc-custom-heading"), "August 2023");
        assert_eq!(harness.text_content(year_value), "2023");

        // Select December (12), click Next -> January 2024 & reactive sync
        click_and_pump(&mut harness, month_trigger);
        advance_frame_and_pump(&mut harness, 0.02);
        click_and_pump(
            &mut harness,
            "[role='listbox'] [role='option'][data-value='12']",
        );
        advance_frame_and_pump(&mut harness, 0.02);
        advance_frame_and_pump(&mut harness, 0.25);
        click_and_pump(&mut harness, "#rc-custom-next");
        advance_frame_and_pump(&mut harness, 0.02);
        assert_eq!(harness.text_content("#rc-custom-heading"), "January 2024");
        assert_eq!(harness.text_content(month_value), "January");
        assert_eq!(harness.text_content(year_value), "2024");

        click_and_pump(&mut harness, "#rc-custom-prev");
        advance_frame_and_pump(&mut harness, 0.02);
        assert_eq!(harness.text_content("#rc-custom-heading"), "December 2023");
        assert_eq!(harness.text_content(month_value), "December");
        assert_eq!(harness.text_content(year_value), "2023");

        // Context convenience setter & on_select
        click_and_pump(&mut harness, "#rc-ctx-set-oct");
        advance_frame_and_pump(&mut harness, 0.02);
        assert_eq!(harness.text_content("#rc-custom-heading"), "October 2025");
        click_and_pump(&mut harness, "#rc-custom-month-probe-on-select");
        advance_frame_and_pump(&mut harness, 0.02);
        assert_eq!(harness.text_content("#rc-custom-heading"), "April 2025");

        // Disabled root propagates to SelectTrigger & blocks callbacks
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
        click_and_pump(&mut harness, "#rc-custom-dis-month-probe-on-value-change");
        click_and_pump(&mut harness, "#rc-custom-dis-year-probe-on-select");
        assert_eq!(harness.text_content("#rc-custom-dis-heading"), "May 2024");
    }

    #[component]
    fn NativeRangeCalendarPredicateAndAsChildEscapeScenario() -> Element {
        let mut pred_stage = use_signal(|| 0_u8);
        let stage = *pred_stage.read();
        let is_date_disabled = if stage == 0 {
            Some(Callback::new(|date: CalendarDate| date == d(2024, 1, 25)))
        } else {
            Some(Callback::new(|date: CalendarDate| date == d(2024, 1, 12)))
        };
        let is_date_unavailable = if stage == 0 {
            Some(Callback::new(|date: CalendarDate| date == d(2024, 1, 26)))
        } else {
            Some(Callback::new(|date: CalendarDate| date == d(2024, 1, 18)))
        };

        rsx! {
            div {
                style: "padding: 16px; display: flex; flex-direction: column; gap: 16px;",
                button {
                    id: "rc-pred-swap",
                    r#type: "button",
                    style: "width: 80px; height: 28px;",
                    onclick: move |_| {
                        let next = 1 - *pred_stage.read();
                        pred_stage.set(next);
                    },
                    "Swap"
                }

                // (a) Reactive predicate swap + exclude_disabled reconciliation
                RangeCalendarRoot {
                    id: "rc-pred",
                    default_placeholder: d(2024, 1, 1),
                    exclude_disabled: true,
                    is_date_disabled,
                    is_date_unavailable,
                    render_children: move |snap: RangeCalendarSnapshot| rsx! {
                        div {
                            id: "rc-pred-probe",
                            "data-start": snap.start_value.map(|x| x.to_iso_string()).unwrap_or_default(),
                            "data-end": snap.end_value.map(|x| x.to_iso_string()).unwrap_or_default(),
                        }
                        RangeCalendarGrid {
                            RangeCalendarGridBody {
                                for (r_idx, week) in snap.months[0].weeks.iter().enumerate() {
                                    RangeCalendarGridRow {
                                        key: "{r_idx}",
                                        for date in week.iter().copied() {
                                            RangeCalendarCell {
                                                key: "{date}",
                                                id: "rc-pred-cell-{date}",
                                                date,
                                                month: snap.months[0].value,
                                                RangeCalendarDay {
                                                    id: "rc-pred-day-{date}",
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

                // (b) Standalone RangeCalendarRoot(child) Escape cancellation outside day cell
                RangeCalendarRoot {
                    id: "rc-ac",
                    default_placeholder: d(2024, 1, 1),
                    child: move |props: Vec<Attribute>| rsx! {
                        NativeRangeAsChildEscapeBody { attrs: props }
                    },
                }
            }
        }
    }

    #[component]
    fn NativeRangeAsChildEscapeBody(attrs: Vec<Attribute>) -> Element {
        let snap = use_range_calendar_context().snapshot();
        rsx! {
            section {
                tabindex: "-1",
                ..attrs,
                div {
                    id: "rc-ac-probe",
                    "data-start": snap.start_value.map(|x| x.to_iso_string()).unwrap_or_default(),
                    "data-end": snap.end_value.map(|x| x.to_iso_string()).unwrap_or_default(),
                }
                button {
                    id: "rc-ac-outside-day",
                    r#type: "button",
                    style: "width: 80px; height: 24px;",
                    "Header Focus Target"
                }
                RangeCalendarGrid {
                    RangeCalendarGridBody {
                        for (r_idx, week) in snap.months[0].weeks.iter().enumerate() {
                            RangeCalendarGridRow {
                                key: "{r_idx}",
                                for date in week.iter().copied() {
                                    RangeCalendarCell {
                                        key: "{date}",
                                        date,
                                        month: snap.months[0].value,
                                        RangeCalendarDay {
                                            id: "rc-ac-day-{date}",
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

    #[test]
    fn native_range_calendar_reactive_predicate_reconciles_and_as_child_escape() {
        let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let mut harness =
            mount_native_scenario(NativeRangeCalendarPredicateAndAsChildEscapeScenario);

        // (a) Select valid range Jan 10..Jan 15 while Jan 25 is disabled
        click_and_pump(&mut harness, "#rc-pred-day-2024-01-10");
        click_and_pump(&mut harness, "#rc-pred-day-2024-01-15");
        assert_eq!(
            harness.attr("#rc-pred-probe", "data-start").as_deref(),
            Some("2024-01-10")
        );
        assert_eq!(
            harness.attr("#rc-pred-probe", "data-end").as_deref(),
            Some("2024-01-15")
        );
        assert_eq!(
            harness.attr("#rc-pred-cell-2024-01-12", "data-disabled"),
            None
        );
        assert_eq!(
            harness
                .attr("#rc-pred-cell-2024-01-25", "data-disabled")
                .as_deref(),
            Some("")
        );
        assert_eq!(
            harness
                .attr("#rc-pred-cell-2024-01-26", "data-unavailable")
                .as_deref(),
            Some("")
        );

        // Swap is_date_disabled -> Jan 12 (inside 10..15) and is_date_unavailable -> Jan 18
        click_and_pump(&mut harness, "#rc-pred-swap");

        // Cell attributes update immediately AND exclude_disabled reconciles (clears) the active range
        assert_eq!(
            harness
                .attr("#rc-pred-cell-2024-01-12", "data-disabled")
                .as_deref(),
            Some("")
        );
        assert_eq!(
            harness
                .attr("#rc-pred-day-2024-01-12", "aria-disabled")
                .as_deref(),
            Some("true")
        );
        assert_eq!(
            harness.attr("#rc-pred-cell-2024-01-25", "data-disabled"),
            None
        );
        assert_eq!(
            harness
                .attr("#rc-pred-cell-2024-01-18", "data-unavailable")
                .as_deref(),
            Some("")
        );
        assert_eq!(
            harness.attr("#rc-pred-cell-2024-01-26", "data-unavailable"),
            None
        );
        assert_eq!(
            harness.attr("#rc-pred-probe", "data-start").as_deref(),
            Some("")
        );
        assert_eq!(
            harness.attr("#rc-pred-probe", "data-end").as_deref(),
            Some("")
        );

        // (b) Standalone RangeCalendarRoot(as_child: true): start partial range, move focus outside day cell, press Escape
        click_and_pump(&mut harness, "#rc-ac-day-2024-01-10");
        assert_eq!(
            harness.attr("#rc-ac-probe", "data-start").as_deref(),
            Some("2024-01-10")
        );
        assert_eq!(
            harness.attr("#rc-ac-probe", "data-end").as_deref(),
            Some("")
        );
        focus_node(&mut harness, "#rc-ac-outside-day");
        send_key_and_pump(&mut harness, Key::Named(NamedKey::Escape), Code::Escape);
        assert_eq!(
            harness.attr("#rc-ac-probe", "data-start").as_deref(),
            Some("")
        );
        assert_eq!(
            harness.attr("#rc-ac-probe", "data-end").as_deref(),
            Some("")
        );
    }

    #[test]
    fn native_range_calendar_unpinned_today_hydrates_post_mount() {
        let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let expected_today = monoxus::calendar::local_today();

        #[component]
        fn HydrateRangeCalApp() -> Element {
            rsx! {
                div {
                    RangeCalendarRoot {
                        id: "rc-hydrate",
                        locale: CalendarLocale::KoKr,
                        render_children: move |snap: RangeCalendarSnapshot| rsx! {
                            div {
                                id: "rc-hydrate-meta",
                                "data-placeholder": "{snap.placeholder}",
                                "data-locale": "{snap.locale:?}",
                            }
                            RangeCalendarGrid {
                                RangeCalendarGridBody {
                                    for (r_idx, week) in snap.months[0].weeks.iter().enumerate() {
                                        RangeCalendarGridRow {
                                            key: "{r_idx}",
                                            for date in week.iter().copied() {
                                                RangeCalendarCell {
                                                    key: "{date}",
                                                    id: format!("rc-hydrate-cell-{date}"),
                                                    date,
                                                    month: snap.months[0].value,
                                                    RangeCalendarDay {
                                                        id: format!("rc-hydrate-day-{date}"),
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                    RangeCalendarRoot {
                        id: "rc-pinned",
                        today: Some(d(2026, 5, 12)),
                        render_children: move |snap: RangeCalendarSnapshot| rsx! {
                            div {
                                id: "rc-pinned-meta",
                                "data-placeholder": "{snap.placeholder}",
                            }
                            RangeCalendarGrid {
                                RangeCalendarGridBody {
                                    for (r_idx, week) in snap.months[0].weeks.iter().enumerate() {
                                        RangeCalendarGridRow {
                                            key: "{r_idx}",
                                            for date in week.iter().copied() {
                                                RangeCalendarCell {
                                                    key: "{date}",
                                                    id: format!("rc-pinned-cell-{date}"),
                                                    date,
                                                    month: snap.months[0].value,
                                                    RangeCalendarDay {
                                                        id: format!("rc-pinned-day-{date}"),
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

        let harness = mount_native_scenario(HydrateRangeCalApp);
        assert_eq!(
            harness
                .attr("#rc-hydrate-meta", "data-placeholder")
                .as_deref(),
            Some(expected_today.to_string().as_str())
        );
        assert_eq!(
            harness.attr("#rc-hydrate-meta", "data-locale").as_deref(),
            Some("KoKr")
        );
        assert_eq!(
            harness
                .attr(&format!("#rc-hydrate-day-{expected_today}"), "data-today")
                .as_deref(),
            Some("")
        );
        assert_eq!(
            harness
                .attr("#rc-pinned-meta", "data-placeholder")
                .as_deref(),
            Some("2026-05-12")
        );
        assert_eq!(
            harness
                .attr("#rc-pinned-day-2026-05-12", "data-today")
                .as_deref(),
            Some("")
        );
    }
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
        Some(monoxus::calendar::DETERMINISTIC_FALLBACK_TODAY)
    );
    assert_eq!(r.unpinned_today_date, Some(None));
    assert!(r.pinned_today_has_attr);
    assert_eq!(r.explicit_locale, Some(CalendarLocale::KoKr));
    assert_eq!(r.inherited_locale, Some(CalendarLocale::EnGb));
}
