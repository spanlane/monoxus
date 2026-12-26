use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};

use dioxus::prelude::*;
use ui_sdk::avatar::{
    AvatarFallbackAttributes, AvatarFallbackState, AvatarImageAttributes, AvatarImageLoadingStatus,
    AvatarRelationships, AvatarRootAttributes, AvatarStateMachine,
};

use crate::{
    foundation::state::ControllableSignal,
    host::{HostGuard, HostHandle},
};

#[derive(Clone)]
pub struct AvatarContext {
    pub status_ctl: ControllableSignal<AvatarImageLoadingStatus>,
    pub relationships: AvatarRelationships,
    pub image_count: Signal<usize>,
}

impl AvatarContext {
    pub fn new(
        status_ctl: ControllableSignal<AvatarImageLoadingStatus>,
        relationships: AvatarRelationships,
        image_count: Signal<usize>,
    ) -> Self {
        Self {
            status_ctl,
            relationships,
            image_count,
        }
    }

    pub fn status(&self) -> AvatarImageLoadingStatus {
        self.status_ctl.get()
    }

    pub fn relationships(&self) -> &AvatarRelationships {
        &self.relationships
    }

    pub fn root_attributes(&self) -> AvatarRootAttributes {
        AvatarRootAttributes::new(self.status())
    }

    pub fn image_attributes(&self) -> AvatarImageAttributes {
        AvatarImageAttributes::new(self.status())
    }

    pub fn image_attributes_with_keep_mounted(&self, keep_mounted: bool) -> AvatarImageAttributes {
        if keep_mounted {
            AvatarImageAttributes::for_keep_mounted(self.status())
        } else {
            AvatarImageAttributes::new(self.status())
        }
    }

    pub fn fallback_attributes(&self) -> AvatarFallbackAttributes {
        AvatarFallbackAttributes::new(self.status())
    }

    pub fn publish(&self, status: AvatarImageLoadingStatus) {
        if !self.status_ctl.is_controlled() {
            self.status_ctl.set(status);
        }
    }

    pub fn register_image(&self) {
        let mut image_count = self.image_count;
        if let Ok(mut count) = image_count.try_write() {
            *count += 1;
            if *count > 1 {
                #[cfg(debug_assertions)]
                eprintln!(
                    "monoxus::Avatar: multiple AvatarImage children are unsupported; received {}",
                    *count
                );
            }
        }
    }

    pub fn unregister_image(&self) {
        let mut image_count = self.image_count;
        let is_empty = if let Ok(mut count) = image_count.try_write() {
            *count = count.saturating_sub(1);
            *count == 0
        } else {
            false
        };
        if is_empty {
            self.publish(AvatarImageLoadingStatus::Idle);
        }
    }
}

pub fn use_avatar_context() -> AvatarContext {
    use_context::<AvatarContext>()
}

pub fn try_use_avatar_context() -> Option<AvatarContext> {
    try_consume_context::<AvatarContext>()
}

/// Host-neutral generation guard wrapping [`AvatarStateMachine`] and mount liveness.
#[derive(Clone)]
pub struct AvatarImageGeneration {
    state: Rc<RefCell<AvatarStateMachine>>,
    alive: Rc<Cell<bool>>,
}

impl AvatarImageGeneration {
    #[allow(clippy::new_without_default)]
    pub fn new() -> Self {
        Self {
            state: use_hook(|| Rc::new(RefCell::new(AvatarStateMachine::new()))),
            alive: use_hook(|| Rc::new(Cell::new(true))),
        }
    }

    pub fn begin_generation(&self) -> u64 {
        self.state.borrow_mut().begin_generation()
    }

    pub fn owns_generation(&self, generation: u64) -> bool {
        self.state.borrow().owns(generation)
    }

    pub fn owns_generation_fn(&self, generation: u64) -> impl Fn() -> bool + 'static {
        let state = self.state.clone();
        move || state.borrow().owns(generation)
    }

    pub fn transition(
        &self,
        generation: u64,
        status: AvatarImageLoadingStatus,
    ) -> Option<AvatarImageLoadingStatus> {
        self.state.borrow_mut().transition(generation, status)
    }

    pub fn alive(&self) -> Rc<Cell<bool>> {
        self.alive.clone()
    }

    pub fn mark_dead(&self) {
        self.alive.set(false);
    }
}

