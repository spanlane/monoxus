//! Host-neutral RAII guard slot, cancellable delay, and hover grace corridor orchestration.

use std::{cell::RefCell, rc::Rc};

use dioxus::prelude::*;
pub use ui_sdk::foundation::overlay::grace::*;

use crate::host::{HostGuard, HostHandle, OverlayPointerKind};

/// Zero-overhead `Copy` slot managing a single [`HostGuard`] with monotonic generation
/// invalidation and drop strictly outside the `CopyValue` write lock.
#[derive(Clone, Copy, PartialEq)]
pub struct GuardSlot {
    guard: CopyValue<Option<HostGuard>>,
    generation: CopyValue<u64>,
}

impl GuardSlot {
    /// Returns the current monotonic generation counter without subscribing.
    #[inline]
    pub fn generation(&self) -> u64 {
        self.generation.try_read().map(|g| *g).unwrap_or(0)
    }

    /// Returns `true` when an active [`HostGuard`] is currently held.
    #[inline]
    pub fn is_armed(&self) -> bool {
        self.guard.try_read().is_ok_and(|g| g.is_some())
    }

    /// Bumps the generation counter and drops any active guard strictly outside the borrow.
    pub fn clear(&self) -> u64 {
        let mut gen_slot = self.generation;
        let next = gen_slot
            .try_write()
            .map(|mut g| {
                *g = g.wrapping_add(1);
                *g
            })
            .unwrap_or(0);
        let mut guard_slot = self.guard;
        let old = guard_slot.try_write().ok().and_then(|mut w| w.take());
        drop(old);
        next
    }

    /// Replaces the active guard with `next_guard`, dropping any previous guard outside the
    /// borrow, and returns the new monotonic generation token.
    pub fn replace(&self, next_guard: HostGuard) -> u64 {
        let generation = self.clear();
        let mut guard_slot = self.guard;
        if let Ok(mut w) = guard_slot.try_write() {
            *w = Some(next_guard);
        } else {
            drop(next_guard);
        }
        generation
    }

    /// Arms a new optional guard produced by `make_guard(generation)` after clearing the prior
    /// guard, allowing callbacks to verify `slot.generation() == generation` before mutating state.
    pub fn arm_with(&self, make_guard: impl FnOnce(u64) -> Option<HostGuard>) -> u64 {
        let generation = self.clear();
        let next_guard = make_guard(generation);
        if let Some(guard) = next_guard {
            let mut guard_slot = self.guard;
            if let Ok(mut w) = guard_slot.try_write() {
                *w = Some(guard);
            } else {
                drop(guard);
            }
        }
        generation
    }

    /// Clears the slot only if its generation still matches `expected_gen`.
    pub fn clear_if_generation(&self, expected_gen: u64) -> bool {
        if self.generation() == expected_gen {
            self.clear();
            true
        } else {
            false
        }
    }
}

/// Allocates a [`GuardSlot`] that automatically clears and drops its active guard on unmount.
pub fn use_guard_slot() -> GuardSlot {
    let slot = GuardSlot {
        guard: use_hook(|| CopyValue::new(Option::<HostGuard>::None)),
        generation: use_hook(|| CopyValue::new(0_u64)),
    };
    use_drop(move || {
        slot.clear();
    });
    slot
}

type DelayOnceCallbackCell = Rc<RefCell<Option<Box<dyn FnOnce()>>>>;

/// Zero-overhead `Copy` cancellable timer handle backed by [`GuardSlot`] and [`HostHandle`]
/// clock capabilities with automatic `use_drop` cancellation.
#[derive(Clone, Copy, PartialEq)]
pub struct CancellableDelay {
    host: HostHandle,
    slot: GuardSlot,
    alive: CopyValue<bool>,
}

impl CancellableDelay {
    #[inline]
    pub fn is_pending(&self) -> bool {
        self.slot.is_armed()
    }

    #[inline]
    pub fn generation(&self) -> u64 {
        self.slot.generation()
    }

