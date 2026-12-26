//! Host-neutral presence configuration, `ui-sdk` presence state re-exports, and
//! [`PresenceHandle`] lifecycle orchestration over [`crate::host::OverlayPresenceHost`].

use std::rc::Rc;

use dioxus::prelude::*;
pub use ui_sdk::foundation::overlay::presence::*;

use crate::host::HostHandle;

use super::grace::{GuardSlot, use_guard_slot};

/// Configuration options for `use_presence_with_options`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PresenceOptions {
    /// Retain mount during exit animations (`PresenceState::Suspended`).
    pub retain_mount: bool,
    /// Keep the node mounted permanently while hidden after exit completes.
    pub keep_mounted: bool,
    /// Defer `TransitionStatus::Ending` (`data-ending-style=""`) by 2 animation frames on close
    /// (matching the 2-rAF enter `starting-style` cadence) so height-transitioning disclosures can
    /// snapshot `<H>px` from `height: auto` on Frame 0 before `data-ending-style` applies
    /// `height: 0` on Frame 2.
    pub defer_ending_state: bool,
}

impl PresenceOptions {
    #[inline]
    pub const fn with_retain_mount(mut self, retain_mount: bool) -> Self {
        self.retain_mount = retain_mount;
        self
    }

    #[inline]
    pub const fn with_keep_mounted(mut self, keep_mounted: bool) -> Self {
        self.keep_mounted = keep_mounted;
        self
    }

    #[inline]
    pub const fn with_defer_ending_state(mut self, defer_ending_state: bool) -> Self {
        self.defer_ending_state = defer_ending_state;
        if defer_ending_state {
            self.retain_mount = true;
        }
        self
    }
}

/// Zero-overhead `Copy` presence handle uniting [`PresenceController`], [`TransitionStatus`]
/// enter/exit cadence (`enter_frame_count()` / `deferred_ending_frame_count()`),
/// `keep_mounted`, mount-flush open safety (`bits#2274`), monotonic close-cycle invalidation,
/// and [`crate::host::OverlayPresenceHost`] exit settlement.
#[derive(Clone, Copy, PartialEq)]
pub struct PresenceHandle {
    host: HostHandle,
    controller: Signal<PresenceController>,
    transition_status: Signal<TransitionStatus>,
    exit_guard: GuardSlot,
    starting_frame_guard: GuardSlot,
    ending_frame_guard: GuardSlot,
    has_mounted: CopyValue<bool>,
    alive: CopyValue<bool>,
    element_id: CopyValue<String>,
    on_complete: CopyValue<Option<EventHandler<bool>>>,
    keep_mounted: CopyValue<bool>,
    armed_close_cycle: CopyValue<Option<PresenceCloseCycleId>>,
}

impl PresenceHandle {
    /// Returns the current [`PresenceState`] (subscribing the calling reactive scope).
    pub fn state(&self) -> PresenceState {
        self.controller.read().state()
    }

    /// Returns the current [`TransitionStatus`] (subscribing the calling reactive scope).
    pub fn transition_status(&self) -> TransitionStatus {
        *self.transition_status.read()
    }

