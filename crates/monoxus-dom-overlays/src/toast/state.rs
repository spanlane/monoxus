use std::ops::{Deref, DerefMut};
use std::time::Duration;

use dioxus::prelude::Callback;
use ui_sdk::toast::state::{ToastAddOutcome, ToastQueue, ToastQueueItem};

pub use ui_sdk::toast::state::{
    ToastInteractionState, ToastItemMetrics, ToastUpdateOutcome,
};

use super::types::*;

/// Invokes a removed toast's one-shot `on_remove` callback if `skip_on_remove` is `false`.
///
/// Callers MUST invoke this AFTER dropping any mutable borrow of `Signal<ToastStore>` so
/// user callbacks can re-entrantly read or mutate toast stores safely.
pub(crate) fn fire_on_remove_if_needed(removed: &Option<ToastItem>) {
    if let Some(item) = removed
        && !item.skip_on_remove
        && let Some(cb) = item.options.on_remove
    {
        cb.call(());
    }
}

/// Reactive toast queue store delegating pure queue, height damping, pause/resume countdown,
/// expand precedence, and pointer-press sequencing to [`ui_sdk::toast::state::ToastQueue`].
#[derive(Clone)]
pub struct ToastStore {
    queue: ToastQueue<ToastOptions, ToastInstant>,
}

impl Default for ToastStore {
    fn default() -> Self {
        Self::new()
    }
}

impl Deref for ToastStore {
    type Target = ToastQueue<ToastOptions, ToastInstant>;

    #[inline]
    fn deref(&self) -> &Self::Target {
        &self.queue
    }
}

impl DerefMut for ToastStore {
    #[inline]
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.queue
    }
}

impl ToastStore {
    pub fn new() -> Self {
        Self::with_config(ToastConfig::default())
    }

    pub fn with_toaster_id(toaster_id: impl Into<String>) -> Self {
        Self {
            queue: ToastQueue::with_toaster_id(toaster_id),
        }
    }

    pub fn with_config(config: ToastConfig) -> Self {
        Self {
            queue: ToastQueue::with_config(config),
        }
    }

    pub fn with_config_and_toaster_id(config: ToastConfig, toaster_id: Option<String>) -> Self {
        Self {
            queue: ToastQueue::with_config_and_toaster_id(config, toaster_id),
        }
    }

    /// Returns the optional isolation identifier bound to this store (`None` = default store).
    #[inline]
    pub fn toaster_id(&self) -> Option<&str> {
        self.queue.toaster_id()
    }

    pub(crate) fn begin_viewport_pointer_press(&mut self) -> u64 {
        self.queue.begin_viewport_pointer_press()
    }

    pub(crate) fn end_viewport_pointer_press(&mut self, seq: u64) {
        self.queue.end_viewport_pointer_press(seq);
    }

    pub(crate) fn clear_viewport_pointer_press(&mut self) {
        self.queue.clear_viewport_pointer_press();
    }

    /// Returns whether at least one queued toast is currently in [`ToastPhase::Active`].
    pub fn has_active_toasts(&self) -> bool {
        self.queue.has_active_toasts()
    }

    /// Returns whether at least one queued toast is currently dismissing / ending.
    pub fn has_dismissing_toasts(&self) -> bool {
        self.queue.has_dismissing_toasts()
    }

    /// Synchronizes provider `timeout` and `limit` props reactively, recomputing `limited` flags.
    pub fn sync_provider_props(&mut self, timeout: Duration, limit: usize) -> bool {
        self.queue.sync_provider_props(timeout, limit)
    }

    /// Transitions a non-ending toast's `transition_status` (e.g., `Starting -> Active`).
    pub fn set_transition_status(&mut self, id: ToastId, status: ToastTransitionStatus) -> bool {
        self.queue.set_transition_status(id, status)
    }

    /// Clears transient hover, focus, and swipe interaction state when no active toasts remain.
    pub fn clear_interaction_if_queue_empty(&mut self) {
        if self
            .queue
            .clear_interaction_if_queue_empty(ToastInstant::now())
        {
            super::runtime::notify_toast_timers();
        }
    }

    /// Records the measured unscaled border-box height for a toast card.
    pub fn set_toast_height(&mut self, id: ToastId, height: f64) -> bool {
        self.queue.set_toast_height(id, height)
    }

    /// Returns the measured unscaled border-box height for a toast card if recorded.
    pub fn toast_height(&self, id: ToastId) -> Option<f64> {
        self.queue.toast_height(id)
    }

