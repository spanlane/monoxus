//! Dev-only diagnostic reporting, capture guards, and lane-partitioned
//! controlled-refusal tracking (`S2-LD-05`, `FM-A2`).
//!
//! All public types and functions remain available in release builds so
//! callsites require no `#[cfg(debug_assertions)]` gating, while internal
//! storage and emission compile down to inline no-ops when `debug_assertions`
//! are disabled.

use std::time::Duration;

#[cfg(debug_assertions)]
use std::{
    cell::{Cell, RefCell},
    collections::HashMap,
    rc::Rc,
    sync::atomic::{AtomicU64, Ordering},
};

use crate::host::{HostHandle, NOOP_HOST};
#[cfg(debug_assertions)]
use crate::host::HostTimerGuard;

/// Default grace window before an unacknowledged controlled transition emits
/// [`DiagnosticKind::ControlledRefusal`].
pub const DEFAULT_CONTROLLED_REFUSAL_GRACE: Duration = Duration::from_millis(1000);

/// Categories of development-time diagnostics emitted by `monoxus`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum DiagnosticKind {
    ControlledRefusal,
    ControlledModeSwitch,
    ControlledAndDefaultProvided,
    DetachedHandleAction,
    TwoWayAndReadOnlyConflict,
    HandleOverlap,
    InvalidProp,
}

/// Structured development diagnostic payload.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DevDiagnostic {
    pub kind: DiagnosticKind,
    pub component: &'static str,
    pub instance_id: String,
    pub prop: &'static str,
    pub message: String,
}

#[cfg(debug_assertions)]
type SinkBuf = Rc<RefCell<Vec<DevDiagnostic>>>;

#[cfg(debug_assertions)]
struct PendingControlledCheck {
    epoch: u64,
    check: Box<dyn FnOnce()>,
    timer: Option<HostTimerGuard>,
}

/// Lane-partitioned map of pending controlled-refusal checks (`lane_id -> (key -> entry)`).
#[cfg(debug_assertions)]
type PendingCheckByLaneMap = HashMap<u64, HashMap<u64, PendingControlledCheck>>;

#[cfg(debug_assertions)]
static NEXT_DIAG_INSTANCE_ID: AtomicU64 = AtomicU64::new(1);

#[cfg(debug_assertions)]
thread_local! {
    static CAPTURE_SINK: RefCell<Option<SinkBuf>> = const { RefCell::new(None) };
    static STRICT_MODE: Cell<bool> = const { Cell::new(false) };
    static REFUSAL_GRACE: Cell<Duration> = const { Cell::new(DEFAULT_CONTROLLED_REFUSAL_GRACE) };
    static PENDING_CHECKS: RefCell<PendingCheckByLaneMap> = RefCell::new(HashMap::new());
}

/// RAII guard that captures emitted [`DevDiagnostic`] values on the current
/// thread and restores the previous sink on drop.
pub struct DiagnosticCaptureGuard {
    #[cfg(debug_assertions)]
    buf: SinkBuf,
    #[cfg(debug_assertions)]
    previous: Option<SinkBuf>,
}

impl DiagnosticCaptureGuard {
    /// Returns a cloned snapshot of all diagnostics captured so far.
    #[inline]
    pub fn diagnostics(&self) -> Vec<DevDiagnostic> {
        #[cfg(debug_assertions)]
        {
            self.buf.borrow().clone()
        }
        #[cfg(not(debug_assertions))]
        {
            Vec::new()
        }
    }

    /// Drains and returns all diagnostics captured so far.
    #[inline]
    pub fn take(&self) -> Vec<DevDiagnostic> {
        #[cfg(debug_assertions)]
        {
            std::mem::take(&mut *self.buf.borrow_mut())
        }
        #[cfg(not(debug_assertions))]
        {
            Vec::new()
        }
    }
}

#[cfg(debug_assertions)]
impl Drop for DiagnosticCaptureGuard {
    fn drop(&mut self) {
        let prev = self.previous.take();
        let _ = CAPTURE_SINK.try_with(|slot| {
            *slot.borrow_mut() = prev;
        });
    }
}

/// Installs a thread-local diagnostic capture sink and returns an RAII guard
/// that restores the previous sink on drop.
#[inline]
pub fn capture_diagnostics() -> DiagnosticCaptureGuard {
    #[cfg(debug_assertions)]
    {
        let buf = Rc::new(RefCell::new(Vec::new()));
        let previous = CAPTURE_SINK.with(|slot| slot.borrow_mut().replace(Rc::clone(&buf)));
        DiagnosticCaptureGuard { buf, previous }
    }
    #[cfg(not(debug_assertions))]
    {
        DiagnosticCaptureGuard {}
    }
}