    /// Bumps the generation token and cancels any pending timer immediately.
    pub fn cancel(&self) -> u64 {
        self.slot.clear()
    }

    /// Cancels any previous timer and schedules `on_fire` after `delay_ms` milliseconds via
    /// `host.clock().set_timeout(...)`.
    pub fn schedule(&self, delay_ms: u64, on_fire: impl FnOnce() + 'static) -> u64 {
        let handle = *self;
        let cb_cell: DelayOnceCallbackCell = Rc::new(RefCell::new(Some(Box::new(on_fire))));
        let runtime = dioxus::core::Runtime::try_current();
        self.slot.arm_with(move |expected_gen| {
            handle.host.clock().set_timeout(
                delay_ms,
                Rc::new(move || {
                    let _rt_guard = runtime
                        .as_ref()
                        .map(|rt| dioxus::core::RuntimeGuard::new(rt.clone()));
                    if !handle.alive.try_read().is_ok_and(|a| *a)
                        || handle.slot.generation() != expected_gen
                    {
                        return;
                    }
                    handle.slot.clear_if_generation(expected_gen);
                    if let Some(cb) = cb_cell.borrow_mut().take() {
                        cb();
                    }
                }),
            )
        })
    }

    /// Cancels any previous timer and schedules `on_fire` on the next animation frame via
    /// `host.clock().schedule_next_frame(...)`.
    pub fn schedule_next_frame(&self, on_fire: impl FnOnce() + 'static) -> u64 {
        let handle = *self;
        let cb_cell: DelayOnceCallbackCell = Rc::new(RefCell::new(Some(Box::new(on_fire))));
        let runtime = dioxus::core::Runtime::try_current();
        self.slot.arm_with(move |expected_gen| {
            handle.host.clock().schedule_next_frame(Rc::new(move || {
                let _rt_guard = runtime
                    .as_ref()
                    .map(|rt| dioxus::core::RuntimeGuard::new(rt.clone()));
                if !handle.alive.try_read().is_ok_and(|a| *a)
                    || handle.slot.generation() != expected_gen
                {
                    return;
                }
                handle.slot.clear_if_generation(expected_gen);
                if let Some(cb) = cb_cell.borrow_mut().take() {
                    cb();
                }
            }))
        })
    }
}

/// Allocates a [`CancellableDelay`] bound to `host` that cancels automatically on component drop.
pub fn use_cancellable_delay_with_host(host: HostHandle) -> CancellableDelay {
    let slot = use_guard_slot();
    let mut alive = use_hook(|| CopyValue::new(true));

    let handle = CancellableDelay { host, slot, alive };

    use_drop(move || {
        if let Ok(mut flag) = alive.try_write() {
            *flag = false;
        }
        handle.cancel();
    });

    handle
}

/// Outcome emitted when an active [`GraceCorridorHandle`] completes, progresses, or terminates.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum GraceCorridorOutcome {
    InTransit(Point2D),
    ReachedTarget(Point2D),
    ExitedCorridor(Point2D),
    Stalled,
}

/// Computes Euclidean distance from `point` to the nearest edge of `rect` (`0.0` when inside).
pub fn point_to_rect_distance(point: Point2D, rect: &Rect2D) -> f64 {
    let dx = if point.x < rect.left() {
        rect.left() - point.x
    } else if point.x > rect.right() {
        point.x - rect.right()
    } else {
        0.0
    };
    let dy = if point.y < rect.top() {
        rect.top() - point.y
    } else if point.y > rect.bottom() {
        point.y - rect.bottom()
    } else {
        0.0
    };
    (dx * dx + dy * dy).sqrt()
}

/// Zero-overhead `Copy` grace corridor handle backed by [`GuardSlot`], [`CancellableDelay`],
/// [`HostHandle`] pointer/clock capabilities, and `ui_sdk`'s [`GraceTransit`].
#[derive(Clone, Copy, PartialEq)]
pub struct GraceCorridorHandle {
    host: HostHandle,
    watcher: GuardSlot,
    timeout_delay: CancellableDelay,
    transit: CopyValue<Option<GraceTransit>>,
    last_pointer_x: CopyValue<Option<f64>>,
    last_pointer_y: CopyValue<Option<f64>>,
    best_progress_dist: CopyValue<Option<f64>>,
    alive: CopyValue<bool>,
}