    /// Returns the measured height of the frontmost toast card if positive and finite.
    pub fn frontmost_height(&self) -> Option<f64> {
        self.queue.frontmost_height()
    }

    /// Adds a new toast or updates/replaces an existing toast with matching ID, returning detailed outcome.
    pub fn add_toast_detailed(
        &mut self,
        item: ToastItem,
    ) -> ToastAddOutcome<ToastOptions, ToastInstant> {
        let explicit_id = item.options.id;
        let outcome =
            self.queue
                .add_toast_detailed(ToastQueueItem::from(item), explicit_id, ToastInstant::now());
        if outcome.timers_dirty {
            super::runtime::notify_toast_timers();
        }
        outcome
    }

    /// Adds a new toast or updates/replaces an existing toast with matching ID.
    pub fn add_toast(&mut self, item: ToastItem) -> ToastId {
        self.add_toast_detailed(item).id
    }

    /// Updates fields on an existing active toast in place.
    pub fn update_toast<F: FnOnce(&mut ToastQueueItem<ToastOptions, ToastInstant>)>(
        &mut self,
        id: ToastId,
        updater: F,
    ) -> bool {
        if self.queue.update_toast(id, updater) {
            super::runtime::notify_toast_timers();
            true
        } else {
            false
        }
    }

    /// Applies a structured [`ToastUpdate`] patch to an existing active toast in place, incrementing
    /// `content_generation` and `update_key` and returning [`ToastUpdateOutcome`] so the runtime can
    /// re-arm auto-dismiss timers when transitioning out of `ToastType::Loading` or supplying `duration`.
    ///
    /// Strict no-op when the target toast is missing or in `ToastPhase::Dismissing` / `Removed`.
    pub fn update(&mut self, id: ToastId, patch: ToastUpdate) -> ToastUpdateOutcome {
        let maybe_outcome = self.queue.update_with(id, ToastInstant::now(), |item| {
            if let Some(toast_type) = patch.toast_type {
                item.toast_type = toast_type;
            }
            if let Some(priority) = patch.priority {
                item.priority = priority;
                item.meta.priority = priority;
            }
            if let Some(title) = patch.title {
                item.title = title;
            }
            if let Some(description) = patch.description {
                item.description = description.clone();
                item.meta.description = description;
            }
            if let Some(duration) = patch.duration {
                item.set_explicit_timeout(duration);
                item.meta.duration = Some(duration);
            }
            if let Some(action) = patch.action {
                item.meta.action = action;
            }
            if let Some(cancel) = patch.cancel {
                item.meta.cancel = cancel;
            }
            if let Some(on_dismiss) = patch.on_dismiss {
                item.meta.on_dismiss = on_dismiss;
            }
            if let Some(on_auto_close) = patch.on_auto_close {
                item.meta.on_auto_close = on_auto_close;
            }
            if let Some(on_remove) = patch.on_remove {
                item.meta.on_remove = on_remove;
            }
            if let Some(dismissible) = patch.dismissible {
                item.meta.dismissible = dismissible;
            }
            if let Some(close_button) = patch.close_button {
                item.meta.close_button = close_button;
            }
            if let Some(position) = patch.position {
                item.meta.position = position;
            }
            if let Some(positioner_props) = patch.positioner_props {
                item.meta.positioner_props = positioner_props;
            }
            if let Some(test_id) = patch.test_id {
                item.meta.test_id = test_id;
            }
            if let Some(custom_renderer) = patch.custom_renderer {
                item.meta.custom_renderer = custom_renderer;
            }
        });
        match maybe_outcome {
            Some(outcome) => {
                if outcome.updated {
                    super::runtime::notify_toast_timers();
                }
                outcome
            }
            None => ToastUpdateOutcome {
                updated: false,
                generation: 0,
                update_key: 0,
                should_arm_timer: false,
            },
        }
    }

    /// Computes a [`ToastUpdate`] patch from the current active toast and applies it in place.
    ///
    /// Never invokes `updater` when the target toast is missing or in `ToastPhase::Dismissing` /
    /// `Removed` (`FM-T2`).
    pub fn update_with<F: FnOnce(&ToastItem) -> ToastUpdate>(
        &mut self,
        id: ToastId,
        updater: F,
    ) -> ToastUpdateOutcome {
        let Some(prev) = self
            .queue
            .toasts
            .iter()
            .find(|t| {
                t.id == id
                    && t.phase == ToastPhase::Active
                    && t.transition_status != ToastTransitionStatus::Ending
            })
            .cloned()
            .map(ToastItem::from)
        else {
            return ToastUpdateOutcome {
                updated: false,
                generation: 0,
                update_key: 0,
                should_arm_timer: false,
            };
        };
        let patch = updater(&prev);
        self.update(id, patch)
    }