/// Enables or disables thread-local strict mode. When enabled in debug builds,
/// [`emit_diagnostic`] panics after recording/logging the diagnostic.
#[inline]
pub fn set_strict_mode(strict: bool) {
    #[cfg(debug_assertions)]
    {
        STRICT_MODE.with(|flag| flag.set(strict));
    }
    #[cfg(not(debug_assertions))]
    {
        let _ = strict;
    }
}

/// Returns whether thread-local strict mode is currently enabled.
#[inline]
pub fn is_strict_mode() -> bool {
    #[cfg(debug_assertions)]
    {
        STRICT_MODE.with(Cell::get)
    }
    #[cfg(not(debug_assertions))]
    {
        false
    }
}

/// Sets the thread-local controlled-refusal grace duration and returns the
/// previous duration.
#[inline]
pub fn with_controlled_refusal_grace(duration: Duration) -> Duration {
    #[cfg(debug_assertions)]
    {
        REFUSAL_GRACE.with(|cell| {
            let prev = cell.get();
            cell.set(duration);
            prev
        })
    }
    #[cfg(not(debug_assertions))]
    {
        let _ = duration;
        DEFAULT_CONTROLLED_REFUSAL_GRACE
    }
}

/// Returns the current thread-local controlled-refusal grace duration.
#[inline]
pub fn controlled_refusal_grace() -> Duration {
    #[cfg(debug_assertions)]
    {
        REFUSAL_GRACE.with(Cell::get)
    }
    #[cfg(not(debug_assertions))]
    {
        DEFAULT_CONTROLLED_REFUSAL_GRACE
    }
}

/// Synchronously evaluates and drains all pending controlled-refusal checks
/// registered under `lane_id` on the current thread, without touching other lanes
/// (`FM-A2`).
///
/// Drops each entry's [`HostTimerGuard`] strictly before invoking `check()` and
/// releases the `PENDING_CHECKS` borrow before executing any callback so re-entrant
/// registrations/flushes never panic.
#[inline]
pub fn flush_pending_controlled_checks_for_lane(lane_id: u64) {
    #[cfg(debug_assertions)]
    {
        let entries: Vec<PendingControlledCheck> = PENDING_CHECKS.with(|lanes| {
            let mut lanes = lanes.borrow_mut();
            lanes
                .remove(&lane_id)
                .map(|mut map| map.drain().map(|(_, entry)| entry).collect())
                .unwrap_or_default()
        });
        for entry in entries {
            let PendingControlledCheck { check, timer, .. } = entry;
            drop(timer);
            check();
        }
    }
    #[cfg(not(debug_assertions))]
    {
        let _ = lane_id;
    }
}

/// Synchronously evaluates and drains all pending controlled-refusal checks across
/// all lanes on the current thread. Intended for deterministic headless `VirtualDom`
/// tests.
#[inline]
pub fn flush_pending_controlled_checks() {
    #[cfg(debug_assertions)]
    {
        let entries: Vec<PendingControlledCheck> = PENDING_CHECKS.with(|lanes| {
            let mut lanes = lanes.borrow_mut();
            let mut drained = Vec::new();
            for (_, mut lane_map) in lanes.drain() {
                drained.extend(lane_map.drain().map(|(_, entry)| entry));
            }
            drained
        });
        for entry in entries {
            let PendingControlledCheck { check, timer, .. } = entry;
            drop(timer);
            check();
        }
    }
}

/// Emits a development diagnostic to the active thread-local capture sink (if
/// installed) or logs it to stderr on non-WASM hosts. Panics when strict mode
/// is active. Compiles to an empty inline no-op in release builds.
#[inline]
pub fn emit_diagnostic(diag: DevDiagnostic) {
    #[cfg(debug_assertions)]
    {
        let captured = CAPTURE_SINK.with(|slot| {
            if let Some(buf) = slot.borrow().as_ref() {
                buf.borrow_mut().push(diag.clone());
                true
            } else {
                false
            }
        });

        if !captured {
            #[cfg(not(target_arch = "wasm32"))]
            {
                eprintln!(
                    "[monoxus {:?}] <{}#{}> ({}): {}",
                    diag.kind, diag.component, diag.instance_id, diag.prop, diag.message
                );
            }
        }

        if STRICT_MODE.with(Cell::get) {
            panic!(
                "[monoxus strict {:?}] <{}#{}> ({}): {}",
                diag.kind, diag.component, diag.instance_id, diag.prop, diag.message
            );
        }
    }
    #[cfg(not(debug_assertions))]
    {
        let _ = diag;
    }
}

