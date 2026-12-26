//! Host-neutral overlay hover tree (`PopupTree`) and hover-intent / grace-corridor bridge.

use std::{cell::RefCell, rc::Rc};

use dioxus::prelude::*;

use crate::foundation::{
    overlay::grace::{
        CancellableDelay, GraceCorridorHandle, GraceCorridorOutcome, GraceTransit, Point2D,
        use_cancellable_delay_with_host, use_grace_corridor_with_host,
    },
    state::sync_signal,
};
use crate::host::HostHandle;

struct HoverTreeNode {
    node_id: String,
    parent: Option<OverlayHoverTreeContext>,
    open_children: Vec<String>,
    pending_child_close: bool,
    on_cascade_close: Option<Rc<dyn Fn()>>,
    on_child_enter: Option<Rc<dyn Fn()>>,
}

/// Host-neutral `PopupTree` context coordinating parent-child hover veto and cascading hover
/// closes without render-time `Signal` writes.
#[derive(Clone)]
pub struct OverlayHoverTreeContext {
    node: Rc<RefCell<HoverTreeNode>>,
}

impl PartialEq for OverlayHoverTreeContext {
    fn eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.node, &other.node)
    }
}

impl Eq for OverlayHoverTreeContext {}

impl OverlayHoverTreeContext {
    pub fn new(node_id: impl Into<String>, parent: Option<OverlayHoverTreeContext>) -> Self {
        Self {
            node: Rc::new(RefCell::new(HoverTreeNode {
                node_id: node_id.into(),
                parent,
                open_children: Vec::new(),
                pending_child_close: false,
                on_cascade_close: None,
                on_child_enter: None,
            })),
        }
    }

    pub fn node_id(&self) -> String {
        self.node.borrow().node_id.clone()
    }

    pub fn set_callbacks(
        &self,
        on_cascade_close: Option<Rc<dyn Fn()>>,
        on_child_enter: Option<Rc<dyn Fn()>>,
    ) {
        let mut node = self.node.borrow_mut();
        node.on_cascade_close = on_cascade_close;
        node.on_child_enter = on_child_enter;
    }

    /// Registers this node as an open hover child on its parent when `counts_as_floating_child` is
    /// `true`. Inline-nested menus (`is_inline_nested_peek`) pass `false` so they never veto or
    /// cascade parent floating close.
    pub fn notify_self_open(&self, counts_as_floating_child: bool) {
        if !counts_as_floating_child {
            return;
        }
        let (node_id, parent) = {
            let node = self.node.borrow();
            (node.node_id.clone(), node.parent.clone())
        };
        if let Some(parent) = parent {
            let mut p = parent.node.borrow_mut();
            if !p.open_children.iter().any(|id| id == &node_id) {
                p.open_children.push(node_id);
            }
        }
    }

    /// Unregisters this node from its parent's open hover children. When `is_hover_close` is `true`
    /// and the parent now has zero open hover children while `pending_child_close` was marked,
    /// invokes the parent's `on_cascade_close` callback strictly outside the `RefCell` borrow.
    pub fn notify_self_close(&self, is_hover_close: bool) {
        let (node_id, parent) = {
            let mut node = self.node.borrow_mut();
            node.pending_child_close = false;
            (node.node_id.clone(), node.parent.clone())
        };
        if let Some(parent) = parent {
            let cascade_cb = {
                let mut p = parent.node.borrow_mut();
                p.open_children.retain(|id| id != &node_id);
                if is_hover_close && p.open_children.is_empty() && p.pending_child_close {
                    p.pending_child_close = false;
                    p.on_cascade_close.clone()
                } else {
                    None
                }
            };
            if let Some(cb) = cascade_cb {
                cb();
            }
        }
    }