    /// Returns `Some("")` while the enter starting-style phase is active (`data-starting-style`).
    pub fn data_starting_style(&self) -> Option<&'static str> {
        self.transition_status().is_starting().then_some("")
    }

    /// Returns `Some("")` while the exit ending-style phase is active (`data-ending-style`).
    pub fn data_ending_style(&self) -> Option<&'static str> {
        self.transition_status().is_ending().then_some("")
    }

    /// Returns `true` when closing is awaiting deferred `data-ending-style` before Frame 2 commit.
    pub fn is_ending_deferred(&self) -> bool {
        self.controller.read().is_ending_deferred()
    }

    /// Returns `true` when the element is configured to remain mounted even when hidden.
    pub fn keep_mounted(&self) -> bool {
        self.keep_mounted.try_read().map(|g| *g).unwrap_or(false)
    }

    /// Returns `true` when the element is kept mounted while logically unmounted.
    pub fn is_hidden(&self) -> bool {
        self.keep_mounted() && !self.controller.read().should_render()
    }

    /// Synchronizes `keep_mounted` reactively if the prop changes post-mount.
    pub fn sync_keep_mounted(&self, keep_mounted: bool) {
        let mut slot = self.keep_mounted;
        if let Ok(mut current) = slot.try_write()
            && *current != keep_mounted
        {
            *current = keep_mounted;
        }
    }

    /// Returns `true` when the element should remain mounted (subscribing).
    pub fn should_render(&self) -> bool {
        self.keep_mounted() || self.controller.read().should_render()
    }

    /// Returns `true` while the element is mounted or exiting
    /// (`PresenceState::Mounted | PresenceState::Suspended`), strictly independent of
    /// `keep_mounted` (subscribing).
    pub fn is_open_or_exiting(&self) -> bool {
        self.controller.read().should_render()
    }

    /// Alias for [`Self::should_render`].
    pub fn is_present(&self) -> bool {
        self.should_render()
    }

    /// Returns the last synchronized `desired_present` target (subscribing).
    pub fn desired_present(&self) -> bool {
        self.controller.read().desired_present()
    }

    /// Returns the active close cycle ID if currently exiting (`PresenceState::Suspended`).
    pub fn active_close_cycle(&self) -> Option<PresenceCloseCycleId> {
        self.controller
            .try_peek()
            .ok()
            .and_then(|c| c.active_close_cycle())
    }

    /// Returns `true` when the owning component has completed its first mount effect flush.
    pub fn has_mounted(&self) -> bool {
        self.has_mounted.try_read().map(|g| *g).unwrap_or(false)
    }

    /// Returns `true` while the owning component has not been dropped.
    pub fn is_alive(&self) -> bool {
        self.alive.try_read().map(|g| *g).unwrap_or(false)
    }

    /// Stops any active exit settlement watcher without mutating controller state.
    pub fn stop(&self) {
        self.exit_guard.clear();
    }

    #[doc(hidden)]
    pub fn controller_transition_status(&self) -> TransitionStatus {
        self.controller
            .try_peek()
            .map(|c| c.transition_status())
            .unwrap_or(TransitionStatus::None)
    }

    #[doc(hidden)]
    pub fn set_transition_status_for_test(&self, status: TransitionStatus) {
        self.set_transition_status(status);
    }

    #[doc(hidden)]
    pub fn finish_enter_frame_for_test(&self) {
        self.finish_enter_frame();
    }

    /// Synchronizes `retain_mount` reactively if the prop changes post-mount.
    ///
    /// When `retain_mount` transitions to `false` while an exit cycle is `Suspended`,
    /// completes the unmount immediately and cancels the active presence watcher.
    pub fn sync_retain_mount(&self, retain_mount: bool) {
        let should_complete_unmount = {
            let mut ctrl_sig = self.controller;
            let Ok(mut ctrl) = ctrl_sig.try_write() else {
                return;
            };
            if ctrl.retain_mount() == retain_mount {
                return;
            }
            let was_suspended = ctrl.state() == PresenceState::Suspended;
            let desired = ctrl.desired_present();
            *ctrl = (*ctrl).with_retained_mount(retain_mount);
            if !retain_mount && !desired && was_suspended {
                let upd = ctrl.sync(false);
                !upd.should_render()
            } else {
                false
            }
        };

        if should_complete_unmount {
            self.exit_guard.clear();
            self.starting_frame_guard.clear();
            self.ending_frame_guard.clear();
            self.clear_armed_close_cycle();
            self.set_transition_status(TransitionStatus::None);
            let cid = self.current_element_id();
            self.host.overlay_presence().on_exit_cleanup(&cid, false);
            self.notify_complete(false);
        }
    }

    /// Synchronizes `desired_present` against the underlying [`PresenceController`], arming or
    /// invalidating exit settlement and frame timers strictly outside signal borrows.
    pub fn sync(&self, desired_present: bool, element_id: &str) -> PresenceControllerUpdate {
        let mut id_slot = self.element_id;
        if let Ok(mut current_id) = id_slot.try_write()
            && *current_id != element_id
        {
            *current_id = element_id.to_owned();
        }

        if desired_present {
            self.host
                .overlay_presence()
                .on_exit_cleanup(element_id, false);
        }

        let (prev_desired, prev_state, update) = {
            let mut ctrl_sig = self.controller;
            let Ok(mut ctrl) = ctrl_sig.try_write() else {
                return PresenceController::new(desired_present).sync(desired_present);
            };
            let prev_d = ctrl.desired_present();
            let prev_s = ctrl.state();
            let upd = ctrl.sync(desired_present);
            (prev_d, prev_s, upd)
        };

        if let Some(cycle_id) = update.started_close_cycle() {
            self.starting_frame_guard.clear();
            self.ending_frame_guard.clear();
            self.clear_armed_close_cycle();
            if update.is_ending_deferred() {
                self.set_transition_status(TransitionStatus::Idle);
                self.schedule_deferred_ending_frame(element_id, cycle_id);
            } else {
                self.set_transition_status(TransitionStatus::Ending);
                self.set_armed_close_cycle(Some(cycle_id));
                self.arm_exit_watcher(element_id, cycle_id);
            }
        } else if !desired_present {
            self.starting_frame_guard.clear();
            if !update.should_render() {
                self.ending_frame_guard.clear();
                self.clear_armed_close_cycle();
                self.exit_guard.clear();
                self.set_transition_status(TransitionStatus::None);
                if prev_desired && prev_state != PresenceState::Unmounted {
                    self.notify_complete(false);
                }
            }
        } else {
            self.ending_frame_guard.clear();
            if update.invalidated_close_cycle().is_some() {
                self.exit_guard.clear();
                self.clear_armed_close_cycle();
            }
            if !prev_desired {
                if update.transition_status().is_starting() {
                    self.set_transition_status(TransitionStatus::Starting);
                    self.schedule_starting_frame();
                } else {
                    self.starting_frame_guard.clear();
                    self.set_transition_status(update.transition_status());
                }
                if self.has_mounted() {
                    self.notify_complete(true);
                }
            }
        }

        update
    }

    /// Completes `cycle_id` if it is still the active close cycle, clearing the watcher and
    /// invoking `on_open_change_complete(false)` once.
    pub fn complete_close_cycle(&self, cycle_id: PresenceCloseCycleId) -> bool {
        if !self.is_alive() {
            return false;
        }
        let completed = {
            let mut ctrl_sig = self.controller;
            let Ok(mut ctrl) = ctrl_sig.try_write() else {
                return false;
            };
            ctrl.complete_close_cycle(cycle_id)
        };
        if completed {
            self.ending_frame_guard.clear();
            self.clear_armed_close_cycle();
            self.exit_guard.clear();
            self.set_transition_status(TransitionStatus::None);
            let cid = self.current_element_id();
            self.host.overlay_presence().on_exit_cleanup(&cid, true);
            self.notify_complete(false);
        }
        completed
    }

    /// Completes the currently active exit cycle (if any), invoking `on_ending_committed` prior to
    /// completing so host flash guards (e.g. DOM `animation-fill-mode: forwards`) run before
    /// unmount.
    pub fn finish_active_exit(&self) -> bool {
        let Some(cycle_id) = self.active_close_cycle() else {
            return false;
        };
        let cid = self.current_element_id();
        if !cid.is_empty() {
            self.host.overlay_presence().on_ending_committed(&cid);
        }
        self.complete_close_cycle(cycle_id)
    }

    fn current_element_id(&self) -> String {
        self.element_id
            .try_read()
            .map(|g| g.clone())
            .unwrap_or_default()
    }

    fn arm_exit_watcher(&self, element_id: &str, cycle_id: PresenceCloseCycleId) {
        if element_id.is_empty() {
            self.complete_close_cycle(cycle_id);
            return;
        }

        let handle = *self;
        let runtime = dioxus::core::Runtime::try_current();
        let mut armed = false;
        self.exit_guard.arm_with(|expected_gen| {
            let guard = handle.host.overlay_presence().arm_exit_settlement(
                element_id,
                cycle_id,
                Rc::new(move |settled_cycle| {
                    let _rt_guard = runtime
                        .as_ref()
                        .map(|rt| dioxus::core::RuntimeGuard::new(rt.clone()));
                    if !handle.is_alive() || handle.exit_guard.generation() != expected_gen {
                        return;
                    }
                    handle.complete_close_cycle(settled_cycle);
                }),
            );
            armed = guard.is_some();
            guard
        });

        if !armed {
            self.complete_close_cycle(cycle_id);
        }
    }

    fn set_transition_status(&self, status: TransitionStatus) {
        let mut sig = self.transition_status;
        if let Ok(mut current) = sig.try_write()
            && *current != status
        {
            *current = status;
        }
    }

    fn set_armed_close_cycle(&self, cycle: Option<PresenceCloseCycleId>) {
        let mut slot = self.armed_close_cycle;
        if let Ok(mut w) = slot.try_write() {
            *w = cycle;
        }
    }

    fn clear_armed_close_cycle(&self) {
        self.set_armed_close_cycle(None);
    }

    fn finish_enter_frame(&self) {
        let mut ctrl_sig = self.controller;
        if let Ok(mut ctrl) = ctrl_sig.try_write() {
            ctrl.complete_enter_frame();
        }
        self.set_transition_status(TransitionStatus::Idle);
    }

    fn schedule_starting_frame(&self) {
        let frames = self.host.overlay_presence().enter_frame_count();
        if frames == 0 {
            self.finish_enter_frame();
            return;
        }
        schedule_starting_frame_step(*self, frames);
    }

    fn schedule_deferred_ending_frame(&self, element_id: &str, cycle_id: PresenceCloseCycleId) {
        let frames = self.host.overlay_presence().deferred_ending_frame_count();
        let arms_in_effect = self.host.overlay_presence().arms_deferred_exit_in_effect();
        if frames == 0 {
            commit_deferred_ending(*self, element_id, cycle_id, arms_in_effect);
            return;
        }
        schedule_deferred_ending_step(
            *self,
            element_id.to_owned(),
            cycle_id,
            frames,
            arms_in_effect,
        );
    }

    fn notify_complete(&self, open: bool) {
        let cb = self.on_complete.try_read().ok().and_then(|slot| *slot);
        if let Some(handler) = cb {
            handler.call(open);
        }
    }
}