    /// Marks an active toast as dismissing (`ToastPhase::Dismissing`, `ToastTransitionStatus::Ending`),
    /// returning `(dismissed, on_dismiss_callback)` so callers can invoke callbacks after releasing
    /// signal borrows.
    pub(crate) fn dismiss_toast_collecting(&mut self, id: ToastId) -> (bool, Option<Callback<()>>) {
        let mut on_dismiss_cb = None;
        let dismissed = self
            .queue
            .dismiss_toast_with(id, ToastInstant::now(), |opts| {
                on_dismiss_cb = opts.on_dismiss;
            });
        if dismissed {
            super::runtime::notify_toast_timers();
        }
        (dismissed, on_dismiss_cb)
    }

    /// Marks a toast as dismissing (`data-state="closed"` / `data-ending-style=""`).
    pub fn dismiss_toast(&mut self, id: ToastId) -> bool {
        let (dismissed, cb) = self.dismiss_toast_collecting(id);
        if let Some(cb) = cb {
            cb.call(());
        }
        dismissed
    }

    /// Evicts a toast completely from the active store.
    pub fn remove_toast(&mut self, id: ToastId) -> Option<ToastItem> {
        let (removed, dirty) = self.queue.remove_toast(id, ToastInstant::now());
        if dirty {
            super::runtime::notify_toast_timers();
        }
        removed.map(ToastItem::from)
    }

    /// Evicts a toast from the store only if it is currently in `ToastPhase::Dismissing`.
    pub fn remove_toast_if_dismissing(&mut self, id: ToastId) -> Option<ToastItem> {
        let (removed, dirty) = self
            .queue
            .remove_toast_if_dismissing(id, ToastInstant::now());
        if dirty {
            super::runtime::notify_toast_timers();
        }
        removed.map(ToastItem::from)
    }

    /// Evicts a toast from the store only if it is in `ToastPhase::Dismissing` and matches `generation`.
    pub fn remove_toast_if_dismissing_generation(
        &mut self,
        id: ToastId,
        generation: u64,
    ) -> Option<ToastItem> {
        let (removed, dirty) =
            self.queue
                .remove_toast_if_dismissing_generation(id, generation, ToastInstant::now());
        if dirty {
            super::runtime::notify_toast_timers();
        }
        removed.map(ToastItem::from)
    }

    /// Transitions all active toasts to dismissing, collecting their `on_dismiss` callbacks.
    pub(crate) fn dismiss_all_collecting(&mut self) -> Vec<Callback<()>> {
        let mut callbacks = Vec::new();
        let _ = self.queue.dismiss_all_with(ToastInstant::now(), |opts| {
            if let Some(cb) = opts.on_dismiss {
                callbacks.push(cb);
            }
        });
        super::runtime::notify_toast_timers();
        callbacks
    }

    /// Transitions all active toasts to dismissing.
    pub fn dismiss_all(&mut self) {
        let callbacks = self.dismiss_all_collecting();
        for cb in callbacks {
            cb.call(());
        }
    }

    /// Pauses all auto-dismiss countdown timers, recording elapsed time.
    pub fn pause_all(&mut self) {
        if self.queue.pause_all(ToastInstant::now()) {
            super::runtime::notify_toast_timers();
        }
    }

    /// Resumes all auto-dismiss countdown timers with their remaining durations.
    pub fn resume_all(&mut self) {
        if self.queue.resume_all(ToastInstant::now()) {
            super::runtime::notify_toast_timers();
        }
    }

    /// Synchronizes paused and expanded state against active interaction flags.
    pub fn sync_interaction_state(&mut self) {
        if self.queue.sync_interaction_state(ToastInstant::now()) {
            super::runtime::notify_toast_timers();
        }
    }

    /// Sets whether the document/tab is currently hidden.
    pub fn set_page_hidden(&mut self, hidden: bool) {
        if self.queue.set_page_hidden(hidden, ToastInstant::now()) {
            super::runtime::notify_toast_timers();
        }
    }

    /// Sets whether the host browser/application window currently has focus.
    pub fn set_window_focused(&mut self, focused: bool) {
        if self.queue.set_window_focused(focused, ToastInstant::now()) {
            super::runtime::notify_toast_timers();
        }
    }