    /// Clears own `pending_child_close` and bubbles `on_child_enter` up the ancestor chain
    /// (cancelling pending close timers and corridors on ancestors) strictly outside `RefCell`
    /// borrows.
    pub fn notify_pointer_enter_self(&self) {
        let mut cursor = {
            let mut node = self.node.borrow_mut();
            node.pending_child_close = false;
            node.parent.clone()
        };
        while let Some(ancestor) = cursor {
            let (cb, next_parent) = {
                let node = ancestor.node.borrow();
                (node.on_child_enter.clone(), node.parent.clone())
            };
            if let Some(cb) = cb {
                cb();
            }
            cursor = next_parent;
        }
    }

    pub fn has_open_hover_child(&self) -> bool {
        !self.node.borrow().open_children.is_empty()
    }

    pub fn mark_pending_child_close(&self) {
        self.node.borrow_mut().pending_child_close = true;
    }

    pub fn clear_pending_child_close(&self) {
        self.node.borrow_mut().pending_child_close = false;
    }

    pub fn is_pending_child_close(&self) -> bool {
        self.node.borrow().pending_child_close
    }
}

/// Creates and provides an [`OverlayHoverTreeContext`] linked to any ancestor hover tree node,
/// capturing the parent once on mount so re-renders never self-consume, and auto-unregistering on
/// `use_drop`.
pub fn use_overlay_hover_tree_node(node_id: String) -> OverlayHoverTreeContext {
    let parent = use_hook(try_consume_context::<OverlayHoverTreeContext>);
    let ctx = use_hook(|| OverlayHoverTreeContext::new(node_id, parent));
    use_context_provider(|| ctx.clone());

    let drop_ctx = ctx.clone();
    use_drop(move || {
        drop_ctx.notify_self_close(false);
    });

    ctx
}

/// Geometry and timing options for hover-intent safe corridors in [`OverlayHoverBridge`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HoverCorridorOptions {
    pub padding: Option<f64>,
    pub require_intent: bool,
    pub stall_timeout_ms: Option<u64>,
}

impl Default for HoverCorridorOptions {
    fn default() -> Self {
        Self {
            padding: Some(5.0),
            require_intent: true,
            stall_timeout_ms: Some(300),
        }
    }
}

/// Zero-overhead `Copy` hover-intent bridge consolidating open/close delays, patient-click
/// promotion, sibling-trigger hit-testing, parent-child `PopupTree` veto, 0ms next-frame close
/// deferral, and safe-polygon grace corridors over [`HostHandle`].
#[derive(Clone, Copy, PartialEq)]
pub struct OverlayHoverBridge {
    host: HostHandle,
    opened_via_hover: Signal<bool>,
    open_delay: CancellableDelay,
    close_delay: CancellableDelay,
    stick_delay: CancellableDelay,
    grace: GraceCorridorHandle,
    close_delay_ms: CopyValue<u64>,
    opened_at_ms: CopyValue<Option<u64>>,
    stick_if_open: CopyValue<bool>,
    tree_node: CopyValue<Option<OverlayHoverTreeContext>>,
    alive: CopyValue<bool>,
}

impl OverlayHoverBridge {
    pub const fn host(&self) -> HostHandle {
        self.host
    }

    pub fn opened_via_hover(&self) -> bool {
        self.opened_via_hover.try_peek().map(|v| *v).unwrap_or(false)
    }

    pub fn set_opened_via_hover(&self, value: bool) {
        let mut sig = self.opened_via_hover;
        sync_signal(&mut sig, value);
    }

    pub fn is_stick_if_open(&self) -> bool {
        self.stick_if_open.try_read().map(|v| *v).unwrap_or(false)
    }

    pub fn close_delay_ms(&self) -> u64 {
        self.close_delay_ms.try_read().map(|v| *v).unwrap_or(0)
    }

    pub fn set_close_delay_ms(&self, ms: u64) {
        let mut slot = self.close_delay_ms;
        if let Ok(mut w) = slot.try_write() {
            *w = ms;
        }
    }

    pub const fn grace(&self) -> GraceCorridorHandle {
        self.grace
    }

    pub fn tree_node(&self) -> Option<OverlayHoverTreeContext> {
        self.tree_node.try_read().ok().and_then(|g| g.clone())
    }

