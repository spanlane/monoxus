use dioxus::prelude::*;
use std::rc::Rc;
use std::time::Duration;

pub use ui_sdk::toast::types::*;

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

/// Primary or cancel action button configuration attached to a toast item.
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

    pub fn with_label(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            alt_text: String::new(),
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
    /// Auto-dismiss timeout (`Some(Duration::ZERO)` disables auto-dismiss completely).
    pub duration: Option<Duration>,
    /// Announcement priority (`ToastPriority::Low` default, `ToastPriority::High` assertive alert mirror).
    pub priority: ToastPriority,
    pub action: Option<ToastActionData>,
    pub cancel: Option<ToastActionData>,
    pub on_dismiss: Option<Callback<()>>,
    pub on_auto_close: Option<Callback<()>>,
    /// One-shot callback invoked after the toast finishes exiting and is removed from the store.
    pub on_remove: Option<Callback<()>>,
    pub dismissible: Option<bool>,
    pub close_button: Option<bool>,
    pub position: Option<ToastPosition>,
    pub positioner_props: Option<ToastPositionerConfig>,
    pub test_id: Option<String>,
    pub custom_renderer: Option<ToastCustomRenderer>,
}

impl ToastOptions {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_id(mut self, id: ToastId) -> Self {
        self.id = Some(id);
        self
    }

    pub fn with_toaster_id(mut self, toaster_id: impl Into<String>) -> Self {
        self.toaster_id = normalize_toaster_id(Some(&toaster_id.into()));
        self
    }

    pub fn with_description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    pub fn with_duration(mut self, duration: Duration) -> Self {
        self.duration = Some(duration);
        self
    }

    /// Alias for [`Self::with_duration`].
    pub fn with_timeout(self, timeout: Duration) -> Self {
        self.with_duration(timeout)
    }

    pub fn with_priority(mut self, priority: ToastPriority) -> Self {
        self.priority = priority;
        self
    }

    pub fn with_action(mut self, action: ToastActionData) -> Self {
        self.action = Some(action);
        self
    }

    pub fn with_cancel(mut self, cancel: ToastActionData) -> Self {
        self.cancel = Some(cancel);
        self
    }

    pub fn with_on_dismiss(mut self, cb: Callback<()>) -> Self {
        self.on_dismiss = Some(cb);
        self
    }

    pub fn with_on_auto_close(mut self, cb: Callback<()>) -> Self {
        self.on_auto_close = Some(cb);
        self
    }

    pub fn with_on_remove(mut self, cb: Callback<()>) -> Self {
        self.on_remove = Some(cb);
        self
    }

    pub fn with_dismissible(mut self, dismissible: bool) -> Self {
        self.dismissible = Some(dismissible);
        self
    }

    pub fn with_close_button(mut self, close_button: bool) -> Self {
        self.close_button = Some(close_button);
        self
    }

    pub fn with_position(mut self, position: ToastPosition) -> Self {
        self.position = Some(position);
        self
    }

    pub fn with_positioner_props(mut self, positioner_props: ToastPositionerConfig) -> Self {
        self.positioner_props = Some(positioner_props);
        self
    }

    pub fn with_test_id(mut self, test_id: impl Into<String>) -> Self {
        self.test_id = Some(test_id.into());
        self
    }

    pub fn with_custom_renderer(mut self, renderer: impl Fn(ToastId) -> Element + 'static) -> Self {
        self.custom_renderer = Some(Rc::new(renderer));
        self
    }
}

