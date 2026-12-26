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
    use monoxus::foundation::date_time::{CalendarDate, DateRange};
use monoxus_dom_datetime::range_calendar::{
            RangeCalendar, RangeCalendarCell, RangeCalendarDay, RangeCalendarGrid,
            RangeCalendarGridBody, RangeCalendarGridRow, RangeCalendarRuntime,
            use_range_calendar_context,
        };

    use super::super::fixtures::d;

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
