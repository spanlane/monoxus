//! Shared host-neutral async button action handles (`S2-LD-09`).

use std::{cell::RefCell, future::Future, pin::Pin, rc::Rc};

use dioxus::core::SuperFrom;
use dioxus::prelude::*;

use crate::{
    foundation::overlay::grace::use_cancellable_delay_with_host,
    host::HostHandle,
};

/// Delay before announcing a continuously pending button via polite live region (`S2-LD-09`).
pub const PENDING_ANNOUNCEMENT_DELAY_MS: u64 = 1000;

/// Schedules a delayed polite screen-reader announcement (`PENDING_ANNOUNCEMENT_DELAY_MS`)
/// whenever `effective_pending` remains `true`, cancelling cleanly on completion or unmount
/// via [`CancellableDelay`] (`ClockHost`) and [`AnnounceHost`].
pub fn use_pending_announcement_with_host(
    effective_pending: bool,
    pending_announcement: Option<String>,
    host: HostHandle,
) {
    let mut announce_armed = use_hook(|| CopyValue::new(false));
    let mut announce_msg_slot = use_hook(|| CopyValue::new(pending_announcement.clone()));
    announce_msg_slot.set(pending_announcement);
    let delay = use_cancellable_delay_with_host(host);

    if effective_pending {
        let already_armed = announce_armed.try_read().is_ok_and(|flag| *flag);
        if !already_armed {
            announce_armed.set(true);
            delay.schedule(PENDING_ANNOUNCEMENT_DELAY_MS, move || {
                if announce_armed.try_read().is_ok_and(|armed| *armed) {
                    let custom = announce_msg_slot
                        .try_read()
                        .ok()
                        .and_then(|slot| slot.clone());
                    let message = custom.as_deref().unwrap_or("Loading");
                    if !message.trim().is_empty() {
                        crate::foundation::announce::announce_polite_with_host(host, message);
                    }
                }
            });
        }
    } else if announce_armed.try_read().is_ok_and(|flag| *flag) {
        announce_armed.set(false);
        delay.cancel();
    }
}

/// Zero-overhead `Copy` handle for coordinating an async button action with
/// double-submit guarding and unmount cancellation safety (`S2-LD-09`).
#[derive(Clone, Copy, PartialEq)]
pub struct AsyncActionHandle {
    pending: Signal<bool>,
    generation: CopyValue<u64>,
    alive: CopyValue<bool>,
}

struct AsyncPendingResetGuard {
    pending: Signal<bool>,
    generation: CopyValue<u64>,
    alive: CopyValue<bool>,
    expected_gen: u64,
}

impl Drop for AsyncPendingResetGuard {
    fn drop(&mut self) {
        let still_alive = self.alive.try_read().is_ok_and(|flag| *flag);
        let matches_gen = self
            .generation
            .try_read()
            .is_ok_and(|g| *g == self.expected_gen);
        if still_alive && matches_gen {
            let mut pending = self.pending;
            if let Ok(mut guard) = pending.try_write() {
                *guard = false;
            }
        }
    }
}

impl AsyncActionHandle {
    /// Returns `true` while an async action launched through this handle is in flight,
    /// subscribing the active reactive scope.
    pub fn pending(&self) -> bool {
        (self.pending)()
    }

    /// Non-subscribing, drop-safe check of whether an action is currently in flight.
    pub fn peek_pending(&self) -> bool {
        self.pending.try_peek().is_ok_and(|flag| *flag)
    }

    /// Launches `fut` unless another action is already pending on this handle.
    ///
    /// Automatically clears the pending state when `fut` settles, and never writes
    /// to dropped signals if the owning component unmounts before settlement.
    pub fn run(&self, fut: impl Future<Output = ()> + 'static) {
        if self.peek_pending() || !self.alive.try_read().is_ok_and(|flag| *flag) {
            return;
        }

        let mut gen_slot = self.generation;
        let expected_gen = gen_slot
            .try_write()
            .map(|mut g| {
                *g = g.wrapping_add(1);
                *g
            })
            .unwrap_or(0);

        let mut pending_sig = self.pending;
        if let Ok(mut guard) = pending_sig.try_write() {
            *guard = true;
        }

        let guard = AsyncPendingResetGuard {
            pending: self.pending,
            generation: self.generation,
            alive: self.alive,
            expected_gen,
        };

        dioxus::core::spawn_forever(async move {
            let _reset_guard = guard;
            fut.await;
        });
    }
}

/// Creates a component-scoped [`AsyncActionHandle`] with double-submit guarding
/// and unmount-safe signal writes.
pub fn use_async_action() -> AsyncActionHandle {
    let pending = use_signal(|| false);
    let mut generation = use_hook(|| CopyValue::new(0_u64));
    let mut alive = use_hook(|| CopyValue::new(true));

    use_drop(move || {
        if let Ok(mut flag) = alive.try_write() {
            *flag = false;
        }
        if let Ok(mut g) = generation.try_write() {
            *g = g.wrapping_add(1);
        }
    });

    AsyncActionHandle {
        pending,
        generation,
        alive,
    }
}

