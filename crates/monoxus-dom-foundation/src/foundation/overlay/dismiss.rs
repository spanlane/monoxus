use std::cell::Cell;

use dioxus::prelude::keyboard_types::{Code, Key, Location, Modifiers, NamedKey};
use dioxus::prelude::*;

pub use monoxus_core::foundation::overlay::dismiss::{
    DismissBehavior, DismissCallbacks, DismissEvent, DismissLayer, EscapeDispatchResult,
    OverlayDismissConfig, OverlayDismissLayerHandle, change_context_for_dismiss_reason,
    dismiss_event_from_reason, dispatch_dismiss_event, use_overlay_dismiss_layer_with_host,
};
use monoxus_core::host::OverlayDismissReason;
use ui_sdk::kernel::ChangeEvent;

use crate::foundation::{
    browser::is_body_pointer_events_locked,
    host::{
        dom_dismiss_reset_interaction, dom_dismiss_stop_watcher, dom_host,
    },
    keyboard::{is_escape_key, is_ime_composing_key},
};

use super::{
    ensure_active_overlay_layer, is_overlay_escape_consumed, mark_overlay_escape_consumed,
    overlay_layer_bubbles_escape, replace_active_overlay_layer, unregister_active_overlay_layer,
};

thread_local! {
    /// Render-time modal pointer-events lock counter (`radix#4105`), ensuring modal content and
    /// nested overlays emit `pointer-events: auto` on frame 0 before `use_effect` runs.
    static MODAL_POINTER_LOCK_COUNT: Cell<usize> = const { Cell::new(0) };
}

/// Increments the render-time modal pointer-events lock reference count (`radix#4105`).
pub fn acquire_modal_pointer_lock() {
    MODAL_POINTER_LOCK_COUNT.with(|count| count.set(count.get().saturating_add(1)));
}

/// Decrements the render-time modal pointer-events lock reference count (`radix#4105`).
pub fn release_modal_pointer_lock() {
    MODAL_POINTER_LOCK_COUNT.with(|count| count.set(count.get().saturating_sub(1)));
}

/// Returns `true` when any mounted modal layer holds a render-time or DOM body pointer lock.
pub fn is_modal_pointer_lock_active() -> bool {
    MODAL_POINTER_LOCK_COUNT.with(|count| count.get() > 0) || is_body_pointer_events_locked()
}

/// Synthetic `Escape` `KeyboardData` payload for primitives needing a Dioxus `KeyboardEvent`
/// facade when bridging document-level Escape dismissal.
pub struct SyntheticEscapeKey;

impl dioxus::html::ModifiersInteraction for SyntheticEscapeKey {
    fn modifiers(&self) -> Modifiers {
        Modifiers::empty()
    }
}

impl dioxus::events::HasKeyboardData for SyntheticEscapeKey {
    fn key(&self) -> Key {
        Key::Named(NamedKey::Escape)
    }

    fn code(&self) -> Code {
        Code::Escape
    }

    fn location(&self) -> Location {
        Location::Standard
    }

    fn is_auto_repeating(&self) -> bool {
        false
    }

    fn is_composing(&self) -> bool {
        false
    }

    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

/// Registers `layer_id` on the global LIFO `ACTIVE_OVERLAY_LAYERS` stack while `active` is `true`,
/// preserving stack order as a no-op when re-rendered with the same `layer_id` (`bits#2143`),
/// and cleaning up automatically on close or unmount (`use_drop`).
pub fn use_overlay_layer_registration(layer_id: &str, active: bool) {
    let mut registered = use_hook(|| CopyValue::new(Option::<String>::None));

    if active && !layer_id.is_empty() {
        let same = registered
            .try_read()
            .is_ok_and(|cur| cur.as_deref() == Some(layer_id));
        if !same {
            let prev = registered.try_write().ok().and_then(|mut cur| cur.take());
            if let Some(prev_id) = prev {
                replace_active_overlay_layer(&prev_id, layer_id);
            } else {
                ensure_active_overlay_layer(layer_id);
            }
            if let Ok(mut cur) = registered.try_write() {
                *cur = Some(layer_id.to_owned());
            }
        }
    } else {
        let prev = registered.try_write().ok().and_then(|mut cur| cur.take());
        if let Some(prev_id) = prev {
            unregister_active_overlay_layer(&prev_id);
        }
    }

    use_drop(move || {
        let prev = registered.try_write().ok().and_then(|mut cur| cur.take());
        if let Some(prev_id) = prev {
            unregister_active_overlay_layer(&prev_id);
        }
    });
}

/// Configuration for [`use_dismissable_layer`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DismissConfig {
    pub layer_id: String,
    pub boundaries: Vec<String>,
    pub modal: bool,
    pub listen_escape: bool,
    pub listen_pointer_down_outside: bool,
    pub listen_focus_outside: bool,
    pub disable_outside_pointer_events: bool,
}