/// Structured in-place patch payload for imperative [`crate::toast::toast::update`] and
/// [`crate::toast::ToastManager::update`] / [`crate::toast::ToastManager::update_with`] calls.
///
/// Any field left as `None` keeps the toast's existing value. For nullable fields
/// (`Option<Option<T>>`), `Some(Some(val))` sets the value and `Some(None)` clears it.
#[derive(Clone, Default)]
pub struct ToastUpdate {
    /// Optional target toaster store identifier (`None` targets the default `TOAST_STORE`).
    pub toaster_id: Option<String>,
    pub toast_type: Option<ToastType>,
    pub priority: Option<ToastPriority>,
    pub title: Option<String>,
    pub description: Option<Option<String>>,
    pub duration: Option<Duration>,
    pub action: Option<Option<ToastActionData>>,
    pub cancel: Option<Option<ToastActionData>>,
    pub on_dismiss: Option<Option<Callback<()>>>,
    pub on_auto_close: Option<Option<Callback<()>>>,
    pub on_remove: Option<Option<Callback<()>>>,
    pub dismissible: Option<Option<bool>>,
    pub close_button: Option<Option<bool>>,
    pub position: Option<Option<ToastPosition>>,
    pub positioner_props: Option<Option<ToastPositionerConfig>>,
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