fn schedule_starting_frame_step(handle: PresenceHandle, remaining_frames: u8) {
    let runtime = dioxus::core::Runtime::try_current();
    let mut scheduled = false;
    handle.starting_frame_guard.arm_with(|expected_gen| {
        let guard = handle.host.clock().schedule_next_frame(Rc::new(move || {
            let _rt_guard = runtime
                .as_ref()
                .map(|rt| dioxus::core::RuntimeGuard::new(rt.clone()));
            if !handle.is_alive() || handle.starting_frame_guard.generation() != expected_gen {
                return;
            }
            let still_desired = handle
                .controller
                .try_peek()
                .is_ok_and(|c| c.desired_present());
            if !still_desired {
                handle
                    .starting_frame_guard
                    .clear_if_generation(expected_gen);
                return;
            }
            if remaining_frames > 1 {
                schedule_starting_frame_step(handle, remaining_frames - 1);
            } else {
                handle
                    .starting_frame_guard
                    .clear_if_generation(expected_gen);
                handle.finish_enter_frame();
            }
        }));
        scheduled = guard.is_some();
        guard
    });

    if !scheduled {
        handle.finish_enter_frame();
    }
}

fn commit_deferred_ending(
    handle: PresenceHandle,
    element_id: &str,
    cycle_id: PresenceCloseCycleId,
    arms_in_effect: bool,
) {
    let committed = {
        let mut ctrl_sig = handle.controller;
        ctrl_sig
            .try_write()
            .is_ok_and(|mut ctrl| ctrl.commit_ending_phase(cycle_id))
    };
    if committed {
        handle.set_transition_status(TransitionStatus::Ending);
        if !arms_in_effect {
            if !element_id.is_empty() {
                handle.host.overlay_presence().on_ending_committed(element_id);
            }
            handle.set_armed_close_cycle(Some(cycle_id));
            handle.arm_exit_watcher(element_id, cycle_id);
        }
    }
}