impl DismissConfig {
    pub fn new(layer_id: impl Into<String>) -> Self {
        let id = layer_id.into();
        Self {
            boundaries: vec![id.clone()],
            layer_id: id,
            modal: false,
            listen_escape: true,
            listen_pointer_down_outside: true,
            listen_focus_outside: true,
            disable_outside_pointer_events: false,
        }
    }

    pub fn with_boundaries(mut self, boundaries: Vec<String>) -> Self {
        self.boundaries = boundaries;
        self
    }

    pub fn with_modal(mut self, modal: bool) -> Self {
        self.modal = modal;
        self
    }

    pub fn with_disable_outside_pointer_events(mut self, disable: bool) -> Self {
        self.disable_outside_pointer_events = disable;
        self
    }

    pub fn with_listen_escape(mut self, enabled: bool) -> Self {
        self.listen_escape = enabled;
        self
    }

    pub fn with_listen_pointer_down_outside(mut self, enabled: bool) -> Self {
        self.listen_pointer_down_outside = enabled;
        self
    }

    pub fn with_listen_focus_outside(mut self, enabled: bool) -> Self {
        self.listen_focus_outside = enabled;
        self
    }

    fn to_overlay_dismiss_config(&self) -> OverlayDismissConfig {
        OverlayDismissConfig::new(self.layer_id.clone())
            .with_boundaries(self.boundaries.clone())
            .with_modal(self.modal)
            .with_disable_outside_pointer_events(self.disable_outside_pointer_events)
            .with_escape_behavior(if self.listen_escape {
                DismissBehavior::Close
            } else {
                DismissBehavior::Ignore
            })
            .with_pointer_down_outside_behavior(if self.listen_pointer_down_outside {
                DismissBehavior::Close
            } else {
                DismissBehavior::Ignore
            })
            .with_focus_outside_behavior(if self.listen_focus_outside {
                DismissBehavior::Close
            } else {
                DismissBehavior::Ignore
            })
            .with_escape_prevented_bubbles(false)
    }
}

/// Thin `Copy` DOM adapter over `monoxus-core`'s [`OverlayDismissLayerHandle`], maintaining
/// separate `context_branches` and `manual_branches` slots, a reactive [`Self::branches_signal`],
/// and DOM-specific `handle_keydown(&KeyboardEvent)`.
#[derive(Clone, Copy, PartialEq)]
pub struct DismissLayerHandle {
    inner: OverlayDismissLayerHandle,
    layer_id: CopyValue<String>,
    listen_escape: CopyValue<bool>,
    manual_branches: CopyValue<Vec<String>>,
    context_branches: CopyValue<Vec<String>>,
    branches: Signal<Vec<String>>,
}

impl DismissLayerHandle {
    #[inline]
    pub fn is_alive(&self) -> bool {
        self.inner.is_alive()
    }

    /// Updates the context-aware dismissal callback without breaking [`DismissCallbacks`] literals.
    #[inline]
    pub fn set_on_dismiss_details(
        &self,
        handler: Option<EventHandler<(DismissEvent, ChangeEvent<bool>)>>,
    ) {
        self.inner.set_on_dismiss_details(handler);
    }