    pub fn set_tree_node(&self, node: Option<OverlayHoverTreeContext>) {
        let mut slot = self.tree_node;
        if let Ok(mut w) = slot.try_write() {
            *w = node;
        }
    }

    /// Cancels pending close timers and grace corridors, notifies ancestor hover tree nodes, and
    /// opens immediately (when `immediate_if_switching || delay_ms == 0`) or schedules `on_open`
    /// after `delay_ms`.
    pub fn schedule_open(
        &self,
        delay_ms: u64,
        close_delay_ms: u64,
        immediate_if_switching: bool,
        on_open: impl FnOnce() + 'static,
    ) {
        self.close_delay.cancel();
        self.grace.clear();
        self.set_close_delay_ms(close_delay_ms);
        if let Some(node) = self.tree_node() {
            node.notify_pointer_enter_self();
        }
        if immediate_if_switching || delay_ms == 0 {
            self.open_delay.cancel();
            on_open();
        } else {
            self.open_delay.schedule(delay_ms, on_open);
        }
    }

    /// Records a hover-initiated open, capturing the current host clock timestamp and arming the
    /// patient-click stickiness window (`patient_click_ms`).
    pub fn record_hover_open(&self, patient_click_ms: u64) {
        let now = self.host.clock().now_ms();
        let mut opened_at = self.opened_at_ms;
        if let Ok(mut w) = opened_at.try_write() {
            *w = now;
        }
        self.set_opened_via_hover(true);
        let mut stick = self.stick_if_open;
        if let Ok(mut w) = stick.try_write() {
            *w = patient_click_ms > 0;
        }
        if patient_click_ms > 0 {
            let handle = *self;
            self.stick_delay.schedule(patient_click_ms, move || {
                if !handle.alive.try_read().is_ok_and(|a| *a) {
                    return;
                }
                let mut s = handle.stick_if_open;
                if let Ok(mut w) = s.try_write() {
                    *w = false;
                }
            });
        } else {
            self.stick_delay.cancel();
        }
    }

    /// Records a click-initiated open, clearing hover ownership and cancelling all hover timers.
    pub fn record_click_open(&self) {
        self.set_opened_via_hover(false);
        self.clear_stick_state();
        self.cancel_all();
    }

    /// Records an overlay close, clearing hover ownership and cancelling all hover timers.
    pub fn record_close(&self) {
        self.set_opened_via_hover(false);
        self.clear_stick_state();
        self.cancel_all();
    }

    /// Evaluates whether a trigger click within `patient_click_ms` of hover-open should promote
    /// the overlay from hover-owned to click-owned instead of toggling it closed.
    pub fn check_patient_click_promotion(&self, patient_click_ms: u64) -> bool {
        if !self.opened_via_hover() {
            return false;
        }
        let within_window = match (
            self.opened_at_ms.try_read().ok().and_then(|g| *g),
            self.host.clock().now_ms(),
        ) {
            (Some(opened_at), Some(now)) => now.saturating_sub(opened_at) < patient_click_ms,
            _ => self.is_stick_if_open(),
        };
        if within_window {
            self.set_opened_via_hover(false);
            self.clear_stick_state();
            self.cancel_all();
            true
        } else {
            false
        }
    }