/// Emits [`DiagnosticKind::DetachedHandleAction`] when a handle verb is called
/// before the handle has ever attached to a mounted root.
#[inline]
pub fn warn_detached_handle_action(component: &'static str, verb: &'static str) {
    #[cfg(debug_assertions)]
    {
        emit_diagnostic(DevDiagnostic {
            kind: DiagnosticKind::DetachedHandleAction,
            component,
            instance_id: String::new(),
            prop: verb,
            message: format!(
                "{component} handle.{verb}() was called before attaching to a mounted root."
            ),
        });
    }
    #[cfg(not(debug_assertions))]
    {
        let _ = (component, verb);
    }
}

/// Emits [`DiagnosticKind::HandleOverlap`] when multiple roots attach to the
/// same overlay handle simultaneously.
#[inline]
pub fn warn_handle_overlap(component: &'static str) {
    #[cfg(debug_assertions)]
    {
        emit_diagnostic(DevDiagnostic {
            kind: DiagnosticKind::HandleOverlap,
            component,
            instance_id: String::new(),
            prop: "handle",
            message: format!(
                "Multiple {component} roots are attached to the same handle simultaneously."
            ),
        });
    }
    #[cfg(not(debug_assertions))]
    {
        let _ = component;
    }
}

/// Emits [`DiagnosticKind::InvalidProp`] for invalid or out-of-range component
/// prop values.
#[inline]
pub fn warn_invalid_prop(component: &'static str, prop: &'static str, message: impl Into<String>) {
    #[cfg(debug_assertions)]
    {
        emit_diagnostic(DevDiagnostic {
            kind: DiagnosticKind::InvalidProp,
            component,
            instance_id: String::new(),
            prop,
            message: message.into(),
        });
    }
    #[cfg(not(debug_assertions))]
    {
        let _ = (component, prop, message);
    }
}

/// Allocates a unique diagnostic instance key.
#[inline]
pub fn next_diagnostic_instance_id() -> u64 {
    #[cfg(debug_assertions)]
    {
        NEXT_DIAG_INSTANCE_ID.fetch_add(1, Ordering::Relaxed)
    }
    #[cfg(not(debug_assertions))]
    {
        0
    }
}

/// Registers a pending controlled-refusal check under `host.lane_id()`, scheduling
/// its grace timeout through `host.clock().set_timeout(...)`.
#[inline]
pub fn register_pending_controlled_check_with_host(
    host: HostHandle,
    key: u64,
    epoch: u64,
    check: Box<dyn FnOnce()>,
) {
    #[cfg(debug_assertions)]
    {
        let lane_id = host.lane_id();
        let grace_ms = REFUSAL_GRACE
            .with(Cell::get)
            .as_millis()
            .min(u64::MAX as u128) as u64;
        let timer = host.clock().set_timeout(
            grace_ms,
            Rc::new(move || {
                run_pending_controlled_check_for_lane(lane_id, key, epoch);
            }),
        );

        let replaced = PENDING_CHECKS.with(|lanes| {
            lanes.borrow_mut().entry(lane_id).or_default().insert(
                key,
                PendingControlledCheck {
                    epoch,
                    check,
                    timer,
                },
            )
        });
        drop(replaced);
    }
    #[cfg(not(debug_assertions))]
    {
        let _ = (host, key, epoch, check);
    }
}

/// Registers a pending controlled-refusal check using [`NOOP_HOST`].
#[inline]
pub fn register_pending_controlled_check(key: u64, epoch: u64, check: Box<dyn FnOnce()>) {
    register_pending_controlled_check_with_host(NOOP_HOST, key, epoch, check);
}

/// Cancels a pending controlled-refusal check for `lane_id` and `key`, dropping its
/// [`HostTimerGuard`] outside any `PENDING_CHECKS` borrow.
#[inline]
pub fn cancel_pending_controlled_check_for_lane(lane_id: u64, key: u64) {
    #[cfg(debug_assertions)]
    {
        let removed = PENDING_CHECKS
            .try_with(|lanes| {
                let mut lanes = lanes.borrow_mut();
                let removed = lanes.get_mut(&lane_id).and_then(|map| map.remove(&key));
                if lanes.get(&lane_id).is_some_and(HashMap::is_empty) {
                    lanes.remove(&lane_id);
                }
                removed
            })
            .ok()
            .flatten();
        drop(removed);
    }
    #[cfg(not(debug_assertions))]
    {
        let _ = (lane_id, key);
    }
}

