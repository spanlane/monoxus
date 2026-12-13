use dioxus::prelude::*;
use ui_sdk::kernel::ChangeEvent;

pub use monoxus_dom_foundation::foundation::browser::local_today;

use monoxus_dom_foundation::foundation::{
    date_time::{CalendarConfig, CalendarDate},
    host::dom_host,
};

use super::{relationships::CalendarRelationships, types::CalendarKind};

pub use monoxus_core::calendar::{
    CalendarBaseRuntime, CalendarContext, CalendarRuntime, CalendarSharedContext,
    CalendarTodayContext, CalendarTodayProvider, CalendarTodayProviderProps, CalendarViewConfig,
    DETERMINISTIC_FALLBACK_TODAY, calendar_locale_tag, initial_deterministic_today,
    is_calendar_activate_key, local_today_from_host, translate_calendar_nav_key,
    try_use_calendar_context, try_use_calendar_shared_context, use_calendar_base_runtime_with_host,
    use_calendar_context, use_calendar_shared_context, use_today_context,
};

pub(crate) fn parse_agent_range_arg<T, F>(
    args: &std::collections::BTreeMap<String, monoxus_dom_foundation::agent::SnapshotValue>,
    parse: F,
    kind_label: &str,
) -> Result<(Option<T>, Option<T>), String>
where
    F: Fn(&str) -> Option<T>,
{
    use monoxus_dom_foundation::agent::SnapshotValue;

    let parse_opt = |val: Option<&SnapshotValue>| -> Result<Option<T>, String> {
        match val {
            None | Some(SnapshotValue::Null) => Ok(None),
            Some(SnapshotValue::Text(raw)) => {
                let trimmed = raw.trim();
                if trimmed.is_empty() {
                    return Ok(None);
                }
                parse(trimmed)
                    .map(Some)
                    .ok_or_else(|| format!("invalid ISO {kind_label}: {raw}"))
            }
            Some(_) => Err(format!("expected ISO {kind_label} string or null")),
        }
    };

    if args.contains_key("start") || args.contains_key("end") {
        let start = parse_opt(args.get("start"))?;
        let end = parse_opt(args.get("end"))?;
        return Ok((start, end));
    }

    match args.get("value") {
        Some(SnapshotValue::Null) => Ok((None, None)),
        Some(SnapshotValue::Map(map)) => {
            let start = parse_opt(map.get("start"))?;
            let end = parse_opt(map.get("end"))?;
            Ok((start, end))
        }
        Some(SnapshotValue::Text(raw)) => {
            let trimmed = raw.trim();
            if let Some((s, e)) = trimmed.split_once("..").or_else(|| trimmed.split_once('/')) {
                let start = if s.trim().is_empty() {
                    None
                } else {
                    Some(parse(s.trim()).ok_or_else(|| format!("invalid ISO {kind_label}: {s}"))?)
                };
                let end = if e.trim().is_empty() {
                    None
                } else {
                    Some(parse(e.trim()).ok_or_else(|| format!("invalid ISO {kind_label}: {e}"))?)
                };
                Ok((start, end))
            } else {
                Err(format!(
                    "expected `start`/`end` or range string for {kind_label}"
                ))
            }
        }
        _ => Err(format!(
            "missing range arguments (`start`/`end` or `value`) for {kind_label}"
        )),
    }
}

