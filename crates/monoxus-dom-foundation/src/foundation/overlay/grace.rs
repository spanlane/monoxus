//! DOM lane thin wrappers over `monoxus-core`'s host-neutral [`GuardSlot`], [`CancellableDelay`],
//! and [`GraceCorridorHandle`].

pub use monoxus_core::foundation::overlay::grace::*;

use crate::foundation::host::dom_host;

/// Allocates a [`CancellableDelay`] bound to [`dom_host()`] that cancels automatically on drop.
pub fn use_cancellable_delay() -> CancellableDelay {
    monoxus_core::foundation::overlay::grace::use_cancellable_delay_with_host(dom_host())
}

/// Allocates a [`GraceCorridorHandle`] bound to [`dom_host()`] with automatic `use_drop` cleanup.
pub fn use_grace_corridor() -> GraceCorridorHandle {
    monoxus_core::foundation::overlay::grace::use_grace_corridor_with_host(dom_host())
}
