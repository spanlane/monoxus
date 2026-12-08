use dioxus::prelude::*;
use std::rc::Rc;
use std::time::Duration;

pub use crate::compat::toast::types::*;

/// Primary or cancel action button configuration.
/// Helper conversion trait allowing closures or Callbacks to be used as toast action handlers.
pub trait IntoToastActionHandler<Marker = ()> {
    fn into_handler(self) -> Callback<ToastActionEvent>;
}

impl IntoToastActionHandler<()> for Callback<ToastActionEvent> {
    fn into_handler(self) -> Callback<ToastActionEvent> {
        self
    }
}

fn make_root_action_callback<F: FnMut(ToastActionEvent) + 'static>(
    f: F,
) -> Callback<ToastActionEvent> {
    if let Some(rt) = dioxus::core::Runtime::try_current() {
        rt.in_scope(dioxus::core::ScopeId::ROOT, || Callback::new(f))
    } else {
        Callback::new(f)
    }
}

pub struct ActionEventClosureMarker;
impl<F: FnMut(ToastActionEvent) + 'static> IntoToastActionHandler<ActionEventClosureMarker> for F {
    fn into_handler(self) -> Callback<ToastActionEvent> {
        make_root_action_callback(self)
    }
}

pub struct UnitClosureMarker;
impl<F: FnMut() + 'static> IntoToastActionHandler<UnitClosureMarker> for F {
    fn into_handler(mut self) -> Callback<ToastActionEvent> {
        make_root_action_callback(move |_| self())
    }
}

#[derive(Clone)]
pub struct ToastActionData {
    pub label: String,
    pub alt_text: String,
    pub on_click: Option<Callback<ToastActionEvent>>,
}

impl ToastActionData {
    pub fn new(label: impl Into<String>, alt_text: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            alt_text: alt_text.into(),
            on_click: None,
        }
    }

    pub fn with_handler<Marker>(mut self, handler: impl IntoToastActionHandler<Marker>) -> Self {
        self.on_click = Some(handler.into_handler());
        self
    }
}

/// Renderer closure for custom arbitrary RSX toast notification content.
pub type ToastCustomRenderer = Rc<dyn Fn(ToastId) -> Element>;

/// Normalizes an optional toaster isolation ID (`Some("")` collapses to `None`).
#[inline]
pub fn normalize_toaster_id(toaster_id: Option<&str>) -> Option<String> {
    toaster_id.filter(|id| !id.is_empty()).map(str::to_string)
}

/// Returns the canonical DOM element `id` for a toast card within a toaster scope.
///
/// The default store (`None`) preserves `"monoxus-toast-<id>"`; named stores use
/// `"monoxus-toast-<toaster_id>-<id>"` so concurrent toasters never collide on DOM IDs.
pub fn toast_dom_id(toaster_id: Option<&str>, id: ToastId) -> String {
    match normalize_toaster_id(toaster_id) {
        Some(tid) => format!("monoxus-toast-{tid}-{}", id.0),
        None => format!("monoxus-toast-{}", id.0),
    }
}

/// Per-toast optional overrides bag.
#[derive(Clone, Default)]
pub struct ToastOptions {
    pub id: Option<ToastId>,
    /// Optional target toaster store identifier (`None` routes to the default `TOAST_STORE`).
    pub toaster_id: Option<String>,
    pub description: Option<String>,
    pub duration: Option<Duration>,
    pub action: Option<ToastActionData>,
    pub cancel: Option<ToastActionData>,
    pub on_dismiss: Option<Callback<()>>,
    pub on_auto_close: Option<Callback<()>>,
    pub dismissible: Option<bool>,
    pub close_button: Option<bool>,
    pub position: Option<ToastPosition>,
    pub test_id: Option<String>,
    pub custom_renderer: Option<ToastCustomRenderer>,
}

/// Structured in-place patch payload for imperative [`crate::toast::toast::update`] calls.
///
/// Any field left as `None` keeps the toast's existing value. For nullable fields
/// (`Option<Option<T>>`), `Some(Some(val))` sets the value and `Some(None)` clears it.
#[derive(Clone, Default)]
pub struct ToastUpdate {
    /// Optional target toaster store identifier (`None` targets the default `TOAST_STORE`).
    pub toaster_id: Option<String>,
    pub toast_type: Option<ToastType>,
    pub title: Option<String>,
    pub description: Option<Option<String>>,
    pub duration: Option<Duration>,
    pub action: Option<Option<ToastActionData>>,
    pub cancel: Option<Option<ToastActionData>>,
    pub on_dismiss: Option<Option<Callback<()>>>,
    pub on_auto_close: Option<Option<Callback<()>>>,
    pub dismissible: Option<Option<bool>>,
    pub close_button: Option<Option<bool>>,
    pub position: Option<Option<ToastPosition>>,
    pub test_id: Option<Option<String>>,
    pub custom_renderer: Option<Option<ToastCustomRenderer>>,
}

impl ToastUpdate {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_toaster_id(mut self, toaster_id: impl Into<String>) -> Self {
        self.toaster_id = normalize_toaster_id(Some(&toaster_id.into()));
        self
    }

    pub fn with_type(mut self, toast_type: ToastType) -> Self {
        self.toast_type = Some(toast_type);
        self
    }

    pub fn with_title(mut self, title: impl Into<String>) -> Self {
        self.title = Some(title.into());
        self
    }