    /// Synchronously renames the active layer ID in place (preserving LIFO stack position) when
    /// a child `*Content` registers a custom DOM `id` during the initial render pass.
    pub fn rename_layer_id(&self, new_id: &str) {
        if new_id.is_empty() {
            return;
        }
        let mut lid = self.layer_id;
        if lid.try_read().is_ok_and(|cur| cur.as_str() != new_id) {
            let _ = lid.try_write().map(|mut w| *w = new_id.to_owned());
        }
        self.inner.rename(new_id);
    }

    /// Evaluates live LIFO topmost membership against `ACTIVE_OVERLAY_LAYERS` (`radix#4143/#4253`).
    #[inline]
    pub fn is_topmost(&self) -> bool {
        self.inner.is_topmost()
    }

    /// Evaluates live LIFO topmost membership for outside-press dispatch, treating any
    /// descendant layers that called [`ChangeEvent::allow_propagation`] on the current
    /// outside-press tick as transparent.
    #[inline]
    pub fn is_topmost_for_outside_press(&self) -> bool {
        self.inner.is_topmost_for_outside_press()
    }

    fn sync_merged_branches(&self) {
        let manual = self
            .manual_branches
            .try_read()
            .map(|g| g.clone())
            .unwrap_or_default();
        let ctx = self
            .context_branches
            .try_read()
            .map(|g| g.clone())
            .unwrap_or_default();
        let mut merged = Vec::with_capacity(manual.len() + ctx.len());
        for id in manual.into_iter().chain(ctx.into_iter()) {
            if !id.is_empty() && !merged.contains(&id) {
                merged.push(id);
            }
        }
        let mut sig = self.branches;
        if sig.try_peek().is_ok_and(|cur| *cur != merged)
            && let Ok(mut w) = sig.try_write()
        {
            *w = merged.clone();
        }
        self.inner.update_boundaries(&merged);
    }

    /// Replaces the `OverlayBranchContext`-owned branch snapshot without clobbering manual
    /// [`Self::register_branch`] registrations.
    pub fn set_context_branches(&self, ids: &[String]) {
        let mut slot = self.context_branches;
        let changed = slot.try_read().is_ok_and(|cur| cur.as_slice() != ids);
        if changed {
            let _ = slot.try_write().map(|mut w| *w = ids.to_vec());
            self.sync_merged_branches();
        }
    }

    pub fn register_branch(&self, id: impl Into<String>) {
        let id = id.into();
        if id.is_empty() {
            return;
        }
        let mut manual = self.manual_branches;
        let added = manual
            .try_write()
            .map(|mut list| {
                if !list.contains(&id) {
                    list.push(id);
                    true
                } else {
                    false
                }
            })
            .unwrap_or(false);
        if added {
            self.sync_merged_branches();
        }
    }

    pub fn unregister_branch(&self, id: &str) {
        let mut manual = self.manual_branches;
        let removed = manual
            .try_write()
            .map(|mut list| {
                let before = list.len();
                list.retain(|entry| entry != id);
                list.len() != before
            })
            .unwrap_or(false);
        if removed {
            self.sync_merged_branches();
        }
    }

    pub fn branches_signal(&self) -> Signal<Vec<String>> {
        self.branches
    }

    pub fn should_force_pointer_events_auto(&self) -> bool {
        is_modal_pointer_lock_active()
    }

    /// Synchronously resets outside pointer interaction settlement state (`bits#2111/#2229`).
    pub fn reset_interaction(&self) {
        if let Ok(lid) = self.layer_id.try_read() {
            dom_dismiss_reset_interaction(&lid);
        }
    }

