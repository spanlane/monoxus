use std::cell::{Cell, RefCell};
use std::rc::Rc;

use dioxus::prelude::*;

use super::{
    ClockHost, FocusOrigin, FocusRequest, HostGuard, HostHandle, HostTimerGuard, NOOP_HOST,
    NOOP_LANE_ID, SMOOTH_SCROLL_DURATION_MS, ScrollHost, ScrollMetrics, SmoothScrollController,
    cubic_ease_out, next_host_lane_id, provide_monoxus_host, try_consume_monoxus_host,
    use_monoxus_host_or,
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
    NOOP_HOST.focus().blur_by_id("a");
    NOOP_HOST.announce().announce_polite("noop");
    assert_eq!(NOOP_HOST.scroll().viewport_scroll_metrics("vp"), None);
    assert_eq!(NOOP_HOST.scroll().node_box_padding_and_gap("vp"), None);
    assert!(!NOOP_HOST.scroll().scroll_to("vp", 0.0, 100.0, true));
    assert!(!NOOP_HOST.scroll().prefers_reduced_motion());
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

#[test]
fn focus_request_struct_literal_and_host_handle_new_remain_semver_compatible() {
    // Explicit 2-field struct literal must continue compiling without changes.
    let literal = FocusRequest {
        origin: FocusOrigin::Keyboard,
        prevent_scroll: true,
    };
    let overlay_req = super::OverlayFocusRequest::new(literal).with_focus_visible(Some(false));
    assert_eq!(overlay_req.request, literal);
    assert_eq!(overlay_req.focus_visible, Some(false));

    // 4-arg HostHandle::new defaults scroll and overlay capability traits to NoopHost.
    let lane = next_host_lane_id();
    let base = HostHandle::new(
        lane,
        NOOP_HOST.focus(),
        NOOP_HOST.clock(),
        NOOP_HOST.announce(),
    );
    let built = base
        .with_scroll(NOOP_HOST.scroll())
        .with_overlay_pointer(NOOP_HOST.overlay_pointer())
        .with_overlay_focus(NOOP_HOST.overlay_focus())
        .with_overlay_dismiss(NOOP_HOST.overlay_dismiss())
        .with_overlay_presence(NOOP_HOST.overlay_presence())
        .with_overlay_floating(NOOP_HOST.overlay_floating());
    assert_eq!(base, built);
    assert!(built.overlay_dismiss().is_topmost("any"));
    assert_eq!(built.overlay_presence().enter_frame_count(), 1);
    assert_eq!(built.overlay_presence().deferred_ending_frame_count(), 2);
    assert!(!built.overlay_presence().arms_deferred_exit_in_effect());
    assert_eq!(
        built.overlay_floating().default_position_method(),
        super::FloatingPositionMethod::Absolute
    );
    assert_eq!(
        built.overlay_floating().wrapper_coordinate_mode(),
        super::FloatingWrapperCoordinateMode::TransformTranslate
    );
    assert!(
        built
            .overlay_floating()
            .compute_position(
                &crate::foundation::overlay::floating::FloatingMonitorSpec::new("a", "c"),
                None,
            )
            .is_none()
    );

    // HostFocusTarget equality across Id and Opaque with matching dom_id.
    #[derive(Debug)]
    struct DummyNode(u32);
    impl super::HostFocusNode for DummyNode {
        fn as_any(&self) -> &dyn std::any::Any {
            self
        }
        fn eq_node(&self, other: &dyn super::HostFocusNode) -> bool {
            other
                .as_any()
                .downcast_ref::<Self>()
                .is_some_and(|o| o.0 == self.0)
        }
    }
    let id_target = super::HostFocusTarget::Id("btn-1".to_owned());
    let opaque_same_id = super::HostFocusTarget::Opaque {
        node: Rc::new(DummyNode(1)),
        dom_id: Some("btn-1".to_owned()),
    };
    let opaque_same_node = super::HostFocusTarget::Opaque {
        node: Rc::new(DummyNode(1)),
        dom_id: None,
    };
    assert_eq!(id_target, opaque_same_id);
    assert_eq!(opaque_same_id, opaque_same_node);
    assert_eq!(id_target.id(), Some("btn-1"));
    assert_eq!(opaque_same_node.id(), None);
}

// ---------------------------------------------------------------------------
// Deterministic mock-ClockHost tests for SmoothScrollController
// ---------------------------------------------------------------------------

struct MockFrameEntry {
    armed: Rc<Cell<bool>>,
    on_fire: Rc<dyn Fn()>,
}

struct MockFrameGuard {
    armed: Rc<Cell<bool>>,
    cancelled_count: Rc<Cell<usize>>,
}

impl Drop for MockFrameGuard {
    fn drop(&mut self) {
        if self.armed.replace(false) {
            self.cancelled_count.set(self.cancelled_count.get() + 1);
        }
    }
}

struct MockClockState {
    now_ms: u64,
    scheduled_count: usize,
    cancelled_count: Rc<Cell<usize>>,
    frames: Vec<MockFrameEntry>,
}

impl MockClockState {
    fn new(now_ms: u64) -> Self {
        Self {
            now_ms,
            scheduled_count: 0,
            cancelled_count: Rc::new(Cell::new(0)),
            frames: Vec::new(),
        }
    }
}

thread_local! {
    static SMOOTH_TEST_CLOCK: RefCell<MockClockState> = RefCell::new(MockClockState::new(0));
}

struct DeterministicFrameClock;

impl ClockHost for DeterministicFrameClock {
    fn now_ms(&self) -> Option<u64> {
        Some(SMOOTH_TEST_CLOCK.with(|c| c.borrow().now_ms))
    }

    fn local_today_ymd(&self) -> (i32, u8, u8) {
        (2026, 12, 25)
    }

    fn set_timeout(&self, _delay_ms: u64, _on_fire: Rc<dyn Fn()>) -> Option<HostGuard> {
        None
    }

    fn schedule_next_frame(&self, on_fire: Rc<dyn Fn()>) -> Option<HostGuard> {
        let armed = Rc::new(Cell::new(true));
        let cancelled_count = SMOOTH_TEST_CLOCK.with(|c| {
            let mut st = c.borrow_mut();
            st.scheduled_count += 1;
            st.frames.push(MockFrameEntry {
                armed: Rc::clone(&armed),
                on_fire,
            });
            Rc::clone(&st.cancelled_count)
        });
        Some(HostGuard::new(MockFrameGuard {
            armed,
            cancelled_count,
        }))
    }
}

static DETERMINISTIC_CLOCK: DeterministicFrameClock = DeterministicFrameClock;

fn reset_mock_clock(start_ms: u64) {
    SMOOTH_TEST_CLOCK.with(|c| *c.borrow_mut() = MockClockState::new(start_ms));
}

fn mock_scheduled_frames() -> usize {
    SMOOTH_TEST_CLOCK.with(|c| c.borrow().scheduled_count)
}

fn mock_cancelled_guards() -> usize {
    SMOOTH_TEST_CLOCK.with(|c| c.borrow().cancelled_count.get())
}

fn mock_pending_armed_frames() -> usize {
    SMOOTH_TEST_CLOCK.with(|c| c.borrow().frames.iter().filter(|f| f.armed.get()).count())
}

fn tick_mock_clock_to(next_ms: u64) {
    let entries: Vec<MockFrameEntry> = SMOOTH_TEST_CLOCK.with(|c| {
        let mut st = c.borrow_mut();
        st.now_ms = next_ms;
        std::mem::take(&mut st.frames)
    });
    for entry in entries {
        if entry.armed.replace(false) {
            (entry.on_fire)();
        }
    }
}

#[test]
fn smooth_scroll_fm1_reduced_motion_snaps_immediately_with_zero_frames() {
    reset_mock_clock(1_000);
    let ctrl = SmoothScrollController::new();
    let writes: Rc<RefCell<Vec<(f32, f32)>>> = Rc::new(RefCell::new(Vec::new()));
    let w = Rc::clone(&writes);

    ctrl.scroll_to_with_clock(
        &DETERMINISTIC_CLOCK,
        (0.0, 0.0),
        (10.0, 480.0),
        true,
        true, // prefers_reduced_motion
        Rc::new(move |x, y| w.borrow_mut().push((x, y))),
    );

    assert!(!ctrl.is_animating());
    assert_eq!(mock_scheduled_frames(), 0, "reduced motion must schedule 0 frames");
    assert_eq!(*writes.borrow(), vec![(10.0, 480.0)]);
}

#[test]
fn smooth_scroll_fm2_progresses_monotonically_along_cubic_ease_out_and_lands_exact_at_240ms() {
    reset_mock_clock(1_000);
    let ctrl = SmoothScrollController::new();
    assert_eq!(ctrl.duration_ms(), SMOOTH_SCROLL_DURATION_MS);

    let writes: Rc<RefCell<Vec<f32>>> = Rc::new(RefCell::new(Vec::new()));
    let w = Rc::clone(&writes);
    let start_y = 100.0_f32;
    let target_y = 500.0_f32;

    ctrl.scroll_y_with_clock(
        &DETERMINISTIC_CLOCK,
        start_y,
        target_y,
        true,
        false,
        Rc::new(move |y| w.borrow_mut().push(y)),
    );

    assert!(ctrl.is_animating());
    assert_eq!(mock_scheduled_frames(), 1);
    assert!(writes.borrow().is_empty(), "first write happens on first animation frame");

    let checkpoints_ms = [40_u64, 80, 120, 160, 200, 240];
    for elapsed in checkpoints_ms {
        tick_mock_clock_to(1_000 + elapsed);
    }

    let samples = writes.borrow().clone();
    assert_eq!(samples.len(), checkpoints_ms.len());

    // Monotonic progression along 1 - (1 - t)^3
    for pair in samples.windows(2) {
        assert!(
            pair[1] > pair[0],
            "expected strictly monotonic progression, got {} -> {}",
            pair[0],
            pair[1]
        );
    }

    for (&elapsed, &actual) in checkpoints_ms.iter().zip(samples.iter()) {
        let t = (elapsed as f64) / 240.0;
        let expected = start_y + (f64::from(target_y - start_y) * cubic_ease_out(t)) as f32;
        assert!(
            (actual - expected).abs() <= 1e-4,
            "at elapsed={elapsed}ms expected {expected}, got {actual}"
        );
    }

    assert_eq!(
        *samples.last().unwrap(),
        target_y,
        "must snap to exact target at t = 240ms"
    );
    assert!(!ctrl.is_animating());
    assert_eq!(mock_pending_armed_frames(), 0, "no further frames scheduled after completion");

    // Subsequent ticks after completion perform zero writes.
    tick_mock_clock_to(1_500);
    assert_eq!(writes.borrow().len(), checkpoints_ms.len());
}

#[test]
fn smooth_scroll_fm3_user_scroll_intent_supersede_and_drop_cancel_guard_with_zero_subsequent_writes()
{
    // Case A: user scroll intent mid-flight cancels HostGuard and stops all writes.
    reset_mock_clock(500);
    let ctrl = SmoothScrollController::new();
    let writes: Rc<RefCell<Vec<f32>>> = Rc::new(RefCell::new(Vec::new()));
    let w = Rc::clone(&writes);

    ctrl.scroll_y_with_clock(
        &DETERMINISTIC_CLOCK,
        0.0,
        300.0,
        true,
        false,
        Rc::new(move |y| w.borrow_mut().push(y)),
    );
    tick_mock_clock_to(560);
    assert_eq!(writes.borrow().len(), 1);
    assert!(ctrl.is_animating());
    assert_eq!(mock_pending_armed_frames(), 1);

    ctrl.on_user_scroll();
    assert!(!ctrl.is_animating());
    assert_eq!(mock_cancelled_guards(), 1, "active HostGuard must be cancelled immediately");
    assert_eq!(mock_pending_armed_frames(), 0);

    tick_mock_clock_to(620);
    tick_mock_clock_to(740);
    assert_eq!(
        writes.borrow().len(),
        1,
        "subsequent clock ticks after on_user_scroll must perform zero writes"
    );

    // Case B: superseding scroll_to cancels prior guard and drives only the new target.
    reset_mock_clock(1_000);
    let writes_sup: Rc<RefCell<Vec<f32>>> = Rc::new(RefCell::new(Vec::new()));
    let w1 = Rc::clone(&writes_sup);
    ctrl.scroll_y_with_clock(
        &DETERMINISTIC_CLOCK,
        0.0,
        200.0,
        true,
        false,
        Rc::new(move |y| w1.borrow_mut().push(y)),
    );
    let w2 = Rc::clone(&writes_sup);
    ctrl.scroll_y_with_clock(
        &DETERMINISTIC_CLOCK,
        0.0,
        400.0,
        true,
        false,
        Rc::new(move |y| w2.borrow_mut().push(y)),
    );
    assert_eq!(mock_cancelled_guards(), 1, "superseding scroll must cancel prior HostGuard");
    tick_mock_clock_to(1_240);
    assert_eq!(*writes_sup.borrow(), vec![400.0]);

    // Case C: Drop mid-flight cancels HostGuard so subsequent ticks perform zero writes.
    reset_mock_clock(2_000);
    let writes_drop: Rc<RefCell<Vec<f32>>> = Rc::new(RefCell::new(Vec::new()));
    {
        let owned = SmoothScrollController::new();
        let wd = Rc::clone(&writes_drop);
        owned.scroll_y_with_clock(
            &DETERMINISTIC_CLOCK,
            0.0,
            600.0,
            true,
            false,
            Rc::new(move |y| wd.borrow_mut().push(y)),
        );
        tick_mock_clock_to(2_080);
        assert_eq!(writes_drop.borrow().len(), 1);
        assert_eq!(mock_pending_armed_frames(), 1);
    }
    assert_eq!(mock_cancelled_guards(), 1, "Drop must cancel active HostGuard");
    assert_eq!(mock_pending_armed_frames(), 0);
    tick_mock_clock_to(2_160);
    tick_mock_clock_to(2_240);
    assert_eq!(
        writes_drop.borrow().len(),
        1,
        "subsequent clock ticks after Drop must perform zero writes"
    );
}

#[test]
fn smooth_scroll_fm4_delta_within_half_px_or_non_smooth_snaps_immediately() {
    for (start, target) in [(100.0_f32, 100.5_f32), (100.0, 99.5), (100.0, 100.25), (50.0, 50.0)] {
        reset_mock_clock(100);
        let ctrl = SmoothScrollController::new();
        let writes: Rc<RefCell<Vec<f32>>> = Rc::new(RefCell::new(Vec::new()));
        let w = Rc::clone(&writes);
        ctrl.scroll_y_with_clock(
            &DETERMINISTIC_CLOCK,
            start,
            target,
            true,
            false,
            Rc::new(move |y| w.borrow_mut().push(y)),
        );
        assert!(!ctrl.is_animating());
        assert_eq!(
            mock_scheduled_frames(),
            0,
            "delta <= 0.5px ({start} -> {target}) must snap with 0 frames"
        );
        assert_eq!(*writes.borrow(), vec![target]);
    }

    // `!smooth` with large delta also snaps immediately with 0 frames.
    reset_mock_clock(100);
    let ctrl = SmoothScrollController::new();
    let writes: Rc<RefCell<Vec<f32>>> = Rc::new(RefCell::new(Vec::new()));
    let w = Rc::clone(&writes);
    ctrl.scroll_y_with_clock(
        &DETERMINISTIC_CLOCK,
        0.0,
        900.0,
        false,
        false,
        Rc::new(move |y| w.borrow_mut().push(y)),
    );
    assert!(!ctrl.is_animating());
    assert_eq!(mock_scheduled_frames(), 0);
    assert_eq!(*writes.borrow(), vec![900.0]);
}

#[test]
fn smooth_scroll_controller_drives_host_handle_scroll_trait() {
    thread_local! {
        static MOCK_SCROLL_POS: Cell<(f32, f32)> = const { Cell::new((0.0, 20.0)) };
        static MOCK_REDUCED_MOTION: Cell<bool> = const { Cell::new(false) };
    }

    struct MockScrollHost;

    impl ScrollHost for MockScrollHost {
        fn viewport_scroll_metrics(&self, id: &str) -> Option<ScrollMetrics> {
            (id == "chat-vp").then(|| {
                let (x, y) = MOCK_SCROLL_POS.with(Cell::get);
                ScrollMetrics {
                    scroll_left: f64::from(x),
                    scroll_top: f64::from(y),
                    scroll_width: 400.0,
                    scroll_height: 1200.0,
                    client_width: 400.0,
                    client_height: 300.0,
                }
            })
        }

        fn node_box_padding_and_gap(&self, id: &str) -> Option<(f32, f32, f32)> {
            (id == "chat-content").then_some((12.0, 16.0, 8.0))
        }

        fn scroll_to(&self, id: &str, x: f32, y: f32, _smooth: bool) -> bool {
            if id != "chat-vp" {
                return false;
            }
            MOCK_SCROLL_POS.with(|p| p.set((x, y)));
            true
        }

        fn prefers_reduced_motion(&self) -> bool {
            MOCK_REDUCED_MOTION.with(Cell::get)
        }
    }

    static MOCK_SCROLL: MockScrollHost = MockScrollHost;
    let host = HostHandle::new(
        next_host_lane_id(),
        NOOP_HOST.focus(),
        &DETERMINISTIC_CLOCK,
        NOOP_HOST.announce(),
    )
    .with_scroll(&MOCK_SCROLL);

    assert_eq!(host.scroll().node_box_padding_and_gap("chat-content"), Some((12.0, 16.0, 8.0)));
    assert_eq!(host.scroll().node_box_padding_and_gap("missing"), None);

    reset_mock_clock(0);
    MOCK_SCROLL_POS.with(|p| p.set((0.0, 20.0)));
    MOCK_REDUCED_MOTION.with(|r| r.set(false));

    let ctrl = SmoothScrollController::new();
    assert!(ctrl.scroll_to(host, "chat-vp", 0.0, 220.0, true));
    assert!(ctrl.is_animating());

    tick_mock_clock_to(120);
    let mid_y = MOCK_SCROLL_POS.with(Cell::get).1;
    assert!(mid_y > 20.0 && mid_y < 220.0, "midway scroll expected between 20 and 220, got {mid_y}");

    tick_mock_clock_to(240);
    assert_eq!(MOCK_SCROLL_POS.with(Cell::get), (0.0, 220.0));
    assert!(!ctrl.is_animating());
}