type GraceOutcomeCallbackCell = Rc<RefCell<Box<dyn FnMut(GraceCorridorOutcome)>>>;

impl GraceCorridorHandle {
    #[inline]
    pub fn is_active(&self) -> bool {
        self.transit.try_read().is_ok_and(|t| t.is_some())
    }

    /// Records the latest observed pointer coordinates for coalesced `pointerleave` direction
    /// recomputation (`radix menu.tsx:488`).
    pub fn record_pointer(&self, x: f64, y: f64) {
        let mut lx = self.last_pointer_x;
        if let Ok(mut w) = lx.try_write() {
            *w = Some(x);
        }
        let mut ly = self.last_pointer_y;
        if let Ok(mut w) = ly.try_write() {
            *w = Some(y);
        }
    }

    pub fn last_pointer(&self) -> Option<Point2D> {
        let x = self.last_pointer_x.try_read().ok().and_then(|g| *g)?;
        let y = self.last_pointer_y.try_read().ok().and_then(|g| *g)?;
        Some(Point2D::new(x, y))
    }

    /// Returns `client_x - last_pointer_x` so coalesced `pointerleave` events can recompute
    /// horizontal exit direction accurately (`radix menu.tsx:488`).
    pub fn horizontal_leave_delta(&self, client_x: f64) -> Option<f64> {
        self.last_pointer_x
            .try_read()
            .ok()
            .and_then(|g| *g)
            .map(|prev_x| client_x - prev_x)
    }

    /// Stops the pointer stream, cancels any stall timer, and clears active corridor geometry.
    pub fn clear(&self) {
        self.timeout_delay.cancel();
        self.watcher.clear();
        let mut best = self.best_progress_dist;
        if let Ok(mut w) = best.try_write() {
            *w = None;
        }
        let mut transit_sig = self.transit;
        if transit_sig.try_read().is_ok_and(|t| t.is_some())
            && let Ok(mut w) = transit_sig.try_write()
        {
            *w = None;
        }
    }

    /// Starts monitoring pointer movement through `transit` using `transit.exit_point` as the
    /// initial leave sample.
    pub fn start(
        &self,
        transit: GraceTransit,
        stall_timeout_ms: Option<u64>,
        on_outcome: impl FnMut(GraceCorridorOutcome) + 'static,
    ) {
        let _ =
            self.start_with_exit_point(transit.exit_point, transit, stall_timeout_ms, on_outcome);
    }

    /// Starts monitoring pointer movement through `transit` with an explicit raw `exit_point`.
    pub fn start_with_exit_point(
        &self,
        exit_point: Point2D,
        transit: GraceTransit,
        stall_timeout_ms: Option<u64>,
        on_outcome: impl FnMut(GraceCorridorOutcome) + 'static,
    ) -> GraceTransitStatus {
        self.start_with_exit_point_and_veto(
            exit_point,
            transit,
            stall_timeout_ms,
            || false,
            on_outcome,
        )
    }

