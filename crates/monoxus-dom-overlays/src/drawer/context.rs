use std::{
    cell::RefCell,
    collections::{HashMap, HashSet},
    rc::Rc,
};

use dioxus::prelude::*;
use ui_sdk::drawer::{DrawerDirection, DrawerMode, DrawerSnapPoint, DrawerSwipeDirection};

use monoxus_dom_foundation::foundation::{
    overlay::AnyDrawerHandle,
    shared::Direction,
    state::{ControllableSignal, sync_signal},
};

use super::runtime::DrawerRuntime;

/// Live visual state shared from the active top-level drawer to [`crate::drawer::DrawerIndent`].
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct DrawerVisualState {
    /// Normalized swipe/snap progress (`0.0` = open / expanded .. `1.0` = dismissed).
    pub swipe_progress: f64,
    /// Height in pixels of the frontmost open drawer while progress is active (`0.0` when idle).
    pub frontmost_height: f64,
}

type VisualStateListener = Rc<RefCell<dyn FnMut(DrawerVisualState)>>;

/// Lightweight pub/sub visual state store owned by [`crate::drawer::DrawerProvider`].
///
/// Updates notify subscribed [`crate::drawer::DrawerIndent`] consumers without forcing
/// full-tree re-renders of the provider or unrelated children.
#[derive(Clone, Copy)]
pub struct DrawerVisualStateStore {
    state: Signal<DrawerVisualState>,
    listeners: CopyValue<HashMap<u64, VisualStateListener>>,
    next_listener_id: CopyValue<u64>,
}

impl DrawerVisualStateStore {
    pub(crate) fn new() -> Self {
        Self {
            state: use_signal(DrawerVisualState::default),
            listeners: use_hook(|| CopyValue::new(HashMap::new())),
            next_listener_id: use_hook(|| CopyValue::new(1_u64)),
        }
    }

    /// Reads the current snapshot without subscribing the caller's reactive scope.
    pub fn get_snapshot(&self) -> DrawerVisualState {
        self.state
            .try_peek()
            .map(|v| *v)
            .unwrap_or_default()
    }

    /// Reads the current visual state reactively (intended strictly for `DrawerIndent`).
    pub fn read_reactive(&self) -> DrawerVisualState {
        *self.state.read()
    }

    /// Updates `swipe_progress` and/or `frontmost_height`, notifying subscribers only on change.
    pub fn set(&self, swipe_progress: Option<f64>, frontmost_height: Option<f64>) {
        let current = self.get_snapshot();
        let next_progress = match swipe_progress {
            Some(v) if v.is_finite() => v.clamp(0.0, 1.0),
            Some(_) => 0.0,
            None => current.swipe_progress,
        };
        let next_height = match frontmost_height {
            Some(v) if v.is_finite() && v > 0.0 => v,
            Some(_) => 0.0,
            None => current.frontmost_height,
        };
        let next = DrawerVisualState {
            swipe_progress: next_progress,
            frontmost_height: next_height,
        };
        if next.swipe_progress.to_bits() == current.swipe_progress.to_bits()
            && next.frontmost_height.to_bits() == current.frontmost_height.to_bits()
        {
            return;
        }
        let mut sig = self.state;
        sync_signal(&mut sig, next);

        let snapshot_listeners: Vec<VisualStateListener> = self
            .listeners
            .try_read()
            .map(|map| map.values().cloned().collect())
            .unwrap_or_default();
        for listener in snapshot_listeners {
            if let Ok(mut cb) = listener.try_borrow_mut() {
                cb(next);
            }
        }
    }

    /// Subscribes a listener invoked whenever visual state changes, returning a token for removal.
    pub fn subscribe(&self, listener: impl FnMut(DrawerVisualState) + 'static) -> u64 {
        let mut id_slot = self.next_listener_id;
        let id = id_slot
            .try_write()
            .map(|mut cur| {
                let assigned = *cur;
                *cur = cur.wrapping_add(1).max(1);
                assigned
            })
            .unwrap_or(0);
        let mut listeners = self.listeners;
        if let Ok(mut map) = listeners.try_write() {
            map.insert(id, Rc::new(RefCell::new(listener)));
        }
        id
    }

    /// Removes a previously subscribed listener by token.
    pub fn unsubscribe(&self, id: u64) {
        let mut listeners = self.listeners;
        if let Ok(mut map) = listeners.try_write() {
            map.remove(&id);
        }
    }
}

