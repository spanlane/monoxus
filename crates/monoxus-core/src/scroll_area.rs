//! Host-neutral `ScrollArea` runtime orchestration, timer scheduling, and wheel forwarding.

use dioxus::prelude::*;
pub use ui_sdk::scroll_area::state::{
    compute_forwarded_wheel_scroll, should_consume_scrollbar_wheel,
};
use ui_sdk::scroll_area::{
    state::{compute_overflow_edges, transition_scroll_state},
    types::{
        OverflowEdgeThreshold, OverflowEdges, ScrollAreaStateEvent, ScrollAreaType,
        ScrollAreaVisibilityState,
    },
};

use crate::{
    foundation::{
        overlay::grace::{CancellableDelay, use_cancellable_delay_with_host},
        shared::{Direction, Orientation},
        state::{sync_f64_signal, sync_signal},
    },
    host::{HostHandle, NOOP_HOST},
};

/// Host-neutral viewport scroll geometry snapshot.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ScrollMetricsSnapshot {
    pub scroll_left: f64,
    pub scroll_top: f64,
    pub scroll_width: f64,
    pub scroll_height: f64,
    pub client_width: f64,
    pub client_height: f64,
}

/// Narrow substrate adapter implemented by DOM and GPU hosts for `ScrollArea`.
pub trait ScrollAreaHostAdapter {
    fn read_scroll_metrics(&self, viewport_id: &str) -> Option<ScrollMetricsSnapshot>;

    fn set_scroll_position(&self, viewport_id: &str, left: f64, top: f64) -> bool;

    fn set_overflow_edge_vars(&self, _viewport_id: &str, _edges: OverflowEdges) {}
}

/// No-op [`ScrollAreaHostAdapter`] used in SSR, headless tests, and fallback paths.
pub struct NoopScrollAreaHost;

impl ScrollAreaHostAdapter for NoopScrollAreaHost {
    fn read_scroll_metrics(&self, _viewport_id: &str) -> Option<ScrollMetricsSnapshot> {
        None
    }

    fn set_scroll_position(&self, _viewport_id: &str, _left: f64, _top: f64) -> bool {
        false
    }
}

pub static NOOP_SCROLL_AREA_HOST: NoopScrollAreaHost = NoopScrollAreaHost;

/// Default `ScrollAreaType::Scroll` scroll-end debounce duration (100ms).
pub const SCROLL_END_DEBOUNCE_MS: u64 = 100;

fn identity_snapshot(metrics: ScrollMetricsSnapshot) -> ScrollMetricsSnapshot {
    metrics
}

/// Full 19-signal Base UI `ScrollArea` reactive runtime backed by [`CancellableDelay`] timers
/// and a narrow [`ScrollAreaHostAdapter`].
#[derive(Clone, Copy)]
pub struct ScrollAreaRuntime<M: Copy + PartialEq + 'static = ScrollMetricsSnapshot> {
    pub hover_visible: Signal<bool>,
    pub hovering: Signal<bool>,
    pub scrolling_x: Signal<bool>,
    pub scrolling_y: Signal<bool>,
    pub overflow_edges: Signal<OverflowEdges>,
    pub has_measured_overflow: Signal<bool>,
    pub scroll_state: Signal<ScrollAreaVisibilityState>,
    pub scrollbar_x_enabled: Signal<bool>,
    pub scrollbar_y_enabled: Signal<bool>,
    pub scrollbar_x_visible: Signal<bool>,
    pub scrollbar_y_visible: Signal<bool>,
    pub corner_width: Signal<f64>,
    pub corner_height: Signal<f64>,
    pub viewport_metrics: Signal<Option<M>>,
    pub pointer_inside: Signal<bool>,
    pub active_drag_count: Signal<usize>,
    pub hide_timer_gen: Signal<u64>,
    pub scrolling_x_timer_gen: Signal<u64>,
    pub scrolling_y_timer_gen: Signal<u64>,
    hover_hide_delay: Option<CancellableDelay>,
    scrolling_x_delay: Option<CancellableDelay>,
    scrolling_y_delay: Option<CancellableDelay>,
    scroll_end_delay: Option<CancellableDelay>,
    idle_hide_delay: Option<CancellableDelay>,
    adapter: &'static dyn ScrollAreaHostAdapter,
    to_snapshot: fn(M) -> ScrollMetricsSnapshot,
    from_snapshot: fn(ScrollMetricsSnapshot) -> M,
}