    /// Sets whether the toaster viewport is currently hovered by pointer.
    pub fn set_hovered(&mut self, hovered: bool) {
        if self.queue.set_hovered(hovered, ToastInstant::now()) {
            super::runtime::notify_toast_timers();
        }
    }

    /// Sets whether an active touch gesture is underway inside the viewport.
    pub fn set_touch_active(&mut self, active: bool) {
        if self.queue.set_touch_active(active, ToastInstant::now()) {
            super::runtime::notify_toast_timers();
        }
    }

    /// Handles pointer leaving the viewport while deferring collapse during dismissing toasts,
    /// active touch interaction, or active swipe.
    pub(crate) fn handle_viewport_mouse_leave(&mut self) {
        if self.queue.handle_viewport_mouse_leave(ToastInstant::now()) {
            super::runtime::notify_toast_timers();
        }
    }

    /// Flushes any deferred `mouseleave` once dismissing toasts, touch, and swipe have ended.
    pub(crate) fn flush_deferred_hover_leave(&mut self) {
        if self.queue.flush_deferred_hover_leave(ToastInstant::now()) {
            super::runtime::notify_toast_timers();
        }
    }

    /// Collapses hover/focus and resumes timers when a touch `pointerdown` occurs outside the viewport.
    pub fn handle_touch_outside(&mut self) {
        if self.queue.handle_touch_outside(ToastInstant::now()) {
            super::runtime::notify_toast_timers();
        }
    }

    /// Sets whether keyboard focus is currently inside the toaster viewport.
    pub fn set_focused(&mut self, focused: bool) {
        if self.queue.set_focused(focused, ToastInstant::now()) {
            super::runtime::notify_toast_timers();
        }
    }

    /// Sets whether a toast is actively undergoing a touch/pointer swipe gesture.
    pub fn set_swiping(&mut self, swiping: bool) {
        if self.queue.set_swiping(swiping, ToastInstant::now()) {
            super::runtime::notify_toast_timers();
        }
    }

    /// Evaluates visibility for all queued toasts without dropping any items.
    pub fn visible_items(&self) -> Vec<(&ToastQueueItem<ToastOptions, ToastInstant>, bool)> {
        self.queue.visible_items()
    }

    /// Evaluates visibility for queued toasts whose effective position matches `position`.
    ///
    /// An item's effective position is `item.meta.position.unwrap_or(self.config.position)`.
    /// Visibility (`idx < self.config.visible_toasts`) is evaluated strictly within that
    /// position's stack slice.
    pub fn visible_items_for_position(
        &self,
        position: ToastPosition,
    ) -> Vec<(&ToastQueueItem<ToastOptions, ToastInstant>, bool)> {
        let default_pos = self.config.position;
        self.queue
            .visible_items_filtered(|item| item.meta.position.unwrap_or(default_pos) == position)
    }

    /// Returns the distinct effective positions currently present across queued toasts,
    /// preserving first-seen order.
    pub fn active_positions(&self) -> Vec<ToastPosition> {
        let default_pos = self.config.position;
        let mut positions = Vec::new();
        for item in &self.queue.toasts {
            let pos = item.meta.position.unwrap_or(default_pos);
            if !positions.contains(&pos) {
                positions.push(pos);
            }
        }
        positions
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn viewport_pointer_press_sequence_guards_stale_release_and_clears_on_empty() {
        let mut store = ToastStore::new();
        assert!(!store.pointer_down_in_viewport);
        assert_eq!(store.pointer_down_seq, 0);

        let seq1 = store.begin_viewport_pointer_press();
        assert_eq!(seq1, 1);
        assert!(store.pointer_down_in_viewport);

        let seq2 = store.begin_viewport_pointer_press();
        assert_eq!(seq2, 2);
        assert!(store.pointer_down_in_viewport);

        store.end_viewport_pointer_press(seq1);
        assert!(store.pointer_down_in_viewport);

        store.end_viewport_pointer_press(seq2);
        assert!(!store.pointer_down_in_viewport);

        let seq3 = store.begin_viewport_pointer_press();
        assert_eq!(seq3, 3);
        store.clear_viewport_pointer_press();
        assert!(!store.pointer_down_in_viewport);
        assert_eq!(store.pointer_down_seq, 4);

        let seq5 = store.begin_viewport_pointer_press();
        assert_eq!(seq5, 5);
        store.clear_interaction_if_queue_empty();
        assert!(!store.pointer_down_in_viewport);
        assert_eq!(store.pointer_down_seq, 6);
    }
}