/// Shared context provided by [`crate::drawer::DrawerProvider`] coordinating open-drawer
/// presence and [`DrawerVisualStateStore`] across sibling `DrawerIndent` / `DrawerIndentBackground`.
#[derive(Clone, Copy)]
pub struct DrawerProviderContext {
    open_drawers: CopyValue<HashSet<u64>>,
    active: Signal<bool>,
    visual_state_store: DrawerVisualStateStore,
}

impl DrawerProviderContext {
    pub(crate) fn new() -> Self {
        Self {
            open_drawers: use_hook(|| CopyValue::new(HashSet::new())),
            active: use_signal(|| false),
            visual_state_store: DrawerVisualStateStore::new(),
        }
    }

    /// Returns `true` when at least one drawer within this provider is currently open.
    pub fn is_active(&self) -> bool {
        *self.active.read()
    }

    /// Registers or unregisters `drawer_id` as open within this provider.
    pub fn set_drawer_open(&self, drawer_id: u64, open: bool) {
        let mut set_slot = self.open_drawers;
        let next_active = {
            let Ok(mut set) = set_slot.try_write() else {
                return;
            };
            let already = set.contains(&drawer_id);
            if already == open {
                return;
            }
            if open {
                set.insert(drawer_id);
            } else {
                set.remove(&drawer_id);
            }
            !set.is_empty()
        };
        let mut active_sig = self.active;
        sync_signal(&mut active_sig, next_active);
        if !next_active {
            self.visual_state_store.set(Some(0.0), Some(0.0));
        }
    }

    /// Removes `drawer_id` from the tracked open set on unmount.
    pub fn remove_drawer(&self, drawer_id: u64) {
        self.set_drawer_open(drawer_id, false);
    }

    /// Returns the shared [`DrawerVisualStateStore`].
    pub const fn visual_state_store(&self) -> DrawerVisualStateStore {
        self.visual_state_store
    }

    /// Convenience helper updating the visual state store.
    pub fn set_visual_state(&self, swipe_progress: Option<f64>, frontmost_height: Option<f64>) {
        self.visual_state_store
            .set(swipe_progress, frontmost_height);
    }
}

/// Returns the enclosing [`DrawerProviderContext`] if rendered inside a [`crate::drawer::DrawerProvider`].
pub fn try_use_drawer_provider_context() -> Option<DrawerProviderContext> {
    try_consume_context::<DrawerProviderContext>()
}

/// Context tracking nested drawer hierarchy metrics across `DrawerRoot` / `DrawerNestedRoot` trees.
///
/// Strictly scoped to `Drawer` primitives so nested `Dialog` / `AlertDialog` overlays
/// never increment `--nested-drawers` or freeze parent drawer height.
#[derive(Clone, Copy)]
pub struct DrawerNestingContext {
    pub drawer_id: u64,
    pub parent: CopyValue<Option<DrawerNestingContext>>,
    pub child_counts: Signal<HashMap<u64, usize>>,
    pub child_presence: Signal<HashMap<u64, bool>>,
    pub child_frontmost_heights: Signal<HashMap<u64, f64>>,
    pub child_swiping: Signal<HashMap<u64, bool>>,
    pub child_swipe_progress: Signal<HashMap<u64, f64>>,
}

impl DrawerNestingContext {
    /// Synchronously propagates nested swiping status and progress up the entire
    /// ancestor drawer chain in one tick so multi-level (3–4+ level) stacks update immediately.
    pub(crate) fn propagate_swiping_up(&self, child_id: u64, swiping: bool, progress: f64) {
        self.set_child_swiping(child_id, swiping);
        self.set_child_swipe_progress(child_id, if swiping { progress } else { 0.0 });
        if let Ok(parent_opt) = self.parent.try_read()
            && let Some(parent) = *parent_opt
        {
            let agg_swiping = self
                .child_swiping
                .try_peek()
                .map(|m| m.values().any(|&v| v))
                .unwrap_or(swiping);
            let agg_progress = self
                .child_swipe_progress
                .try_peek()
                .map(|m| m.values().copied().fold(0.0_f64, f64::max))
                .unwrap_or(0.0);
            parent.propagate_swiping_up(self.drawer_id, agg_swiping, agg_progress);
        }
    }
    pub(crate) fn set_child_count(&self, child_id: u64, count: Option<usize>) {
        let mut sig = self.child_counts;
        let needs_update = sig
            .try_peek()
            .is_ok_and(|map| map.get(&child_id).copied() != count);
        if needs_update && let Ok(mut map) = sig.try_write() {
            match count {
                Some(c) if c > 0 => {
                    map.insert(child_id, c);
                }
                _ => {
                    map.remove(&child_id);
                }
            }
        }
    }