impl<M: Copy + PartialEq + 'static> PartialEq for ScrollAreaRuntime<M> {
    fn eq(&self, other: &Self) -> bool {
        self.hover_visible == other.hover_visible
            && self.hovering == other.hovering
            && self.scrolling_x == other.scrolling_x
            && self.scrolling_y == other.scrolling_y
            && self.overflow_edges == other.overflow_edges
            && self.has_measured_overflow == other.has_measured_overflow
            && self.scroll_state == other.scroll_state
            && self.scrollbar_x_enabled == other.scrollbar_x_enabled
            && self.scrollbar_y_enabled == other.scrollbar_y_enabled
            && self.scrollbar_x_visible == other.scrollbar_x_visible
            && self.scrollbar_y_visible == other.scrollbar_y_visible
            && self.corner_width == other.corner_width
            && self.corner_height == other.corner_height
            && self.viewport_metrics == other.viewport_metrics
            && self.pointer_inside == other.pointer_inside
            && self.active_drag_count == other.active_drag_count
            && self.hide_timer_gen == other.hide_timer_gen
            && self.scrolling_x_timer_gen == other.scrolling_x_timer_gen
            && self.scrolling_y_timer_gen == other.scrolling_y_timer_gen
            && self.hover_hide_delay == other.hover_hide_delay
            && self.scrolling_x_delay == other.scrolling_x_delay
            && self.scrolling_y_delay == other.scrolling_y_delay
            && self.scroll_end_delay == other.scroll_end_delay
            && self.idle_hide_delay == other.idle_hide_delay
    }
}

impl ScrollAreaRuntime<ScrollMetricsSnapshot> {
    pub fn new() -> Self {
        Self::new_with_adapter(&NOOP_SCROLL_AREA_HOST, identity_snapshot, identity_snapshot)
    }
}

impl Default for ScrollAreaRuntime<ScrollMetricsSnapshot> {
    fn default() -> Self {
        Self::new()
    }
}