fn schedule_deferred_ending_step(
    handle: PresenceHandle,
    element_id: String,
    cycle_id: PresenceCloseCycleId,
    remaining_frames: u8,
    arms_in_effect: bool,
) {
    let runtime = dioxus::core::Runtime::try_current();
    let mut scheduled = false;
    let cid_cb = element_id.clone();
    handle.ending_frame_guard.arm_with(|expected_gen| {
        let guard = handle.host.clock().schedule_next_frame(Rc::new(move || {
            let _rt_guard = runtime
                .as_ref()
                .map(|rt| dioxus::core::RuntimeGuard::new(rt.clone()));
            if !handle.is_alive() || handle.ending_frame_guard.generation() != expected_gen {
                return;
            }
            let still_deferred = handle
                .controller
                .try_peek()
                .is_ok_and(|c| c.is_ending_deferred() && c.active_close_cycle() == Some(cycle_id));
            if !still_deferred {
                handle.ending_frame_guard.clear_if_generation(expected_gen);
                return;
            }
            if remaining_frames > 1 {
                schedule_deferred_ending_step(
                    handle,
                    cid_cb.clone(),
                    cycle_id,
                    remaining_frames - 1,
                    arms_in_effect,
                );
            } else {
                handle.ending_frame_guard.clear_if_generation(expected_gen);
                commit_deferred_ending(handle, &cid_cb, cycle_id, arms_in_effect);
            }
        }));
        scheduled = guard.is_some();
        guard
    });

    if !scheduled {
        // Headless fallback: commit and arm exit settlement immediately.
        commit_deferred_ending(handle, &element_id, cycle_id, false);
    }
}