    pub(crate) fn set_child_presence(&self, child_id: u64, present: bool) {
        let mut sig = self.child_presence;
        let current = sig
            .try_peek()
            .ok()
            .and_then(|map| map.get(&child_id).copied())
            .unwrap_or(false);
        if current != present && let Ok(mut map) = sig.try_write() {
            if present {
                map.insert(child_id, true);
            } else {
                map.remove(&child_id);
            }
        }
    }

    pub(crate) fn set_child_frontmost_height(&self, child_id: u64, height: Option<f64>) {
        let normalized = height.filter(|h| h.is_finite() && *h > 0.0);
        let mut sig = self.child_frontmost_heights;
        let same = sig.try_peek().is_ok_and(|map| match (map.get(&child_id), normalized) {
            (Some(a), Some(b)) => a.to_bits() == b.to_bits(),
            (None, None) => true,
            _ => false,
        });
        if !same && let Ok(mut map) = sig.try_write() {
            match normalized {
                Some(h) => {
                    map.insert(child_id, h);
                }
                None => {
                    map.remove(&child_id);
                }
            }
        }
    }

    pub(crate) fn set_child_swiping(&self, child_id: u64, swiping: bool) {
        let mut sig = self.child_swiping;
        let current = sig
            .try_peek()
            .ok()
            .and_then(|map| map.get(&child_id).copied())
            .unwrap_or(false);
        if current != swiping && let Ok(mut map) = sig.try_write() {
            if swiping {
                map.insert(child_id, true);
            } else {
                map.remove(&child_id);
            }
        }
    }

    pub(crate) fn set_child_swipe_progress(&self, child_id: u64, progress: f64) {
        let normalized = if progress.is_finite() && progress > 0.0 {
            Some(progress.clamp(0.0, 1.0))
        } else {
            None
        };
        let mut sig = self.child_swipe_progress;
        let same = sig.try_peek().is_ok_and(|map| match (map.get(&child_id), normalized) {
            (Some(a), Some(b)) => a.to_bits() == b.to_bits(),
            (None, None) => true,
            _ => false,
        });
        if !same && let Ok(mut map) = sig.try_write() {
            match normalized {
                Some(p) => {
                    map.insert(child_id, p);
                }
                None => {
                    map.remove(&child_id);
                }
            }
        }
    }

    pub(crate) fn is_child_swiping_reactive(&self) -> bool {
        self.child_swiping.read().values().any(|&v| v)
    }

    pub(crate) fn max_child_swipe_progress_reactive(&self) -> f64 {
        self.child_swipe_progress
            .read()
            .values()
            .copied()
            .fold(0.0_f64, f64::max)
    }

    pub(crate) fn has_child_presence_reactive(&self) -> bool {
        self.child_presence.read().values().any(|&v| v)
    }

    pub(crate) fn max_child_frontmost_height_reactive(&self) -> Option<f64> {
        self.child_frontmost_heights
            .read()
            .values()
            .copied()
            .filter(|h| h.is_finite() && *h > 0.0)
            .reduce(f64::max)
    }

    pub(crate) fn remove_child(&self, child_id: u64) {
        self.set_child_count(child_id, None);
        self.set_child_presence(child_id, false);
        self.set_child_frontmost_height(child_id, None);
        self.set_child_swiping(child_id, false);
        self.set_child_swipe_progress(child_id, 0.0);
    }
}

/// Context provided by [`crate::drawer::DrawerPortal`] propagating `keep_mounted` to portal children.
#[derive(Clone, Copy)]
pub struct DrawerPortalContext {
    pub keep_mounted: Signal<bool>,
}

/// Returns the enclosing [`DrawerPortalContext`] if rendered inside a [`crate::drawer::DrawerPortal`].
pub fn try_use_drawer_portal_context() -> Option<DrawerPortalContext> {
    try_consume_context::<DrawerPortalContext>()
}

/// Context provided by [`crate::drawer::DrawerViewport`] exposing gesture ownership to [`crate::drawer::DrawerPopup`].
#[derive(Clone, Copy)]
pub struct DrawerViewportContext {
    pub viewport_id: Signal<Option<String>>,
    pub swiping: Signal<bool>,
    pub swipe_dismiss: Signal<bool>,
    pub swipe_strength: Signal<Option<f64>>,
}

