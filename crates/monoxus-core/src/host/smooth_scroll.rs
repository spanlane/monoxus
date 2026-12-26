//! Reusable [`ClockHost`]-driven cubic ease-out smooth scroll controller.

use std::cell::RefCell;
use std::rc::{Rc, Weak};

use super::{ClockHost, HostGuard, HostHandle};

/// Default smooth-scroll animation duration in milliseconds.
pub const SMOOTH_SCROLL_DURATION_MS: f64 = 240.0;

/// Distance threshold (in logical pixels) at or below which smooth scrolling snaps immediately.
pub const SMOOTH_SCROLL_SNAP_THRESHOLD_PX: f32 = 0.5;

/// Cubic ease-out timing function: `1 - (1 - t)^3` for `t` clamped to `[0.0, 1.0]`.
#[inline]
pub fn cubic_ease_out(t: f64) -> f64 {
    let clamped = t.clamp(0.0, 1.0);
    1.0 - (1.0 - clamped).powi(3)
}

struct SmoothScrollInner {
    generation: u64,
    active_guard: Option<HostGuard>,
    is_animating: bool,
}

#[derive(Clone)]
struct SmoothScrollJob {
    clock: &'static dyn ClockHost,
    expected_gen: u64,
    start_ms: f64,
    duration_ms: f64,
    start: (f32, f32),
    target: (f32, f32),
    apply: Rc<dyn Fn(f32, f32)>,
}

/// Reusable smooth-scroll animation controller driven by [`ClockHost::now_ms`] and
/// [`ClockHost::schedule_next_frame`].
///
/// - Snaps immediately with zero scheduled frames when `!smooth`, `prefers_reduced_motion`,
///   or `(target - start).abs() <= 0.5px` on both axes.
/// - Otherwise interpolates over `240ms` (configurable via [`Self::with_duration_ms`]) using
///   cubic ease-out (`1 - (1 - t)^3`), snapping to exact `target` at `t >= 1.0`.
/// - Immediately cancels its active [`HostGuard`] on superseding scroll requests, explicit
///   cancellation ([`Self::cancel`] / [`Self::on_user_scroll`]), or [`Drop`], guaranteeing
///   subsequent clock ticks perform zero writes.
pub struct SmoothScrollController {
    inner: Rc<RefCell<SmoothScrollInner>>,
    duration_ms: f64,
}

impl Default for SmoothScrollController {
    fn default() -> Self {
        Self::new()
    }
}

impl SmoothScrollController {
    /// Creates a new controller with the default `240ms` duration.
    pub fn new() -> Self {
        Self {
            inner: Rc::new(RefCell::new(SmoothScrollInner {
                generation: 0,
                active_guard: None,
                is_animating: false,
            })),
            duration_ms: SMOOTH_SCROLL_DURATION_MS,
        }
    }

    /// Overrides the animation duration in milliseconds. Non-finite or non-positive values snap.
    pub fn with_duration_ms(mut self, duration_ms: f64) -> Self {
        self.duration_ms = duration_ms;
        self
    }

    /// Returns the configured animation duration in milliseconds.
    #[inline]
    pub fn duration_ms(&self) -> f64 {
        self.duration_ms
    }

    /// Returns `true` while a smooth-scroll animation is actively in flight.
    #[inline]
    pub fn is_animating(&self) -> bool {
        self.inner.borrow().is_animating
    }

    /// Cancels any active animation and drops its underlying [`HostGuard`] immediately.
    pub fn cancel(&self) {
        let old_guard = {
            let mut st = self.inner.borrow_mut();
            st.generation = st.generation.wrapping_add(1);
            st.is_animating = false;
            st.active_guard.take()
        };
        drop(old_guard);
    }

    /// Cancels any in-flight programmatic smooth scroll upon user scroll intent.
    #[inline]
    pub fn on_user_scroll(&self) {
        self.cancel();
    }

    /// Drives a 2D scroll from `start` to `target` using `clock` and `apply(x, y)`.
    pub fn scroll_to_with_clock(
        &self,
        clock: &'static dyn ClockHost,
        start: (f32, f32),
        target: (f32, f32),
        smooth: bool,
        prefers_reduced_motion: bool,
        apply: Rc<dyn Fn(f32, f32)>,
    ) {
        self.cancel();

        let dx = target.0 - start.0;
        let dy = target.1 - start.1;
        let within_snap = !dx.is_finite()
            || !dy.is_finite()
            || (dx.abs() <= SMOOTH_SCROLL_SNAP_THRESHOLD_PX
                && dy.abs() <= SMOOTH_SCROLL_SNAP_THRESHOLD_PX);
        let invalid_duration = !self.duration_ms.is_finite() || self.duration_ms <= 0.0;

        if !smooth || prefers_reduced_motion || within_snap || invalid_duration {
            apply(target.0, target.1);
            return;
        }

        let Some(start_ms) = clock.now_ms_f64() else {
            apply(target.0, target.1);
            return;
        };

        let expected_gen = {
            let mut st = self.inner.borrow_mut();
            st.is_animating = true;
            st.generation
        };

        let job = SmoothScrollJob {
            clock,
            expected_gen,
            start_ms,
            duration_ms: self.duration_ms,
            start,
            target,
            apply,
        };
        schedule_smooth_scroll_frame(Rc::downgrade(&self.inner), job);
    }