    /// Handles a content-scoped `onkeydown` event, filtering IME composition (`radix#4153`),
    /// verifying live LIFO topmost state, firing `on_escape_key_down`, and triggering
    /// `on_dismiss_details` / `on_dismiss(DismissEvent::Escape)` unless prevented.
    pub fn handle_keydown(&self, evt: &KeyboardEvent) -> bool {
        if !self.is_alive() || is_ime_composing_key(evt) || !is_escape_key(&evt.key()) {
            return false;
        }
        let listen_escape = self.listen_escape.try_read().map(|g| *g).unwrap_or(true);
        let layer_id = self
            .layer_id
            .try_read()
            .map(|g| g.clone())
            .unwrap_or_default();
        if !listen_escape || is_overlay_escape_consumed() || !self.is_topmost() {
            return false;
        }

        let bubbles_escape = overlay_layer_bubbles_escape(&layer_id);
        let decision = self.inner.dispatch_reason(OverlayDismissReason::Escape);
        if !decision.consumed {
            return false;
        }
        if !decision.canceled {
            evt.prevent_default();
        }
        if !bubbles_escape && !decision.allow_propagation {
            evt.stop_propagation();
            mark_overlay_escape_consumed();
        }
        true
    }

    pub fn stop(&self) {
        if let Ok(lid) = self.layer_id.try_read() {
            dom_dismiss_stop_watcher(&lid);
        }
    }

    #[cfg(test)]
    pub(crate) fn dispatch_pointer_down_outside_for_test(&self, path_ids: &[String]) {
        if let Ok(lid) = self.layer_id.try_read() {
            crate::foundation::host::dom_dismiss_dispatch_pointer_down_outside(&lid, path_ids);
        }
    }
}

/// Shared zero-overhead DOM dismissable layer hook delegating to `monoxus-core`'s
/// [`use_overlay_dismiss_layer_with_host`] with [`dom_host()`].
pub fn use_dismissable_layer(
    active: bool,
    config: DismissConfig,
    callbacks: DismissCallbacks,
) -> DismissLayerHandle {
    use_dismissable_layer_with_details(active, config, callbacks, None)
}

/// Like [`use_dismissable_layer`], with a context-aware dismissal callback receiving
/// `(DismissEvent, ChangeEvent<bool>)` for live `cancel()` and `allow_propagation()`.
pub fn use_dismissable_layer_with_details(
    active: bool,
    config: DismissConfig,
    callbacks: DismissCallbacks,
    on_dismiss_details: Option<EventHandler<(DismissEvent, ChangeEvent<bool>)>>,
) -> DismissLayerHandle {
    let mut layer_id = use_hook(|| CopyValue::new(config.layer_id.clone()));
    let mut listen_escape = use_hook(|| CopyValue::new(config.listen_escape));
    let manual_branches = use_hook(|| CopyValue::new(Vec::<String>::new()));
    let context_branches = use_hook(|| CopyValue::new(Vec::<String>::new()));
    let branches = use_signal(Vec::<String>::new);

    if layer_id
        .try_read()
        .is_ok_and(|cur| cur.as_str() != config.layer_id.as_str())
    {
        layer_id.set(config.layer_id.clone());
    }
    if listen_escape
        .try_read()
        .is_ok_and(|cur| *cur != config.listen_escape)
    {
        listen_escape.set(config.listen_escape);
    }

    let core_cfg = config.to_overlay_dismiss_config();
    let inner = use_overlay_dismiss_layer_with_host(
        dom_host(),
        active,
        core_cfg,
        callbacks,
        on_dismiss_details,
    );

    DismissLayerHandle {
        inner,
        layer_id,
        listen_escape,
        manual_branches,
        context_branches,
        branches,
    }
}

#[cfg(test)]
mod tests {
    use std::{cell::RefCell, rc::Rc};

    use dioxus::core::ScopeId;

    use super::*;
    use crate::foundation::overlay::{
        clear_outside_press_propagating, dispatch_central_escape_event_for_test,
        reset_overlay_coordinator_for_test,
    };

    #[derive(Clone, Props)]
    struct PropagatingNestedProps {
        child_allow_propagation: bool,
        child_cancel: bool,
        parent_dismissed: Rc<RefCell<usize>>,
        child_dismissed: Rc<RefCell<usize>>,
        parent_handle: Rc<RefCell<Option<DismissLayerHandle>>>,
        child_handle: Rc<RefCell<Option<DismissLayerHandle>>>,
    }

