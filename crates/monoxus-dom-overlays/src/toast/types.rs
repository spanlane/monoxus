use std::time::Duration;

pub use monoxus_core::toast::{
    ActionEventClosureMarker, IntoToastActionHandler, ToastActionData, ToastClockNow,
    ToastCustomRenderer, ToastData, ToastOptions, ToastPromiseState, ToastUpdate,
    UnitClosureMarker, normalize_toaster_id, toast_dom_id,
};
pub use ui_sdk::toast::types::*;

/// WASM-safe monotonic instant measuring real wall-clock durations without panicking on web targets.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct ToastInstant(oxidase::time::MonotonicInstant);

impl ToastInstant {
    pub fn now() -> Self {
        Self(oxidase::time::MonotonicInstant::now())
    }

    pub fn saturating_duration_since(&self, earlier: Self) -> Duration {
        self.0.saturating_duration_since(earlier.0)
    }
}

impl ToastClockNow for ToastInstant {
    #[inline]
    fn now() -> Self {
        Self::now()
    }
}

impl ui_sdk::toast::state::ToastClockInstant for ToastInstant {
    #[inline]
    fn saturating_duration_since(&self, earlier: Self) -> Duration {
        self.0.saturating_duration_since(earlier.0)
    }
}

/// A queued or active toast notification record backed by DOM [`ToastInstant`].
pub type ToastItem = monoxus_core::toast::ToastItem<ToastInstant>;
