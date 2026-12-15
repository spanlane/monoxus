use dioxus::prelude::*;

pub use ui_sdk::foundation::overlay::presence::*;

use crate::foundation::browser::{
    PresenceMonitorEvent, is_element_animating, start_presence_monitor,
};

use super::watcher::{WatcherSlot, use_watcher_slot};

fn extract_inline_style_property(inline_style: &str, property: &str) -> Option<String> {
    let mut found = None;
    for decl in inline_style.split(';') {
        let Some((name, val)) = decl.split_once(':') else {
            continue;
        };
        if name.trim().eq_ignore_ascii_case(property) {
            let trimmed = val.trim();
            if !trimmed.is_empty() {
                found = Some(trimmed.to_owned());
            }
        }
    }
    found
}

fn inline_fill_mode_holds_end(inline_style: &str) -> bool {
    if let Some(fill) = extract_inline_style_property(inline_style, "animation-fill-mode") {
        let mut parts = fill.split(',').peekable();
        return parts.peek().is_some()
            && parts.all(|part| {
                let lower = part.trim().to_ascii_lowercase();
                matches!(lower.as_str(), "forwards" | "both")
            });
    }
    if let Some(anim) = extract_inline_style_property(inline_style, "animation") {
        let mut layers = anim.split(',').peekable();
        return layers.peek().is_some()
            && layers.all(|layer| {
                layer.split_ascii_whitespace().any(|tok| {
                    let lower = tok.to_ascii_lowercase();
                    matches!(lower.as_str(), "forwards" | "both")
                })
            });
    }
    false
}

fn restore_element_fill_mode(element_id: &str, prior_value: Option<&str>) {
    if element_id.is_empty() {
        return;
    }
    if let Some(doc) = oxidase::dom::Document::current()
        && let Some(el) = doc.element_by_id(element_id)
    {
        match prior_value {
            Some(prev) => {
                let _ = el.set_style_property("animation-fill-mode", prev);
            }
            None => {
                let _ = el.remove_style_property("animation-fill-mode");
            }
        }
    }
}

/// Configuration options for [`use_presence_with_options`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PresenceOptions {
    /// Retain DOM mount during exit animations (`PresenceState::Suspended`).
    pub retain_mount: bool,
    /// Keep the DOM node mounted permanently while hidden after exit completes.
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

/// Zero-overhead `Copy` presence handle uniting [`PresenceController`], a [`WatcherSlot`],
/// mount-flush open safety (`bits#2274`), monotonic cycle invalidation, and `animation-fill-mode: forwards`
/// exit flash protection (`radix#1849/#2763`).
#[derive(Clone, Copy, PartialEq)]
pub struct PresenceHandle {
    controller: Signal<PresenceController>,
    transition_status: Signal<TransitionStatus>,
    watcher: WatcherSlot,
    has_mounted: CopyValue<bool>,
    alive: CopyValue<bool>,
    element_id: CopyValue<String>,
    on_complete: CopyValue<Option<EventHandler<bool>>>,
    fill_mode_guard_gen: CopyValue<u64>,
    pending_fill_mode_restore: CopyValue<Option<(String, Option<String>)>>,
    fill_mode_restore_frame: CopyValue<Option<oxidase::frame::FrameRequestGuard>>,
    keep_mounted: CopyValue<bool>,
    starting_frame_gen: CopyValue<u64>,
    starting_frame_guard: CopyValue<Option<oxidase::frame::FrameRequestGuard>>,
    ending_frame_gen: CopyValue<u64>,
    ending_frame_guard: CopyValue<Option<oxidase::frame::FrameRequestGuard>>,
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

    /// Returns `true` when closing is awaiting deferred `data-ending-style` (Frames 0–1 before Frame 2 commit).
    pub fn is_ending_deferred(&self) -> bool {
        self.controller.read().is_ending_deferred()
    }

    /// Returns `true` when the element is configured to remain mounted even when hidden.
    pub fn keep_mounted(&self) -> bool {
        self.keep_mounted.try_read().map(|g| *g).unwrap_or(false)
    }

    /// Returns `true` when the element is kept mounted in the DOM while logically unmounted.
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

