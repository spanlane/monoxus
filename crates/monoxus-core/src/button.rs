//! Shared host-neutral async button action handles (`S2-LD-09`).

use std::{future::Future, pin::Pin, rc::Rc};

use dioxus::prelude::*;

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

type AsyncButtonActionHandler = dyn Fn(MouseEvent) -> Pin<Box<dyn Future<Output = ()>>>;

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
    pub fn new<F, Fut>(handler: F) -> Self
    where
        F: Fn(MouseEvent) -> Fut + 'static,
        Fut: Future<Output = ()> + 'static,
    {
        Self {
            handler: Rc::new(move |evt| Box::pin(handler(evt))),
        }
    }

    /// Invokes the underlying handler to produce the action future.
    pub fn call(&self, evt: MouseEvent) -> Pin<Box<dyn Future<Output = ()>>> {
        (self.handler)(evt)
    }
}