/// Shared host-neutral presence hook bound to `host`.
pub fn use_presence_with_host(
    host: HostHandle,
    desired_present: bool,
    element_id: &str,
    retain_mount: bool,
    on_open_change_complete: Option<EventHandler<bool>>,
) -> PresenceHandle {
    use_presence_with_keep_mounted_and_host(
        host,
        desired_present,
        element_id,
        retain_mount,
        false,
        on_open_change_complete,
    )
}

/// Extended host-neutral presence hook supporting `keep_mounted`.
pub fn use_presence_with_keep_mounted_and_host(
    host: HostHandle,
    desired_present: bool,
    element_id: &str,
    retain_mount: bool,
    keep_mounted: bool,
    on_open_change_complete: Option<EventHandler<bool>>,
) -> PresenceHandle {
    use_presence_with_options_and_host(
        host,
        desired_present,
        element_id,
        PresenceOptions {
            retain_mount,
            keep_mounted,
            defer_ending_state: false,
        },
        on_open_change_complete,
    )
}

/// Full-featured host-neutral presence hook supporting `retain_mount`, `keep_mounted`, and
/// symmetric deferred ending (`defer_ending_state`).
pub fn use_presence_with_options_and_host(
    host: HostHandle,
    desired_present: bool,
    element_id: &str,
    options: PresenceOptions,
    on_open_change_complete: Option<EventHandler<bool>>,
) -> PresenceHandle {
    let effective_retain = options.retain_mount || options.defer_ending_state;
    let keep_mounted = options.keep_mounted;
    let defer_ending = options.defer_ending_state;

    let controller = use_signal(|| {
        PresenceController::new(desired_present)
            .with_retained_mount(effective_retain)
            .with_defer_ending(defer_ending)
    });
    let transition_status = use_signal(|| {
        if desired_present {
            TransitionStatus::Idle
        } else {
            TransitionStatus::None
        }
    });
    let exit_guard = use_guard_slot();
    let starting_frame_guard = use_guard_slot();
    let ending_frame_guard = use_guard_slot();
    let has_mounted = use_hook(|| CopyValue::new(false));
    let mut alive = use_hook(|| CopyValue::new(true));
    let mut element_id_slot = use_hook(|| CopyValue::new(element_id.to_owned()));
    let mut on_complete = use_hook(|| CopyValue::new(on_open_change_complete));
    let keep_mounted_slot = use_hook(|| CopyValue::new(keep_mounted));
    let armed_close_cycle = use_hook(|| CopyValue::new(Option::<PresenceCloseCycleId>::None));

    if element_id_slot
        .try_read()
        .is_ok_and(|cur| cur.as_str() != element_id)
    {
        element_id_slot.set(element_id.to_owned());
    }
    on_complete.set(on_open_change_complete);

    let handle = PresenceHandle {
        host,
        controller,
        transition_status,
        exit_guard,
        starting_frame_guard,
        ending_frame_guard,
        has_mounted,
        alive,
        element_id: element_id_slot,
        on_complete,
        keep_mounted: keep_mounted_slot,
        armed_close_cycle,
    };

    if handle.keep_mounted() != keep_mounted {
        handle.sync_keep_mounted(keep_mounted);
    }

    let retain_changed = controller
        .try_peek()
        .is_ok_and(|c| c.retain_mount() != effective_retain);
    if retain_changed {
        handle.sync_retain_mount(effective_retain);
    }

    let needs_sync = controller
        .try_peek()
        .is_ok_and(|c| c.desired_present() != desired_present);
    if needs_sync {
        handle.sync(desired_present, element_id);
    }

    // Post-mutation flush on `TransitionStatus::Ending`:
    // 1. Notify host `on_ending_committed` (e.g. DOM `animation-fill-mode: forwards` guard).
    // 2. When `arms_deferred_exit_in_effect()` is true, arm the deferred exit settlement watcher
    //    strictly AFTER `data-ending-style=""` commits to the DOM.
    use_effect(move || {
        let status = *transition_status.read();
        if status != TransitionStatus::Ending {
            return;
        }
        let cid = element_id_slot
            .try_read()
            .map(|g| g.clone())
            .unwrap_or_default();
        if !cid.is_empty() {
            handle.host.overlay_presence().on_ending_committed(&cid);
        }
        if !handle.host.overlay_presence().arms_deferred_exit_in_effect() {
            return;
        }
        let Some((cycle_id, is_deferred)) = controller
            .try_peek()
            .ok()
            .and_then(|c| c.active_close_cycle().map(|id| (id, c.defer_ending())))
        else {
            return;
        };
        if !is_deferred {
            return;
        }
        if armed_close_cycle
            .try_read()
            .is_ok_and(|cur| *cur == Some(cycle_id))
        {
            return;
        }
        handle.set_armed_close_cycle(Some(cycle_id));
        handle.arm_exit_watcher(&cid, cycle_id);
    });

    let mut mounted_effect = has_mounted;
    use_effect(move || {
        if mounted_effect.try_read().is_ok_and(|m| !*m) {
            mounted_effect.set(true);
        }
    });

    use_drop(move || {
        if let Ok(mut flag) = alive.try_write() {
            *flag = false;
        }
        handle.exit_guard.clear();
        handle.starting_frame_guard.clear();
        handle.ending_frame_guard.clear();
        handle.clear_armed_close_cycle();
        let cid = handle.current_element_id();
        handle.host.overlay_presence().on_exit_cleanup(&cid, false);
    });

    handle
}

