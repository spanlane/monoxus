//! Synchronous, ref-counted, zero-Signal-render-write transitive overlay branch registry.

use std::{cell::RefCell, collections::BTreeMap, rc::Rc};

use dioxus::prelude::*;

/// Callback invoked synchronously whenever the set of active branch IDs in a branch node changes.
pub type OverlayBranchChangeCallback = Rc<dyn Fn(&[String])>;

struct BranchNode {
    counts: BTreeMap<String, usize>,
    parent: Option<OverlayBranchContext>,
    on_change: Option<OverlayBranchChangeCallback>,
}

/// Synchronous, ref-counted, zero-Signal-render-write transitive overlay branch registry.
///
/// Child overlays register their branch IDs synchronously during render (Frame 0, before any
/// `use_effect`) and unregister on `active = false`, dynamic ID change, or unmount.
/// Changes fire `on_change(&snapshot)` after dropping the `RefCell` borrow and forward transitively
/// up to ancestor [`OverlayBranchContext`]s so modal dismiss layers and focus scopes stay shielded
/// without triggering VDOM re-renders.
#[derive(Clone)]
pub struct OverlayBranchContext {
    node: Rc<RefCell<BranchNode>>,
}

impl PartialEq for OverlayBranchContext {
    fn eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.node, &other.node)
    }
}

impl Eq for OverlayBranchContext {}

impl OverlayBranchContext {
    pub fn new_root(on_change: Option<OverlayBranchChangeCallback>) -> Self {
        Self::new_child(None, on_change)
    }

    pub fn new_child(
        parent: Option<OverlayBranchContext>,
        on_change: Option<OverlayBranchChangeCallback>,
    ) -> Self {
        Self {
            node: Rc::new(RefCell::new(BranchNode {
                counts: BTreeMap::new(),
                parent,
                on_change,
            })),
        }
    }

    pub fn set_on_change(&self, on_change: Option<OverlayBranchChangeCallback>) {
        self.node.borrow_mut().on_change = on_change;
    }

    pub fn register_branch(&self, id: impl Into<String>) {
        let id = id.into();
        if id.is_empty() {
            return;
        }
        let (snapshot, on_change, parent) = {
            let mut node = self.node.borrow_mut();
            let entry = node.counts.entry(id.clone()).or_insert(0);
            let became_active = *entry == 0;
            *entry += 1;
            let snapshot = became_active.then(|| node.counts.keys().cloned().collect::<Vec<_>>());
            let on_change = if became_active {
                node.on_change.clone()
            } else {
                None
            };
            let parent = node.parent.clone();
            (snapshot, on_change, parent)
        };
        if let (Some(snapshot), Some(cb)) = (snapshot, on_change) {
            cb(&snapshot);
        }
        if let Some(parent) = parent {
            parent.register_branch(id);
        }
    }

    pub fn unregister_branch(&self, id: impl AsRef<str>) {
        let id = id.as_ref();
        if id.is_empty() {
            return;
        }
        let (removed_any, snapshot, on_change, parent) = {
            let mut node = self.node.borrow_mut();
            let Some(count) = node.counts.get_mut(id) else {
                return;
            };
            *count -= 1;
            let became_inactive = *count == 0;
            if became_inactive {
                node.counts.remove(id);
            }
            let snapshot = became_inactive.then(|| node.counts.keys().cloned().collect::<Vec<_>>());
            let on_change = if became_inactive {
                node.on_change.clone()
            } else {
                None
            };
            let parent = node.parent.clone();
            (true, snapshot, on_change, parent)
        };
        if removed_any {
            if let (Some(snapshot), Some(cb)) = (snapshot, on_change) {
                cb(&snapshot);
            }
            if let Some(parent) = parent {
                parent.unregister_branch(id);
            }
        }
    }

    /// Returns the sorted, deduplicated list of currently active branch IDs.
    pub fn active_branches(&self) -> Vec<String> {
        self.node.borrow().counts.keys().cloned().collect()
    }

    pub fn contains(&self, id: &str) -> bool {
        self.node.borrow().counts.contains_key(id)
    }
}

/// Creates and provides a child [`OverlayBranchContext`] linked to any ancestor
/// [`OverlayBranchContext`], capturing the parent once on mount so re-renders never
/// self-consume the context provided by the same component.
pub fn use_overlay_branch_provider() -> OverlayBranchContext {
    let parent = use_hook(try_consume_context::<OverlayBranchContext>);
    let child = use_hook(|| OverlayBranchContext::new_child(parent, None));
    use_context_provider(|| child.clone());
    child
}