    impl PartialEq for PropagatingNestedProps {
        fn eq(&self, other: &Self) -> bool {
            self.child_allow_propagation == other.child_allow_propagation
                && self.child_cancel == other.child_cancel
                && Rc::ptr_eq(&self.parent_dismissed, &other.parent_dismissed)
                && Rc::ptr_eq(&self.child_dismissed, &other.child_dismissed)
                && Rc::ptr_eq(&self.parent_handle, &other.parent_handle)
                && Rc::ptr_eq(&self.child_handle, &other.child_handle)
        }
    }

    #[component]
    fn PropagatingNestedScenario(props: PropagatingNestedProps) -> Element {
        let mut parent_open = use_signal(|| true);
        let mut child_open = use_signal(|| true);

        let p_hits = Rc::clone(&props.parent_dismissed);
        let parent = use_dismissable_layer_with_details(
            parent_open(),
            DismissConfig::new("prop-parent").with_modal(true),
            DismissCallbacks::default(),
            Some(EventHandler::new(
                move |(_evt, change): (DismissEvent, ChangeEvent<bool>)| {
                    if !change.is_canceled() {
                        *p_hits.borrow_mut() += 1;
                        parent_open.set(false);
                    }
                },
            )),
        );
        *props.parent_handle.borrow_mut() = Some(parent);

        let c_hits = Rc::clone(&props.child_dismissed);
        let allow_prop = props.child_allow_propagation;
        let cancel_child = props.child_cancel;
        let child = use_dismissable_layer_with_details(
            child_open(),
            DismissConfig::new("prop-child"),
            DismissCallbacks::default(),
            Some(EventHandler::new(
                move |(_evt, change): (DismissEvent, ChangeEvent<bool>)| {
                    if allow_prop {
                        change.allow_propagation();
                    }
                    if cancel_child {
                        change.cancel();
                        return;
                    }
                    *c_hits.borrow_mut() += 1;
                    child_open.set(false);
                },
            )),
        );
        *props.child_handle.borrow_mut() = Some(child);

        rsx! {}
    }

    #[test]
    fn nested_escape_respects_dynamic_allow_propagation() {
        reset_overlay_coordinator_for_test();

        // 1. Without allow_propagation(): child closes, parent stays open, Escape consumed.
        let parent_hits = Rc::new(RefCell::new(0usize));
        let child_hits = Rc::new(RefCell::new(0usize));
        let mut dom = VirtualDom::new_with_props(
            PropagatingNestedScenario,
            PropagatingNestedProps {
                child_allow_propagation: false,
                child_cancel: false,
                parent_dismissed: Rc::clone(&parent_hits),
                child_dismissed: Rc::clone(&child_hits),
                parent_handle: Rc::new(RefCell::new(None)),
                child_handle: Rc::new(RefCell::new(None)),
            },
        );
        dom.rebuild_in_place();

        let outcome = dispatch_central_escape_event_for_test();
        assert!(outcome.consumed);
        assert_eq!(outcome.dismissed_layers, vec!["prop-child".to_string()]);
        assert_eq!(*child_hits.borrow(), 1);
        assert_eq!(*parent_hits.borrow(), 0);
        assert!(is_overlay_escape_consumed());
        drop(dom);

        // 2. With allow_propagation(): BOTH child and parent close in the same Escape dispatch.
        reset_overlay_coordinator_for_test();
        let parent_hits2 = Rc::new(RefCell::new(0usize));
        let child_hits2 = Rc::new(RefCell::new(0usize));
        let mut dom2 = VirtualDom::new_with_props(
            PropagatingNestedScenario,
            PropagatingNestedProps {
                child_allow_propagation: true,
                child_cancel: false,
                parent_dismissed: Rc::clone(&parent_hits2),
                child_dismissed: Rc::clone(&child_hits2),
                parent_handle: Rc::new(RefCell::new(None)),
                child_handle: Rc::new(RefCell::new(None)),
            },
        );
        dom2.rebuild_in_place();

        let outcome2 = dispatch_central_escape_event_for_test();
        assert!(outcome2.consumed);
        assert_eq!(
            outcome2.dismissed_layers,
            vec!["prop-child".to_string(), "prop-parent".to_string()]
        );
        assert_eq!(*child_hits2.borrow(), 1);
        assert_eq!(*parent_hits2.borrow(), 1);
        assert!(is_overlay_escape_consumed());
        drop(dom2);

        // 3. With cancel() + allow_propagation(): child stays open, parent closes.
        reset_overlay_coordinator_for_test();
        let parent_hits3 = Rc::new(RefCell::new(0usize));
        let child_hits3 = Rc::new(RefCell::new(0usize));
        let mut dom3 = VirtualDom::new_with_props(
            PropagatingNestedScenario,
            PropagatingNestedProps {
                child_allow_propagation: true,
                child_cancel: true,
                parent_dismissed: Rc::clone(&parent_hits3),
                child_dismissed: Rc::clone(&child_hits3),
                parent_handle: Rc::new(RefCell::new(None)),
                child_handle: Rc::new(RefCell::new(None)),
            },
        );
        dom3.rebuild_in_place();

        let _ = dispatch_central_escape_event_for_test();
        assert_eq!(*child_hits3.borrow(), 0);
        assert_eq!(*parent_hits3.borrow(), 1);
        drop(dom3);
        reset_overlay_coordinator_for_test();
    }