#[cfg(test)]
mod tests {
    use std::cell::{Cell, RefCell};
    use std::rc::Rc;

    use dioxus::prelude::*;

    use super::{
        PresenceCloseCycleId, PresenceHandle, PresenceOptions, TransitionStatus,
        use_presence_with_options_and_host,
    };
    use crate::host::{
        ClockHost, HostGuard, HostHandle, NOOP_HOST, OverlayPresenceHost, next_host_lane_id,
    };

    #[test]
    fn presence_options_builders_preserve_flags_and_defer_enables_retain() {
        assert_eq!(
            PresenceOptions::default(),
            PresenceOptions {
                retain_mount: false,
                keep_mounted: false,
                defer_ending_state: false,
            }
        );
        let opts = PresenceOptions::default()
            .with_keep_mounted(true)
            .with_defer_ending_state(true);
        assert!(opts.retain_mount);
        assert!(opts.keep_mounted);
        assert!(opts.defer_ending_state);

        let cleared = opts.with_retain_mount(false);
        assert!(!cleared.retain_mount);
    }

    #[test]
    fn presence_handle_supports_1_and_2_enter_frames_and_sync_vs_effect_deferred_exit() {
        type ExitSettleEntry = (PresenceCloseCycleId, Rc<dyn Fn(PresenceCloseCycleId)>);

        thread_local! {
            static FRAME_QUEUE: RefCell<Vec<Rc<dyn Fn()>>> = const { RefCell::new(Vec::new()) };
            static EXIT_ARMED_COUNT: Cell<usize> = const { Cell::new(0) };
            static EXIT_SETTLE_CB: RefCell<Option<ExitSettleEntry>> = const { RefCell::new(None) };
        }

        struct FrameClock;
        impl ClockHost for FrameClock {
            fn now_ms(&self) -> Option<u64> {
                Some(0)
            }
            fn local_today_ymd(&self) -> (i32, u8, u8) {
                (2026, 12, 20)
            }
            fn set_timeout(&self, _delay_ms: u64, on_fire: Rc<dyn Fn()>) -> Option<HostGuard> {
                FRAME_QUEUE.with(|q| q.borrow_mut().push(on_fire));
                Some(HostGuard::new(()))
            }
        }

        struct GpuStylePresence;
        impl OverlayPresenceHost for GpuStylePresence {
            fn enter_frame_count(&self) -> u8 {
                1
            }
            fn arms_deferred_exit_in_effect(&self) -> bool {
                false
            }
            fn arm_exit_settlement(
                &self,
                _element_id: &str,
                cycle_id: PresenceCloseCycleId,
                on_settled: Rc<dyn Fn(PresenceCloseCycleId)>,
            ) -> Option<HostGuard> {
                EXIT_ARMED_COUNT.with(|c| c.set(c.get() + 1));
                EXIT_SETTLE_CB.with(|s| *s.borrow_mut() = Some((cycle_id, on_settled)));
                Some(HostGuard::new(()))
            }
        }

        struct DomStylePresence;
        impl OverlayPresenceHost for DomStylePresence {
            fn enter_frame_count(&self) -> u8 {
                2
            }
            fn arms_deferred_exit_in_effect(&self) -> bool {
                true
            }
            fn arm_exit_settlement(
                &self,
                _element_id: &str,
                cycle_id: PresenceCloseCycleId,
                on_settled: Rc<dyn Fn(PresenceCloseCycleId)>,
            ) -> Option<HostGuard> {
                EXIT_ARMED_COUNT.with(|c| c.set(c.get() + 1));
                EXIT_SETTLE_CB.with(|s| *s.borrow_mut() = Some((cycle_id, on_settled)));
                Some(HostGuard::new(()))
            }
        }

        static CLOCK: FrameClock = FrameClock;
        static GPU_PRESENCE: GpuStylePresence = GpuStylePresence;
        static DOM_PRESENCE: DomStylePresence = DomStylePresence;

        let flush_one_frame = || {
            let batch: Vec<Rc<dyn Fn()>> =
                FRAME_QUEUE.with(|q| std::mem::take(&mut *q.borrow_mut()));
            for cb in batch {
                cb();
            }
        };

        // --- Case 1: 1 enter frame + synchronous Frame-2 deferred exit arming (GPU mode) ---
        FRAME_QUEUE.with(|q| q.borrow_mut().clear());
        EXIT_ARMED_COUNT.with(|c| c.set(0));
        let gpu_host = HostHandle::new(
            next_host_lane_id(),
            NOOP_HOST.focus(),
            &CLOCK,
            NOOP_HOST.announce(),
        )
        .with_overlay_presence(&GPU_PRESENCE);

        let gpu_handle: Rc<RefCell<Option<PresenceHandle>>> = Rc::new(RefCell::new(None));
        let gpu_open: Rc<RefCell<Option<Signal<bool>>>> = Rc::new(RefCell::new(None));
        let gh_c = Rc::clone(&gpu_handle);
        let go_c = Rc::clone(&gpu_open);
        let mut gpu_dom = VirtualDom::new_with_props(
            move |()| {
                let open = use_signal(|| false);
                *go_c.borrow_mut() = Some(open);
                let h = use_presence_with_options_and_host(
                    gpu_host,
                    open(),
                    "gpu-el",
                    PresenceOptions::default().with_defer_ending_state(true),
                    None,
                );
                *gh_c.borrow_mut() = Some(h);
                rsx! {}
            },
            (),
        );
        gpu_dom.rebuild_in_place();

        // Open -> Starting -> 1 frame -> Idle.
        gpu_open.borrow().expect("sig").set(true);
        gpu_dom.render_immediate(&mut dioxus::core::NoOpMutations);
        let gh = gpu_handle.borrow().expect("gh");
        assert_eq!(gh.transition_status(), TransitionStatus::Starting);
        flush_one_frame();
        assert_eq!(gh.transition_status(), TransitionStatus::Idle);

        // Close with defer_ending_state -> 2 frames -> Ending + exit armed synchronously!
        gpu_open.borrow().expect("sig").set(false);
        gpu_dom.render_immediate(&mut dioxus::core::NoOpMutations);
        assert!(gh.is_ending_deferred());
        assert_eq!(EXIT_ARMED_COUNT.with(Cell::get), 0);
        flush_one_frame();
        assert!(gh.is_ending_deferred());
        flush_one_frame();
        assert_eq!(gh.transition_status(), TransitionStatus::Ending);
        assert_eq!(
            EXIT_ARMED_COUNT.with(Cell::get),
            1,
            "GPU mode arms exit settlement synchronously on Frame 2"
        );

        // --- Case 2: 2 enter frames + effect-driven deferred exit arming (DOM mode) ---
        FRAME_QUEUE.with(|q| q.borrow_mut().clear());
        EXIT_ARMED_COUNT.with(|c| c.set(0));
        let dom_host = HostHandle::new(
            next_host_lane_id(),
            NOOP_HOST.focus(),
            &CLOCK,
            NOOP_HOST.announce(),
        )
        .with_overlay_presence(&DOM_PRESENCE);

        let dom_handle: Rc<RefCell<Option<PresenceHandle>>> = Rc::new(RefCell::new(None));
        let dom_open: Rc<RefCell<Option<Signal<bool>>>> = Rc::new(RefCell::new(None));
        let dh_c = Rc::clone(&dom_handle);
        let do_c = Rc::clone(&dom_open);
        let mut web_dom = VirtualDom::new_with_props(
            move |()| {
                let open = use_signal(|| false);
                *do_c.borrow_mut() = Some(open);
                let h = use_presence_with_options_and_host(
                    dom_host,
                    open(),
                    "dom-el",
                    PresenceOptions::default().with_defer_ending_state(true),
                    None,
                );
                *dh_c.borrow_mut() = Some(h);
                rsx! {}
            },
            (),
        );
        web_dom.rebuild_in_place();

        // Open -> Starting -> 1 frame still Starting -> 2nd frame Idle.
        dom_open.borrow().expect("sig").set(true);
        web_dom.render_immediate(&mut dioxus::core::NoOpMutations);
        let dh = dom_handle.borrow().expect("dh");
        assert_eq!(dh.transition_status(), TransitionStatus::Starting);
        flush_one_frame();
        assert_eq!(dh.transition_status(), TransitionStatus::Starting);
        flush_one_frame();
        assert_eq!(dh.transition_status(), TransitionStatus::Idle);

        // Close with defer_ending_state -> 2 frames -> Ending, NOT armed yet until effect runs!
        dom_open.borrow().expect("sig").set(false);
        web_dom.render_immediate(&mut dioxus::core::NoOpMutations);
        flush_one_frame();
        flush_one_frame();
        assert_eq!(dh.transition_status(), TransitionStatus::Ending);
        assert_eq!(
            EXIT_ARMED_COUNT.with(Cell::get),
            0,
            "DOM mode waits for post-mutation use_effect before arming exit settlement"
        );
        web_dom.render_immediate(&mut dioxus::core::NoOpMutations);
        assert_eq!(
            EXIT_ARMED_COUNT.with(Cell::get),
            1,
            "post-mutation use_effect arms exit settlement"
        );
    }
}