/// Cancels a pending controlled-refusal check across any lane containing `key`.
#[inline]
pub fn cancel_pending_controlled_check(key: u64) {
    #[cfg(debug_assertions)]
    {
        let removed: Vec<PendingControlledCheck> = PENDING_CHECKS
            .try_with(|lanes| {
                let mut lanes = lanes.borrow_mut();
                let mut out = Vec::new();
                for lane_map in lanes.values_mut() {
                    if let Some(entry) = lane_map.remove(&key) {
                        out.push(entry);
                    }
                }
                lanes.retain(|_, map| !map.is_empty());
                out
            })
            .ok()
            .unwrap_or_default();
        drop(removed);
    }
    #[cfg(not(debug_assertions))]
    {
        let _ = key;
    }
}

#[cfg(debug_assertions)]
fn run_pending_controlled_check_for_lane(lane_id: u64, key: u64, expected_epoch: u64) {
    let entry = PENDING_CHECKS
        .try_with(|lanes| {
            let mut lanes = lanes.borrow_mut();
            let entry = lanes.get_mut(&lane_id).and_then(|map| {
                let matches = map
                    .get(&key)
                    .is_some_and(|entry| entry.epoch == expected_epoch);
                if matches { map.remove(&key) } else { None }
            });
            if lanes.get(&lane_id).is_some_and(HashMap::is_empty) {
                lanes.remove(&lane_id);
            }
            entry
        })
        .ok()
        .flatten();

    if let Some(PendingControlledCheck { check, timer, .. }) = entry {
        // Strictly drop HostTimerGuard before invoking check() (FM-A2).
        drop(timer);
        check();
    }
}

#[cfg(all(test, debug_assertions))]
mod tests {
    use std::cell::{Cell, RefCell};
    use std::rc::Rc;
    use std::time::Duration;

    use crate::host::{ClockHost, HostHandle, HostTimerGuard, NOOP_HOST, next_host_lane_id};

    use super::{
        DEFAULT_CONTROLLED_REFUSAL_GRACE, DevDiagnostic, DiagnosticKind,
        cancel_pending_controlled_check, capture_diagnostics, controlled_refusal_grace,
        emit_diagnostic, flush_pending_controlled_checks,
        flush_pending_controlled_checks_for_lane, is_strict_mode, next_diagnostic_instance_id,
        register_pending_controlled_check, register_pending_controlled_check_with_host,
        set_strict_mode, warn_detached_handle_action, warn_handle_overlap, warn_invalid_prop,
        with_controlled_refusal_grace,
    };

    #[test]
    fn capture_guard_nests_restores_and_takes_diagnostics() {
        let outer = capture_diagnostics();
        warn_invalid_prop("Progress", "min", "min must be finite");
        assert_eq!(outer.diagnostics().len(), 1);

        {
            let inner = capture_diagnostics();
            warn_detached_handle_action("Dialog", "open");
            warn_handle_overlap("Dialog");
            let drained = inner.take();
            assert_eq!(drained.len(), 2);
            assert_eq!(drained[0].kind, DiagnosticKind::DetachedHandleAction);
            assert_eq!(drained[0].prop, "open");
            assert_eq!(drained[1].kind, DiagnosticKind::HandleOverlap);
            assert!(inner.diagnostics().is_empty());
        }

        emit_diagnostic(DevDiagnostic {
            kind: DiagnosticKind::ControlledRefusal,
            component: "Dialog",
            instance_id: String::from("Dialog-1"),
            prop: "open",
            message: String::from("refused"),
        });
        let outer_diags = outer.take();
        assert_eq!(outer_diags.len(), 2);
        assert_eq!(outer_diags[0].kind, DiagnosticKind::InvalidProp);
        assert_eq!(outer_diags[1].kind, DiagnosticKind::ControlledRefusal);
    }

    #[test]
    fn pending_checks_flush_and_cancel_deterministically() {
        let fired = Rc::new(Cell::new(0_usize));
        let key_a = next_diagnostic_instance_id();
        let key_b = next_diagnostic_instance_id();

        let fired_a = Rc::clone(&fired);
        register_pending_controlled_check(
            key_a,
            1,
            Box::new(move || fired_a.set(fired_a.get() + 1)),
        );
        let fired_b = Rc::clone(&fired);
        register_pending_controlled_check(
            key_b,
            1,
            Box::new(move || fired_b.set(fired_b.get() + 10)),
        );

        cancel_pending_controlled_check(key_b);
        flush_pending_controlled_checks();
        assert_eq!(fired.get(), 1);

        flush_pending_controlled_checks();
        assert_eq!(fired.get(), 1);
    }