/// Synchronously registers `branch_id` into an optional parent [`OverlayBranchContext`].
///
/// - O(1) no-op when `(branch_id, active)` is unchanged across re-renders.
/// - Handles dynamic `branch_id` changes cleanly by unregistering the previous ID and registering
///   the new ID.
/// - `use_drop` reads the latest tracked ID so unmount always unregisters the current ID.
pub fn use_overlay_branch_registration(branch_id: String, active: bool) {
    let parent = use_hook(try_consume_context::<OverlayBranchContext>);
    let tracked: Rc<RefCell<Option<String>>> = use_hook(|| Rc::new(RefCell::new(None)));

    let desired = active.then_some(branch_id).filter(|id| !id.is_empty());
    let prev = tracked.borrow().clone();
    if prev != desired {
        if let (Some(old_id), Some(ctx)) = (prev, &parent) {
            ctx.unregister_branch(&old_id);
        }
        *tracked.borrow_mut() = desired.clone();
        if let (Some(new_id), Some(ctx)) = (desired, &parent) {
            ctx.register_branch(new_id);
        }
    }

    let drop_tracked = tracked.clone();
    let drop_parent = parent;
    use_drop(move || {
        let current = drop_tracked.borrow_mut().take();
        if let (Some(id), Some(ctx)) = (current, &drop_parent) {
            ctx.unregister_branch(&id);
        }
    });
}

/// Synchronously registers a list of `branch_ids` into an optional parent
/// [`OverlayBranchContext`], unregistering removed IDs on diff and all tracked IDs on `use_drop`.
pub fn use_overlay_branches_registration(branch_ids: Vec<String>, active: bool) {
    let parent = use_hook(try_consume_context::<OverlayBranchContext>);
    let tracked: Rc<RefCell<Vec<String>>> = use_hook(|| Rc::new(RefCell::new(Vec::new())));

    let desired: Vec<String> = if active {
        let mut deduped = Vec::new();
        for id in branch_ids {
            if !id.is_empty() && !deduped.contains(&id) {
                deduped.push(id);
            }
        }
        deduped
    } else {
        Vec::new()
    };

    let prev = tracked.borrow().clone();
    if prev != desired {
        if let Some(ctx) = &parent {
            for old_id in &prev {
                if !desired.contains(old_id) {
                    ctx.unregister_branch(old_id);
                }
            }
            for new_id in &desired {
                if !prev.contains(new_id) {
                    ctx.register_branch(new_id.clone());
                }
            }
        }
        *tracked.borrow_mut() = desired;
    }

    let drop_tracked = tracked.clone();
    let drop_parent = parent;
    use_drop(move || {
        let current = std::mem::take(&mut *drop_tracked.borrow_mut());
        if let Some(ctx) = &drop_parent {
            for id in current {
                ctx.unregister_branch(id);
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use std::{cell::RefCell, rc::Rc};

    use super::OverlayBranchContext;

    #[test]
    fn branch_context_propagates_transitively_and_supports_as_ref_str_unregister() {
        let root_snapshots: Rc<RefCell<Vec<Vec<String>>>> = Rc::new(RefCell::new(Vec::new()));
        let child_snapshots: Rc<RefCell<Vec<Vec<String>>>> = Rc::new(RefCell::new(Vec::new()));

        let root_cb_log = Rc::clone(&root_snapshots);
        let root = OverlayBranchContext::new_root(Some(Rc::new(move |ids| {
            root_cb_log.borrow_mut().push(ids.to_vec());
        })));
        let child_cb_log = Rc::clone(&child_snapshots);
        let child = OverlayBranchContext::new_child(
            Some(root.clone()),
            Some(Rc::new(move |ids| {
                child_cb_log.borrow_mut().push(ids.to_vec());
            })),
        );

        // Register duplicate IDs -> ref-counted, on_change fires once on 0->1.
        child.register_branch("nested-menu");
        child.register_branch(String::from("nested-menu"));
        assert_eq!(child.active_branches(), vec!["nested-menu".to_owned()]);
        assert_eq!(root.active_branches(), vec!["nested-menu".to_owned()]);
        assert_eq!(child_snapshots.borrow().len(), 1);
        assert_eq!(root_snapshots.borrow().len(), 1);

        // First unregister via &str decrements count 2 -> 1 (still active).
        child.unregister_branch("nested-menu");
        assert!(child.contains("nested-menu"));
        assert!(root.contains("nested-menu"));
        assert_eq!(root_snapshots.borrow().len(), 1);

        // Second unregister via String decrements count 1 -> 0 (fires on_change & removes from root).
        child.unregister_branch(String::from("nested-menu"));
        assert!(!child.contains("nested-menu"));
        assert!(!root.contains("nested-menu"));
        assert_eq!(child_snapshots.borrow().last().cloned(), Some(Vec::new()));
        assert_eq!(root_snapshots.borrow().last().cloned(), Some(Vec::new()));
    }
}
