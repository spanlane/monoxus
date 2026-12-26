use std::ops::{Deref, DerefMut};

pub use monoxus_core::toast::{
    ToastInteractionState, ToastItemMetrics, ToastUpdateOutcome, fire_on_remove_if_needed,
};

use super::types::*;

/// Reactive DOM toast queue store backed by [`monoxus_core::toast::ToastStore`] with
/// automatic `notify_toast_timers()` wakeups on timer-dirtying mutations.
#[derive(Clone)]
pub struct ToastStore(monoxus_core::toast::ToastStore<ToastInstant>);

impl Default for ToastStore {
    fn default() -> Self {
        Self::new()
    }
}

impl Deref for ToastStore {
    type Target = monoxus_core::toast::ToastStore<ToastInstant>;

    #[inline]
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl DerefMut for ToastStore {
    #[inline]
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}

impl ToastStore {
    pub fn new() -> Self {
        Self(
            monoxus_core::toast::ToastStore::new()
                .with_timers_dirty_hook(super::runtime::notify_toast_timers),
        )
    }

    pub fn with_toaster_id(toaster_id: impl Into<String>) -> Self {
        Self(
            monoxus_core::toast::ToastStore::with_toaster_id(toaster_id)
                .with_timers_dirty_hook(super::runtime::notify_toast_timers),
        )
    }

    pub fn with_config(config: ToastConfig) -> Self {
        Self(
            monoxus_core::toast::ToastStore::with_config(config)
                .with_timers_dirty_hook(super::runtime::notify_toast_timers),
        )
    }

    pub fn with_config_and_toaster_id(config: ToastConfig, toaster_id: Option<String>) -> Self {
        Self(
            monoxus_core::toast::ToastStore::with_config_and_toaster_id(config, toaster_id)
                .with_timers_dirty_hook(super::runtime::notify_toast_timers),
        )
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