/// Unified host-neutral delay timer hook for `AvatarFallback`.
///
/// Transition table:
/// - `* -> Loaded`: cancels any active timer and sets `elapsed = false`.
/// - Restarts timer ONLY on initial mount, `delay_ms` change, `Loaded -> !Loaded`,
///   or `Error -> Loading` (retry).
/// - Does NOT restart on forward initial-load progression (`Idle -> Loading`,
///   `Idle -> Error`, `Loading -> Error`).
pub fn use_avatar_fallback_delay_with_host(
    status: AvatarImageLoadingStatus,
    delay_ms: Option<u64>,
    host: &HostHandle,
) -> bool {
    let fallback_state = use_hook(|| Rc::new(RefCell::new(AvatarFallbackState::new())));
    let mut elapsed = use_signal(|| delay_ms.unwrap_or(0) == 0 && !status.is_loaded());
    let timer_slot: Rc<RefCell<Option<HostGuard>>> = use_hook(|| Rc::new(RefCell::new(None)));
    let alive = use_hook(|| Rc::new(Cell::new(true)));
    let last_timer_key =
        use_hook(|| Rc::new(RefCell::new(None::<(AvatarImageLoadingStatus, Option<u64>)>)));

    let timer_key = (status, delay_ms);
    if *last_timer_key.borrow() != Some(timer_key) {
        let prev_key = *last_timer_key.borrow();
        *last_timer_key.borrow_mut() = Some(timer_key);

        if status.is_loaded() {
            *timer_slot.borrow_mut() = None;
            let _ = fallback_state.borrow_mut().begin(false);
            if *elapsed.peek() {
                elapsed.set(false);
            }
        } else {
            let should_restart = match prev_key {
                None => true,
                Some((prev_status, prev_delay)) => {
                    prev_delay != delay_ms
                        || prev_status.is_loaded()
                        || (prev_status == AvatarImageLoadingStatus::Error
                            && status == AvatarImageLoadingStatus::Loading)
                }
            };

            if should_restart {
                *timer_slot.borrow_mut() = None;
                let milliseconds = delay_ms.unwrap_or(0);
                if milliseconds == 0 {
                    let _ = fallback_state.borrow_mut().begin(true);
                    if !*elapsed.peek() {
                        elapsed.set(true);
                    }
                } else {
                    let generation = fallback_state.borrow_mut().begin(false);
                    if *elapsed.peek() {
                        elapsed.set(false);
                    }
                    let alive_cb = alive.clone();
                    let state_cb = fallback_state.clone();
                    let timer_slot_cb = timer_slot.clone();
                    let elapsed_cb = elapsed;
                    if let Some(guard) = host.clock().set_timeout(
                        milliseconds,
                        Rc::new(move || {
                            if alive_cb.get() && state_cb.borrow_mut().finish(generation) {
                                *timer_slot_cb.borrow_mut() = None;
                                let mut elapsed_sig = elapsed_cb;
                                if let Ok(mut guard) = elapsed_sig.try_write() {
                                    *guard = true;
                                }
                            }
                        }),
                    ) {
                        *timer_slot.borrow_mut() = Some(guard);
                    }
                }
            }
        }
    }

    use_drop({
        let alive = alive.clone();
        let fallback_state = fallback_state.clone();
        let timer_slot = timer_slot.clone();
        move || {
            alive.set(false);
            let _ = fallback_state.borrow_mut().begin(false);
            *timer_slot.borrow_mut() = None;
        }
    });

    *elapsed.read() && !status.is_loaded()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::host::ClockHost;

    type ScheduledTimer = (u64, Rc<dyn Fn()>, Rc<Cell<bool>>);

    struct FakeClock {
        scheduled: RefCell<Vec<ScheduledTimer>>,
    }

    impl FakeClock {
        fn new() -> Self {
            Self {
                scheduled: RefCell::new(Vec::new()),
            }
        }

        fn active_count(&self) -> usize {
            self.scheduled
                .borrow()
                .iter()
                .filter(|(_, _, cancelled)| !cancelled.get())
                .count()
        }

        fn fire_latest(&self) {
            let cb = self
                .scheduled
                .borrow()
                .iter()
                .rev()
                .find(|(_, _, cancelled)| !cancelled.get())
                .map(|(_, cb, _)| cb.clone());
            if let Some(cb) = cb {
                cb();
            }
        }
    }

    struct CancelGuard(Rc<Cell<bool>>);
    impl Drop for CancelGuard {
        fn drop(&mut self) {
            self.0.set(true);
        }
    }

    impl ClockHost for FakeClock {
        fn now_ms(&self) -> Option<u64> {
            Some(0)
        }
        fn local_today_ymd(&self) -> (i32, u8, u8) {
            (2026, 1, 1)
        }
        fn set_timeout(&self, delay_ms: u64, on_fire: Rc<dyn Fn()>) -> Option<HostGuard> {
            let cancelled = Rc::new(Cell::new(false));
            self.scheduled
                .borrow_mut()
                .push((delay_ms, on_fire, cancelled.clone()));
            Some(HostGuard::new(CancelGuard(cancelled)))
        }
    }

    #[test]
    fn fallback_delay_transition_table_matches_unified_contract() {
        use crate::host::{NOOP_HOST, NOOP_LANE_ID};

        let clock: &'static FakeClock = Box::leak(Box::new(FakeClock::new()));
        let host = HostHandle::new(NOOP_LANE_ID, NOOP_HOST.focus(), clock, NOOP_HOST.announce());
        let status_sig_slot: Rc<RefCell<Option<Signal<AvatarImageLoadingStatus>>>> =
            Rc::new(RefCell::new(None));
        let visible_cell = Rc::new(Cell::new(false));

        #[derive(Props, Clone)]
        struct HarnessProps {
            host: HostHandle,
            status_sig_slot: Rc<RefCell<Option<Signal<AvatarImageLoadingStatus>>>>,
            visible: Rc<Cell<bool>>,
        }
        impl PartialEq for HarnessProps {
            fn eq(&self, _other: &Self) -> bool {
                true
            }
        }

        #[component]
        fn Harness(props: HarnessProps) -> Element {
            let status_sig = use_signal(|| AvatarImageLoadingStatus::Idle);
            *props.status_sig_slot.borrow_mut() = Some(status_sig);
            let visible =
                use_avatar_fallback_delay_with_host(*status_sig.read(), Some(300), &props.host);
            props.visible.set(visible);
            rsx! { div {} }
        }

        let mut dom = VirtualDom::new_with_props(
            Harness,
            HarnessProps {
                host,
                status_sig_slot: status_sig_slot.clone(),
                visible: visible_cell.clone(),
            },
        );
        dom.rebuild_in_place();
        let mut status_sig = status_sig_slot.borrow().expect("signal captured");
        assert_eq!(clock.scheduled.borrow().len(), 1);
        assert_eq!(clock.active_count(), 1);
        assert!(!visible_cell.get());

        // Forward initial-load progression: Idle -> Loading -> Error MUST NOT restart timer.
        for next in [
            AvatarImageLoadingStatus::Loading,
            AvatarImageLoadingStatus::Error,
        ] {
            status_sig.set(next);
            dom.render_immediate(&mut dioxus::core::NoOpMutations);
            assert_eq!(clock.scheduled.borrow().len(), 1);
            assert_eq!(clock.active_count(), 1);
        }

        // Firing timer makes fallback visible.
        clock.fire_latest();
        dom.render_immediate(&mut dioxus::core::NoOpMutations);
        assert!(visible_cell.get());

        // Error -> Loading (retry) MUST restart timer.
        status_sig.set(AvatarImageLoadingStatus::Loading);
        dom.render_immediate(&mut dioxus::core::NoOpMutations);
        assert_eq!(clock.scheduled.borrow().len(), 2);
        assert!(!visible_cell.get());

        // * -> Loaded cancels timer & hides fallback.
        status_sig.set(AvatarImageLoadingStatus::Loaded);
        dom.render_immediate(&mut dioxus::core::NoOpMutations);
        assert_eq!(clock.active_count(), 0);
        assert!(!visible_cell.get());

        // Loaded -> Error MUST restart timer.
        status_sig.set(AvatarImageLoadingStatus::Error);
        dom.render_immediate(&mut dioxus::core::NoOpMutations);
        assert_eq!(clock.scheduled.borrow().len(), 3);
        assert_eq!(clock.active_count(), 1);
    }
}