    /// Returns `true` when the element should remain mounted in the DOM (subscribing).
    pub fn should_render(&self) -> bool {
        self.keep_mounted() || self.controller.read().should_render()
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

    /// Stops any active presence watcher without mutating controller state.
    pub fn stop(&self) {
        self.watcher.clear();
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
            self.watcher.clear();
            self.cancel_starting_frame();
            self.cancel_ending_frame();
            self.clear_armed_close_cycle();
            self.set_transition_status(TransitionStatus::None);
            self.restore_pending_fill_mode();
            self.notify_complete(false);
        }
    }

    /// Synchronizes `desired_present` against the underlying [`PresenceController`], arming or
    /// invalidating the exit animation watcher strictly outside signal borrows.
    pub fn sync(&self, desired_present: bool, element_id: &str) -> PresenceControllerUpdate {
        let mut id_slot = self.element_id;
        if let Ok(mut current_id) = id_slot.try_write()
            && *current_id != element_id
        {
            *current_id = element_id.to_owned();
        }

        if desired_present {
            self.restore_pending_fill_mode();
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
            self.cancel_starting_frame();
            self.cancel_ending_frame();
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
            self.cancel_starting_frame();
            if !update.should_render() {
                self.cancel_ending_frame();
                self.clear_armed_close_cycle();
                self.watcher.clear();
                self.set_transition_status(TransitionStatus::None);
                if prev_desired && prev_state != PresenceState::Unmounted {
                    self.notify_complete(false);
                }
            }
        } else {
            self.cancel_ending_frame();
            if update.invalidated_close_cycle().is_some() {
                self.watcher.clear();
                self.clear_armed_close_cycle();
            }
            if !prev_desired {
                if update.transition_status().is_starting() {
                    self.set_transition_status(TransitionStatus::Starting);
                    self.schedule_starting_frame();
                } else {
                    self.cancel_starting_frame();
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
            self.cancel_ending_frame();
            self.clear_armed_close_cycle();
            self.watcher.clear();
            self.set_transition_status(TransitionStatus::None);
            if self
                .fill_mode_restore_frame
                .try_read()
                .is_ok_and(|f| f.is_none())
            {
                self.schedule_pending_fill_mode_restore();
            }
            self.notify_complete(false);
        }
        completed
    }

    /// Completes the currently active exit cycle (if any) after applying the `forwards` flash guard.
    pub fn finish_active_exit(&self) -> bool {
        let Some(cycle_id) = self.active_close_cycle() else {
            return false;
        };
        let cid = self
            .element_id
            .try_read()
            .map(|g| g.clone())
            .unwrap_or_default();
        if !cid.is_empty() {
            self.apply_exit_fill_mode_flash_guard(&cid);
        }
        self.complete_close_cycle(cycle_id)
    }

    /// Applies `animation-fill-mode: forwards` post-mutation flush when `TransitionStatus::Ending`
    /// begins (unless inline `animation-fill-mode`/`animation` already holds `forwards`/`both`),
    /// holding the end-frame across the entire exit cycle until completion, reopen, or drop.
    fn arm_exit_start_fill_mode_guard(&self, element_id: &str) {
        if element_id.is_empty() {
            return;
        }
        let Some(doc) = oxidase::dom::Document::current() else {
            return;
        };
        let Some(el) = doc.element_by_id(element_id) else {
            return;
        };

        let raw_style = el.get_attribute("style");
        if raw_style.as_deref().is_some_and(inline_fill_mode_holds_end) {
            return;
        }

        // Cancel any pending restore from an earlier cycle so it cannot race with this exit.
        let mut gen_slot = self.fill_mode_guard_gen;
        let _ = gen_slot.try_write().map(|mut g| *g = g.wrapping_add(1));
        let mut frame_slot = self.fill_mode_restore_frame;
        let _ = frame_slot.try_write().map(|mut w| w.take());

        // Preserve any original inline `animation-fill-mode` prior to applying the `forwards`
        // guard so retained (`force_mount`/`keep_mounted`) or reopened nodes restore cleanly.
        let mut pending_slot = self.pending_fill_mode_restore;
        let already_saved_for_id = pending_slot
            .try_read()
            .ok()
            .and_then(|existing| existing.as_ref().map(|(saved_id, _)| saved_id == element_id))
            .unwrap_or(false);
        if !already_saved_for_id {
            let captured = raw_style
                .as_deref()
                .and_then(|s| extract_inline_style_property(s, "animation-fill-mode"));
            if let Ok(mut w) = pending_slot.try_write() {
                *w = Some((element_id.to_owned(), captured));
            }
        }

        let _ = el.set_style_property("animation-fill-mode", "forwards");
    }

    fn schedule_pending_fill_mode_restore(&self) {
        let has_pending = self
            .pending_fill_mode_restore
            .try_read()
            .is_ok_and(|p| p.is_some());
        if !has_pending {
            return;
        }

        let mut gen_slot = self.fill_mode_guard_gen;
        let expected_gen = gen_slot
            .try_write()
            .map(|mut g| {
                *g = g.wrapping_add(1);
                *g
            })
            .unwrap_or(0);

        let handle = *self;
        let mut frame_slot = self.fill_mode_restore_frame;
        let _ = frame_slot.try_write().map(|mut w| w.take());
        // Schedule via `oxidase::frame::request_next_frame` (not `dioxus::spawn`) so exit
        // completion works safely even when invoked outside an active Dioxus runtime scope.
        match oxidase::frame::request_next_frame(move |_| {
            let gen_matches = handle
                .fill_mode_guard_gen
                .try_read()
                .is_ok_and(|g| *g == expected_gen);
            if !gen_matches {
                return;
            }
            let mut slot = handle.pending_fill_mode_restore;
            let pending = slot.try_write().ok().and_then(|mut w| w.take());
            if let Some((saved_id, saved_val)) = pending {
                restore_element_fill_mode(&saved_id, saved_val.as_deref());
            }
            let mut frame_done = handle.fill_mode_restore_frame;
            let _ = frame_done.try_write().map(|mut w| w.take());
        }) {
            Ok(guard) => {
                if let Ok(mut w) = frame_slot.try_write() {
                    *w = Some(guard);
                }
            }
            Err(_) => {
                self.restore_pending_fill_mode();
            }
        }
    }

    fn apply_exit_fill_mode_flash_guard(&self, element_id: &str) {
        self.arm_exit_start_fill_mode_guard(element_id);
        self.schedule_pending_fill_mode_restore();
    }

    fn restore_pending_fill_mode(&self) {
        let mut gen_slot = self.fill_mode_guard_gen;
        let _ = gen_slot.try_write().map(|mut g| *g = g.wrapping_add(1));
        let mut frame_slot = self.fill_mode_restore_frame;
        let _ = frame_slot.try_write().map(|mut w| w.take());
        let mut pending_slot = self.pending_fill_mode_restore;
        let pending = pending_slot.try_write().ok().and_then(|mut w| w.take());
        if let Some((saved_id, saved_val)) = pending {
            restore_element_fill_mode(&saved_id, saved_val.as_deref());
        }
    }

    fn arm_exit_watcher(&self, element_id: &str, cycle_id: PresenceCloseCycleId) {
        let handle = *self;
        let cid = element_id.to_owned();
        if cid.is_empty() {
            self.complete_close_cycle(cycle_id);
            return;
        }
        self.watcher.arm_with(move |expected_gen| {
            let cid_cb = cid.clone();
            start_presence_monitor(&cid, cycle_id, move |event| {
                if !handle.is_alive() || handle.watcher.generation() != expected_gen {
                    return;
                }
                match event {
                    PresenceMonitorEvent::AnimationEnd {
                        cycle_id: event_cycle,
                        ..
                    } => {
                        // Guard against 1-frame snap-back flash before VDOM unmount (`radix#1849/#2763`).
                        if handle.active_close_cycle() == Some(event_cycle) {
                            if is_element_animating(&cid_cb) {
                                handle.arm_exit_watcher(&cid_cb, event_cycle);
                            } else {
                                handle.apply_exit_fill_mode_flash_guard(&cid_cb);
                                handle.complete_close_cycle(event_cycle);
                            }
                        }
                    }
                    PresenceMonitorEvent::AnimationCancel {
                        cycle_id: event_cycle,
                        ..
                    }
                    | PresenceMonitorEvent::TransitionEnd {
                        cycle_id: event_cycle,
                        ..
                    }
                    | PresenceMonitorEvent::TransitionCancel {
                        cycle_id: event_cycle,
                        ..
                    } => {
                        if handle.active_close_cycle() == Some(event_cycle) {
                            if is_element_animating(&cid_cb) {
                                handle.arm_exit_watcher(&cid_cb, event_cycle);
                            } else {
                                handle.complete_close_cycle(event_cycle);
                            }
                        }
                    }
                    PresenceMonitorEvent::Fallback {
                        cycle_id: event_cycle,
                        ..
                    } => {
                        handle.complete_close_cycle(event_cycle);
                    }
                    PresenceMonitorEvent::Stopped { .. } => {}
                }
            })
        });
    }

    fn set_transition_status(&self, status: TransitionStatus) {
        let mut sig = self.transition_status;
        if let Ok(mut current) = sig.try_write()
            && *current != status
        {
            *current = status;
        }
    }

    fn cancel_starting_frame(&self) {
        let mut gen_slot = self.starting_frame_gen;
        let _ = gen_slot.try_write().map(|mut g| *g = g.wrapping_add(1));
        let mut guard_slot = self.starting_frame_guard;
        let _ = guard_slot.try_write().map(|mut g| g.take());
    }

    fn cancel_ending_frame(&self) {
        let mut gen_slot = self.ending_frame_gen;
        let _ = gen_slot.try_write().map(|mut g| *g = g.wrapping_add(1));
        let mut guard_slot = self.ending_frame_guard;
        let _ = guard_slot.try_write().map(|mut g| g.take());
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

    fn schedule_deferred_ending_frame(&self, element_id: &str, cycle_id: PresenceCloseCycleId) {
        let mut gen_slot = self.ending_frame_gen;
        let expected_gen = gen_slot
            .try_write()
            .map(|mut g| {
                *g = g.wrapping_add(1);
                *g
            })
            .unwrap_or(0);

        let mut guard_slot = self.ending_frame_guard;
        let _ = guard_slot.try_write().map(|mut g| g.take());

        let handle = *self;
        let cid = element_id.to_owned();
        let runtime = dioxus::core::Runtime::try_current();
        let inner_runtime = runtime.clone();
        match oxidase::frame::request_next_frame(move |_| {
            let _rt_guard = runtime
                .as_ref()
                .map(|rt| dioxus::core::RuntimeGuard::new(rt.clone()));
            if !handle.is_alive() {
                return;
            }
            let gen_matches = handle
                .ending_frame_gen
                .try_read()
                .is_ok_and(|g| *g == expected_gen);
            if !gen_matches {
                return;
            }
            let still_deferred = handle
                .controller
                .try_peek()
                .is_ok_and(|c| c.is_ending_deferred() && c.active_close_cycle() == Some(cycle_id));
            if !still_deferred {
                let mut done_slot = handle.ending_frame_guard;
                let _ = done_slot.try_write().map(|mut g| g.take());
                return;
            }

            let inner_handle = handle;
            let inner_rt = inner_runtime.clone();
            match oxidase::frame::request_next_frame(move |_| {
                let _rt_guard = inner_rt
                    .as_ref()
                    .map(|rt| dioxus::core::RuntimeGuard::new(rt.clone()));
                if !inner_handle.is_alive() {
                    return;
                }
                let gen_matches = inner_handle
                    .ending_frame_gen
                    .try_read()
                    .is_ok_and(|g| *g == expected_gen);
                if !gen_matches {
                    return;
                }
                let mut done_slot = inner_handle.ending_frame_guard;
                let _ = done_slot.try_write().map(|mut g| g.take());

                let committed = {
                    let mut ctrl_sig = inner_handle.controller;
                    ctrl_sig
                        .try_write()
                        .is_ok_and(|mut ctrl| ctrl.commit_ending_phase(cycle_id))
                };
                if committed {
                    inner_handle.set_transition_status(TransitionStatus::Ending);
                }
            }) {
                Ok(inner_guard) => {
                    let mut inner_guard_slot = handle.ending_frame_guard;
                    if let Ok(mut g) = inner_guard_slot.try_write() {
                        *g = Some(inner_guard);
                    }
                }
                Err(_) => {
                    let mut done_slot = handle.ending_frame_guard;
                    let _ = done_slot.try_write().map(|mut g| g.take());
                    let committed = {
                        let mut ctrl_sig = handle.controller;
                        ctrl_sig
                            .try_write()
                            .is_ok_and(|mut ctrl| ctrl.commit_ending_phase(cycle_id))
                    };
                    if committed {
                        handle.set_transition_status(TransitionStatus::Ending);
                        handle.set_armed_close_cycle(Some(cycle_id));
                        handle.arm_exit_watcher(&cid, cycle_id);
                    }
                }
            }
        }) {
            Ok(guard) => {
                if let Ok(mut g) = guard_slot.try_write() {
                    *g = Some(guard);
                }
            }
            Err(_) => {
                let committed = {
                    let mut ctrl_sig = self.controller;
                    ctrl_sig
                        .try_write()
                        .is_ok_and(|mut ctrl| ctrl.commit_ending_phase(cycle_id))
                };
                if committed {
                    self.set_transition_status(TransitionStatus::Ending);
                    self.set_armed_close_cycle(Some(cycle_id));
                    self.arm_exit_watcher(element_id, cycle_id);
                }
            }
        }
    }

    fn schedule_starting_frame(&self) {
        let mut gen_slot = self.starting_frame_gen;
        let expected_gen = gen_slot
            .try_write()
            .map(|mut g| {
                *g = g.wrapping_add(1);
                *g
            })
            .unwrap_or(0);

        let mut guard_slot = self.starting_frame_guard;
        let _ = guard_slot.try_write().map(|mut g| g.take());

        let handle = *self;
        let runtime = dioxus::core::Runtime::try_current();
        let inner_runtime = runtime.clone();
        match oxidase::frame::request_next_frame(move |_| {
            let _rt_guard = runtime
                .as_ref()
                .map(|rt| dioxus::core::RuntimeGuard::new(rt.clone()));
            if !handle.is_alive() {
                return;
            }
            let gen_matches = handle
                .starting_frame_gen
                .try_read()
                .is_ok_and(|g| *g == expected_gen);
            if !gen_matches {
                return;
            }
            let still_desired = handle
                .controller
                .try_peek()
                .is_ok_and(|c| c.desired_present());
            if !still_desired {
                let mut done_slot = handle.starting_frame_guard;
                let _ = done_slot.try_write().map(|mut g| g.take());
                return;
            }

            let inner_handle = handle;
            let inner_rt = inner_runtime.clone();
            match oxidase::frame::request_next_frame(move |_| {
                let _rt_guard = inner_rt
                    .as_ref()
                    .map(|rt| dioxus::core::RuntimeGuard::new(rt.clone()));
                if !inner_handle.is_alive() {
                    return;
                }
                let gen_matches = inner_handle
                    .starting_frame_gen
                    .try_read()
                    .is_ok_and(|g| *g == expected_gen);
                if !gen_matches {
                    return;
                }
                let still_desired = inner_handle
                    .controller
                    .try_peek()
                    .is_ok_and(|c| c.desired_present());
                if still_desired {
                    inner_handle.set_transition_status(TransitionStatus::Idle);
                }
                let mut done_slot = inner_handle.starting_frame_guard;
                let _ = done_slot.try_write().map(|mut g| g.take());
            }) {
                Ok(inner_guard) => {
                    let mut inner_guard_slot = handle.starting_frame_guard;
                    if let Ok(mut g) = inner_guard_slot.try_write() {
                        *g = Some(inner_guard);
                    }
                }
                Err(_) => {
                    let mut done_slot = handle.starting_frame_guard;
                    let _ = done_slot.try_write().map(|mut g| g.take());
                    handle.set_transition_status(TransitionStatus::Idle);
                }
            }
        }) {
            Ok(guard) => {
                if let Ok(mut g) = guard_slot.try_write() {
                    *g = Some(guard);
                }
            }
            Err(_) => {
                self.set_transition_status(TransitionStatus::Idle);
            }
        }
    }

    fn notify_complete(&self, open: bool) {
        let cb = self.on_complete.try_read().ok().and_then(|slot| *slot);
        if let Some(handler) = cb {
            handler.call(open);
        }
    }
}

/// Shared zero-overhead presence hook with mount-flush open guard (`bits#2274`), monotonic
/// close-cycle invalidation, `animation-fill-mode: forwards` exit flash guard (`radix#1849/#2763`),
/// and immediate-unmount fallback when no CSS animation/transition is active.
pub fn use_presence(
    desired_present: bool,
    element_id: &str,
    retain_mount: bool,
    on_open_change_complete: Option<EventHandler<bool>>,
) -> PresenceHandle {
    use_presence_with_keep_mounted(
        desired_present,
        element_id,
        retain_mount,
        false,
        on_open_change_complete,
    )
}

/// Extended presence hook supporting `keep_mounted` (preserving DOM mount while hidden) in
/// addition to [`TransitionStatus`] enter/exit lifecycle tracking.
pub fn use_presence_with_keep_mounted(
    desired_present: bool,
    element_id: &str,
    retain_mount: bool,
    keep_mounted: bool,
    on_open_change_complete: Option<EventHandler<bool>>,
) -> PresenceHandle {
    use_presence_with_options(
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

/// Full-featured presence hook supporting `retain_mount`, `keep_mounted`, and symmetric 2-frame
/// `defer_ending_state` (matching `base-ui` `useTransitionStatus(open, true, true)`).
pub fn use_presence_with_options(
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
    let watcher = use_watcher_slot();
    let has_mounted = use_hook(|| CopyValue::new(false));
    let mut alive = use_hook(|| CopyValue::new(true));
    let mut element_id_slot = use_hook(|| CopyValue::new(element_id.to_owned()));
    let mut on_complete = use_hook(|| CopyValue::new(on_open_change_complete));
    let fill_mode_guard_gen = use_hook(|| CopyValue::new(0_u64));
    let pending_fill_mode_restore =
        use_hook(|| CopyValue::new(Option::<(String, Option<String>)>::None));
    let fill_mode_restore_frame =
        use_hook(|| CopyValue::new(Option::<oxidase::frame::FrameRequestGuard>::None));
    let keep_mounted_slot = use_hook(|| CopyValue::new(keep_mounted));
    let starting_frame_gen = use_hook(|| CopyValue::new(0_u64));
    let starting_frame_guard =
        use_hook(|| CopyValue::new(Option::<oxidase::frame::FrameRequestGuard>::None));
    let ending_frame_gen = use_hook(|| CopyValue::new(0_u64));
    let ending_frame_guard =
        use_hook(|| CopyValue::new(Option::<oxidase::frame::FrameRequestGuard>::None));
    let armed_close_cycle = use_hook(|| CopyValue::new(Option::<PresenceCloseCycleId>::None));

    if element_id_slot
        .try_read()
        .is_ok_and(|cur| cur.as_str() != element_id)
    {
        element_id_slot.set(element_id.to_owned());
    }
    on_complete.set(on_open_change_complete);

    let handle = PresenceHandle {
        controller,
        transition_status,
        watcher,
        has_mounted,
        alive,
        element_id: element_id_slot,
        on_complete,
        fill_mode_guard_gen,
        pending_fill_mode_restore,
        fill_mode_restore_frame,
        keep_mounted: keep_mounted_slot,
        starting_frame_gen,
        starting_frame_guard,
        ending_frame_gen,
        ending_frame_guard,
        armed_close_cycle,
    };

    if handle.keep_mounted() != keep_mounted {
        handle.sync_keep_mounted(keep_mounted);
    }

    // Reactively sync `retain_mount` changes before reconciling `desired_present`.
    let retain_changed = controller
        .try_peek()
        .is_ok_and(|c| c.retain_mount() != effective_retain);
    if retain_changed {
        handle.sync_retain_mount(effective_retain);
    }

    // Synchronous render-time reconciliation prevents mount-closed -> immediate-open drops (`bits#2274`).
    let needs_sync = controller
        .try_peek()
        .is_ok_and(|c| c.desired_present() != desired_present);
    if needs_sync {
        handle.sync(desired_present, element_id);
    }

    // Post-mutation flush on `TransitionStatus::Ending`:
    // 1. Apply `animation-fill-mode: forwards` exit-start guard (`P1-DEC-05b`) so finished
    //    exit animations hold their end-frame without 1-frame snap-back flash before unmount.
    // 2. For `defer_ending_state`, arm the exit watcher strictly AFTER `data-ending-style=""`
    //    has committed to the DOM so Frame 0 never trips premature `NoAnimation`.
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
            handle.arm_exit_start_fill_mode_guard(&cid);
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
        watcher.clear();
        handle.cancel_starting_frame();
        handle.cancel_ending_frame();
        handle.clear_armed_close_cycle();
        handle.restore_pending_fill_mode();
    });

    handle
}

#[cfg(test)]
mod tests {
    use super::{TransitionStatus, extract_inline_style_property, inline_fill_mode_holds_end};

    #[test]
    fn transition_status_default_and_accessors() {
        assert_eq!(TransitionStatus::default(), TransitionStatus::None);

        assert_eq!(TransitionStatus::None.as_str(), None);
        assert!(!TransitionStatus::None.is_starting());
        assert!(!TransitionStatus::None.is_idle());
        assert!(!TransitionStatus::None.is_ending());

        assert_eq!(TransitionStatus::Starting.as_str(), Some("starting"));
        assert!(TransitionStatus::Starting.is_starting());
        assert!(!TransitionStatus::Starting.is_idle());
        assert!(!TransitionStatus::Starting.is_ending());

        assert_eq!(TransitionStatus::Idle.as_str(), Some("idle"));
        assert!(!TransitionStatus::Idle.is_starting());
        assert!(TransitionStatus::Idle.is_idle());
        assert!(!TransitionStatus::Idle.is_ending());

        assert_eq!(TransitionStatus::Ending.as_str(), Some("ending"));
        assert!(!TransitionStatus::Ending.is_starting());
        assert!(!TransitionStatus::Ending.is_idle());
        assert!(TransitionStatus::Ending.is_ending());
    }

    #[test]
    fn extract_inline_style_property_edge_cases() {
        assert_eq!(
            extract_inline_style_property("", "animation-fill-mode"),
            None
        );
        assert_eq!(
            extract_inline_style_property("opacity: 1; color: red", "animation-fill-mode"),
            None
        );
        assert_eq!(
            extract_inline_style_property(
                "  Animation-Fill-Mode :  both ; color: red ",
                "animation-fill-mode"
            ),
            Some("both".to_owned())
        );
        assert_eq!(
            extract_inline_style_property(
                "animation-fill-mode: none; animation-fill-mode: backwards",
                "animation-fill-mode"
            ),
            Some("backwards".to_owned())
        );
        assert_eq!(
            extract_inline_style_property(
                "animation-fill-mode: forwards; animation-fill-mode:   ;",
                "animation-fill-mode"
            ),
            Some("forwards".to_owned())
        );
        assert_eq!(
            extract_inline_style_property(
                "malformed-entry; animation-fill-mode: forwards; trailing",
                "animation-fill-mode"
            ),
            Some("forwards".to_owned())
        );
    }

    #[test]
    fn inline_fill_mode_holds_end_detects_forwards_and_both() {
        assert!(!inline_fill_mode_holds_end(""));
        assert!(!inline_fill_mode_holds_end("opacity: 1;"));
        assert!(!inline_fill_mode_holds_end("animation-fill-mode: none;"));
        assert!(!inline_fill_mode_holds_end(
            "animation-fill-mode: backwards;"
        ));
        assert!(inline_fill_mode_holds_end("animation-fill-mode: forwards;"));
        assert!(inline_fill_mode_holds_end("animation-fill-mode: BOTH;"));
        assert!(inline_fill_mode_holds_end(
            "animation-fill-mode: forwards, both;"
        ));
        assert!(!inline_fill_mode_holds_end(
            "animation-fill-mode: forwards, none;"
        ));
        assert!(inline_fill_mode_holds_end(
            "animation: exit 200ms 50ms both;"
        ));
        assert!(inline_fill_mode_holds_end(
            "animation: fade 150ms forwards, slide 150ms both;"
        ));
        assert!(!inline_fill_mode_holds_end(
            "animation: fade 150ms forwards, slide 150ms linear;"
        ));
    }
}