    pub fn with_description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(Some(description.into()));
        self
    }

    pub fn clear_description(mut self) -> Self {
        self.description = Some(None);
        self
    }

    pub fn with_duration(mut self, duration: Duration) -> Self {
        self.duration = Some(duration);
        self
    }

    pub fn with_action(mut self, action: ToastActionData) -> Self {
        self.action = Some(Some(action));
        self
    }

    pub fn clear_action(mut self) -> Self {
        self.action = Some(None);
        self
    }

    pub fn with_cancel(mut self, cancel: ToastActionData) -> Self {
        self.cancel = Some(Some(cancel));
        self
    }

    pub fn clear_cancel(mut self) -> Self {
        self.cancel = Some(None);
        self
    }

    pub fn with_on_dismiss(mut self, cb: Callback<()>) -> Self {
        self.on_dismiss = Some(Some(cb));
        self
    }

    pub fn with_on_auto_close(mut self, cb: Callback<()>) -> Self {
        self.on_auto_close = Some(Some(cb));
        self
    }

    pub fn with_dismissible(mut self, dismissible: bool) -> Self {
        self.dismissible = Some(Some(dismissible));
        self
    }

    pub fn with_close_button(mut self, close_button: bool) -> Self {
        self.close_button = Some(Some(close_button));
        self
    }

    pub fn with_position(mut self, position: ToastPosition) -> Self {
        self.position = Some(Some(position));
        self
    }

    pub fn with_test_id(mut self, test_id: impl Into<String>) -> Self {
        self.test_id = Some(Some(test_id.into()));
        self
    }

    pub fn with_custom_renderer(mut self, renderer: impl Fn(ToastId) -> Element + 'static) -> Self {
        self.custom_renderer = Some(Some(Rc::new(renderer)));
        self
    }

    /// Merges all `Some(...)` overrides from a [`ToastOptions`] bag into this update payload.
    pub fn with_options(mut self, options: ToastOptions) -> Self {
        if let Some(tid) = options.toaster_id {
            self.toaster_id = normalize_toaster_id(Some(&tid));
        }
        if let Some(desc) = options.description {
            self.description = Some(Some(desc));
        }
        if let Some(dur) = options.duration {
            self.duration = Some(dur);
        }
        if let Some(action) = options.action {
            self.action = Some(Some(action));
        }
        if let Some(cancel) = options.cancel {
            self.cancel = Some(Some(cancel));
        }
        if let Some(cb) = options.on_dismiss {
            self.on_dismiss = Some(Some(cb));
        }
        if let Some(cb) = options.on_auto_close {
            self.on_auto_close = Some(Some(cb));
        }
        if let Some(dismissible) = options.dismissible {
            self.dismissible = Some(Some(dismissible));
        }
        if let Some(close_button) = options.close_button {
            self.close_button = Some(Some(close_button));
        }
        if let Some(position) = options.position {
            self.position = Some(Some(position));
        }
        if let Some(test_id) = options.test_id {
            self.test_id = Some(Some(test_id));
        }
        if let Some(renderer) = options.custom_renderer {
            self.custom_renderer = Some(Some(renderer));
        }
        self
    }
}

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

impl crate::compat::toast::state::ToastClockInstant for ToastInstant {
    #[inline]
    fn saturating_duration_since(&self, earlier: Self) -> Duration {
        self.0.saturating_duration_since(earlier.0)
    }
}

/// A queued or active toast notification record.
#[derive(Clone)]
pub struct ToastItem {
    pub id: ToastId,
    pub generation: u64,
    pub content_generation: u64,
    pub toast_type: ToastType,
    pub title: String,
    pub description: Option<String>,
    pub phase: ToastPhase,
    pub duration: Duration,
    pub remaining_duration: Duration,
    pub created_at: ToastInstant,
    pub last_started_at: ToastInstant,
    pub paused_at: Option<ToastInstant>,
    pub options: ToastOptions,
}

impl ToastItem {
    pub fn new(
        id: ToastId,
        toast_type: ToastType,
        title: impl Into<String>,
        duration: Duration,
        options: ToastOptions,
    ) -> Self {
        let now = ToastInstant::now();
        Self {
            id,
            generation: 0,
            content_generation: 0,
            toast_type,
            title: title.into(),
            description: options.description.clone(),
            phase: ToastPhase::Active,
            duration,
            remaining_duration: duration,
            created_at: now,
            last_started_at: now,
            paused_at: None,
            options,
        }
    }
}

impl From<ToastItem> for crate::compat::toast::state::ToastQueueItem<ToastOptions, ToastInstant> {
    fn from(item: ToastItem) -> Self {
        Self {
            id: item.id,
            generation: item.generation,
            content_generation: item.content_generation,
            toast_type: item.toast_type,
            title: item.title,
            description: item.description,
            phase: item.phase,
            duration: item.duration,
            remaining_duration: item.remaining_duration,
            created_at: item.created_at,
            last_started_at: item.last_started_at,
            paused_at: item.paused_at,
            meta: item.options,
        }
    }
}

impl From<crate::compat::toast::state::ToastQueueItem<ToastOptions, ToastInstant>> for ToastItem {
    fn from(item: crate::compat::toast::state::ToastQueueItem<ToastOptions, ToastInstant>) -> Self {
        Self {
            id: item.id,
            generation: item.generation,
            content_generation: item.content_generation,
            toast_type: item.toast_type,
            title: item.title,
            description: item.description,
            phase: item.phase,
            duration: item.duration,
            remaining_duration: item.remaining_duration,
            created_at: item.created_at,
            last_started_at: item.last_started_at,
            paused_at: item.paused_at,
            options: item.meta,
        }
    }
}