    /// Handles pointer leaving a trigger element: cancels pending open, checks parent-child hover
    /// veto, hit-tests sibling triggers, starts a safe-polygon grace corridor toward `popup_id`,
    /// and schedules close (using `schedule_next_frame` when `close_delay_ms == 0`).
    #[allow(clippy::too_many_arguments)]
    pub fn on_trigger_leave(
        &self,
        trigger_id: &str,
        popup_id: &str,
        exit_point: Point2D,
        sibling_trigger_ids: &[String],
        opts: HoverCorridorOptions,
        close_delay_ms: u64,
        extra_veto: impl Fn() -> bool + 'static,
        on_close: impl FnOnce() + 'static,
    ) {
        self.open_delay.cancel();
        self.set_close_delay_ms(close_delay_ms);

        if let Some(node) = self.tree_node()
            && node.has_open_hover_child()
        {
            node.mark_pending_child_close();
            return;
        }
        if extra_veto() {
            return;
        }

        let pointer_host = self.host.overlay_pointer();
        for sid in sibling_trigger_ids {
            if sid != trigger_id
                && !sid.is_empty()
                && pointer_host
                    .element_rect(sid)
                    .is_some_and(|rect| rect.contains_point(exit_point))
            {
                return;
            }
        }

        let trigger_rect = (!trigger_id.is_empty())
            .then(|| pointer_host.element_rect(trigger_id))
            .flatten();
        let popup_rect = (!popup_id.is_empty())
            .then(|| pointer_host.element_rect(popup_id))
            .flatten();

        self.start_leave_corridor_or_close(
            trigger_rect,
            popup_rect,
            exit_point,
            false,
            opts,
            close_delay_ms,
            extra_veto,
            on_close,
        );
    }

    /// Handles pointer entering the popup surface: cancels pending close, clears active corridor,
    /// and notifies ancestor hover tree nodes.
    pub fn on_popup_enter(&self) {
        self.close_delay.cancel();
        self.grace.clear();
        if let Some(node) = self.tree_node() {
            node.notify_pointer_enter_self();
        }
    }

    /// Handles pointer leaving the popup surface symmetrically with `has_landed = true` and
    /// `has_open_hover_child` veto.
    #[allow(clippy::too_many_arguments)]
    pub fn on_popup_leave(
        &self,
        trigger_id: &str,
        popup_id: &str,
        exit_point: Point2D,
        opts: HoverCorridorOptions,
        close_delay_ms: u64,
        extra_veto: impl Fn() -> bool + 'static,
        on_close: impl FnOnce() + 'static,
    ) {
        self.set_close_delay_ms(close_delay_ms);

        if let Some(node) = self.tree_node()
            && node.has_open_hover_child()
        {
            node.mark_pending_child_close();
            return;
        }
        if extra_veto() {
            return;
        }

        let pointer_host = self.host.overlay_pointer();
        let popup_rect = (!popup_id.is_empty())
            .then(|| pointer_host.element_rect(popup_id))
            .flatten();
        let trigger_rect = (!trigger_id.is_empty())
            .then(|| pointer_host.element_rect(trigger_id))
            .flatten();

        self.start_leave_corridor_or_close(
            popup_rect,
            trigger_rect,
            exit_point,
            true,
            opts,
            close_delay_ms,
            extra_veto,
            on_close,
        );
    }

    /// Cancels all pending hover timers and stops any active grace corridor.
    pub fn cancel_all(&self) {
        self.open_delay.cancel();
        self.close_delay.cancel();
        self.stick_delay.cancel();
        self.grace.clear();
    }