    #[test]
    fn nested_outside_press_respects_dynamic_allow_propagation() {
        reset_overlay_coordinator_for_test();

        let outside = vec!["outside-backdrop".to_string()];

        // 1. Without allow_propagation(): child dismisses, parent is NOT topmost and stays open.
        let parent_hits = Rc::new(RefCell::new(0usize));
        let child_hits = Rc::new(RefCell::new(0usize));
        let parent_slot = Rc::new(RefCell::new(None));
        let child_slot = Rc::new(RefCell::new(None));
        let mut dom = VirtualDom::new_with_props(
            PropagatingNestedScenario,
            PropagatingNestedProps {
                child_allow_propagation: false,
                child_cancel: false,
                parent_dismissed: Rc::clone(&parent_hits),
                child_dismissed: Rc::clone(&child_hits),
                parent_handle: Rc::clone(&parent_slot),
                child_handle: Rc::clone(&child_slot),
            },
        );
        dom.rebuild_in_place();

        dom.in_scope(ScopeId::ROOT, || {
            let child = child_slot.borrow().unwrap();
            let parent = parent_slot.borrow().unwrap();
            child.dispatch_pointer_down_outside_for_test(&outside);
            parent.dispatch_pointer_down_outside_for_test(&outside);
        });
        assert_eq!(*child_hits.borrow(), 1);
        assert_eq!(*parent_hits.borrow(), 0);
        drop(dom);

        // 2. With allow_propagation(): child marks propagating -> parent receives same tick!
        reset_overlay_coordinator_for_test();
        let parent_hits2 = Rc::new(RefCell::new(0usize));
        let child_hits2 = Rc::new(RefCell::new(0usize));
        let parent_slot2 = Rc::new(RefCell::new(None));
        let child_slot2 = Rc::new(RefCell::new(None));
        let mut dom2 = VirtualDom::new_with_props(
            PropagatingNestedScenario,
            PropagatingNestedProps {
                child_allow_propagation: true,
                child_cancel: false,
                parent_dismissed: Rc::clone(&parent_hits2),
                child_dismissed: Rc::clone(&child_hits2),
                parent_handle: Rc::clone(&parent_slot2),
                child_handle: Rc::clone(&child_slot2),
            },
        );
        dom2.rebuild_in_place();

        dom2.in_scope(ScopeId::ROOT, || {
            let child = child_slot2.borrow().unwrap();
            let parent = parent_slot2.borrow().unwrap();
            assert!(!parent.is_topmost_for_outside_press());
            child.dispatch_pointer_down_outside_for_test(&outside);
            assert!(parent.is_topmost_for_outside_press());
            parent.dispatch_pointer_down_outside_for_test(&outside);
        });
        assert_eq!(*child_hits2.borrow(), 1);
        assert_eq!(*parent_hits2.borrow(), 1);

        clear_outside_press_propagating();
        drop(dom2);
        reset_overlay_coordinator_for_test();
    }
}