    pub fn with_priority(mut self, priority: ToastPriority) -> Self {
        self.priority = Some(priority);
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

    /// Alias for [`Self::with_duration`].
    pub fn with_timeout(self, timeout: Duration) -> Self {
        self.with_duration(timeout)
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

    pub fn with_on_remove(mut self, cb: Callback<()>) -> Self {
        self.on_remove = Some(Some(cb));
        self
    }

    pub fn clear_on_remove(mut self) -> Self {
        self.on_remove = Some(None);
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

    pub fn with_positioner_props(mut self, positioner_props: ToastPositionerConfig) -> Self {
        self.positioner_props = Some(Some(positioner_props));
        self
    }

    pub fn clear_positioner_props(mut self) -> Self {
        self.positioner_props = Some(None);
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
        if options.priority != ToastPriority::default() {
            self.priority = Some(options.priority);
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
        if let Some(cb) = options.on_remove {
            self.on_remove = Some(Some(cb));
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
        if let Some(positioner_props) = options.positioner_props {
            self.positioner_props = Some(Some(positioner_props));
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

/// Option patch payload for [`crate::toast::ToastManager::promise_options`] loading, success,
/// and error states.
///
/// Converting a `&str` or `String` directly maps it to `description` (matching Base UI
/// `resolvePromiseOptions`).
#[derive(Clone, Default)]
pub struct ToastPromiseState {
    pub title: Option<String>,
    pub description: Option<String>,
    pub toast_type: Option<ToastType>,
    pub priority: Option<ToastPriority>,
    pub timeout: Option<Duration>,
    pub action: Option<ToastActionData>,
    pub cancel: Option<ToastActionData>,
    pub on_dismiss: Option<Callback<()>>,
    pub on_auto_close: Option<Callback<()>>,
    pub on_remove: Option<Callback<()>>,
    pub dismissible: Option<bool>,
    pub close_button: Option<bool>,
    pub position: Option<ToastPosition>,
    pub positioner_props: Option<ToastPositionerConfig>,
    pub test_id: Option<String>,
    pub custom_renderer: Option<ToastCustomRenderer>,
}

impl ToastPromiseState {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_title(mut self, title: impl Into<String>) -> Self {
        self.title = Some(title.into());
        self
    }

    pub fn with_description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    pub fn with_type(mut self, toast_type: ToastType) -> Self {
        self.toast_type = Some(toast_type);
        self
    }

    pub fn with_priority(mut self, priority: ToastPriority) -> Self {
        self.priority = Some(priority);
        self
    }

    pub fn with_timeout(mut self, timeout: Duration) -> Self {
        self.timeout = Some(timeout);
        self
    }

    pub fn with_action(mut self, action: ToastActionData) -> Self {
        self.action = Some(action);
        self
    }

    pub fn with_cancel(mut self, cancel: ToastActionData) -> Self {
        self.cancel = Some(cancel);
        self
    }

    pub fn with_on_dismiss(mut self, cb: Callback<()>) -> Self {
        self.on_dismiss = Some(cb);
        self
    }

    pub fn with_on_auto_close(mut self, cb: Callback<()>) -> Self {
        self.on_auto_close = Some(cb);
        self
    }

    pub fn with_on_remove(mut self, cb: Callback<()>) -> Self {
        self.on_remove = Some(cb);
        self
    }

    pub fn with_dismissible(mut self, dismissible: bool) -> Self {
        self.dismissible = Some(dismissible);
        self
    }

    pub fn with_close_button(mut self, close_button: bool) -> Self {
        self.close_button = Some(close_button);
        self
    }

    pub fn with_position(mut self, position: ToastPosition) -> Self {
        self.position = Some(position);
        self
    }

    pub fn with_positioner_props(mut self, positioner_props: ToastPositionerConfig) -> Self {
        self.positioner_props = Some(positioner_props);
        self
    }

    pub fn with_test_id(mut self, test_id: impl Into<String>) -> Self {
        self.test_id = Some(test_id.into());
        self
    }

    pub fn with_custom_renderer(mut self, renderer: impl Fn(ToastId) -> Element + 'static) -> Self {
        self.custom_renderer = Some(Rc::new(renderer));
        self
    }
}

impl From<&str> for ToastPromiseState {
    fn from(description: &str) -> Self {
        Self::new().with_description(description)
    }
}

impl From<String> for ToastPromiseState {
    fn from(description: String) -> Self {
        Self::new().with_description(description)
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

impl ui_sdk::toast::state::ToastClockInstant for ToastInstant {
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
    pub update_key: u64,
    pub toast_type: ToastType,
    pub priority: ToastPriority,
    pub title: String,
    pub description: Option<String>,
    pub phase: ToastPhase,
    pub transition_status: ToastTransitionStatus,
    pub limited: bool,
    pub skip_on_remove: bool,
    pub height: f64,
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
            update_key: 0,
            toast_type,
            priority: options.priority,
            title: title.into(),
            description: options.description.clone(),
            phase: ToastPhase::Active,
            transition_status: ToastTransitionStatus::Starting,
            limited: false,
            skip_on_remove: false,
            height: 0.0,
            duration,
            remaining_duration: duration,
            created_at: now,
            last_started_at: now,
            paused_at: None,
            options,
        }
    }

    /// Returns whether this toast should run an auto-dismiss countdown timer.
    ///
    /// `Duration::ZERO` and `ToastType::Loading` are persistent and never auto-dismiss.
    #[inline]
    pub fn has_timer(&self) -> bool {
        self.phase == ToastPhase::Active
            && self.transition_status != ToastTransitionStatus::Ending
            && self.toast_type != ToastType::Loading
            && !self.duration.is_zero()
    }
}

impl From<ToastItem> for ui_sdk::toast::state::ToastQueueItem<ToastOptions, ToastInstant> {
    fn from(item: ToastItem) -> Self {
        let mut q = Self::new(
            item.id,
            item.toast_type,
            item.title,
            item.description,
            item.duration,
            item.created_at,
            item.options,
        );
        q.generation = item.generation;
        q.content_generation = item.content_generation;
        q.update_key = item.update_key;
        q.priority = item.priority;
        q.phase = item.phase;
        q.transition_status = item.transition_status;
        q.limited = item.limited;
        q.skip_on_remove = item.skip_on_remove;
        q.height = item.height;
        q.remaining_duration = item.remaining_duration;
        q.last_started_at = item.last_started_at;
        q.paused_at = item.paused_at;
        q
    }
}

impl From<ui_sdk::toast::state::ToastQueueItem<ToastOptions, ToastInstant>> for ToastItem {
    fn from(item: ui_sdk::toast::state::ToastQueueItem<ToastOptions, ToastInstant>) -> Self {
        Self {
            id: item.id,
            generation: item.generation,
            content_generation: item.content_generation,
            update_key: item.update_key,
            toast_type: item.toast_type,
            priority: item.priority,
            title: item.title,
            description: item.description,
            phase: item.phase,
            transition_status: item.transition_status,
            limited: item.limited,
            skip_on_remove: item.skip_on_remove,
            height: item.height,
            duration: item.duration,
            remaining_duration: item.remaining_duration,
            created_at: item.created_at,
            last_started_at: item.last_started_at,
            paused_at: item.paused_at,
            options: item.meta,
        }
    }
}
