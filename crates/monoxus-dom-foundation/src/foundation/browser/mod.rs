use std::cell::RefCell;
use std::rc::{Rc, Weak};

use ui_sdk::foundation::date_time::CalendarDate;

#[doc(hidden)]
pub mod announce;
#[doc(hidden)]
pub mod floating_measure;
#[doc(hidden)]
pub mod focus;
#[doc(hidden)]
pub mod pointer;
#[doc(hidden)]
pub mod portal;
#[doc(hidden)]
pub mod scroll_lock;
#[doc(hidden)]
pub mod viewport;

#[cfg(test)]
mod tests;

#[allow(unused_imports)]
pub use oxidase::watcher::{
    DismissEvent, DocumentDismissEvent as DocumentDismissEventPayload, FloatingAutoUpdateEvent,
    FloatingAutoUpdatePayload, FormResetEvent, FormResetEventPayload, PresenceEvent,
    PresenceEventPayload, PresenceFallbackReason, PresenceMonitorFallback,
};

pub use oxidase::WatcherGuard;
#[allow(unused_imports)]
pub use oxidase::dom::{
    BoxSides, ElementBoxInsets, ElementScrollPadding, FocusOptions, ModalShieldGuard,
    ModalShieldMode, ResizeObserverBox, ScrollLockOptions,
};

#[allow(unused_imports)]
pub use ui_sdk::foundation::shared::{
    ElementScrollMetrics, ElementSize, ViewportScrollAlignment,
};

#[allow(unused_imports)]
pub use self::announce::{
    AnnouncerRecorderGuard, LIVE_ANNOUNCER_ID, announce_polite, capture_announcements,
    set_announcer_recorder,
};
#[allow(unused_imports)]
pub use self::floating_measure::*;
#[allow(unused_imports)]
pub use self::focus::*;
#[allow(unused_imports)]
pub use self::pointer::*;
#[allow(unused_imports)]
pub use self::portal::*;
#[allow(unused_imports)]
pub use self::scroll_lock::*;
#[allow(unused_imports)]
pub use self::viewport::*;

#[derive(Clone)]
struct ScopeLivenessAnchor(Rc<()>);

/// Captures the current Dioxus [`Runtime`](dioxus::core::Runtime) and [`ScopeId`](dioxus::core::ScopeId)
/// alongside a weak liveness anchor stored on non-root scopes so asynchronous callbacks safely fall
/// back to [`ScopeId::ROOT`](dioxus::core::ScopeId::ROOT) after a child scope unmounts.
#[derive(Clone)]
pub struct LiveScopeHandle {
    runtime: Rc<dioxus::core::Runtime>,
    scope_id: dioxus::core::ScopeId,
    anchor: Option<Weak<()>>,
}

/// Weak counterpart to [`LiveScopeHandle`] for long-lived registries that must not keep a
/// Dioxus [`Runtime`](dioxus::core::Runtime) alive across teardown.
#[derive(Clone)]
pub struct WeakLiveScopeHandle {
    runtime: Weak<dioxus::core::Runtime>,
    scope_id: dioxus::core::ScopeId,
    anchor: Option<Weak<()>>,
}

impl LiveScopeHandle {
    /// Captures the current Dioxus runtime and scope, anchoring non-root scopes with a weak token.
    pub fn capture_current() -> Option<Self> {
        let runtime = dioxus::core::Runtime::try_current()?;
        let scope_id = runtime
            .try_current_scope_id()
            .unwrap_or(dioxus::core::ScopeId::ROOT);
        let anchor = if scope_id == dioxus::core::ScopeId::ROOT {
            None
        } else {
            let token = runtime
                .has_context::<ScopeLivenessAnchor>(scope_id)
                .unwrap_or_else(|| {
                    runtime.provide_context(scope_id, ScopeLivenessAnchor(Rc::new(())))
                });
            Some(Rc::downgrade(&token.0))
        };
        Some(Self {
            runtime,
            scope_id,
            anchor,
        })
    }

    /// Returns `true` when the captured scope is `ScopeId::ROOT` or its liveness anchor is still alive.
    pub fn is_alive(&self) -> bool {
        self.scope_id == dioxus::core::ScopeId::ROOT
            || self.anchor.as_ref().is_some_and(|w| w.upgrade().is_some())
    }

    /// Returns the captured scope when alive, or [`ScopeId::ROOT`](dioxus::core::ScopeId::ROOT) after unmount.
    pub fn live_scope_id(&self) -> dioxus::core::ScopeId {
        if self.is_alive() {
            self.scope_id
        } else {
            dioxus::core::ScopeId::ROOT
        }
    }

    /// Downgrades the runtime reference to a [`WeakLiveScopeHandle`].
    pub fn downgrade(&self) -> WeakLiveScopeHandle {
        WeakLiveScopeHandle {
            runtime: Rc::downgrade(&self.runtime),
            scope_id: self.scope_id,
            anchor: self.anchor.clone(),
        }
    }

    /// Returns a weak reference to the captured runtime.
    pub fn runtime_weak(&self) -> Weak<dioxus::core::Runtime> {
        Rc::downgrade(&self.runtime)
    }

    /// Runs `f` inside the captured scope if still alive, falling back to `ScopeId::ROOT`.
    pub fn run<R>(&self, f: impl FnOnce() -> R) -> R {
        self.runtime.in_scope(self.live_scope_id(), f)
    }
}

impl WeakLiveScopeHandle {
    /// Upgrades to a [`LiveScopeHandle`] if the Dioxus runtime is still alive.
    pub fn upgrade(&self) -> Option<LiveScopeHandle> {
        Some(LiveScopeHandle {
            runtime: self.runtime.upgrade()?,
            scope_id: self.scope_id,
            anchor: self.anchor.clone(),
        })
    }

