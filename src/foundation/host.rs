//! DOM lane host capability adapter (`DomHostAdapter`) implementing
//! `monoxus-core`'s orthogonal [`FocusHost`], [`ClockHost`], and [`AnnounceHost`] traits.

use std::cell::Cell;
use std::rc::{Rc, Weak};
use std::time::Duration;

use oxidase::dom::FocusOptions;

pub use monoxus_core::host::*;

/// Dedicated lane identifier for the outer DOM (`monoxus`) lane.
pub const DOM_LANE_ID: u64 = 1;

struct DomTimerGuard {
    armed: Rc<Cell<bool>>,
    task: Option<dioxus::core::Task>,
    runtime: Weak<dioxus::core::Runtime>,
}

impl Drop for DomTimerGuard {
    fn drop(&mut self) {
        self.armed.set(false);
        if let Some(task) = self.task.take() {
            if dioxus::core::Runtime::try_current().is_some() {
                task.cancel();
            } else if let Some(rt) = self.runtime.upgrade() {
                rt.in_scope(dioxus::core::ScopeId::ROOT, || task.cancel());
            }
        }
    }
}

/// Zero-sized DOM lane adapter implementing [`FocusHost`], [`ClockHost`], and [`AnnounceHost`].
pub struct DomHostAdapter;

impl FocusHost for DomHostAdapter {
    fn focus_by_id(&self, id: &str, request: FocusRequest) {
        crate::foundation::browser::focus::focus_element_sync_or_defer(
            id,
            FocusOptions::new(request.prevent_scroll),
        );
    }

    fn query_descendant_order(
        &self,
        root_id: &str,
        candidate_ids: &[&str],
    ) -> Option<Vec<String>> {
        crate::foundation::browser::floating_measure::query_descendant_order(
            root_id,
            candidate_ids,
        )
        .ok()
    }

    fn is_focus_within(&self, id: &str) -> bool {
        crate::foundation::browser::focus::is_focus_within_element(id)
    }
}

impl ClockHost for DomHostAdapter {
    fn now_ms(&self) -> Option<u64> {
        Some(oxidase::time::monotonic_now_ms().max(0.0) as u64)
    }

    fn local_today_ymd(&self) -> (i32, u8, u8) {
        oxidase::time::local_today_ymd()
    }

    fn set_timeout(
        &self,
        delay_ms: u64,
        on_fire: Rc<dyn Fn()>,
    ) -> Option<HostTimerGuard> {
        let runtime = dioxus::core::Runtime::try_current()?;
        let scope_id = runtime.try_current_scope_id();
        let runtime_weak = Rc::downgrade(&runtime);
        let armed = Rc::new(Cell::new(true));
        let armed_for_task = Rc::clone(&armed);

        let task = crate::foundation::browser::spawn_root_task(async move {
            futures_timer::Delay::new(Duration::from_millis(delay_ms)).await;
            if !armed_for_task.get() {
                return;
            }
            armed_for_task.set(false);
            if let Some(scope) = scope_id {
                runtime.in_scope(scope, || on_fire());
            } else {
                on_fire();
            }
        });

        Some(HostTimerGuard::new(DomTimerGuard {
            armed,
            task: Some(task),
            runtime: runtime_weak,
        }))
    }
}

impl AnnounceHost for DomHostAdapter {
    fn announce_polite(&self, text: &str) {
        crate::foundation::browser::announce::dispatch_dom_announce_polite(text);
    }
}

/// Static DOM host adapter singleton.
pub static DOM_HOST_ADAPTER: DomHostAdapter = DomHostAdapter;

/// Default [`HostHandle`] for the outer DOM (`monoxus`) lane.
pub const DOM_HOST: HostHandle = HostHandle::new(
    DOM_LANE_ID,
    &DOM_HOST_ADAPTER,
    &DOM_HOST_ADAPTER,
    &DOM_HOST_ADAPTER,
);

/// Resolves the active [`MonoxusHostContext`] or falls back to [`DOM_HOST`].
#[inline]
pub fn dom_host() -> HostHandle {
    monoxus_core::host::use_monoxus_host_or(DOM_HOST)
}

#[cfg(test)]
mod tests {
    use std::cell::{Cell, RefCell};
    use std::rc::Rc;

    use dioxus::prelude::*;

    use super::{ClockHost, DOM_HOST, DOM_HOST_ADAPTER, DOM_LANE_ID, dom_host};

    #[test]
    fn dom_host_exposes_lane_id_and_clock_without_runtime() {
        assert_eq!(DOM_HOST.lane_id(), DOM_LANE_ID);
        assert_eq!(dom_host(), DOM_HOST);
        assert!(DOM_HOST_ADAPTER.now_ms().is_some());
        let (year, month, day) = DOM_HOST_ADAPTER.local_today_ymd();
        assert!(year >= 1970);
        assert!((1..=12).contains(&month));
        assert!((1..=31).contains(&day));
        assert!(
            DOM_HOST_ADAPTER
                .set_timeout(10, Rc::new(|| {}))
                .is_none()
        );
    }

    #[test]
    fn fm_a1_dom_clock_host_timer_guard_cancels_task_on_drop() {
        let fired = Rc::new(Cell::new(0usize));
        let guard_slot: Rc<RefCell<Option<super::HostTimerGuard>>> =
            Rc::new(RefCell::new(None));

        let fired_probe = Rc::clone(&fired);
        let slot_probe = Rc::clone(&guard_slot);
        let mut dom = VirtualDom::new_with_props(
            move |()| {
                let f = Rc::clone(&fired_probe);
                let slot = Rc::clone(&slot_probe);
                use_hook(move || {
                    let guard =
                        DOM_HOST_ADAPTER.set_timeout(1, Rc::new(move || f.set(f.get() + 1)));
                    *slot.borrow_mut() = guard;
                });
                rsx! { div {} }
            },
            (),
        );
        dom.rebuild_in_place();
        assert!(guard_slot.borrow().is_some());

        // Drop guard immediately before the timer fires -> armed=false + Task::cancel().
        drop(guard_slot.borrow_mut().take());
        std::thread::sleep(std::time::Duration::from_millis(15));
        dom.render_immediate(&mut dioxus::core::NoOpMutations);
        assert_eq!(fired.get(), 0);
    }
}
