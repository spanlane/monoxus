use dioxus::prelude::*;
use monoxus::foundation::date_time::{CalendarDate, CalendarLocale};
use monoxus_dom_datetime::calendar::{
    CalendarCell, CalendarDay, CalendarGrid, CalendarGridBody, CalendarGridRow, CalendarRoot,
    CalendarSnapshot, use_calendar_context,
};

use super::fixtures::d;

#[test]
fn calendar_d1_day_id_override_token_and_month_crossing_preserves_custom_day_id() {
    use std::{
        cell::RefCell,
        future::Future,
        pin::Pin,
        rc::Rc,
        task::{Context, Waker},
    };
    use monoxus::foundation::date_time::CalendarNavKey;
use monoxus_dom_datetime::calendar::CalendarRuntime;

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
    use monoxus::foundation::date_time::CalendarNavKey;
use monoxus_dom_datetime::calendar::CalendarRuntime;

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
