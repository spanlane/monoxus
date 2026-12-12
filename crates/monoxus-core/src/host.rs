//! Orthogonal host capability traits, RAII timer guard, and dual-lane-safe
//! [`HostHandle`] / [`MonoxusHostContext`] plumbing.

use std::any::Any;
use std::fmt;
use std::rc::Rc;
use std::sync::atomic::{AtomicU64, Ordering};

use dioxus::prelude::{try_consume_context, use_context_provider};

/// Lane ID reserved for [`NOOP_HOST`] (headless tests and fallback contexts).
pub const NOOP_LANE_ID: u64 = 0;

static NEXT_HOST_LANE_ID: AtomicU64 = AtomicU64::new(1024);

/// Allocates a globally unique lane identifier for custom or test [`HostHandle`] instances.
pub fn next_host_lane_id() -> u64 {
    NEXT_HOST_LANE_ID.fetch_add(1, Ordering::Relaxed)
}

/// Originating modality of a programmatic focus request.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum FocusOrigin {
    Keyboard,
    Programmatic,
}

/// Focus request payload propagating both modality (`origin`) and scroll suppression
/// (`prevent_scroll`) across host lanes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct FocusRequest {
    pub origin: FocusOrigin,
    pub prevent_scroll: bool,
}

impl FocusRequest {
    pub const fn keyboard() -> Self {
        Self {
            origin: FocusOrigin::Keyboard,
            prevent_scroll: false,
        }
    }

    pub const fn programmatic() -> Self {
        Self {
            origin: FocusOrigin::Programmatic,
            prevent_scroll: false,
        }
    }

    pub const fn with_prevent_scroll(mut self, prevent_scroll: bool) -> Self {
        self.prevent_scroll = prevent_scroll;
        self
    }
}

/// Opaque RAII handle cancelling the underlying host timer on `Drop`.
pub struct HostTimerGuard(#[allow(dead_code)] Box<dyn Any>);

impl HostTimerGuard {
    pub fn new<T: 'static>(guard: T) -> Self {
        Self(Box::new(guard))
    }
}

impl fmt::Debug for HostTimerGuard {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("HostTimerGuard(..)")
    }
}

/// Orthogonal focus capability implemented by each host lane.
pub trait FocusHost {
    fn focus_by_id(&self, id: &str, request: FocusRequest);

    fn query_descendant_order(
        &self,
        root_id: &str,
        candidate_ids: &[&str],
    ) -> Option<Vec<String>>;

    fn is_focus_within(&self, id: &str) -> bool;
}

/// Orthogonal clock and timer capability implemented by each host lane.
pub trait ClockHost {
    fn now_ms(&self) -> Option<u64>;

    fn local_today_ymd(&self) -> (i32, u8, u8);

    fn set_timeout(
        &self,
        delay_ms: u64,
        on_fire: Rc<dyn Fn()>,
    ) -> Option<HostTimerGuard>;
}

/// Orthogonal polite live-region announcement capability implemented by each host lane.
pub trait AnnounceHost {
    fn announce_polite(&self, text: &str);
}

/// Zero-allocation `Copy` bundle of a lane's orthogonal host capabilities plus its
/// isolation `lane_id`.
#[derive(Clone, Copy)]
pub struct HostHandle {
    lane_id: u64,
    focus: &'static dyn FocusHost,
    clock: &'static dyn ClockHost,
    announce: &'static dyn AnnounceHost,
}

impl HostHandle {
    pub const fn new(
        lane_id: u64,
        focus: &'static dyn FocusHost,
        clock: &'static dyn ClockHost,
        announce: &'static dyn AnnounceHost,
    ) -> Self {
        Self {
            lane_id,
            focus,
            clock,
            announce,
        }
    }

    #[inline]
    pub const fn lane_id(&self) -> u64 {
        self.lane_id
    }

    #[inline]
    pub const fn focus(&self) -> &'static dyn FocusHost {
        self.focus
    }

    #[inline]
    pub const fn clock(&self) -> &'static dyn ClockHost {
        self.clock
    }

    #[inline]
    pub const fn announce(&self) -> &'static dyn AnnounceHost {
        self.announce
    }
}

impl PartialEq for HostHandle {
    fn eq(&self, other: &Self) -> bool {
        self.lane_id == other.lane_id
            && core::ptr::addr_eq(self.focus, other.focus)
            && core::ptr::addr_eq(self.clock, other.clock)
            && core::ptr::addr_eq(self.announce, other.announce)
    }
}