    #[test]
    fn fm_a2_lane_partitioning_timer_drop_ordering_and_reentrant_flush_safety() {
        thread_local! {
            static EVENTS: RefCell<Vec<&'static str>> = const { RefCell::new(Vec::new()) };
        }

        struct OrderGuard;
        impl Drop for OrderGuard {
            fn drop(&mut self) {
                EVENTS.with(|ev| ev.borrow_mut().push("timer_dropped"));
            }
        }

        struct OrderClock;
        impl ClockHost for OrderClock {
            fn now_ms(&self) -> Option<u64> {
                Some(0)
            }
            fn local_today_ymd(&self) -> (i32, u8, u8) {
                (2026, 12, 12)
            }
            fn set_timeout(
                &self,
                _delay_ms: u64,
                _on_fire: Rc<dyn Fn()>,
            ) -> Option<HostTimerGuard> {
                Some(HostTimerGuard::new(OrderGuard))
            }
        }
        static ORDER_CLOCK: OrderClock = OrderClock;

        let lane_a = next_host_lane_id();
        let lane_b = next_host_lane_id();
        let host_a = HostHandle::new(lane_a, NOOP_HOST.focus(), &ORDER_CLOCK, NOOP_HOST.announce());
        let host_b = HostHandle::new(lane_b, NOOP_HOST.focus(), &ORDER_CLOCK, NOOP_HOST.announce());

        EVENTS.with(|ev| ev.borrow_mut().clear());
        let lane_a_ran = Rc::new(Cell::new(0usize));
        let lane_b_ran = Rc::new(Cell::new(0usize));
        let reentrant_ran = Rc::new(Cell::new(0usize));

        let key_a = next_diagnostic_instance_id();
        let key_b = next_diagnostic_instance_id();
        let key_reentrant = next_diagnostic_instance_id();

        let a_ran_cb = Rc::clone(&lane_a_ran);
        let re_ran_cb = Rc::clone(&reentrant_ran);
        register_pending_controlled_check_with_host(
            host_a,
            key_a,
            1,
            Box::new(move || {
                EVENTS.with(|ev| ev.borrow_mut().push("check_a_ran"));
                a_ran_cb.set(a_ran_cb.get() + 1);
                // Re-entrantly register another check on lane_a without RefCell panic.
                register_pending_controlled_check_with_host(
                    host_a,
                    key_reentrant,
                    1,
                    Box::new(move || re_ran_cb.set(re_ran_cb.get() + 1)),
                );
            }),
        );

        let b_ran_cb = Rc::clone(&lane_b_ran);
        register_pending_controlled_check_with_host(
            host_b,
            key_b,
            1,
            Box::new(move || {
                EVENTS.with(|ev| ev.borrow_mut().push("check_b_ran"));
                b_ran_cb.set(b_ran_cb.get() + 1);
            }),
        );

        // Flushing lane A must NOT drain lane B, and must drop HostTimerGuard before check().
        flush_pending_controlled_checks_for_lane(lane_a);
        assert_eq!(lane_a_ran.get(), 1);
        assert_eq!(lane_b_ran.get(), 0, "flushing lane A must not drain lane B");
        assert_eq!(reentrant_ran.get(), 0);
        EVENTS.with(|ev| {
            assert_eq!(*ev.borrow(), vec!["timer_dropped", "check_a_ran"]);
        });

        // Second flush on lane A drains the re-entrantly scheduled check.
        flush_pending_controlled_checks_for_lane(lane_a);
        assert_eq!(reentrant_ran.get(), 1);
        assert_eq!(lane_b_ran.get(), 0);

        // Now flush lane B.
        flush_pending_controlled_checks_for_lane(lane_b);
        assert_eq!(lane_b_ran.get(), 1);
    }

    #[test]
    fn grace_duration_override_and_strict_mode_toggle() {
        let prev = with_controlled_refusal_grace(Duration::from_millis(25));
        assert_eq!(controlled_refusal_grace(), Duration::from_millis(25));
        with_controlled_refusal_grace(prev);
        assert_eq!(controlled_refusal_grace(), DEFAULT_CONTROLLED_REFUSAL_GRACE);

        assert!(!is_strict_mode());
        let guard = capture_diagnostics();
        set_strict_mode(true);
        let res = std::panic::catch_unwind(|| {
            warn_handle_overlap("Popover");
        });
        set_strict_mode(false);
        assert!(res.is_err());
        assert_eq!(guard.diagnostics().len(), 1);
    }
}