/// Returns the enclosing [`DrawerViewportContext`] if rendered inside a [`crate::drawer::DrawerViewport`].
pub fn try_use_drawer_viewport_context() -> Option<DrawerViewportContext> {
    try_consume_context::<DrawerViewportContext>()
}

/// Shared context exposed by [`crate::drawer::DrawerRoot`] and [`crate::drawer::DrawerNestedRoot`].
#[derive(Clone, Copy)]
pub struct DrawerContext {
    pub drawer_id: u64,
    pub runtime: Signal<DrawerRuntime>,
    pub open: Signal<bool>,
    pub open_ctl: ControllableSignal<bool>,
    pub direction: Signal<DrawerDirection>,
    pub swipe_direction: Signal<DrawerSwipeDirection>,
    pub dir: Signal<Direction>,
    pub active_snap_point: Signal<Option<DrawerSnapPoint>>,
    pub snap_ctl: ControllableSignal<Option<DrawerSnapPoint>>,
    pub dismissible: Signal<bool>,
    pub disable_pointer_dismissal: Signal<bool>,
    pub modal: Signal<DrawerMode>,
    pub should_scale_background: Signal<bool>,
    pub snap_to_sequential_points: Signal<bool>,
    pub trigger_id: Signal<Option<String>>,
    pub title_id: Signal<Option<String>>,
    pub description_id: Signal<Option<String>>,
    pub on_dismiss_attempt: CopyValue<Option<EventHandler<()>>>,
    pub popup_height: Signal<f64>,
    pub frontmost_height: Signal<f64>,
    pub has_nested_drawer: Signal<bool>,
    pub nested_swiping: Signal<bool>,
    pub nested_swipe_progress: Signal<f64>,
    pub own_nesting: DrawerNestingContext,
    pub parent_nesting: Option<DrawerNestingContext>,
    pub provider: Option<DrawerProviderContext>,
    pub handle: Signal<Option<AnyDrawerHandle>>,
}

impl DrawerContext {
    pub fn direction(&self) -> DrawerDirection {
        *self.direction.read()
    }

    pub fn swipe_direction(&self) -> DrawerSwipeDirection {
        *self.swipe_direction.read()
    }

    pub fn dir(&self) -> Direction {
        *self.dir.read()
    }

    pub fn is_open(&self) -> bool {
        *self.open.read()
    }

    pub fn active_snap_point(&self) -> Option<DrawerSnapPoint> {
        *self.active_snap_point.read()
    }

    pub fn is_dismissible(&self) -> bool {
        *self.dismissible.read()
    }

    pub fn is_pointer_dismissal_disabled(&self) -> bool {
        *self.disable_pointer_dismissal.read()
    }

    pub fn mode(&self) -> DrawerMode {
        *self.modal.read()
    }

    pub fn is_modal(&self) -> bool {
        self.mode().is_modal()
    }

    pub fn should_scale_background(&self) -> bool {
        *self.should_scale_background.read()
    }

    pub fn is_dragging(&self) -> bool {
        self.runtime.read().is_dragging_reactive()
    }

    pub fn is_swiping(&self) -> bool {
        self.is_dragging()
    }

    pub fn drag_offset_px(&self) -> f64 {
        self.runtime.read().drag_offset_px_reactive()
    }

    /// Requests retaining the DOM mount across the current close cycle until reopened.
    pub fn prevent_unmount_on_close(&self) {
        if let Ok(rt) = self.runtime.try_peek() {
            rt.prevent_unmount_on_close();
        }
    }
}

/// Returns the enclosing [`DrawerContext`], panicking if called outside a [`crate::drawer::DrawerRoot`].
pub fn use_drawer_context() -> DrawerContext {
    use_context::<DrawerContext>()
}

/// Returns the enclosing [`DrawerContext`] if rendered inside a [`crate::drawer::DrawerRoot`].
pub fn try_use_drawer_context() -> Option<DrawerContext> {
    try_consume_context::<DrawerContext>()
}

/// Reads the typed payload from the enclosing [`crate::drawer::DrawerRoot`]'s attached
/// handle, subscribing reactively to payload and handle updates.
pub fn use_drawer_payload<P: Clone + 'static>() -> Option<P> {
    let ctx = try_consume_context::<DrawerContext>()?;
    let handle = ctx.handle.read().clone()?;
    handle
        .raw_payload()
        .and_then(|payload| payload.downcast_cloned::<P>())
}
