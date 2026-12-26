//! DOM lane thin wrappers over `monoxus-core`'s host-neutral [`PresenceHandle`].

use dioxus::prelude::*;

pub use monoxus_core::foundation::overlay::presence::*;

use crate::foundation::host::dom_host;

/// Shared zero-overhead presence hook bound to [`dom_host()`] with mount-flush open guard
/// (`bits#2274`), monotonic close-cycle invalidation, `animation-fill-mode: forwards` exit flash
/// guard (`radix#1849/#2763`), and immediate-unmount fallback when no CSS animation/transition is
/// active.
pub fn use_presence(
    desired_present: bool,
    element_id: &str,
    retain_mount: bool,
    on_open_change_complete: Option<EventHandler<bool>>,
) -> PresenceHandle {
    monoxus_core::foundation::overlay::presence::use_presence_with_host(
        dom_host(),
        desired_present,
        element_id,
        retain_mount,
        on_open_change_complete,
    )
}

/// Extended presence hook bound to [`dom_host()`] supporting `keep_mounted` (preserving DOM mount
/// while hidden) in addition to [`TransitionStatus`] enter/exit lifecycle tracking.
pub fn use_presence_with_keep_mounted(
    desired_present: bool,
    element_id: &str,
    retain_mount: bool,
    keep_mounted: bool,
    on_open_change_complete: Option<EventHandler<bool>>,
) -> PresenceHandle {
    monoxus_core::foundation::overlay::presence::use_presence_with_keep_mounted_and_host(
        dom_host(),
        desired_present,
        element_id,
        retain_mount,
        keep_mounted,
        on_open_change_complete,
    )
}

/// Full-featured presence hook bound to [`dom_host()`] supporting `retain_mount`, `keep_mounted`,
/// and symmetric 2-frame `defer_ending_state` (matching `base-ui` `useTransitionStatus(open, true, true)`).
pub fn use_presence_with_options(
    desired_present: bool,
    element_id: &str,
    options: PresenceOptions,
    on_open_change_complete: Option<EventHandler<bool>>,
) -> PresenceHandle {
    monoxus_core::foundation::overlay::presence::use_presence_with_options_and_host(
        dom_host(),
        desired_present,
        element_id,
        options,
        on_open_change_complete,
    )
}