    /// Starts monitoring pointer movement through `transit` with an explicit raw `exit_point` and
    /// a dynamic `has_open_child` veto predicate evaluated on both the initial leave sample and
    /// every subsequent pointer sample (preventing premature close while a nested submenu is open).
    pub fn start_with_exit_point_and_veto(
        &self,
        exit_point: Point2D,
        mut transit: GraceTransit,
        stall_timeout_ms: Option<u64>,
        has_open_child: impl Fn() -> bool + 'static,
        mut on_outcome: impl FnMut(GraceCorridorOutcome) + 'static,
    ) -> GraceTransitStatus {
        self.clear();
        self.record_pointer(exit_point.x, exit_point.y);

        let now_ms = self.host.clock().now_ms().unwrap_or(0) as f64;
        match transit.inspect_leave_sample(exit_point, now_ms, has_open_child()) {
            GraceTransitStatus::ReachedTarget => {
                on_outcome(GraceCorridorOutcome::ReachedTarget(exit_point));
                return GraceTransitStatus::ReachedTarget;
            }
            GraceTransitStatus::ExitedCorridor => {
                on_outcome(GraceCorridorOutcome::ExitedCorridor(exit_point));
                return GraceTransitStatus::ExitedCorridor;
            }
            GraceTransitStatus::InTransit => {}
        }

        let in_trough_or_source =
            transit.from_rect.contains_point(exit_point) || transit.is_in_trough(exit_point);
        let initial_dist = point_to_rect_distance(exit_point, &transit.to_rect);
        let mut best = self.best_progress_dist;
        if let Ok(mut w) = best.try_write() {
            *w = Some(initial_dist);
        }
        let mut transit_sig = self.transit;
        if let Ok(mut w) = transit_sig.try_write() {
            *w = Some(transit);
        }

        let outcome_cb: GraceOutcomeCallbackCell = Rc::new(RefCell::new(Box::new(on_outcome)));
        let handle = *self;
        if let Some(ms) = stall_timeout_ms {
            if in_trough_or_source {
                handle.timeout_delay.cancel();
            } else {
                arm_stall_timer(handle, ms, Rc::clone(&outcome_cb));
            }
        }

        let stream_cb = Rc::clone(&outcome_cb);
        let runtime = dioxus::core::Runtime::try_current();
        self.watcher.arm_with(move |expected_gen| {
            handle.host.overlay_pointer().subscribe_pointer_move(Rc::new(
                move |point, kind| {
                    if matches!(kind, OverlayPointerKind::Touch) {
                        return;
                    }
                    let _rt_guard = runtime
                        .as_ref()
                        .map(|rt| dioxus::core::RuntimeGuard::new(rt.clone()));
                    if !handle.alive.try_read().is_ok_and(|a| *a)
                        || handle.watcher.generation() != expected_gen
                    {
                        return;
                    }
                    if handle.last_pointer() == Some(point) {
                        return;
                    }
                    handle.record_pointer(point.x, point.y);

                    let now_ms = handle.host.clock().now_ms().unwrap_or(0) as f64;
                    let open_child = has_open_child();
                    let mut transit_sig = handle.transit;
                    let evaluation = transit_sig.try_write().ok().and_then(|mut guard| {
                        let active_transit = guard.as_mut()?;
                        let status = active_transit.inspect_sample(point, now_ms, open_child);
                        let in_trough_or_source = active_transit.from_rect.contains_point(point)
                            || active_transit.is_in_trough(point);
                        let to_rect = active_transit.to_rect;
                        Some((status, in_trough_or_source, to_rect))
                    });

                    let Some((status, in_trough_or_source, to_rect)) = evaluation else {
                        handle.clear();
                        return;
                    };

                    match status {
                        GraceTransitStatus::ReachedTarget => {
                            handle.clear();
                            if let Ok(mut cb) = stream_cb.try_borrow_mut() {
                                cb(GraceCorridorOutcome::ReachedTarget(point));
                            }
                        }
                        GraceTransitStatus::ExitedCorridor => {
                            handle.clear();
                            if let Ok(mut cb) = stream_cb.try_borrow_mut() {
                                cb(GraceCorridorOutcome::ExitedCorridor(point));
                            }
                        }
                        GraceTransitStatus::InTransit => {
                            if let Ok(mut cb) = stream_cb.try_borrow_mut() {
                                cb(GraceCorridorOutcome::InTransit(point));
                            }
                            if let Some(ms) = stall_timeout_ms {
                                if in_trough_or_source {
                                    handle.timeout_delay.cancel();
                                } else {
                                    let dist = point_to_rect_distance(point, &to_rect);
                                    let prev_best = handle
                                        .best_progress_dist
                                        .try_read()
                                        .ok()
                                        .and_then(|g| *g)
                                        .unwrap_or(f64::INFINITY);
                                    if !handle.timeout_delay.is_pending()
                                        || prev_best - dist >= SUBMENU_INTENT_MIN_PROGRESS_PX
                                    {
                                        if dist < prev_best {
                                            let mut best_slot = handle.best_progress_dist;
                                            if let Ok(mut w) = best_slot.try_write() {
                                                *w = Some(dist);
                                            }
                                        }
                                        arm_stall_timer(handle, ms, Rc::clone(&stream_cb));
                                    }
                                }
                            }
                        }
                    }
                },
            ))
        });

        GraceTransitStatus::InTransit
    }
}