impl<M: Copy + PartialEq + 'static> ScrollAreaRuntime<M> {
    /// Allocates a [`ScrollAreaRuntime`] without hook-backed timers (suitable for unit tests
    /// running inside `VirtualDom::in_scope`).
    pub fn new_with_adapter(
        adapter: &'static dyn ScrollAreaHostAdapter,
        to_snapshot: fn(M) -> ScrollMetricsSnapshot,
        from_snapshot: fn(ScrollMetricsSnapshot) -> M,
    ) -> Self {
        Self {
            hover_visible: Signal::new(false),
            hovering: Signal::new(false),
            scrolling_x: Signal::new(false),
            scrolling_y: Signal::new(false),
            overflow_edges: Signal::new(OverflowEdges::default()),
            has_measured_overflow: Signal::new(false),
            scroll_state: Signal::new(ScrollAreaVisibilityState::Hidden),
            scrollbar_x_enabled: Signal::new(false),
            scrollbar_y_enabled: Signal::new(false),
            scrollbar_x_visible: Signal::new(false),
            scrollbar_y_visible: Signal::new(false),
            corner_width: Signal::new(0.0),
            corner_height: Signal::new(0.0),
            viewport_metrics: Signal::new(None),
            pointer_inside: Signal::new(false),
            active_drag_count: Signal::new(0),
            hide_timer_gen: Signal::new(0),
            scrolling_x_timer_gen: Signal::new(0),
            scrolling_y_timer_gen: Signal::new(0),
            hover_hide_delay: None,
            scrolling_x_delay: None,
            scrolling_y_delay: None,
            scroll_end_delay: None,
            idle_hide_delay: None,
            adapter,
            to_snapshot,
            from_snapshot,
        }
    }

    pub fn hover_visible(&self) -> bool {
        (self.hover_visible)()
    }

    pub fn hovering(&self) -> bool {
        (self.hovering)()
    }

    pub fn scrolling_x(&self) -> bool {
        (self.scrolling_x)()
    }

    pub fn scrolling_y(&self) -> bool {
        (self.scrolling_y)()
    }

    pub fn is_scrolling(&self) -> bool {
        (self.scrolling_x)() || (self.scrolling_y)()
    }

    pub fn overflow_edges(&self) -> OverflowEdges {
        (self.overflow_edges)()
    }

    pub fn has_measured_overflow(&self) -> bool {
        (self.has_measured_overflow)()
    }

    pub fn set_hovering(&self, hovering: bool) {
        let mut sig = self.hovering;
        sync_signal(&mut sig, hovering);
    }

    pub fn scroll_state(&self) -> ScrollAreaVisibilityState {
        (self.scroll_state)()
    }

    pub fn scrollbar_x_enabled(&self) -> bool {
        (self.scrollbar_x_enabled)()
    }

    pub fn scrollbar_y_enabled(&self) -> bool {
        (self.scrollbar_y_enabled)()
    }

    pub fn scrollbar_x_visible(&self) -> bool {
        (self.scrollbar_x_visible)()
    }

    pub fn scrollbar_y_visible(&self) -> bool {
        (self.scrollbar_y_visible)()
    }

    pub fn corner_width(&self) -> f64 {
        (self.corner_width)()
    }

    pub fn corner_height(&self) -> f64 {
        (self.corner_height)()
    }

    pub fn viewport_metrics(&self) -> Option<M> {
        (self.viewport_metrics)()
    }

    pub fn is_dragging(&self) -> bool {
        (self.active_drag_count)() > 0
    }

    pub fn is_dragging_peek(&self) -> bool {
        self.active_drag_count.try_peek().is_ok_and(|c| *c > 0)
    }

    pub fn is_pointer_inside_peek(&self) -> bool {
        self.pointer_inside.try_peek().is_ok_and(|inside| *inside)
    }

    pub fn set_pointer_inside(&self, inside: bool) {
        let mut sig = self.pointer_inside;
        sync_signal(&mut sig, inside);
    }

    pub fn cancel_hover_hide(&self) {
        let mut gen_sig = self.hide_timer_gen;
        if let Ok(mut guard) = gen_sig.try_write() {
            *guard = guard.wrapping_add(1);
        }
        if let Some(delay) = self.hover_hide_delay {
            delay.cancel();
        }
    }

    pub fn schedule_hover_hide(&self, delay_ms: u64) {
        if self.is_dragging_peek() || self.is_pointer_inside_peek() {
            return;
        }
        let mut gen_sig = self.hide_timer_gen;
        let next_gen = if let Ok(mut guard) = gen_sig.try_write() {
            *guard = guard.wrapping_add(1);
            *guard
        } else {
            return;
        };
        if let Some(delay) = self.hover_hide_delay {
            let runtime = *self;
            delay.schedule(delay_ms, move || {
                if runtime
                    .hide_timer_gen
                    .try_peek()
                    .is_ok_and(|g| *g == next_gen)
                    && !runtime.is_dragging_peek()
                    && !runtime.is_pointer_inside_peek()
                {
                    let mut hover_visible = runtime.hover_visible;
                    if let Ok(mut guard) = hover_visible.try_write() {
                        *guard = false;
                    }
                }
            });
        }
    }

    pub fn begin_drag(&self) {
        self.cancel_hover_hide();
        let mut count_sig = self.active_drag_count;
        if let Ok(mut guard) = count_sig.try_write() {
            *guard = guard.saturating_add(1);
        }
    }

    pub fn end_drag(&self, scroll_type: ScrollAreaType, scroll_hide_delay: u64) {
        let mut count_sig = self.active_drag_count;
        let still_dragging = if let Ok(mut guard) = count_sig.try_write() {
            *guard = guard.saturating_sub(1);
            *guard > 0
        } else {
            false
        };
        if !still_dragging
            && scroll_type == ScrollAreaType::Hover
            && !self.is_pointer_inside_peek()
        {
            self.schedule_hover_hide(scroll_hide_delay);
        }
    }

    /// Reads scroll metrics for `viewport_id` through the configured [`ScrollAreaHostAdapter`]
    /// and synchronizes `viewport_metrics`, overflow edge custom properties/flags, and axis
    /// overflow visibility signals without subscribing.
    pub fn sync_viewport_metrics(
        &mut self,
        viewport_id: &str,
        dir: Direction,
        threshold: OverflowEdgeThreshold,
    ) {
        if let Some(snapshot) = self.adapter.read_scroll_metrics(viewport_id) {
            let metrics = (self.from_snapshot)(snapshot);
            sync_signal(&mut self.viewport_metrics, Some(metrics));
            self.sync_overflow_from_snapshot(viewport_id, snapshot, dir, threshold);
        }
    }

    /// Computes overflow edges from host metrics `M`, writes overflow custom properties via the
    /// adapter, and only updates `overflow_edges` when boolean edge flags change.
    pub fn sync_overflow_from_metrics(
        &mut self,
        viewport_id: &str,
        metrics: M,
        dir: Direction,
        threshold: OverflowEdgeThreshold,
    ) -> OverflowEdges {
        let snapshot = (self.to_snapshot)(metrics);
        self.sync_overflow_from_snapshot(viewport_id, snapshot, dir, threshold)
    }

    /// Computes overflow edges from a [`ScrollMetricsSnapshot`], writes overflow custom properties
    /// via the adapter, and updates overflow visibility signals.
    pub fn sync_overflow_from_snapshot(
        &mut self,
        viewport_id: &str,
        metrics: ScrollMetricsSnapshot,
        dir: Direction,
        threshold: OverflowEdgeThreshold,
    ) -> OverflowEdges {
        let edges = compute_overflow_edges(
            metrics.scroll_left,
            metrics.scroll_top,
            metrics.scroll_width,
            metrics.scroll_height,
            metrics.client_width,
            metrics.client_height,
            dir,
            threshold,
        );
        self.adapter.set_overflow_edge_vars(viewport_id, edges);
        let should_write_edges = self
            .overflow_edges
            .try_peek()
            .is_ok_and(|prev| !prev.boolean_flags_eq(&edges));
        if should_write_edges && let Ok(mut guard) = self.overflow_edges.try_write() {
            *guard = edges;
        }
        sync_signal(
            &mut self.scrollbar_x_visible,
            metrics.client_width < metrics.scroll_width,
        );
        sync_signal(
            &mut self.scrollbar_y_visible,
            metrics.client_height < metrics.scroll_height,
        );
        sync_signal(&mut self.has_measured_overflow, true);
        edges
    }

    pub fn trigger_scrolling(&self, x_changed: bool, y_changed: bool, timeout_ms: u64) {
        if x_changed {
            let mut sig = self.scrolling_x;
            sync_signal(&mut sig, true);
            let mut gen_sig = self.scrolling_x_timer_gen;
            let next_gen = if let Ok(mut guard) = gen_sig.try_write() {
                *guard = guard.wrapping_add(1);
                Some(*guard)
            } else {
                None
            };
            if let Some(next_gen) = next_gen
                && let Some(delay) = self.scrolling_x_delay
            {
                let runtime = *self;
                delay.schedule(timeout_ms, move || {
                    if runtime
                        .scrolling_x_timer_gen
                        .try_peek()
                        .is_ok_and(|g| *g == next_gen)
                    {
                        let mut sig = runtime.scrolling_x;
                        sync_signal(&mut sig, false);
                    }
                });
            }
        }
        if y_changed {
            let mut sig = self.scrolling_y;
            sync_signal(&mut sig, true);
            let mut gen_sig = self.scrolling_y_timer_gen;
            let next_gen = if let Ok(mut guard) = gen_sig.try_write() {
                *guard = guard.wrapping_add(1);
                Some(*guard)
            } else {
                None
            };
            if let Some(next_gen) = next_gen
                && let Some(delay) = self.scrolling_y_delay
            {
                let runtime = *self;
                delay.schedule(timeout_ms, move || {
                    if runtime
                        .scrolling_y_timer_gen
                        .try_peek()
                        .is_ok_and(|g| *g == next_gen)
                    {
                        let mut sig = runtime.scrolling_y;
                        sync_signal(&mut sig, false);
                    }
                });
            }
        }
    }

    pub fn cancel_scrolling_timers(&self) {
        let mut gx = self.scrolling_x_timer_gen;
        if let Ok(mut guard) = gx.try_write() {
            *guard = guard.wrapping_add(1);
        }
        let mut gy = self.scrolling_y_timer_gen;
        if let Ok(mut guard) = gy.try_write() {
            *guard = guard.wrapping_add(1);
        }
        if let Some(delay) = self.scrolling_x_delay {
            delay.cancel();
        }
        if let Some(delay) = self.scrolling_y_delay {
            delay.cancel();
        }
    }

    /// Drives the `ScrollAreaType::Scroll` visibility state machine on viewport scroll events:
    /// transitions to `Scrolling`, cancels any pending `idle_hide`, and schedules `scroll_end`
    /// (100ms) followed by `idle_hide` (`scroll_hide_delay_ms`).
    pub fn on_viewport_scroll_mode(&self, scroll_hide_delay_ms: u64) {
        self.transition_scroll_state_event(ScrollAreaStateEvent::Scroll);
        if let Some(idle_delay) = self.idle_hide_delay {
            idle_delay.cancel();
        }
        if let Some(end_delay) = self.scroll_end_delay {
            let runtime = *self;
            end_delay.schedule(SCROLL_END_DEBOUNCE_MS, move || {
                runtime.transition_scroll_state_event(ScrollAreaStateEvent::ScrollEnd);
                if let Some(idle_delay) = runtime.idle_hide_delay {
                    idle_delay.schedule(scroll_hide_delay_ms, move || {
                        runtime.transition_scroll_state_event(ScrollAreaStateEvent::Hide);
                    });
                }
            });
        }
    }

    /// Cancels pending `scroll_end` and `idle_hide` timers and transitions `scroll_state` on
    /// scrollbar pointer-enter in `ScrollAreaType::Scroll` mode.
    pub fn on_scrollbar_pointer_enter_scroll_mode(&self) {
        self.cancel_scroll_timers();
        self.transition_scroll_state_event(ScrollAreaStateEvent::PointerEnter);
    }

    /// Transitions `scroll_state` on scrollbar pointer-leave in `ScrollAreaType::Scroll` mode
    /// and schedules `idle_hide` when transitioning to `Idle`.
    pub fn on_scrollbar_pointer_leave_scroll_mode(&self, scroll_hide_delay_ms: u64) {
        let next = self.transition_scroll_state_event(ScrollAreaStateEvent::PointerLeave);
        if next == Some(ScrollAreaVisibilityState::Idle)
            && let Some(idle_delay) = self.idle_hide_delay
        {
            let runtime = *self;
            idle_delay.schedule(scroll_hide_delay_ms, move || {
                runtime.transition_scroll_state_event(ScrollAreaStateEvent::Hide);
            });
        }
    }

    /// Cancels pending `ScrollAreaType::Scroll` (`scroll_end` + `idle_hide`) timers.
    pub fn cancel_scroll_timers(&self) {
        if let Some(delay) = self.scroll_end_delay {
            delay.cancel();
        }
        if let Some(delay) = self.idle_hide_delay {
            delay.cancel();
        }
    }

    /// Cancels all 5 `ScrollArea` timer families (`hover_hide`, `scrolling_{x,y}`, `scroll_end`,
    /// `idle_hide`).
    pub fn cancel_all_timers(&self) {
        self.cancel_hover_hide();
        self.cancel_scrolling_timers();
        self.cancel_scroll_timers();
    }

    fn transition_scroll_state_event(
        &self,
        event: ScrollAreaStateEvent,
    ) -> Option<ScrollAreaVisibilityState> {
        let cur = self.scroll_state.try_peek().ok().map(|s| *s)?;
        let next = transition_scroll_state(cur, event);
        if cur != next {
            let mut sig = self.scroll_state;
            if let Ok(mut guard) = sig.try_write() {
                *guard = next;
            }
        }
        Some(next)
    }

    /// Synchronizes corner dimensions for `orientation` using bitwise `f64` equality and drop-safe
    /// `try_write`, allowing collapse to `0.0` (`radix#2383/#4009`).
    pub fn sync_corner_size(&mut self, orientation: Orientation, width: f64, height: f64) {
        match orientation {
            Orientation::Horizontal => {
                sync_f64_signal(&mut self.corner_height, height);
            }
            Orientation::Vertical => {
                sync_f64_signal(&mut self.corner_width, width);
            }
            Orientation::Both => {
                sync_f64_signal(&mut self.corner_height, height);
                sync_f64_signal(&mut self.corner_width, width);
            }
        }
    }
}