    /// Returns `true` if the underlying Dioxus runtime has already been dropped.
    pub fn is_runtime_expired(&self) -> bool {
        self.runtime.upgrade().is_none()
    }
}

pub fn spawn_root_task<F: std::future::Future<Output = ()> + 'static>(
    fut: F,
) -> dioxus::core::Task {
    dioxus::core::spawn_forever(fut)
}

/// Returns the host local calendar date as `(year, month, day)` (`month` in `1..=12`, `day` in `1..=31`).
#[allow(dead_code)]
pub fn local_today_ymd() -> (i32, u8, u8) {
    oxidase::time::local_today_ymd()
}

/// Returns the canonical host local [`CalendarDate`] via [`local_today_ymd`].
#[allow(dead_code)]
pub fn local_today() -> CalendarDate {
    let (year, month, day) = local_today_ymd();
    CalendarDate::from_ymd_clamped(year, month, day)
}

/// Starts a host window `blur` monitor returning an RAII [`WatcherGuard`].
#[allow(dead_code)]
pub fn start_window_blur_monitor(mut on_blur: impl FnMut() + 'static) -> WatcherGuard {
    let live_scope = LiveScopeHandle::capture_current();
    oxidase::dom::observer::observe_window_blur(move || {
        if let Some(scope) = &live_scope {
            scope.run(&mut on_blur);
        } else {
            on_blur();
        }
    })
    .unwrap_or_else(|_| WatcherGuard::noop())
}

pub(crate) fn start_form_reset_monitor(
    element_id: &str,
    form_id: Option<&str>,
    on_reset: impl FnMut() + 'static,
) -> WatcherGuard {
    let live_scope = LiveScopeHandle::capture_current();
    let on_reset = Rc::new(RefCell::new(on_reset));
    oxidase::watcher::watch_form_reset(
        element_id,
        form_id,
        move |_sig: oxidase::watcher::FormResetEvent| {
            let reset = Rc::clone(&on_reset);
            if let Some(scope) = &live_scope {
                let async_scope = scope.clone();
                scope.run(|| {
                    spawn_root_task(async move {
                        let _ = oxidase::frame::next_frame().await;
                        async_scope.run(|| {
                            if let Ok(mut reset) = reset.try_borrow_mut() {
                                reset();
                            }
                        });
                    });
                });
            } else {
                spawn_root_task(async move {
                    let _ = oxidase::frame::next_frame().await;
                    if let Ok(mut reset) = reset.try_borrow_mut() {
                        reset();
                    }
                });
            }
        },
    )
    .unwrap_or_else(|_| WatcherGuard::noop())
}

pub(crate) fn probe_element_form_ancestor(element_id: &str) -> Option<bool> {
    let doc = oxidase::dom::Document::current()?;
    if !doc.is_authoritative() {
        return None;
    }
    let el = doc.element_by_id(element_id)?;
    Some(el.closest_tag("form").is_some())
}

pub fn collect_form_data(
    form_element_id: &str,
) -> Result<Vec<(String, String)>, oxidase::error::HostError> {
    let Some(doc) = oxidase::dom::Document::current() else {
        return Err(oxidase::error::HostError::Unsupported(
            "No active document".into(),
        ));
    };
    doc.collect_form_data(form_element_id)
}

/// Queries all matching descendant elements inside `element_id`.
#[doc(hidden)]
#[allow(dead_code)]
pub fn query_selector_all_by_id(
    element_id: &str,
    selector: &str,
) -> Vec<oxidase::dom::Element> {
    let Some(el) = oxidase::dom::Document::current().and_then(|doc| doc.element_by_id(element_id))
    else {
        return Vec::new();
    };
    el.query_selector_all(selector)
}

/// Dispatches a synchronous DOM click on `element_id`. Returns `true` when dispatched.
#[doc(hidden)]
#[allow(dead_code)]
pub fn click_element_by_id(element_id: &str) -> bool {
    let Some(el) = oxidase::dom::Document::current().and_then(|doc| doc.element_by_id(element_id))
    else {
        return false;
    };
    el.click_sync().is_ok()
}

/// Reads the current `(selection_start, selection_end)` UTF-16 range of the `<input>` identified by `element_id`.
#[doc(hidden)]
#[allow(dead_code)]
pub fn get_input_selection_range(element_id: &str) -> Option<(usize, usize)> {
    let el = oxidase::dom::Document::current()?.element_by_id(element_id)?;
    el.selection_range()
}

/// Sets the `(start, end)` UTF-16 selection range on the `<input>` identified by `element_id`.
#[doc(hidden)]
#[allow(dead_code)]
pub fn set_input_selection_range(element_id: &str, start: usize, end: usize) -> bool {
    let Some(el) = oxidase::dom::Document::current().and_then(|doc| doc.element_by_id(element_id))
    else {
        return false;
    };
    el.set_selection_range(start, end).is_ok()
}

/// Synchronously sets the value of the `<input>` identified by `element_id`.
#[doc(hidden)]
#[allow(dead_code)]
pub fn set_input_value_by_id(element_id: &str, value: &str) -> bool {
    let Some(el) = oxidase::dom::Document::current().and_then(|doc| doc.element_by_id(element_id))
    else {
        return false;
    };
    el.set_input_value(value).is_ok()
}

/// Selects all text in the `<input>` identified by `element_id`.
#[doc(hidden)]
#[allow(dead_code)]
pub fn select_input_by_id(element_id: &str) -> bool {
    let Some(el) = oxidase::dom::Document::current().and_then(|doc| doc.element_by_id(element_id))
    else {
        return false;
    };
    el.select().is_ok()
}