    fn clear_stick_state(&self) {
        let mut opened_at = self.opened_at_ms;
        if let Ok(mut w) = opened_at.try_write() {
            *w = None;
        }
        let mut stick = self.stick_if_open;
        if let Ok(mut w) = stick.try_write() {
            *w = false;
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn start_leave_corridor_or_close(
        &self,
        from_rect: Option<crate::foundation::overlay::grace::Rect2D>,
        to_rect: Option<crate::foundation::overlay::grace::Rect2D>,
        exit_point: Point2D,
        has_landed: bool,
        opts: HoverCorridorOptions,
        close_delay_ms: u64,
        extra_veto: impl Fn() -> bool + 'static,
        on_close: impl FnOnce() + 'static,
    ) {
        type HoverCloseCallbackCell = Rc<RefCell<Option<Box<dyn FnOnce()>>>>;
        let extra_veto = Rc::new(extra_veto);
        let on_close_cell: HoverCloseCallbackCell =
            Rc::new(RefCell::new(Some(Box::new(on_close))));
        let handle = *self;

        let schedule_close = {
            let extra_veto = Rc::clone(&extra_veto);
            let on_close_cell = Rc::clone(&on_close_cell);
            move || {
                let veto = Rc::clone(&extra_veto);
                let cb_cell = Rc::clone(&on_close_cell);
                let fire = move || {
                    if !handle.alive.try_read().is_ok_and(|a| *a) {
                        return;
                    }
                    if let Some(node) = handle.tree_node()
                        && node.has_open_hover_child()
                    {
                        node.mark_pending_child_close();
                        return;
                    }
                    if veto() {
                        return;
                    }
                    if let Some(cb) = cb_cell.borrow_mut().take() {
                        cb();
                    }
                };
                if close_delay_ms == 0 {
                    handle.close_delay.schedule_next_frame(fire);
                } else {
                    handle.close_delay.schedule(close_delay_ms, fire);
                }
            }
        };

        if let (Some(from_r), Some(to_r)) = (from_rect, to_rect) {
            let mut transit =
                GraceTransit::new(exit_point, from_r, to_r, opts.padding, opts.require_intent);
            if has_landed {
                transit = transit.with_has_landed(true);
            }
            let veto_for_corridor = {
                let extra_veto = Rc::clone(&extra_veto);
                move || {
                    handle
                        .tree_node()
                        .is_some_and(|n| n.has_open_hover_child())
                        || extra_veto()
                }
            };
            self.grace.start_with_exit_point_and_veto(
                exit_point,
                transit,
                opts.stall_timeout_ms,
                veto_for_corridor,
                move |outcome| {
                    if matches!(
                        outcome,
                        GraceCorridorOutcome::ExitedCorridor(_) | GraceCorridorOutcome::Stalled
                    ) {
                        schedule_close();
                    }
                },
            );
        } else {
            schedule_close();
        }
    }
}

/// Allocates an [`OverlayHoverBridge`] bound to `host` with automatic `use_drop` cancellation.
pub fn use_overlay_hover_bridge_with_host(
    host: HostHandle,
    tree_node: Option<OverlayHoverTreeContext>,
) -> OverlayHoverBridge {
    let opened_via_hover = use_signal(|| false);
    let open_delay = use_cancellable_delay_with_host(host);
    let close_delay = use_cancellable_delay_with_host(host);
    let stick_delay = use_cancellable_delay_with_host(host);
    let grace = use_grace_corridor_with_host(host);
    let close_delay_ms = use_hook(|| CopyValue::new(0_u64));
    let opened_at_ms = use_hook(|| CopyValue::new(Option::<u64>::None));
    let stick_if_open = use_hook(|| CopyValue::new(false));
    let tree_node_slot = use_hook(|| CopyValue::new(tree_node));
    let mut alive = use_hook(|| CopyValue::new(true));

    let bridge = OverlayHoverBridge {
        host,
        opened_via_hover,
        open_delay,
        close_delay,
        stick_delay,
        grace,
        close_delay_ms,
        opened_at_ms,
        stick_if_open,
        tree_node: tree_node_slot,
        alive,
    };

    use_drop(move || {
        if let Ok(mut flag) = alive.try_write() {
            *flag = false;
        }
        bridge.cancel_all();
    });

    bridge
}

#[cfg(test)]
mod tests {
    use std::cell::{Cell, RefCell};
    use std::collections::BTreeMap;
    use std::rc::Rc;

    use dioxus::prelude::*;

    use super::{
        HoverCorridorOptions, OverlayHoverBridge, OverlayHoverTreeContext, Point2D,
        use_overlay_hover_bridge_with_host, use_overlay_hover_tree_node,
    };
    use crate::foundation::overlay::grace::Rect2D;
    use crate::host::{
        ClockHost, HostGuard, HostHandle, NOOP_HOST, OverlayPointerHost, OverlayPointerKind,
        next_host_lane_id,
    };

    #[test]
    fn hover_tree_veto_cascade_and_inline_nested_skip() {
        let parent_cascades = Rc::new(Cell::new(0usize));
        let parent_child_enters = Rc::new(Cell::new(0usize));

        let parent = OverlayHoverTreeContext::new("parent", None);
        let pc = Rc::clone(&parent_cascades);
        let pce = Rc::clone(&parent_child_enters);
        parent.set_callbacks(
            Some(Rc::new(move || pc.set(pc.get() + 1))),
            Some(Rc::new(move || pce.set(pce.get() + 1))),
        );

        let floating_child = OverlayHoverTreeContext::new("child-floating", Some(parent.clone()));
        let inline_child = OverlayHoverTreeContext::new("child-inline", Some(parent.clone()));

        // Inline nested child does NOT count as a floating hover child.
        inline_child.notify_self_open(false);
        assert!(!parent.has_open_hover_child());

        // Floating child DOES count and vetoes parent close.
        floating_child.notify_self_open(true);
        assert!(parent.has_open_hover_child());

        // Parent marks pending_child_close when pointer leaves parent while child is open.
        parent.mark_pending_child_close();
        assert!(parent.is_pending_child_close());

        // Pointer entering child bubbles on_child_enter while preserving parent's pending_child_close
        // until the pointer re-enters the parent itself.
        floating_child.notify_pointer_enter_self();
        assert_eq!(parent_child_enters.get(), 1);
        assert!(parent.is_pending_child_close());

        // Child closes via hover -> cascades to parent without re-marking.
        floating_child.notify_self_close(true);
        assert!(!parent.has_open_hover_child());
        assert_eq!(parent_cascades.get(), 1);

        // Re-entering parent itself clears pending_child_close.
        parent.mark_pending_child_close();
        assert!(parent.is_pending_child_close());
        parent.notify_pointer_enter_self();
        assert!(!parent.is_pending_child_close());
    }

    #[test]
    fn hover_bridge_patient_click_zero_ms_next_frame_and_drop_cleanup() {
        struct PendingTimer {
            is_frame: bool,
            armed: Rc<Cell<bool>>,
            on_fire: Rc<dyn Fn()>,
        }
        struct TimerGuard(Rc<Cell<bool>>);
        impl Drop for TimerGuard {
            fn drop(&mut self) {
                self.0.set(false);
            }
        }

        thread_local! {
            static NOW_MS: Cell<u64> = const { Cell::new(1000) };
            static TIMERS: RefCell<Vec<PendingTimer>> = const { RefCell::new(Vec::new()) };
            static RECTS: RefCell<BTreeMap<String, Rect2D>> = const { RefCell::new(BTreeMap::new()) };
        }

        struct MockClock;
        impl ClockHost for MockClock {
            fn now_ms(&self) -> Option<u64> {
                Some(NOW_MS.with(Cell::get))
            }
            fn local_today_ymd(&self) -> (i32, u8, u8) {
                (2026, 12, 21)
            }
            fn set_timeout(&self, _delay_ms: u64, on_fire: Rc<dyn Fn()>) -> Option<HostGuard> {
                let armed = Rc::new(Cell::new(true));
                TIMERS.with(|q| {
                    q.borrow_mut().push(PendingTimer {
                        is_frame: false,
                        armed: Rc::clone(&armed),
                        on_fire,
                    });
                });
                Some(HostGuard::new(TimerGuard(armed)))
            }
            fn schedule_next_frame(&self, on_fire: Rc<dyn Fn()>) -> Option<HostGuard> {
                let armed = Rc::new(Cell::new(true));
                TIMERS.with(|q| {
                    q.borrow_mut().push(PendingTimer {
                        is_frame: true,
                        armed: Rc::clone(&armed),
                        on_fire,
                    });
                });
                Some(HostGuard::new(TimerGuard(armed)))
            }
        }

        struct MockPointer;
        impl OverlayPointerHost for MockPointer {
            fn subscribe_pointer_move(
                &self,
                _on_move: Rc<dyn Fn(Point2D, OverlayPointerKind)>,
            ) -> Option<HostGuard> {
                Some(HostGuard::new(()))
            }
            fn element_rect(&self, id: &str) -> Option<Rect2D> {
                RECTS.with(|m| m.borrow().get(id).copied())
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

        TIMERS.with(|q| q.borrow_mut().clear());
        RECTS.with(|m| {
            let mut map = m.borrow_mut();
            map.clear();
            map.insert("sib-trigger".to_owned(), Rect2D::new(200.0, 0.0, 80.0, 32.0));
        });

        let captured: Rc<RefCell<Option<OverlayHoverBridge>>> = Rc::new(RefCell::new(None));
        let captured_c = Rc::clone(&captured);
        let mounted = Rc::new(Cell::new(true));
        let mounted_c = Rc::clone(&mounted);

        #[component]
        fn Child(
            host: HostHandle,
            captured: Rc<RefCell<Option<OverlayHoverBridge>>>,
        ) -> Element {
            let tree = use_overlay_hover_tree_node("node-1".to_owned());
            let bridge = use_overlay_hover_bridge_with_host(host, Some(tree));
            *captured.borrow_mut() = Some(bridge);
            rsx! {}
        }

        let mut dom = VirtualDom::new_with_props(
            move |()| {
                if mounted_c.get() {
                    rsx! { Child { host, captured: captured_c.clone() } }
                } else {
                    rsx! {}
                }
            },
            (),
        );
        dom.rebuild_in_place();

        let bridge = captured.borrow().expect("hover bridge");

        // 1. Patient-click promotion within threshold.
        NOW_MS.with(|t| t.set(1000));
        bridge.record_hover_open(500);
        assert!(bridge.opened_via_hover());
        NOW_MS.with(|t| t.set(1200));
        assert!(bridge.check_patient_click_promotion(500));
        assert!(!bridge.opened_via_hover());

        // 2. Sibling trigger hit-test suppresses close.
        let closed = Rc::new(Cell::new(0usize));
        let closed_c = Rc::clone(&closed);
        bridge.on_trigger_leave(
            "trigger-1",
            "popup-1",
            Point2D::new(220.0, 16.0),
            &["sib-trigger".to_owned()],
            HoverCorridorOptions::default(),
            0,
            || false,
            move || closed_c.set(closed_c.get() + 1),
        );
        assert_eq!(closed.get(), 0);
        assert!(TIMERS.with(|q| q.borrow().iter().all(|t| !t.is_frame || !t.armed.get())));

        // 3. 0ms close defers via schedule_next_frame so on_popup_enter cancels it.
        TIMERS.with(|q| q.borrow_mut().clear());
        let closed_c = Rc::clone(&closed);
        bridge.on_trigger_leave(
            "trigger-1",
            "popup-1",
            Point2D::new(50.0, 50.0),
            &[],
            HoverCorridorOptions::default(),
            0,
            || false,
            move || closed_c.set(closed_c.get() + 1),
        );
        assert_eq!(closed.get(), 0, "0ms close must not fire synchronously");
        assert!(TIMERS.with(|q| q.borrow().iter().any(|t| t.is_frame && t.armed.get())));
        // Popup enter cancels the next-frame close.
        bridge.on_popup_enter();
        let pending: Vec<PendingTimer> = TIMERS.with(|q| std::mem::take(&mut *q.borrow_mut()));
        for t in pending {
            if t.armed.get() {
                (t.on_fire)();
            }
        }
        assert_eq!(closed.get(), 0, "on_popup_enter must cancel deferred 0ms close");

        // 4. Unmount (`use_drop`) cancels pending timers cleanly.
        let closed_c = Rc::clone(&closed);
        bridge.on_trigger_leave(
            "trigger-1",
            "popup-1",
            Point2D::new(50.0, 50.0),
            &[],
            HoverCorridorOptions::default(),
            0,
            || false,
            move || closed_c.set(closed_c.get() + 1),
        );
        mounted.set(false);
        dom.mark_dirty(ScopeId::APP);
        dom.render_immediate(&mut dioxus::core::NoOpMutations);
        let pending: Vec<PendingTimer> = TIMERS.with(|q| std::mem::take(&mut *q.borrow_mut()));
        for t in pending {
            if t.armed.get() {
                (t.on_fire)();
            }
        }
        assert_eq!(closed.get(), 0, "use_drop must cancel pending close timer");
    }
}