type AsyncButtonActionHandler = RefCell<dyn FnMut(MouseEvent) -> Pin<Box<dyn Future<Output = ()>>>>;

/// Cloneable async click action wrapper for `ButtonProps::on_action`.
#[derive(Clone)]
pub struct AsyncButtonAction {
    handler: Rc<AsyncButtonActionHandler>,
}

impl PartialEq for AsyncButtonAction {
    fn eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.handler, &other.handler)
    }
}

impl std::fmt::Debug for AsyncButtonAction {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("AsyncButtonAction(..)")
    }
}

impl AsyncButtonAction {
    /// Wraps an async click handler closure into an [`AsyncButtonAction`].
    pub fn new<F, Fut>(mut handler: F) -> Self
    where
        F: FnMut(MouseEvent) -> Fut + 'static,
        Fut: Future<Output = ()> + 'static,
    {
        Self {
            handler: Rc::new(RefCell::new(move |evt| {
                Box::pin(handler(evt)) as Pin<Box<dyn Future<Output = ()>>>
            })),
        }
    }

    /// Invokes the underlying handler to produce the action future.
    pub fn call(&self, evt: MouseEvent) -> Pin<Box<dyn Future<Output = ()>>> {
        (self.handler.borrow_mut())(evt)
    }
}

/// Marker type for 1-arg `FnMut(MouseEvent) -> Fut` async button action conversions.
pub struct AsyncActionEventClosureMarker;

/// Marker type for 0-arg `FnMut() -> Fut` async button action conversions.
pub struct AsyncActionUnitClosureMarker;

impl<F, Fut> SuperFrom<F, AsyncActionEventClosureMarker> for AsyncButtonAction
where
    F: FnMut(MouseEvent) -> Fut + 'static,
    Fut: Future<Output = ()> + 'static,
{
    fn super_from(input: F) -> Self {
        Self::new(input)
    }
}

impl<F, Fut> SuperFrom<F, AsyncActionUnitClosureMarker> for AsyncButtonAction
where
    F: FnMut() -> Fut + 'static,
    Fut: Future<Output = ()> + 'static,
{
    fn super_from(mut input: F) -> Self {
        Self::new(move |_evt| input())
    }
}

/// Ergonomic wrapper for `Option<AsyncButtonAction>` props so callers may pass bare
/// 1-arg `|evt| async { ... }` closures, 0-arg `|| async { ... }` closures,
/// `AsyncButtonAction`, `Option<AsyncButtonAction>`, or bare `None` seamlessly via `SuperInto`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct OptionalAsyncButtonAction(pub Option<AsyncButtonAction>);

impl OptionalAsyncButtonAction {
    pub fn as_ref(&self) -> Option<&AsyncButtonAction> {
        self.0.as_ref()
    }

    pub fn into_option(self) -> Option<AsyncButtonAction> {
        self.0
    }

    pub fn into_inner(self) -> Option<AsyncButtonAction> {
        self.0
    }

    pub fn is_some(&self) -> bool {
        self.0.is_some()
    }
}

impl From<AsyncButtonAction> for OptionalAsyncButtonAction {
    fn from(action: AsyncButtonAction) -> Self {
        Self(Some(action))
    }
}

impl From<Option<AsyncButtonAction>> for OptionalAsyncButtonAction {
    fn from(action: Option<AsyncButtonAction>) -> Self {
        Self(action)
    }
}

impl<F, Fut> SuperFrom<F, AsyncActionEventClosureMarker> for OptionalAsyncButtonAction
where
    F: FnMut(MouseEvent) -> Fut + 'static,
    Fut: Future<Output = ()> + 'static,
{
    fn super_from(input: F) -> Self {
        Self(Some(AsyncButtonAction::new(input)))
    }
}