impl Eq for HostHandle {}

impl fmt::Debug for HostHandle {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("HostHandle")
            .field("lane_id", &self.lane_id)
            .finish()
    }
}

/// Headless no-op host adapter used by [`NOOP_HOST`].
pub struct NoopHost;

impl FocusHost for NoopHost {
    fn focus_by_id(&self, _id: &str, _request: FocusRequest) {}

    fn query_descendant_order(
        &self,
        _root_id: &str,
        _candidate_ids: &[&str],
    ) -> Option<Vec<String>> {
        None
    }

    fn is_focus_within(&self, _id: &str) -> bool {
        false
    }
}

impl ClockHost for NoopHost {
    fn now_ms(&self) -> Option<u64> {
        None
    }

    fn local_today_ymd(&self) -> (i32, u8, u8) {
        (2026, 1, 1)
    }

    fn set_timeout(
        &self,
        _delay_ms: u64,
        _on_fire: Rc<dyn Fn()>,
    ) -> Option<HostTimerGuard> {
        None
    }
}

impl AnnounceHost for NoopHost {
    fn announce_polite(&self, _text: &str) {}
}

static NOOP_HOST_IMPL: NoopHost = NoopHost;

/// Default headless fallback [`HostHandle`] performing no host side effects.
pub const NOOP_HOST: HostHandle = HostHandle::new(
    NOOP_LANE_ID,
    &NOOP_HOST_IMPL,
    &NOOP_HOST_IMPL,
    &NOOP_HOST_IMPL,
);

/// Dioxus context carrying the active lane [`HostHandle`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MonoxusHostContext(pub HostHandle);

/// Provides `host` as [`MonoxusHostContext`] to descendant components.
pub fn provide_monoxus_host(host: HostHandle) -> MonoxusHostContext {
    use_context_provider(|| MonoxusHostContext(host))
}

/// Fallibly consumes [`MonoxusHostContext`] when executing inside an active Dioxus
/// component scope. Returns `None` safely outside a runtime or when unprovided.
pub fn try_consume_monoxus_host() -> Option<HostHandle> {
    let rt = dioxus::core::Runtime::try_current()?;
    let _scope = rt.try_current_scope_id()?;
    try_consume_context::<MonoxusHostContext>().map(|ctx| ctx.0)
}

/// Resolves the enclosing [`MonoxusHostContext`], falling back to `fallback` when none
/// is mounted in the active `VirtualDom`.
pub fn use_monoxus_host_or(fallback: HostHandle) -> HostHandle {
    try_consume_monoxus_host().unwrap_or(fallback)
}

#[cfg(test)]
mod tests {
    use std::cell::{Cell, RefCell};
    use std::rc::Rc;

    use dioxus::prelude::*;

    use super::{
        ClockHost, FocusOrigin, FocusRequest, HostHandle, HostTimerGuard, NOOP_HOST, NOOP_LANE_ID,
        next_host_lane_id, provide_monoxus_host, try_consume_monoxus_host, use_monoxus_host_or,
    };

    #[test]
    fn focus_request_const_builders_preserve_origin_and_prevent_scroll() {
        let kb = FocusRequest::keyboard();
        assert_eq!(kb.origin, FocusOrigin::Keyboard);
        assert!(!kb.prevent_scroll);

        let kb_no_scroll = kb.with_prevent_scroll(true);
        assert_eq!(kb_no_scroll.origin, FocusOrigin::Keyboard);
        assert!(kb_no_scroll.prevent_scroll);

        let prog = FocusRequest::programmatic().with_prevent_scroll(true);
        assert_eq!(prog.origin, FocusOrigin::Programmatic);
        assert!(prog.prevent_scroll);
    }

    #[test]
    fn noop_host_and_context_lookup_are_safe_outside_runtime() {
        assert_eq!(NOOP_HOST.lane_id(), NOOP_LANE_ID);
        assert_eq!(try_consume_monoxus_host(), None);
        assert_eq!(use_monoxus_host_or(NOOP_HOST), NOOP_HOST);
        assert_eq!(NOOP_HOST.clock().now_ms(), None);
        assert_eq!(NOOP_HOST.clock().local_today_ymd(), (2026, 1, 1));
        assert!(
            NOOP_HOST
                .clock()
                .set_timeout(10, Rc::new(|| {}))
                .is_none()
        );
        assert!(!NOOP_HOST.focus().is_focus_within("any"));
        assert_eq!(NOOP_HOST.focus().query_descendant_order("root", &["a"]), None);
        NOOP_HOST.focus().focus_by_id("a", FocusRequest::keyboard());
        NOOP_HOST.announce().announce_polite("noop");
    }