pub(crate) fn range_snapshot_value(
    start: Option<String>,
    end: Option<String>,
) -> monoxus_dom_foundation::agent::SnapshotValue {
    use monoxus_dom_foundation::agent::SnapshotValue;
    let mut map = std::collections::BTreeMap::new();
    map.insert(
        String::from("start"),
        start
            .map(SnapshotValue::Text)
            .unwrap_or(SnapshotValue::Null),
    );
    map.insert(
        String::from("end"),
        end.map(SnapshotValue::Text).unwrap_or(SnapshotValue::Null),
    );
    SnapshotValue::Map(map)
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn use_calendar_base_runtime(
    kind: CalendarKind,
    rels: CalendarRelationships,
    dom_root_id: String,
    config: CalendarConfig,
    placeholder_prop: Option<CalendarDate>,
    default_placeholder: Option<CalendarDate>,
    initial_default_from_value: Option<CalendarDate>,
    pinned_today: Option<CalendarDate>,
    initial_focus: bool,
    is_date_disabled: Option<Callback<CalendarDate, bool>>,
    is_date_unavailable: Option<Callback<CalendarDate, bool>>,
    on_placeholder_change: Option<EventHandler<CalendarDate>>,
    on_placeholder_change_details: Option<EventHandler<ChangeEvent<CalendarDate>>>,
) -> CalendarBaseRuntime {
    use_calendar_base_runtime_with_host(
        kind,
        rels,
        dom_root_id,
        config,
        placeholder_prop,
        default_placeholder,
        initial_default_from_value,
        pinned_today,
        initial_focus,
        is_date_disabled,
        is_date_unavailable,
        on_placeholder_change,
        on_placeholder_change_details,
        dom_host(),
    )
}

#[cfg(test)]
mod tests {
    use std::{
        cell::RefCell,
        future::Future,
        pin::Pin,
        rc::Rc,
        task::{Context, Waker},
    };

    use super::*;
    use monoxus_dom_foundation::foundation::{
            date_time::{CalendarLocale, CalendarNavKey, DateValue},
            overlay::{active_overlay_layers_snapshot, unregister_active_overlay_layer},
        };
use crate::{
    calendar::{
            CalendarSnapshot,
            components::{
                CalendarCell, CalendarDay, CalendarGrid, CalendarGridBody, CalendarGridRow,
                CalendarRoot,
            },
        },
    date_picker::{
            DatePickerCalendar, DatePickerCell, DatePickerContentStatic, DatePickerDay,
            DatePickerGrid, DatePickerGridBody, DatePickerGridRow, DatePickerRoot,
            DatePickerTrigger,
        },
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

    fn d(y: i32, m: u8, day: u8) -> CalendarDate {
        CalendarDate::new(y, m, day).expect("valid test date")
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

    fn clear_active_overlay_stack() {
        for layer_id in active_overlay_layers_snapshot() {
            unregister_active_overlay_layer(&layer_id);
        }
    }

    #[component]
    fn CaptureCalendarRuntime(slot: Slot<CalendarRuntime>) -> Element {
        let ctx = use_calendar_context();
        slot.set(ctx.runtime.clone());
        rsx! {}
    }

    #[test]
    fn d1_day_id_override_token_guards_stale_drop_and_allows_matching_cleanup() {
        #[component]
        fn Host(rt_slot: Slot<CalendarRuntime>) -> Element {
            rsx! {
                CalendarRoot {
                    id: "d1-unit-cal",
                    locale: CalendarLocale::EnUs,
                    default_placeholder: d(2024, 1, 15),
                    CaptureCalendarRuntime { slot: rt_slot }
                }
            }
        }

        let rt_slot = Slot::new();
        let mut dom = VirtualDom::new_with_props(
            Host,
            HostProps {
                rt_slot: rt_slot.clone(),
            },
        );
        dom.rebuild_in_place();

        let rt = rt_slot.get().expect("calendar runtime captured");
        let feb1 = d(2024, 2, 1);

        let stale_row4_token = rt.base.alloc_day_id_token();
        let fresh_row0_token = rt.base.alloc_day_id_token();
        assert_eq!(stale_row4_token, 1);
        assert_eq!(fresh_row0_token, 2);

        // Stale row-4 mounts first, then new month row-0 mounts the same (0, feb1) before row-4 drops.
        rt.base
            .register_day_id(0, feb1, stale_row4_token, String::from("row4-feb1"));
        assert_eq!(rt.base.resolve_day_id(0, feb1), "row4-feb1");

        rt.base
            .register_day_id(0, feb1, fresh_row0_token, String::from("row0-feb1"));
        assert_eq!(rt.base.resolve_day_id(0, feb1), "row0-feb1");

        // Stale row-4 drop must not remove row-0's newer registration.
        rt.base.unregister_day_id(0, feb1, stale_row4_token);
        assert_eq!(rt.base.resolve_day_id(0, feb1), "row0-feb1");

        // Matching owner token removes the override and restores the default relationship ID.
        rt.base.unregister_day_id(0, feb1, fresh_row0_token);
        assert_eq!(rt.base.resolve_day_id(0, feb1), rt.base.rels.day_id(0, feb1));
    }

    #[test]
    fn d2_controlled_placeholder_pending_focus_waits_for_target_month_and_resolves_day_id() {
        #[component]
        fn ControlledHost(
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
                    id: "d2-unit-cal",
                    locale: CalendarLocale::EnUs,
                    placeholder: Some(placeholder()),
                    on_placeholder_change: move |next: CalendarDate| {
                        requested_cb.set(next);
                    },
                    render_children: move |snap: CalendarSnapshot| {
                        let rt_for_probe = rt_render.clone();
                        rsx! {
                            CaptureCalendarRuntime { slot: rt_for_probe }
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
                                                            id: "d2-day-{m_idx}-{date}",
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
            ControlledHost,
            ControlledHostProps {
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

        // Frame 1: ArrowRight crosses Jan 31 -> Feb 1, requesting controlled placeholder update.
        let nav_target = dom.in_scope(ScopeId::APP, || {
            rt.base.handle_nav_key_target(jan31, CalendarNavKey::Right)
        });
        assert_eq!(nav_target, Some(feb1));
        assert_eq!(requested_slot.get(), Some(feb1));

        // Flush effects BEFORE parent commits the controlled placeholder update.
        // `months` still shows January 2024, so `pending_focus_target` must stay intact.
        flush_vdom(&mut dom);
        let month_before_commit = dom.in_scope(ScopeId::APP, || rt.base.months.peek()[0].value.month);
        assert_eq!(month_before_commit, 1);
        assert_eq!(*rt.base.pending_focus_target.borrow(), Some(feb1));

        // Frame 2: Parent commits controlled placeholder to Feb 1; months rebuilds to Feb 2024,
        // row-0 mounts before stale row-4 drops (D1), and pending_focus_target is consumed (D2).
        let mut ph_sig = ph_slot.get().expect("placeholder signal captured");
        dom.in_scope(ScopeId::APP, || ph_sig.set(feb1));
        flush_vdom(&mut dom);

        let month_after_commit = dom.in_scope(ScopeId::APP, || rt.base.months.peek()[0].value.month);
        assert_eq!(month_after_commit, 2);
        assert_eq!(*rt.base.pending_focus_target.borrow(), None);
        assert_eq!(rt.base.resolve_day_id(0, feb1), "d2-day-0-2024-02-01");
    }

    #[test]
    fn d2_date_picker_controlled_calendar_month_crossing_consumes_pending_focus_and_resolves_day_id()
    {
        clear_active_overlay_stack();

        #[component]
        fn DatePickerHost(rt_slot: Slot<CalendarRuntime>) -> Element {
            let rt_render = rt_slot.clone();
            rsx! {
                DatePickerRoot {
                    id: "d2-dp-unit",
                    locale: CalendarLocale::EnUs,
                    default_placeholder: DateValue::Date(d(2024, 1, 31)),
                    default_open: true,
                    DatePickerTrigger { "Open" }
                    DatePickerContentStatic {
                        DatePickerCalendar {
                            render_children: move |snap: CalendarSnapshot| {
                                let rt_for_probe = rt_render.clone();
                                rsx! {
                                    CaptureCalendarRuntime { slot: rt_for_probe }
                                    for (m_idx, month) in snap.months.iter().enumerate() {
                                        DatePickerGrid {
                                            key: "{m_idx}",
                                            month_idx: Some(m_idx),
                                            DatePickerGridBody {
                                                for (r_idx, week) in month.weeks.iter().enumerate() {
                                                    DatePickerGridRow {
                                                        key: "{r_idx}",
                                                        for date in week.iter().copied() {
                                                            DatePickerCell {
                                                                key: "{date}",
                                                                date,
                                                                month: month.value,
                                                                DatePickerDay {
                                                                    id: "dp-d2-day-{m_idx}-{date}",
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
            }
        }

        let rt_slot = Slot::new();
        let mut dom = VirtualDom::new_with_props(
            DatePickerHost,
            DatePickerHostProps {
                rt_slot: rt_slot.clone(),
            },
        );
        dom.rebuild_in_place();
        flush_vdom(&mut dom);

        let mut rt = rt_slot.get().expect("date picker calendar runtime captured");
        let jan31 = d(2024, 1, 31);
        let feb1 = d(2024, 2, 1);

        let nav_target = dom.in_scope(ScopeId::APP, || {
            rt.base.handle_nav_key_target(jan31, CalendarNavKey::Right)
        });
        assert_eq!(nav_target, Some(feb1));
        let month_before_flush = dom.in_scope(ScopeId::APP, || rt.base.months.peek()[0].value.month);
        assert_eq!(month_before_flush, 1);
        assert_eq!(*rt.base.pending_focus_target.borrow(), Some(feb1));

        flush_vdom(&mut dom);

        let month_after_flush = dom.in_scope(ScopeId::APP, || rt.base.months.peek()[0].value.month);
        assert_eq!(month_after_flush, 2);
        assert_eq!(*rt.base.pending_focus_target.borrow(), None);
        assert_eq!(rt.base.resolve_day_id(0, feb1), "dp-d2-day-0-2024-02-01");

        drop(dom);
        clear_active_overlay_stack();
    }
}