impl<F, Fut> SuperFrom<F, AsyncActionUnitClosureMarker> for OptionalAsyncButtonAction
where
    F: FnMut() -> Fut + 'static,
    Fut: Future<Output = ()> + 'static,
{
    fn super_from(mut input: F) -> Self {
        Self(Some(AsyncButtonAction::new(move |_evt| input())))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use dioxus::core::SuperInto;

    fn into_optional_action<M>(val: impl SuperInto<OptionalAsyncButtonAction, M>) -> OptionalAsyncButtonAction {
        val.super_into()
    }

    fn into_action<M>(val: impl SuperInto<AsyncButtonAction, M>) -> AsyncButtonAction {
        val.super_into()
    }

    #[test]
    fn optional_async_button_action_conversions() {
        assert!(!OptionalAsyncButtonAction::default().is_some());
        assert!(OptionalAsyncButtonAction::default().into_option().is_none());

        let bare_none = into_optional_action(None);
        assert!(!bare_none.is_some());
        assert!(bare_none.into_inner().is_none());

        let direct = AsyncButtonAction::new(|_evt: MouseEvent| async {});
        let from_direct = into_optional_action(direct.clone());
        assert!(from_direct.is_some());
        assert_eq!(from_direct.as_ref(), Some(&direct));

        let from_some = into_optional_action(Some(direct.clone()));
        assert_eq!(from_some.into_option(), Some(direct));

        // 1-arg async FnMut closure
        let mut count_event = 0usize;
        let from_event_closure = into_optional_action(move |_evt: MouseEvent| {
            count_event += 1;
            let _ = count_event;
            async {}
        });
        assert!(from_event_closure.is_some());

        // 0-arg async FnMut closure
        let mut count_unit = 0usize;
        let from_unit_closure = into_optional_action(move || {
            count_unit += 1;
            let _ = count_unit;
            async {}
        });
        assert!(from_unit_closure.is_some());

        // Direct AsyncButtonAction SuperInto from 1-arg and 0-arg closures
        let direct_event = into_action(|_evt: MouseEvent| async {});
        let direct_unit = into_action(|| async {});
        assert_ne!(direct_event, direct_unit);
    }

    #[test]
    fn pending_announcement_fires_after_delay_and_cancels_when_cleared() {
        use std::cell::Cell;
        use crate::host::{AnnounceHost, ClockHost, HostGuard, NOOP_HOST, next_host_lane_id};

        struct PendingTimer {
            delay_ms: u64,
            armed: Rc<Cell<bool>>,
            cb: Rc<dyn Fn()>,
        }
        struct DropFlag(Rc<Cell<bool>>);
        impl Drop for DropFlag {
            fn drop(&mut self) {
                self.0.set(false);
            }
        }

        thread_local! {
            static TIMERS: RefCell<Vec<PendingTimer>> = const { RefCell::new(Vec::new()) };
            static ANNOUNCED: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
        }

        struct MockHost;
        impl ClockHost for MockHost {
            fn now_ms(&self) -> Option<u64> {
                Some(0)
            }
            fn local_today_ymd(&self) -> (i32, u8, u8) {
                (2026, 1, 1)
            }
            fn set_timeout(&self, delay_ms: u64, on_fire: Rc<dyn Fn()>) -> Option<HostGuard> {
                let armed = Rc::new(Cell::new(true));
                TIMERS.with(|q| {
                    q.borrow_mut().push(PendingTimer {
                        delay_ms,
                        armed: Rc::clone(&armed),
                        cb: on_fire,
                    });
                });
                Some(HostGuard::new(DropFlag(armed)))
            }
        }
        impl AnnounceHost for MockHost {
            fn announce_polite(&self, text: &str) {
                ANNOUNCED.with(|a| a.borrow_mut().push(text.to_string()));
            }
        }
        static MOCK: MockHost = MockHost;

        TIMERS.with(|q| q.borrow_mut().clear());
        ANNOUNCED.with(|a| a.borrow_mut().clear());
        let host = HostHandle::new(next_host_lane_id(), NOOP_HOST.focus(), &MOCK, &MOCK);

        #[component]
        fn Harness(pending: Signal<bool>, msg: Option<String>, host: HostHandle) -> Element {
            use_pending_announcement_with_host(pending(), msg, host);
            rsx! {}
        }

        let pending_slot: Rc<RefCell<Option<Signal<bool>>>> = Rc::new(RefCell::new(None));
        #[component]
        fn Root(
            pending_slot: Rc<RefCell<Option<Signal<bool>>>>,
            host: HostHandle,
        ) -> Element {
            let pending = use_signal(|| true);
            *pending_slot.borrow_mut() = Some(pending);
            rsx! { Harness { pending, msg: Some("Saving...".to_string()), host } }
        }

        let mut dom = VirtualDom::new_with_props(
            Root,
            RootProps {
                pending_slot: Rc::clone(&pending_slot),
                host,
            },
        );
        dom.rebuild_in_place();

        let pending_timers = TIMERS.with(|q| std::mem::take(&mut *q.borrow_mut()));
        assert_eq!(pending_timers.len(), 1);
        assert_eq!(pending_timers[0].delay_ms, PENDING_ANNOUNCEMENT_DELAY_MS);
        assert!(pending_timers[0].armed.get());
        (pending_timers[0].cb)();
        ANNOUNCED.with(|a| assert_eq!(*a.borrow(), vec!["Saving...".to_string()]));

        // Re-arming then clearing pending must cancel before fire.
        let mut pending = pending_slot.borrow().expect("signal captured");
        dom.in_scope(ScopeId::APP, || pending.set(false));
        dom.render_immediate(&mut dioxus::core::NoOpMutations);
        dom.in_scope(ScopeId::APP, || pending.set(true));
        dom.render_immediate(&mut dioxus::core::NoOpMutations);
        dom.in_scope(ScopeId::APP, || pending.set(false));
        dom.render_immediate(&mut dioxus::core::NoOpMutations);

        let after_cancel = TIMERS.with(|q| std::mem::take(&mut *q.borrow_mut()));
        assert_eq!(after_cancel.len(), 1);
        assert!(!after_cancel[0].armed.get());
    }
}