/// Allocates a [`ScrollAreaRuntime`] bound to `host` (`ClockHost`-backed [`CancellableDelay`]
/// timers with automatic `use_drop` cancellation) and `adapter`.
pub fn use_scroll_area_runtime_with_host<M: Copy + PartialEq + 'static>(
    host: HostHandle,
    adapter: &'static dyn ScrollAreaHostAdapter,
    to_snapshot: fn(M) -> ScrollMetricsSnapshot,
    from_snapshot: fn(ScrollMetricsSnapshot) -> M,
) -> ScrollAreaRuntime<M> {
    let hover_hide_delay = use_cancellable_delay_with_host(host);
    let scrolling_x_delay = use_cancellable_delay_with_host(host);
    let scrolling_y_delay = use_cancellable_delay_with_host(host);
    let scroll_end_delay = use_cancellable_delay_with_host(host);
    let idle_hide_delay = use_cancellable_delay_with_host(host);

    use_hook(|| ScrollAreaRuntime {
        hover_visible: Signal::new(false),
        hovering: Signal::new(false),
        scrolling_x: Signal::new(false),
        scrolling_y: Signal::new(false),
        overflow_edges: Signal::new(OverflowEdges::default()),
        has_measured_overflow: Signal::new(false),
        scroll_state: Signal::new(ScrollAreaVisibilityState::Hidden),
        scrollbar_x_enabled: Signal::new(false),
        scrollbar_y_enabled: Signal::new(false),
        scrollbar_x_visible: Signal::new(false),
        scrollbar_y_visible: Signal::new(false),
        corner_width: Signal::new(0.0),
        corner_height: Signal::new(0.0),
        viewport_metrics: Signal::new(None),
        pointer_inside: Signal::new(false),
        active_drag_count: Signal::new(0),
        hide_timer_gen: Signal::new(0),
        scrolling_x_timer_gen: Signal::new(0),
        scrolling_y_timer_gen: Signal::new(0),
        hover_hide_delay: Some(hover_hide_delay),
        scrolling_x_delay: Some(scrolling_x_delay),
        scrolling_y_delay: Some(scrolling_y_delay),
        scroll_end_delay: Some(scroll_end_delay),
        idle_hide_delay: Some(idle_hide_delay),
        adapter,
        to_snapshot,
        from_snapshot,
    })
}