    #[test]
    fn fm_a1_dropping_host_timer_guard_cancels_pending_timer_and_rapid_reschedule() {
        struct PendingEntry {
            armed: Rc<Cell<bool>>,
            on_fire: Rc<dyn Fn()>,
        }

        struct MockClockGuard {
            armed: Rc<Cell<bool>>,
        }

        impl Drop for MockClockGuard {
            fn drop(&mut self) {
                self.armed.set(false);
            }
        }

        thread_local! {
            static QUEUE: RefCell<Vec<PendingEntry>> = const { RefCell::new(Vec::new()) };
        }

        struct QueueClock;

        impl ClockHost for QueueClock {
            fn now_ms(&self) -> Option<u64> {
                Some(100)
            }

            fn local_today_ymd(&self) -> (i32, u8, u8) {
                (2026, 12, 12)
            }

            fn set_timeout(
                &self,
                _delay_ms: u64,
                on_fire: Rc<dyn Fn()>,
            ) -> Option<HostTimerGuard> {
                let armed = Rc::new(Cell::new(true));
                QUEUE.with(|q| {
                    q.borrow_mut().push(PendingEntry {
                        armed: Rc::clone(&armed),
                        on_fire,
                    });
                });
                Some(HostTimerGuard::new(MockClockGuard { armed }))
            }
        }

        static CLOCK: QueueClock = QueueClock;

        let flush_queue = || {
            let entries: Vec<PendingEntry> = QUEUE.with(|q| std::mem::take(&mut *q.borrow_mut()));
            for entry in entries {
                if entry.armed.get() {
                    (entry.on_fire)();
                }
            }
        };

        // 1. Dropping guard cancels before fire.
        let fired = Rc::new(Cell::new(0usize));
        {
            let fired_c = Rc::clone(&fired);
            let _guard = CLOCK.set_timeout(50, Rc::new(move || fired_c.set(fired_c.get() + 1)));
        }
        flush_queue();
        assert_eq!(fired.get(), 0, "dropped HostTimerGuard must cancel timer");

        // 2. Rapid re-schedule replacing prior guard cancels prior timer and fires only latest.
        let last_seen = Rc::new(Cell::new(0usize));
        let mut active_guard: Option<HostTimerGuard> = None;
        for seq in 1..=3usize {
            let slot = Rc::clone(&last_seen);
            let count = Rc::clone(&fired);
            active_guard = CLOCK.set_timeout(
                50,
                Rc::new(move || {
                    count.set(count.get() + 1);
                    slot.set(seq);
                }),
            );
        }
        flush_queue();
        assert_eq!(fired.get(), 1, "only latest scheduled timer may fire");
        assert_eq!(last_seen.get(), 3);
        drop(active_guard);
    }

    #[test]
    fn provide_and_consume_monoxus_host_context_isolates_lanes() {
        static ALT_HOST_IMPL: super::NoopHost = super::NoopHost;
        let lane_a = next_host_lane_id();
        let lane_b = next_host_lane_id();
        assert_ne!(lane_a, lane_b);

        let host_a = HostHandle::new(lane_a, &ALT_HOST_IMPL, &ALT_HOST_IMPL, &ALT_HOST_IMPL);
        let host_b = HostHandle::new(lane_b, &ALT_HOST_IMPL, &ALT_HOST_IMPL, &ALT_HOST_IMPL);

        let observed: Rc<RefCell<Vec<u64>>> = Rc::new(RefCell::new(Vec::new()));

        #[component]
        fn Probe(fallback: HostHandle, observed: Rc<RefCell<Vec<u64>>>) -> Element {
            let resolved = use_monoxus_host_or(fallback);
            observed.borrow_mut().push(resolved.lane_id());
            rsx! { div {} }
        }

        #[component]
        fn Root(
            host_a: HostHandle,
            host_b: HostHandle,
            observed: Rc<RefCell<Vec<u64>>>,
        ) -> Element {
            provide_monoxus_host(host_a);
            rsx! {
                Probe { fallback: host_b, observed }
            }
        }

        let mut dom = VirtualDom::new_with_props(
            Root,
            RootProps {
                host_a,
                host_b,
                observed: Rc::clone(&observed),
            },
        );
        dom.rebuild_in_place();

        assert_eq!(*observed.borrow(), vec![lane_a]);
    }
}
