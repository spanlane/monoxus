//! Re-entrancy-safe overlay Escape-key guard registry and context.

use std::{cell::RefCell, collections::BTreeMap, rc::Rc};

use dioxus::prelude::*;

/// Guard callback invoked before an overlay consumes an Escape key press.
///
/// Returning `true` indicates that the guard handled Escape and the enclosing overlay should not
/// dismiss.
pub type OverlayEscapeGuardFn = Rc<dyn Fn() -> bool>;

/// Registry of active Escape-key guards owned by an overlay layer.
#[derive(Clone, Default)]
pub struct OverlayEscapeGuardRegistry {
    guards: Rc<RefCell<BTreeMap<String, OverlayEscapeGuardFn>>>,
}

impl OverlayEscapeGuardRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn register(&self, id: impl Into<String>, guard: OverlayEscapeGuardFn) {
        self.guards.borrow_mut().insert(id.into(), guard);
    }

    /// Registers a mutable Escape-key guard wrapped in a re-entrancy-safe [`RefCell`].
    pub fn register_mut(&self, id: impl Into<String>, guard: impl FnMut() -> bool + 'static) {
        let cell = RefCell::new(guard);
        self.register(
            id,
            Rc::new(move || cell.try_borrow_mut().is_ok_and(|mut f| f())),
        );
    }

    pub fn unregister(&self, id: &str) {
        self.guards.borrow_mut().remove(id);
    }

    /// Invokes registered guards in key order until one returns `true`.
    ///
    /// Clones the guard handles before invocation so the `RefCell` borrow is dropped prior to
    /// calling any guard, allowing guards to safely register or unregister entries re-entrantly.
    pub fn try_consume_escape(&self) -> bool {
        let guards: Vec<OverlayEscapeGuardFn> = self.guards.borrow().values().cloned().collect();
        for guard in guards {
            if guard() {
                return true;
            }
        }
        false
    }
}

struct OverlayEscapeGuardInner {
    on_register: Box<dyn Fn(String, OverlayEscapeGuardFn)>,
    on_unregister: Box<dyn Fn(String)>,
}

/// Context allowing descendant widgets to register Escape-key guards with an enclosing overlay.
#[derive(Clone)]
pub struct OverlayEscapeGuardContext {
    inner: Rc<OverlayEscapeGuardInner>,
}

impl PartialEq for OverlayEscapeGuardContext {
    fn eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.inner, &other.inner)
    }
}

impl Eq for OverlayEscapeGuardContext {}

impl OverlayEscapeGuardContext {
    pub fn new(
        on_register: impl Fn(String, OverlayEscapeGuardFn) + 'static,
        on_unregister: impl Fn(String) + 'static,
    ) -> Self {
        Self {
            inner: Rc::new(OverlayEscapeGuardInner {
                on_register: Box::new(on_register),
                on_unregister: Box::new(on_unregister),
            }),
        }
    }

    pub fn from_registry(registry: OverlayEscapeGuardRegistry) -> Self {
        let reg_add = registry.clone();
        let reg_remove = registry;
        Self::new(
            move |id, guard| reg_add.register(id, guard),
            move |id| reg_remove.unregister(&id),
        )
    }

    pub fn register(&self, id: impl Into<String>, guard: OverlayEscapeGuardFn) {
        (self.inner.on_register)(id.into(), guard);
    }

    /// Registers a mutable Escape-key guard wrapped in a re-entrancy-safe [`RefCell`].
    pub fn register_mut(&self, id: impl Into<String>, guard: impl FnMut() -> bool + 'static) {
        let cell = RefCell::new(guard);
        self.register(
            id,
            Rc::new(move || cell.try_borrow_mut().is_ok_and(|mut f| f())),
        );
    }

    pub fn unregister(&self, id: &str) {
        (self.inner.on_unregister)(id.to_owned());
    }
}

/// Returns the enclosing [`OverlayEscapeGuardContext`], if one has been provided.
pub fn try_use_overlay_escape_guard() -> Option<OverlayEscapeGuardContext> {
    try_consume_context::<OverlayEscapeGuardContext>()
}

#[cfg(test)]
mod tests {
    use std::{cell::Cell, rc::Rc};

    use super::{OverlayEscapeGuardContext, OverlayEscapeGuardRegistry};

    #[test]
    fn registry_try_consume_escape_is_reentrancy_safe_and_supports_register_mut() {
        let registry = OverlayEscapeGuardRegistry::new();
        let ctx = OverlayEscapeGuardContext::from_registry(registry.clone());
        let added_calls = Rc::new(Cell::new(0usize));

        let reg_for_guard = registry.clone();
        let added_for_guard = Rc::clone(&added_calls);
        ctx.register(
            "self-mutating",
            Rc::new(move || {
                reg_for_guard.unregister("self-mutating");
                let calls = Rc::clone(&added_for_guard);
                reg_for_guard.register_mut("added-mut", {
                    let mut count = 0usize;
                    move || {
                        count += 1;
                        calls.set(count);
                        true
                    }
                });
                false
            }),
        );

        assert!(!registry.try_consume_escape());
        assert_eq!(added_calls.get(), 0);

        assert!(registry.try_consume_escape());
        assert_eq!(added_calls.get(), 1);

        assert!(registry.try_consume_escape());
        assert_eq!(added_calls.get(), 2);

        ctx.unregister("added-mut");
        assert!(!registry.try_consume_escape());
    }
}