/// Allocates a [`ScrollAreaRuntime<ScrollMetricsSnapshot>`] backed by [`NOOP_HOST`].
pub fn use_scroll_area_runtime() -> ScrollAreaRuntime<ScrollMetricsSnapshot> {
    use_scroll_area_runtime_with_host(
        NOOP_HOST,
        &NOOP_SCROLL_AREA_HOST,
        identity_snapshot,
        identity_snapshot,
    )
}

/// Forwards a wheel delta received on a scrollbar to the linked viewport via `adapter`,
/// delegating boundary and clamp calculations to [`compute_forwarded_wheel_scroll`].
pub fn forward_wheel_to_viewport_with_adapter(
    adapter: &dyn ScrollAreaHostAdapter,
    viewport_id: &str,
    delta_x: f64,
    delta_y: f64,
    orientation: Orientation,
    dir: Direction,
) -> bool {
    let Some(metrics) = adapter.read_scroll_metrics(viewport_id) else {
        return false;
    };

    match orientation {
        Orientation::Horizontal => {
            let max_scroll = (metrics.scroll_width - metrics.client_width).max(0.0);
            let Some(next_scroll) = compute_forwarded_wheel_scroll(
                metrics.scroll_left,
                max_scroll,
                delta_x,
                orientation,
                dir,
            ) else {
                return false;
            };
            adapter.set_scroll_position(viewport_id, next_scroll, metrics.scroll_top);
            true
        }
        Orientation::Vertical | Orientation::Both => {
            let max_scroll = (metrics.scroll_height - metrics.client_height).max(0.0);
            let Some(next_scroll) = compute_forwarded_wheel_scroll(
                metrics.scroll_top,
                max_scroll,
                delta_y,
                orientation,
                dir,
            ) else {
                return false;
            };
            adapter.set_scroll_position(viewport_id, metrics.scroll_left, next_scroll);
            true
        }
    }
}