    /// Drives a vertical 1D scroll from `start_y` to `target_y` using `clock` and `apply(y)`.
    pub fn scroll_y_with_clock(
        &self,
        clock: &'static dyn ClockHost,
        start_y: f32,
        target_y: f32,
        smooth: bool,
        prefers_reduced_motion: bool,
        apply: Rc<dyn Fn(f32)>,
    ) {
        self.scroll_to_with_clock(
            clock,
            (0.0, start_y),
            (0.0, target_y),
            smooth,
            prefers_reduced_motion,
            Rc::new(move |_x, y| apply(y)),
        );
    }

    /// Drives a scroll on `id` through `host.scroll()` and `host.clock()`, writing each frame
    /// with `smooth = false` so the controller owns interpolation and cancellation cleanly.
    pub fn scroll_to(
        &self,
        host: HostHandle,
        id: &str,
        target_x: f32,
        target_y: f32,
        smooth: bool,
    ) -> bool {
        if id.is_empty() {
            self.cancel();
            return false;
        }

        let scroll = host.scroll();
        let prefers_reduced_motion = scroll.prefers_reduced_motion();
        if !smooth || prefers_reduced_motion {
            self.cancel();
            return scroll.scroll_to(id, target_x, target_y, false);
        }

        let Some(metrics) = scroll.viewport_scroll_metrics(id) else {
            self.cancel();
            return scroll.scroll_to(id, target_x, target_y, false);
        };

        let owned_id = id.to_owned();
        let applied_any = Rc::new(std::cell::Cell::new(false));
        let applied_cb = Rc::clone(&applied_any);
        self.scroll_to_with_clock(
            host.clock(),
            (metrics.scroll_left as f32, metrics.scroll_top as f32),
            (target_x, target_y),
            true,
            false,
            Rc::new(move |x, y| {
                if host.scroll().scroll_to(&owned_id, x, y, false) {
                    applied_cb.set(true);
                }
            }),
        );
        self.is_animating() || applied_any.get()
    }
}

impl Drop for SmoothScrollController {
    fn drop(&mut self) {
        self.cancel();
    }
}

fn schedule_smooth_scroll_frame(weak_inner: Weak<RefCell<SmoothScrollInner>>, job: SmoothScrollJob) {
    let weak_for_cb = Weak::clone(&weak_inner);
    let job_for_cb = job.clone();

    let guard = job.clock.schedule_next_frame(Rc::new(move || {
        let Some(inner) = weak_for_cb.upgrade() else {
            return;
        };
        let should_run = {
            let mut st = inner.borrow_mut();
            if !st.is_animating || st.generation != job_for_cb.expected_gen {
                false
            } else {
                st.active_guard = None;
                true
            }
        };
        if !should_run {
            return;
        }

        let Some(now_ms) = job_for_cb.clock.now_ms_f64() else {
            inner.borrow_mut().is_animating = false;
            (job_for_cb.apply)(job_for_cb.target.0, job_for_cb.target.1);
            return;
        };

        let elapsed = (now_ms - job_for_cb.start_ms).max(0.0);
        let t = (elapsed / job_for_cb.duration_ms).clamp(0.0, 1.0);
        if t >= 1.0 {
            inner.borrow_mut().is_animating = false;
            (job_for_cb.apply)(job_for_cb.target.0, job_for_cb.target.1);
            return;
        }

        let eased = cubic_ease_out(t);
        let next_x =
            job_for_cb.start.0 + (f64::from(job_for_cb.target.0 - job_for_cb.start.0) * eased) as f32;
        let next_y =
            job_for_cb.start.1 + (f64::from(job_for_cb.target.1 - job_for_cb.start.1) * eased) as f32;
        (job_for_cb.apply)(next_x, next_y);

        let keep_going = {
            let st = inner.borrow();
            st.is_animating && st.generation == job_for_cb.expected_gen
        };
        if keep_going {
            schedule_smooth_scroll_frame(Rc::downgrade(&inner), job_for_cb.clone());
        }
    }));

    let Some(inner) = weak_inner.upgrade() else {
        drop(guard);
        return;
    };

    match guard {
        Some(guard) => {
            let stale = {
                let mut st = inner.borrow_mut();
                if st.is_animating && st.generation == job.expected_gen {
                    st.active_guard = Some(guard);
                    None
                } else {
                    Some(guard)
                }
            };
            drop(stale);
        }
        None => {
            let should_snap = {
                let mut st = inner.borrow_mut();
                if st.is_animating && st.generation == job.expected_gen {
                    st.is_animating = false;
                    st.active_guard = None;
                    true
                } else {
                    false
                }
            };
            if should_snap {
                (job.apply)(job.target.0, job.target.1);
            }
        }
    }
}
