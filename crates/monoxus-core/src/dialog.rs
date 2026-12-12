//! Shared host-neutral dialog nesting context (`S2-LD-08`).

use std::{
    collections::HashMap,
    sync::atomic::{AtomicU64, Ordering},
};

use dioxus::prelude::*;

static NEXT_DIALOG_NESTING_ID: AtomicU64 = AtomicU64::new(1);

/// Context tracking nested open dialog counts across `DialogRoot` and `AlertDialogRoot`
/// hierarchies (`S2-LD-08`).
#[derive(Clone, Copy)]
pub struct DialogNestingContext {
    pub dialog_id: u64,
    pub child_counts: Signal<HashMap<u64, usize>>,
}

/// Tracks whether the current dialog is nested inside an ancestor dialog and how many
/// descendant dialogs are currently open.
pub fn use_dialog_nesting(is_open: bool) -> (bool, usize) {
    // Capture parent BEFORE providing our own context so re-renders never read self.
    let parent_nesting = use_hook(|| try_consume_context::<DialogNestingContext>());
    let own_dialog_id = use_hook(|| NEXT_DIALOG_NESTING_ID.fetch_add(1, Ordering::Relaxed));
    let own_child_counts = use_signal(HashMap::<u64, usize>::new);
    use_context_provider(|| DialogNestingContext {
        dialog_id: own_dialog_id,
        child_counts: own_child_counts,
    });

    let is_nested = parent_nesting.is_some();
    let own_nested_open_count: usize = own_child_counts.read().values().copied().sum();
    let mut reported_open = use_hook(|| CopyValue::new(false));

    if let Some(mut parent) = parent_nesting {
        if is_open {
            let report_count = 1usize.saturating_add(own_nested_open_count);
            let needs_update = parent
                .child_counts
                .try_peek()
                .is_ok_and(|map| map.get(&own_dialog_id).copied() != Some(report_count));
            if needs_update && let Ok(mut map) = parent.child_counts.try_write() {
                map.insert(own_dialog_id, report_count);
            }
            if reported_open.try_read().is_ok_and(|flag| !*flag) {
                reported_open.set(true);
            }
        } else if reported_open.try_read().is_ok_and(|flag| *flag) {
            let has_entry = parent
                .child_counts
                .try_peek()
                .is_ok_and(|map| map.contains_key(&own_dialog_id));
            if has_entry && let Ok(mut map) = parent.child_counts.try_write() {
                map.remove(&own_dialog_id);
            }
            reported_open.set(false);
        }
    }

    use_drop(move || {
        let was_reported = reported_open
            .try_write()
            .map(|mut flag| {
                let prev = *flag;
                *flag = false;
                prev
            })
            .unwrap_or(false);
        if was_reported
            && let Some(mut parent) = parent_nesting
            && let Ok(mut map) = parent.child_counts.try_write()
        {
            map.remove(&own_dialog_id);
        }
    });

    (is_nested, own_nested_open_count)
}