#[cfg(test)]
mod tests {
    use std::{cell::Cell, cell::RefCell, rc::Rc};

    use super::*;
    use crate::host::{ClockHost, HostGuard, next_host_lane_id};

    struct PendingTimer {
        delay_ms: u64,
        armed: Rc<Cell<bool>>,
        cb: Rc<dyn Fn()>,
    }

    struct TimerDropGuard(Rc<Cell<bool>>);
    impl Drop for TimerDropGuard {
        fn drop(&mut self) {
            self.0.set(false);
        }
    }

    thread_local! {
        static MOCK_TIMERS: RefCell<Vec<PendingTimer>> = const { RefCell::new(Vec::new()) };
    }

    struct MockClock;
    impl ClockHost for MockClock {
        fn now_ms(&self) -> Option<u64> {
            Some(0)
        }
        fn local_today_ymd(&self) -> (i32, u8, u8) {
            (2026, 1, 1)
        }
        fn set_timeout(&self, delay_ms: u64, on_fire: Rc<dyn Fn()>) -> Option<HostGuard> {
            let armed = Rc::new(Cell::new(true));
            MOCK_TIMERS.with(|q| {
                q.borrow_mut().push(PendingTimer {
                    delay_ms,
                    armed: Rc::clone(&armed),
                    cb: on_fire,
                });
            });
            Some(HostGuard::new(TimerDropGuard(armed)))
        }
    }

