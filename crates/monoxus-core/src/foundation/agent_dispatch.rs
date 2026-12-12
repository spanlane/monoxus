//! Pure thread-local agent action dispatch scope (`GAP-02`).
//!
//! Allows shared runtimes (`calendar`, `range_calendar`, `date_field`, `date_range_field`, etc.)
//! to observe and cancel the active [`ChangeContext`] when an agent dispatcher is running without
//! coupling `monoxus-core` to DOM or JSON serialization dependencies.

use std::cell::RefCell;

use ui_sdk::kernel::ChangeContext;

#[derive(Clone, Copy, Debug)]
struct ActiveAgentDispatchScope {
    ctx: ChangeContext,
    canceled: bool,
}

thread_local! {
    static ACTIVE_AGENT_DISPATCH: RefCell<Option<ActiveAgentDispatchScope>> =
        const { RefCell::new(None) };
}

/// Returns the active [`ChangeContext`] while an agent action dispatcher is running.
pub fn current_change_context() -> Option<ChangeContext> {
    ACTIVE_AGENT_DISPATCH.with(|cell| cell.borrow().map(|scope| scope.ctx))
}

/// Marks the currently executing agent action as canceled by the host or transition gate.
pub fn cancel_current_agent_action() {
    ACTIVE_AGENT_DISPATCH.with(|cell| {
        if let Some(scope) = cell.borrow_mut().as_mut() {
            scope.canceled = true;
            scope.ctx.cancel();
        }
    });
}

/// Returns `true` if the currently executing agent action has been marked canceled.
pub fn is_current_agent_action_canceled() -> bool {
    ACTIVE_AGENT_DISPATCH.with(|cell| {
        cell.borrow()
            .is_some_and(|scope| scope.canceled || scope.ctx.is_canceled())
    })
}

/// RAII scope guard installed by [`enter_agent_dispatch_scope`], restoring any enclosing
/// dispatch scope on drop.
pub struct AgentDispatchScopeGuard {
    previous: Option<ActiveAgentDispatchScope>,
}

impl AgentDispatchScopeGuard {
    /// Enters an active agent dispatch scope for `ctx`.
    pub fn enter(ctx: ChangeContext) -> Self {
        enter_agent_dispatch_scope(ctx)
    }
}

impl Drop for AgentDispatchScopeGuard {
    fn drop(&mut self) {
        let _ = ACTIVE_AGENT_DISPATCH.try_with(|cell| {
            if let Ok(mut slot) = cell.try_borrow_mut() {
                *slot = self.previous;
            }
        });
    }
}

/// Enters an active agent dispatch scope for `ctx`, restoring any outer scope when the
/// returned [`AgentDispatchScopeGuard`] is dropped.
pub fn enter_agent_dispatch_scope(ctx: ChangeContext) -> AgentDispatchScopeGuard {
    let previous = ACTIVE_AGENT_DISPATCH.with(|cell| {
        cell.borrow_mut().replace(ActiveAgentDispatchScope {
            ctx,
            canceled: false,
        })
    });
    AgentDispatchScopeGuard { previous }
}

#[cfg(test)]
mod tests {
    use ui_sdk::kernel::{ChangeContext, ChangeReason, ChangeSource};

    use super::{
        cancel_current_agent_action, current_change_context, enter_agent_dispatch_scope,
        is_current_agent_action_canceled,
    };

    #[test]
    fn agent_dispatch_scope_nests_cancels_and_restores_on_drop() {
        assert_eq!(current_change_context(), None);
        assert!(!is_current_agent_action_canceled());

        let outer_ctx = ChangeContext::new(ChangeReason::ValueChange, ChangeSource::Agent);
        {
            let _outer = enter_agent_dispatch_scope(outer_ctx);
            assert!(current_change_context().is_some());
            assert!(!is_current_agent_action_canceled());

            let inner_ctx = ChangeContext::new(ChangeReason::Open, ChangeSource::Agent);
            {
                let _inner = enter_agent_dispatch_scope(inner_ctx);
                assert_eq!(
                    current_change_context().map(|c| c.reason),
                    Some(ChangeReason::Open)
                );
                cancel_current_agent_action();
                assert!(is_current_agent_action_canceled());
                assert!(current_change_context().is_some_and(|c| c.is_canceled()));
            }

            // Outer scope restored and still uncanceled.
            assert_eq!(
                current_change_context().map(|c| c.reason),
                Some(ChangeReason::ValueChange)
            );
            assert!(!is_current_agent_action_canceled());
        }

        assert_eq!(current_change_context(), None);
        assert!(!is_current_agent_action_canceled());
    }
}