fn arm_stall_timer(
    handle: GraceCorridorHandle,
    ms: u64,
    cb_cell: GraceOutcomeCallbackCell,
) {
    handle.timeout_delay.schedule(ms, move || {
        if !handle.alive.try_read().is_ok_and(|a| *a) || !handle.is_active() {
            return;
        }
        handle.clear();
        if let Ok(mut cb) = cb_cell.try_borrow_mut() {
            cb(GraceCorridorOutcome::Stalled);
        }
    });
}

/// Allocates a [`GraceCorridorHandle`] bound to `host` with automatic `use_drop` cleanup.
pub fn use_grace_corridor_with_host(host: HostHandle) -> GraceCorridorHandle {
    let watcher = use_guard_slot();
    let timeout_delay = use_cancellable_delay_with_host(host);
    let transit = use_hook(|| CopyValue::new(Option::<GraceTransit>::None));
    let last_pointer_x = use_hook(|| CopyValue::new(Option::<f64>::None));
    let last_pointer_y = use_hook(|| CopyValue::new(Option::<f64>::None));
    let best_progress_dist = use_hook(|| CopyValue::new(Option::<f64>::None));
    let mut alive = use_hook(|| CopyValue::new(true));

    let handle = GraceCorridorHandle {
        host,
        watcher,
        timeout_delay,
        transit,
        last_pointer_x,
        last_pointer_y,
        best_progress_dist,
        alive,
    };

    use_drop(move || {
        if let Ok(mut flag) = alive.try_write() {
            *flag = false;
        }
        handle.clear();
    });

    handle
}

#[cfg(test)]
mod tests {
    use std::cell::{Cell, RefCell};
    use std::rc::Rc;

    use dioxus::prelude::*;

    use super::{
        GraceCorridorHandle, GraceCorridorOutcome, GraceTransit, GraceTransitStatus, Point2D,
        Rect2D, SUBMENU_INTENT_MIN_PROGRESS_PX, point_to_rect_distance,
        use_grace_corridor_with_host,
    };
    use crate::host::{
        ClockHost, HostGuard, HostHandle, NOOP_HOST, OverlayPointerHost, OverlayPointerKind,
        next_host_lane_id,
    };

    type PointerMoveCb = Rc<dyn Fn(Point2D, OverlayPointerKind)>;

    #[test]
    fn point_to_rect_distance_measures_progress_toward_submenu_target() {
        let target = Rect2D::new(200.0, 100.0, 120.0, 80.0);
        assert_eq!(
            point_to_rect_distance(Point2D::new(250.0, 140.0), &target),
            0.0
        );

        let d0 = point_to_rect_distance(Point2D::new(150.0, 140.0), &target);
        let d_stall = point_to_rect_distance(Point2D::new(150.5, 140.0), &target);
        let d_progress = point_to_rect_distance(Point2D::new(152.0, 140.0), &target);

        assert!((d0 - 50.0).abs() < 1e-9);
        assert!(d0 - d_stall < SUBMENU_INTENT_MIN_PROGRESS_PX);
        assert!(d0 - d_progress >= SUBMENU_INTENT_MIN_PROGRESS_PX);
    }