    static MOCK_CLOCK: MockClock = MockClock;

    fn mock_host() -> HostHandle {
        HostHandle::new(
            next_host_lane_id(),
            NOOP_HOST.focus(),
            &MOCK_CLOCK,
            NOOP_HOST.announce(),
        )
    }

    fn drain_armed_timers() -> Vec<u64> {
        let pending = MOCK_TIMERS.with(|q| std::mem::take(&mut *q.borrow_mut()));
        let mut fired = Vec::new();
        for t in pending {
            if t.armed.get() {
                fired.push(t.delay_ms);
                (t.cb)();
            }
        }
        fired
    }

    #[test]
    fn sync_corner_size_resets_to_zero_on_collapse() {
        let mut dom = VirtualDom::new(|| rsx! {});
        dom.rebuild_in_place();
        dom.in_scope(ScopeId::APP, || {
            let mut rt = ScrollAreaRuntime::new();
            rt.sync_corner_size(Orientation::Vertical, 14.0, 200.0);
            rt.sync_corner_size(Orientation::Horizontal, 300.0, 12.0);
            assert_eq!(rt.corner_width(), 14.0);
            assert_eq!(rt.corner_height(), 12.0);

            rt.sync_corner_size(Orientation::Vertical, 0.0, 0.0);
            rt.sync_corner_size(Orientation::Horizontal, 0.0, 0.0);
            assert_eq!(rt.corner_width(), 0.0);
            assert_eq!(rt.corner_height(), 0.0);
        });
    }

