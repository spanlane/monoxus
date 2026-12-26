pub use monoxus_core::drawer::{
    DrawerNestingContext, DrawerPortalContext, DrawerProviderContext, DrawerViewportContext,
    DrawerVirtualKeyboardContext, DrawerVisualState, DrawerVisualStateStore,
    try_use_drawer_portal_context, try_use_drawer_provider_context,
    try_use_drawer_viewport_context, try_use_drawer_virtual_keyboard_context,
};

use super::runtime::DrawerRuntime;

/// Shared context exposed by [`crate::drawer::DrawerRoot`] and [`crate::drawer::DrawerNestedRoot`].
pub type DrawerContext = monoxus_core::drawer::DrawerContext<DrawerRuntime>;

/// Returns the enclosing [`DrawerContext`], panicking if called outside a [`crate::drawer::DrawerRoot`].
pub fn use_drawer_context() -> DrawerContext {
    monoxus_core::drawer::use_drawer_context()
}

/// Returns the enclosing [`DrawerContext`] if rendered inside a [`crate::drawer::DrawerRoot`].
pub fn try_use_drawer_context() -> Option<DrawerContext> {
    monoxus_core::drawer::try_use_drawer_context()
}

/// Reads the typed payload from the enclosing [`crate::drawer::DrawerRoot`]'s attached
/// handle, subscribing reactively to payload and handle updates.
pub fn use_drawer_payload<P: Clone + 'static>() -> Option<P> {
    monoxus_core::drawer::use_drawer_payload_for::<P, DrawerRuntime>()
}