    #[test]
    fn grace_corridor_start_with_exit_point_and_veto_respects_open_child_predicate() {
        thread_local! {
            static NOW_MS: Cell<u64> = const { Cell::new(1000) };
            static POINTER_CB: RefCell<Option<PointerMoveCb>> = const { RefCell::new(None) };
        }

        struct MockClock;
        impl ClockHost for MockClock {
            fn now_ms(&self) -> Option<u64> {
                Some(NOW_MS.with(Cell::get))
            }
            fn local_today_ymd(&self) -> (i32, u8, u8) {
                (2026, 12, 20)
            }
            fn set_timeout(&self, _delay_ms: u64, _on_fire: Rc<dyn Fn()>) -> Option<HostGuard> {
                Some(HostGuard::new(()))
            }
        }

        struct MockPointerGuard;
        impl Drop for MockPointerGuard {
            fn drop(&mut self) {
                POINTER_CB.with(|slot| *slot.borrow_mut() = None);
            }
        }

        struct MockPointer;
        impl OverlayPointerHost for MockPointer {
            fn subscribe_pointer_move(&self, on_move: PointerMoveCb) -> Option<HostGuard> {
                POINTER_CB.with(|slot| *slot.borrow_mut() = Some(on_move));
                Some(HostGuard::new(MockPointerGuard))
            }
            fn element_rect(&self, _id: &str) -> Option<Rect2D> {
                None
            }
        }

        static CLOCK: MockClock = MockClock;
        static POINTER: MockPointer = MockPointer;

        let host = HostHandle::new(
            next_host_lane_id(),
            NOOP_HOST.focus(),
            &CLOCK,
            NOOP_HOST.announce(),
        )
        .with_overlay_pointer(&POINTER);

        let captured: Rc<RefCell<Option<GraceCorridorHandle>>> = Rc::new(RefCell::new(None));
        let captured_c = Rc::clone(&captured);
        let mut dom = VirtualDom::new_with_props(
            move |()| {
                let h = use_grace_corridor_with_host(host);
                *captured_c.borrow_mut() = Some(h);
                rsx! {}
            },
            (),
        );
        dom.rebuild_in_place();

        let handle = captured.borrow().expect("corridor handle");
        let from_rect = Rect2D::new(0.0, 0.0, 100.0, 40.0);
        let to_rect = Rect2D::new(150.0, 0.0, 120.0, 100.0);
        let exit_point = Point2D::new(105.0, 20.0);
        let transit = GraceTransit::new(exit_point, from_rect, to_rect, None, false);

        let open_child = Rc::new(Cell::new(true));
        let open_child_c = Rc::clone(&open_child);
        let outcomes: Rc<RefCell<Vec<GraceCorridorOutcome>>> = Rc::new(RefCell::new(Vec::new()));
        let outcomes_c = Rc::clone(&outcomes);

        let status = handle.start_with_exit_point_and_veto(
            exit_point,
            transit,
            Some(300),
            move || open_child_c.get(),
            move |o| outcomes_c.borrow_mut().push(o),
        );
        assert_eq!(status, GraceTransitStatus::InTransit);
        assert!(handle.is_active());

        // Far outside corridor while `has_open_child` is true -> veto keeps it InTransit.
        NOW_MS.with(|t| t.set(1050));
        let outside = Point2D::new(10.0, 500.0);
        let cb = POINTER_CB.with(|slot| slot.borrow().clone()).expect("subscribed");
        cb(outside, OverlayPointerKind::Mouse);
        assert!(handle.is_active());
        assert!(matches!(
            outcomes.borrow().last(),
            Some(GraceCorridorOutcome::InTransit(_))
        ));

        // Touch move is ignored.
        cb(Point2D::new(999.0, 999.0), OverlayPointerKind::Touch);
        assert!(handle.is_active());

        // Disable veto and move outside -> ExitedCorridor clears handle.
        open_child.set(false);
        NOW_MS.with(|t| t.set(1100));
        let far_outside = Point2D::new(12.0, 520.0);
        cb(far_outside, OverlayPointerKind::Mouse);
        assert!(!handle.is_active());
        assert_eq!(
            outcomes.borrow().last().copied(),
            Some(GraceCorridorOutcome::ExitedCorridor(far_outside))
        );
    }
}