    #[test]
    fn clock_backed_hover_hide_and_scroll_mode_timers_fire_and_cancel() {
        MOCK_TIMERS.with(|q| q.borrow_mut().clear());
        let rt_slot: Rc<RefCell<Option<ScrollAreaRuntime>>> = Rc::new(RefCell::new(None));
        let host = mock_host();

        #[component]
        fn Harness(
            rt_slot: Rc<RefCell<Option<ScrollAreaRuntime>>>,
            host: HostHandle,
        ) -> Element {
            let rt = use_scroll_area_runtime_with_host(
                host,
                &NOOP_SCROLL_AREA_HOST,
                identity_snapshot,
                identity_snapshot,
            );
            *rt_slot.borrow_mut() = Some(rt);
            rsx! {}
        }

        let mut dom = VirtualDom::new_with_props(
            Harness,
            HarnessProps {
                rt_slot: Rc::clone(&rt_slot),
                host,
            },
        );
        dom.rebuild_in_place();

        let mut rt = rt_slot.borrow().expect("runtime mounted");
        dom.in_scope(ScopeId::APP, || {
            // Hover hide blocked while dragging, then arms on drag end and hides on timer fire.
            rt.set_pointer_inside(true);
            rt.hover_visible.set(true);
            rt.begin_drag();
            rt.set_pointer_inside(false);
            rt.schedule_hover_hide(50);
            assert!(MOCK_TIMERS.with(|q| q.borrow().is_empty()));

            rt.end_drag(ScrollAreaType::Hover, 50);
            assert_eq!(drain_armed_timers(), vec![50]);
            assert!(!rt.hover_visible());

            // Scroll mode transitions: Hidden -> Scrolling -> (100ms) Idle -> (600ms) Hidden.
            rt.on_viewport_scroll_mode(600);
            assert_eq!(rt.scroll_state(), ScrollAreaVisibilityState::Scrolling);
            assert_eq!(drain_armed_timers(), vec![100]);
            assert_eq!(rt.scroll_state(), ScrollAreaVisibilityState::Idle);
            assert_eq!(drain_armed_timers(), vec![600]);
            assert_eq!(rt.scroll_state(), ScrollAreaVisibilityState::Hidden);

            // Scrolling axis timers set and clear.
            rt.trigger_scrolling(true, true, 150);
            assert!(rt.scrolling_x());
            assert!(rt.scrolling_y());
            assert_eq!(drain_armed_timers(), vec![150, 150]);
            assert!(!rt.scrolling_x());
            assert!(!rt.scrolling_y());
        });
    }
}
