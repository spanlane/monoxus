//! Shared host-neutral Toast option/action/update/promise/item types and helpers.

use std::any::Any;
use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::future::Future;
use std::marker::PhantomData;
use std::ops::{Deref, DerefMut};
use std::pin::Pin;
use std::rc::Rc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::task::{Context, Poll, Waker};
use std::time::Duration;

use dioxus::core::SpawnIfAsync;
use dioxus::prelude::keyboard_types::{Key, NamedKey};
use dioxus::prelude::*;
pub use ui_sdk::toast::state::{
    ToastAddOutcome, ToastClockInstant, ToastInteractionState, ToastItemMetrics, ToastQueue,
    ToastQueueItem, ToastUpdateOutcome,
};

pub use ui_sdk::toast::types::*;

use crate::host::{HostGuard, HostHandle};

/// Delay duration before an evicted toast is removed from the store to allow exit animations.
pub const TIME_BEFORE_UNMOUNT: Duration = Duration::from_millis(200);

/// Default landmark viewport DOM/widget ID.
pub const DEFAULT_TOAST_VIEWPORT_ID: &str = "monoxus-toast-viewport";

/// Internal store-key prefix for isolated `ToastManager` instances.
pub const MANAGER_STORE_PREFIX: &str = "__monoxus-toast-mgr-";

static NEXT_TOAST_MANAGER_ID: AtomicU64 = AtomicU64::new(1);

/// Allocates a globally unique monotonic identifier for a newly created `ToastManager`.
pub fn next_toast_manager_id() -> u64 {
    NEXT_TOAST_MANAGER_ID.fetch_add(1, Ordering::Relaxed)
}

/// Clock constructor trait implemented by host-specific `ToastInstant` wrappers so
/// [`ToastItem::new`] stamps creation time across DOM (`oxidase`) and GPU (`u64` ms) hosts.
pub trait ToastClockNow: Copy {
    fn now() -> Self;
}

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

/// Helper conversion trait allowing closures or `Callback<()>` to be used as toast lifecycle callbacks.
pub trait IntoToastLifecycleCallback<Marker = ()> {
    fn into_lifecycle_callback(self) -> Callback<()>;
}

impl IntoToastLifecycleCallback<()> for Callback<()> {
    fn into_lifecycle_callback(self) -> Callback<()> {
        self
    }
}

fn make_root_lifecycle_callback<F: FnMut(()) + 'static>(f: F) -> Callback<()> {
    if let Some(rt) = dioxus::core::Runtime::try_current() {
        rt.in_scope(dioxus::core::ScopeId::ROOT, || Callback::new(f))
    } else {
        Callback::new(f)
    }
}

/// Marker type for 0-arg `FnMut() -> Spawn` toast lifecycle callback conversions.
pub struct LifecycleUnitClosureMarker<M>(PhantomData<M>);

impl<F, Spawn, M> IntoToastLifecycleCallback<LifecycleUnitClosureMarker<M>> for F
where
    F: FnMut() -> Spawn + 'static,
    Spawn: SpawnIfAsync<M, ()> + 'static,
{
    fn into_lifecycle_callback(mut self) -> Callback<()> {
        make_root_lifecycle_callback(move |()| self().spawn())
    }
}

/// Marker type for 1-arg `FnMut(()) -> Spawn` toast lifecycle callback conversions.
pub struct LifecycleArgClosureMarker<M>(PhantomData<M>);

impl<F, Spawn, M> IntoToastLifecycleCallback<LifecycleArgClosureMarker<M>> for F
where
    F: FnMut(()) -> Spawn + 'static,
    Spawn: SpawnIfAsync<M, ()> + 'static,
{
    fn into_lifecycle_callback(mut self) -> Callback<()> {
        make_root_lifecycle_callback(move |arg| self(arg).spawn())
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

/// Type-erased custom payload attached to a toast item.
#[derive(Clone)]
pub struct ToastData(Rc<dyn Any>);

impl fmt::Debug for ToastData {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ToastData(..)")
    }
}

impl ToastData {
    /// Wraps any `'static` value in a shared type-erased toast payload.
    pub fn new<T: 'static>(value: T) -> Self {
        Self(Rc::new(value))
    }

    /// Downcasts the stored payload to a shared reference of type `T`, if the type matches.
    pub fn downcast_ref<T: 'static>(&self) -> Option<&T> {
        self.0.downcast_ref::<T>()
    }
}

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
    pub class: Option<String>,
    pub style: Option<String>,
    pub class_names: Option<ToastClassNames>,
    pub custom_renderer: Option<ToastCustomRenderer>,
    pub data: Option<ToastData>,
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

    pub fn with_on_dismiss<Marker>(
        mut self,
        cb: impl IntoToastLifecycleCallback<Marker>,
    ) -> Self {
        self.on_dismiss = Some(cb.into_lifecycle_callback());
        self
    }

    pub fn with_on_auto_close<Marker>(
        mut self,
        cb: impl IntoToastLifecycleCallback<Marker>,
    ) -> Self {
        self.on_auto_close = Some(cb.into_lifecycle_callback());
        self
    }

    pub fn with_on_remove<Marker>(
        mut self,
        cb: impl IntoToastLifecycleCallback<Marker>,
    ) -> Self {
        self.on_remove = Some(cb.into_lifecycle_callback());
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

    pub fn with_data<T: 'static>(mut self, value: T) -> Self {
        self.data = Some(ToastData::new(value));
        self
    }
}

/// Structured in-place patch payload for imperative toast update calls.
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
    pub data: Option<Option<ToastData>>,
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

    pub fn with_on_dismiss<Marker>(
        mut self,
        cb: impl IntoToastLifecycleCallback<Marker>,
    ) -> Self {
        self.on_dismiss = Some(Some(cb.into_lifecycle_callback()));
        self
    }

    pub fn with_on_auto_close<Marker>(
        mut self,
        cb: impl IntoToastLifecycleCallback<Marker>,
    ) -> Self {
        self.on_auto_close = Some(Some(cb.into_lifecycle_callback()));
        self
    }

    pub fn with_on_remove<Marker>(
        mut self,
        cb: impl IntoToastLifecycleCallback<Marker>,
    ) -> Self {
        self.on_remove = Some(Some(cb.into_lifecycle_callback()));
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

    pub fn with_data<T: 'static>(mut self, value: T) -> Self {
        self.data = Some(Some(ToastData::new(value)));
        self
    }

    pub fn clear_data(mut self) -> Self {
        self.data = Some(None);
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
        if let Some(data) = options.data {
            self.data = Some(Some(data));
        }
        self
    }
}

/// Option patch payload for `ToastManager::promise_options` loading, success,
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

    pub fn with_on_dismiss<Marker>(
        mut self,
        cb: impl IntoToastLifecycleCallback<Marker>,
    ) -> Self {
        self.on_dismiss = Some(cb.into_lifecycle_callback());
        self
    }

    pub fn with_on_auto_close<Marker>(
        mut self,
        cb: impl IntoToastLifecycleCallback<Marker>,
    ) -> Self {
        self.on_auto_close = Some(cb.into_lifecycle_callback());
        self
    }

    pub fn with_on_remove<Marker>(
        mut self,
        cb: impl IntoToastLifecycleCallback<Marker>,
    ) -> Self {
        self.on_remove = Some(cb.into_lifecycle_callback());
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

/// A queued or active toast notification record parameterized over host clock instant `I`.
#[derive(Clone)]
pub struct ToastItem<I> {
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
    pub created_at: I,
    pub last_started_at: I,
    pub paused_at: Option<I>,
    pub options: ToastOptions,
}

impl<I: ToastClockNow> ToastItem<I> {
    pub fn new(
        id: ToastId,
        toast_type: ToastType,
        title: impl Into<String>,
        duration: Duration,
        options: ToastOptions,
    ) -> Self {
        let now = I::now();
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
}

impl<I> ToastItem<I> {
    /// Returns a reference to the type-erased custom payload, if attached.
    #[inline]
    pub fn data(&self) -> Option<&ToastData> {
        self.options.data.as_ref()
    }

    /// Downcasts and returns a shared reference to the custom payload as `T`, if present and matching.
    #[inline]
    pub fn data_ref<T: 'static>(&self) -> Option<&T> {
        self.options
            .data
            .as_ref()
            .and_then(ToastData::downcast_ref::<T>)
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

impl<I: Copy> From<ToastItem<I>> for ToastQueueItem<ToastOptions, I> {
    fn from(item: ToastItem<I>) -> Self {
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

impl<I> From<ToastQueueItem<ToastOptions, I>> for ToastItem<I> {
    fn from(item: ToastQueueItem<ToastOptions, I>) -> Self {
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

/// Binds an optional `toaster_id` onto an optional [`ToastOptions`] bag.
pub fn bind_toaster_options(
    toaster_id: Option<&str>,
    options: Option<ToastOptions>,
) -> Option<ToastOptions> {
    match normalize_toaster_id(toaster_id) {
        Some(tid) => {
            let mut opts = options.unwrap_or_default();
            opts.toaster_id = Some(tid);
            Some(opts)
        }
        None => options,
    }
}

/// Converts a [`ToastPromiseState`] into `(ToastType, title, ToastOptions)` for initial loading dispatch.
pub fn promise_state_to_options(
    state: ToastPromiseState,
    toaster_id: Option<&str>,
    fallback_timeout: Duration,
) -> (ToastType, String, ToastOptions) {
    let title = state.title.unwrap_or_default();
    let mut opts = ToastOptions {
        toaster_id: normalize_toaster_id(toaster_id),
        description: state.description,
        duration: Some(state.timeout.unwrap_or(fallback_timeout)),
        priority: state.priority.unwrap_or_default(),
        action: state.action,
        cancel: state.cancel,
        on_dismiss: state.on_dismiss,
        on_auto_close: state.on_auto_close,
        on_remove: state.on_remove,
        dismissible: state.dismissible,
        close_button: state.close_button,
        position: state.position,
        positioner_props: state.positioner_props,
        test_id: state.test_id,
        custom_renderer: state.custom_renderer,
        ..ToastOptions::default()
    };
    let toast_type = state.toast_type.unwrap_or(ToastType::Loading);
    if toast_type == ToastType::Loading {
        opts.duration = state.timeout;
    }
    (toast_type, title, opts)
}

/// Converts a resolved [`ToastPromiseState`] into an in-place [`ToastUpdate`] patch.
///
/// Always supplies `duration` (`state.timeout.unwrap_or(fallback_timeout)`) so the initial
/// `loading` timeout is never inherited.
pub fn promise_state_to_update(
    state: ToastPromiseState,
    default_type: ToastType,
    fallback_timeout: Duration,
    toaster_id: Option<String>,
) -> ToastUpdate {
    let mut patch = ToastUpdate::new()
        .with_type(state.toast_type.unwrap_or(default_type))
        .with_duration(state.timeout.unwrap_or(fallback_timeout));
    patch.toaster_id = normalize_toaster_id(toaster_id.as_deref());
    if let Some(title) = state.title {
        patch = patch.with_title(title);
    }
    if let Some(desc) = state.description {
        patch = patch.with_description(desc);
    }
    if let Some(priority) = state.priority {
        patch = patch.with_priority(priority);
    }
    if let Some(action) = state.action {
        patch = patch.with_action(action);
    }
    if let Some(cancel) = state.cancel {
        patch = patch.with_cancel(cancel);
    }
    if let Some(cb) = state.on_dismiss {
        patch = patch.with_on_dismiss(cb);
    }
    if let Some(cb) = state.on_auto_close {
        patch = patch.with_on_auto_close(cb);
    }
    if let Some(cb) = state.on_remove {
        patch = patch.with_on_remove(cb);
    }
    if let Some(dismissible) = state.dismissible {
        patch = patch.with_dismissible(dismissible);
    }
    if let Some(close_button) = state.close_button {
        patch = patch.with_close_button(close_button);
    }
    if let Some(position) = state.position {
        patch = patch.with_position(position);
    }
    if let Some(positioner_props) = state.positioner_props {
        patch = patch.with_positioner_props(positioner_props);
    }
    if let Some(test_id) = state.test_id {
        patch = patch.with_test_id(test_id);
    }
    if let Some(renderer) = state.custom_renderer {
        patch.custom_renderer = Some(Some(renderer));
    }
    patch
}

/// Invokes a removed toast's one-shot `on_remove` callback if `skip_on_remove` is `false`.
///
/// Callers MUST invoke this AFTER dropping any mutable borrow of `Signal<ToastStore>` so
/// user callbacks can re-entrantly read or mutate toast stores safely.
pub fn fire_on_remove_if_needed<I>(removed: &Option<ToastItem<I>>) {
    if let Some(item) = removed
        && !item.skip_on_remove
        && let Some(cb) = item.options.on_remove
    {
        cb.call(());
    }
}

// ============================================================================
// Pure Modifier-Aware Landmark Hotkey Parser & Visibility State Machine
// ============================================================================

fn matches_base_key(pressed_key: &str, configured_key: &str) -> bool {
    if pressed_key.is_empty() || configured_key.is_empty() {
        return false;
    }
    if pressed_key.eq_ignore_ascii_case(configured_key) {
        return true;
    }
    let pressed = pressed_key.strip_prefix("Key").unwrap_or(pressed_key);
    let configured = configured_key.strip_prefix("Key").unwrap_or(configured_key);
    pressed.eq_ignore_ascii_case(configured)
}

/// Checks if a keyboard key + modifier state matches a configured landmark hotkey string.
///
/// Supports single keys (`"F6"`, `"F8"`, `"F1"`..`"F12"`, `"KeyT"`, `"t"`) and modifier-prefixed
/// combinations (`"Alt+T"`, `"Ctrl+Shift+F6"`, `"Meta+K"`, etc.), case-insensitively.
pub fn matches_landmark_hotkey_with_modifiers(
    pressed_key: &str,
    ctrl: bool,
    alt: bool,
    shift: bool,
    meta: bool,
    configured_hotkey: &str,
) -> bool {
    let trimmed = configured_hotkey.trim();
    if trimmed.is_empty() || pressed_key.is_empty() {
        return false;
    }
    let parts: Vec<&str> = trimmed
        .split('+')
        .map(str::trim)
        .filter(|segment| !segment.is_empty())
        .collect();
    let Some((&target_key, modifier_parts)) = parts.split_last() else {
        return false;
    };

    let mut req_ctrl = false;
    let mut req_alt = false;
    let mut req_shift = false;
    let mut req_meta = false;

    for part in modifier_parts {
        match part.to_ascii_lowercase().as_str() {
            "ctrl" | "control" => req_ctrl = true,
            "alt" | "option" => req_alt = true,
            "shift" => req_shift = true,
            "meta" | "cmd" | "command" | "super" => req_meta = true,
            _ => return false,
        }
    }

    if ctrl != req_ctrl || alt != req_alt || shift != req_shift || meta != req_meta {
        return false;
    }

    matches_base_key(pressed_key, target_key)
}

/// Checks if a keyboard event key matches the configured landmark hotkey (with no modifiers active).
pub fn matches_landmark_hotkey(pressed_key: &str, configured_hotkey: &str) -> bool {
    matches_landmark_hotkey_with_modifiers(
        pressed_key,
        false,
        false,
        false,
        false,
        configured_hotkey,
    )
}

/// Converts a Dioxus `keyboard_types::Key` into its canonical hotkey string name.
pub fn key_to_hotkey_name(key: &Key) -> Option<String> {
    match key {
        Key::Character(value) => Some(value.clone()),
        Key::Named(named) => {
            let name = match named {
                NamedKey::F1 => "F1",
                NamedKey::F2 => "F2",
                NamedKey::F3 => "F3",
                NamedKey::F4 => "F4",
                NamedKey::F5 => "F5",
                NamedKey::F6 => "F6",
                NamedKey::F7 => "F7",
                NamedKey::F8 => "F8",
                NamedKey::F9 => "F9",
                NamedKey::F10 => "F10",
                NamedKey::F11 => "F11",
                NamedKey::F12 => "F12",
                NamedKey::Escape => "Escape",
                NamedKey::Enter => "Enter",
                NamedKey::Tab => "Tab",
                NamedKey::Backspace => "Backspace",
                NamedKey::Delete => "Delete",
                NamedKey::Home => "Home",
                NamedKey::End => "End",
                NamedKey::PageUp => "PageUp",
                NamedKey::PageDown => "PageDown",
                NamedKey::ArrowUp => "ArrowUp",
                NamedKey::ArrowDown => "ArrowDown",
                NamedKey::ArrowLeft => "ArrowLeft",
                NamedKey::ArrowRight => "ArrowRight",
                _ => return None,
            };
            Some(name.to_string())
        }
    }
}

/// Evaluates a keydown event against the toast landmark hotkey configuration.
///
/// Returns `Some(viewport_id)` if the hotkey matches and landmark focus should be triggered,
/// or `None` if the key is unrelated.
pub fn evaluate_landmark_hotkey(
    pressed_key: &str,
    configured_hotkey: &str,
    viewport_id: &str,
) -> Option<String> {
    matches_landmark_hotkey(pressed_key, configured_hotkey).then(|| viewport_id.to_string())
}

/// Transition outcome of a document visibility change.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VisibilityTransition {
    /// Document was hidden and active countdown timers were paused.
    Paused,
    /// Document became visible and paused timers were resumed.
    Resumed,
    /// Visibility state was unchanged or pausing on hidden page is disabled.
    Unchanged,
}

/// State machine managing document/tab visibility changes and pausing toast timers.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ToastVisibilityManager {
    pub page_hidden: bool,
    pub pause_when_page_is_hidden: bool,
}

impl ToastVisibilityManager {
    pub fn new(pause_when_page_is_hidden: bool) -> Self {
        Self {
            page_hidden: false,
            pause_when_page_is_hidden,
        }
    }

    pub fn with_hidden(mut self, hidden: bool) -> Self {
        self.page_hidden = hidden;
        self
    }

    /// Processes a visibility change event (`is_visible: true` if document is visible, `false` if hidden).
    pub fn handle_visibility_change(&mut self, is_visible: bool) -> VisibilityTransition {
        let hidden = !is_visible;
        if self.page_hidden == hidden {
            return VisibilityTransition::Unchanged;
        }
        self.page_hidden = hidden;
        if !self.pause_when_page_is_hidden {
            return VisibilityTransition::Unchanged;
        }
        if hidden {
            VisibilityTransition::Paused
        } else {
            VisibilityTransition::Resumed
        }
    }
}

// ============================================================================
// Unified Host-Neutral ToastStore<I>
// ============================================================================

/// Unified reactive toast queue store delegating pure queue, height jitter damping,
/// pause/resume countdown accounting, expand precedence, and pointer-press sequencing
/// to [`ui_sdk::toast::state::ToastQueue`], with monotonic `removed_generations` re-add
/// protection and an optional `on_timers_dirty` host wakeup hook.
#[derive(Clone)]
pub struct ToastStore<I> {
    queue: ToastQueue<ToastOptions, I>,
    removed_generations: BTreeMap<ToastId, (u64, u64)>,
    on_timers_dirty: Option<fn()>,
}

impl<I: ToastClockInstant + ToastClockNow> Default for ToastStore<I> {
    fn default() -> Self {
        Self::new()
    }
}

impl<I> Deref for ToastStore<I> {
    type Target = ToastQueue<ToastOptions, I>;

    #[inline]
    fn deref(&self) -> &Self::Target {
        &self.queue
    }
}

impl<I> DerefMut for ToastStore<I> {
    #[inline]
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.queue
    }
}

impl<I: ToastClockInstant + ToastClockNow> ToastStore<I> {
    pub fn new() -> Self {
        Self::with_config(ToastConfig::default())
    }

    pub fn with_config(config: ToastConfig) -> Self {
        Self {
            queue: ToastQueue::with_config(config),
            removed_generations: BTreeMap::new(),
            on_timers_dirty: None,
        }
    }

    pub fn with_toaster_id(toaster_id: impl Into<String>) -> Self {
        Self {
            queue: ToastQueue::with_toaster_id(toaster_id),
            removed_generations: BTreeMap::new(),
            on_timers_dirty: None,
        }
    }

    pub fn with_config_and_toaster_id(config: ToastConfig, toaster_id: Option<String>) -> Self {
        Self {
            queue: ToastQueue::with_config_and_toaster_id(config, toaster_id),
            removed_generations: BTreeMap::new(),
            on_timers_dirty: None,
        }
    }

    /// Attaches a host timer-notification hook invoked whenever a store mutation dirties timers.
    pub fn with_timers_dirty_hook(mut self, hook: fn()) -> Self {
        self.on_timers_dirty = Some(hook);
        self
    }

    #[inline]
    fn notify_timers_dirty(&self) {
        if let Some(hook) = self.on_timers_dirty {
            hook();
        }
    }

    /// Returns the optional isolation identifier bound to this store (`None` = default store).
    #[inline]
    pub fn toaster_id(&self) -> Option<&str> {
        self.queue.toaster_id()
    }

    pub fn begin_viewport_pointer_press(&mut self) -> u64 {
        self.queue.begin_viewport_pointer_press()
    }

    pub fn end_viewport_pointer_press(&mut self, seq: u64) {
        self.queue.end_viewport_pointer_press(seq);
    }

    pub fn clear_viewport_pointer_press(&mut self) {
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
        if self.queue.clear_interaction_if_queue_empty(I::now()) {
            self.notify_timers_dirty();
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

    /// Adds a new toast or updates/replaces an existing toast with matching ID, returning detailed
    /// outcome and preserving monotonic generation counters when re-adding a previously removed ID.
    pub fn add_toast_detailed(&mut self, item: ToastItem<I>) -> ToastAddOutcome<ToastOptions, I> {
        let explicit_id = item.options.id;
        let requested_id = explicit_id.unwrap_or(item.id);
        let mut queue_item = ToastQueueItem::from(item);
        if !self.queue.toasts.iter().any(|t| t.id == requested_id)
            && let Some((generation, content_generation)) =
                self.removed_generations.remove(&requested_id)
        {
            queue_item.generation = queue_item.generation.max(generation.wrapping_add(1));
            queue_item.content_generation = queue_item
                .content_generation
                .max(content_generation.wrapping_add(1));
        }
        let outcome = self
            .queue
            .add_toast_detailed(queue_item, explicit_id, I::now());
        self.removed_generations.remove(&outcome.id);
        if outcome.timers_dirty {
            self.notify_timers_dirty();
        }
        outcome
    }

    /// Adds a new toast or updates/replaces an existing toast with matching ID.
    pub fn add_toast(&mut self, item: ToastItem<I>) -> ToastId {
        self.add_toast_detailed(item).id
    }

    /// Updates fields on an existing active toast in place.
    pub fn update_toast<F: FnOnce(&mut ToastQueueItem<ToastOptions, I>)>(
        &mut self,
        id: ToastId,
        updater: F,
    ) -> bool {
        if self.queue.update_toast(id, updater) {
            self.notify_timers_dirty();
            true
        } else {
            false
        }
    }

    /// Applies a structured [`ToastUpdate`] patch to an existing active toast in place.
    ///
    /// Strict no-op when the target toast is missing or in `ToastPhase::Dismissing` / `Removed`.
    pub fn update(&mut self, id: ToastId, patch: ToastUpdate) -> ToastUpdateOutcome {
        let maybe_outcome = self.queue.update_with(id, I::now(), |item| {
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
            if let Some(data) = patch.data {
                item.meta.data = data;
            }
        });
        match maybe_outcome {
            Some(outcome) => {
                if outcome.updated {
                    self.notify_timers_dirty();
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
    /// `Removed`.
    pub fn update_with<F: FnOnce(&ToastItem<I>) -> ToastUpdate>(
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

    /// Marks an active toast as dismissing, returning `(dismissed, on_dismiss_callback)` so
    /// callers can invoke callbacks after releasing signal borrows.
    pub fn dismiss_toast_collecting(&mut self, id: ToastId) -> (bool, Option<Callback<()>>) {
        let mut on_dismiss_cb = None;
        let dismissed = self.queue.dismiss_toast_with(id, I::now(), |opts| {
            on_dismiss_cb = opts.on_dismiss;
        });
        if dismissed {
            self.notify_timers_dirty();
        }
        (dismissed, on_dismiss_cb)
    }

    /// Marks a toast as dismissing.
    pub fn dismiss_toast(&mut self, id: ToastId) -> bool {
        let (dismissed, cb) = self.dismiss_toast_collecting(id);
        if let Some(cb) = cb {
            cb.call(());
        }
        dismissed
    }

    /// Transitions all active toasts to dismissing, collecting their `on_dismiss` callbacks.
    pub fn dismiss_all_collecting(&mut self) -> Vec<Callback<()>> {
        let mut callbacks = Vec::new();
        let _ = self.queue.dismiss_all_with(I::now(), |opts| {
            if let Some(cb) = opts.on_dismiss {
                callbacks.push(cb);
            }
        });
        self.notify_timers_dirty();
        callbacks
    }

    /// Transitions all active toasts to dismissing.
    pub fn dismiss_all(&mut self) {
        let callbacks = self.dismiss_all_collecting();
        for cb in callbacks {
            cb.call(());
        }
    }

    fn remember_removed_generations(&mut self, removed: &ToastQueueItem<ToastOptions, I>) {
        self.removed_generations
            .insert(removed.id, (removed.generation, removed.content_generation));
    }

    /// Evicts a toast completely from the active store.
    pub fn remove_toast(&mut self, id: ToastId) -> Option<ToastItem<I>> {
        let (removed, dirty) = self.queue.remove_toast(id, I::now());
        if let Some(ref item) = removed {
            self.remember_removed_generations(item);
        }
        if dirty {
            self.notify_timers_dirty();
        }
        removed.map(ToastItem::from)
    }

    /// Evicts a toast from the store only if it is currently in `ToastPhase::Dismissing`.
    pub fn remove_toast_if_dismissing(&mut self, id: ToastId) -> Option<ToastItem<I>> {
        let (removed, dirty) = self.queue.remove_toast_if_dismissing(id, I::now());
        if let Some(ref item) = removed {
            self.remember_removed_generations(item);
        }
        if dirty {
            self.notify_timers_dirty();
        }
        removed.map(ToastItem::from)
    }

    /// Evicts a toast from the store only if it is in `ToastPhase::Dismissing` and matches `generation`.
    pub fn remove_toast_if_dismissing_generation(
        &mut self,
        id: ToastId,
        generation: u64,
    ) -> Option<ToastItem<I>> {
        let (removed, dirty) = self
            .queue
            .remove_toast_if_dismissing_generation(id, generation, I::now());
        if let Some(ref item) = removed {
            self.remember_removed_generations(item);
        }
        if dirty {
            self.notify_timers_dirty();
        }
        removed.map(ToastItem::from)
    }

    /// Pauses all auto-dismiss countdown timers, recording elapsed time.
    pub fn pause_all(&mut self) {
        if self.queue.pause_all(I::now()) {
            self.notify_timers_dirty();
        }
    }

    /// Resumes all auto-dismiss countdown timers with their remaining durations.
    pub fn resume_all(&mut self) {
        if self.queue.resume_all(I::now()) {
            self.notify_timers_dirty();
        }
    }

    /// Synchronizes paused and expanded state against active interaction flags.
    pub fn sync_interaction_state(&mut self) {
        if self.queue.sync_interaction_state(I::now()) {
            self.notify_timers_dirty();
        }
    }

    /// Sets whether the document/tab is currently hidden.
    pub fn set_page_hidden(&mut self, hidden: bool) {
        if self.queue.set_page_hidden(hidden, I::now()) {
            self.notify_timers_dirty();
        }
    }

    /// Sets whether the host browser/application window currently has focus.
    pub fn set_window_focused(&mut self, focused: bool) {
        if self.queue.set_window_focused(focused, I::now()) {
            self.notify_timers_dirty();
        }
    }

    /// Sets whether the toaster viewport is currently hovered by pointer.
    pub fn set_hovered(&mut self, hovered: bool) {
        if self.queue.set_hovered(hovered, I::now()) {
            self.notify_timers_dirty();
        }
    }

    /// Sets whether an active touch gesture is underway inside the viewport.
    pub fn set_touch_active(&mut self, active: bool) {
        if self.queue.set_touch_active(active, I::now()) {
            self.notify_timers_dirty();
        }
    }

    /// Sets whether a pointer press is actively engaged on a toast card (pre-deadband through release).
    pub fn set_pointer_active(&mut self, active: bool) {
        if self.queue.set_pointer_active(active, I::now()) {
            self.notify_timers_dirty();
        }
    }

    /// Handles pointer leaving the viewport while deferring collapse during dismissing toasts,
    /// active touch interaction, or active swipe.
    pub fn handle_viewport_mouse_leave(&mut self) {
        if self.queue.handle_viewport_mouse_leave(I::now()) {
            self.notify_timers_dirty();
        }
    }

    /// Flushes any deferred `mouseleave` once dismissing toasts, touch, and swipe have ended.
    pub fn flush_deferred_hover_leave(&mut self) {
        if self.queue.flush_deferred_hover_leave(I::now()) {
            self.notify_timers_dirty();
        }
    }

    /// Collapses hover/focus and resumes timers when a touch `pointerdown` occurs outside the viewport.
    pub fn handle_touch_outside(&mut self) {
        if self.queue.handle_touch_outside(I::now()) {
            self.notify_timers_dirty();
        }
    }

    /// Sets whether keyboard focus is currently inside the toaster viewport.
    pub fn set_focused(&mut self, focused: bool) {
        if self.queue.set_focused(focused, I::now()) {
            self.notify_timers_dirty();
        }
    }

    /// Sets whether a toast is actively undergoing a touch/pointer swipe gesture.
    pub fn set_swiping(&mut self, swiping: bool) {
        if self.queue.set_swiping(swiping, I::now()) {
            self.notify_timers_dirty();
        }
    }

    /// Evaluates visibility for all queued toasts without dropping any items.
    pub fn visible_items(&self) -> Vec<(&ToastQueueItem<ToastOptions, I>, bool)> {
        self.queue.visible_items()
    }

    /// Evaluates visibility for queued toasts whose effective position matches `position`.
    pub fn visible_items_for_position(
        &self,
        position: ToastPosition,
    ) -> Vec<(&ToastQueueItem<ToastOptions, I>, bool)> {
        let default_pos = self.config.position;
        self.queue
            .visible_items_filtered(|item| item.meta.position.unwrap_or(default_pos) == position)
    }

    /// Groups queued toasts by effective position and annotates per-group index and visibility.
    #[allow(clippy::type_complexity)]
    pub fn visible_items_grouped_by_position(
        &self,
        default_position: ToastPosition,
    ) -> BTreeMap<ToastPosition, Vec<(&ToastQueueItem<ToastOptions, I>, usize, bool)>> {
        let mut positions = BTreeMap::<
            ToastPosition,
            Vec<(&ToastQueueItem<ToastOptions, I>, usize, bool)>,
        >::new();
        for item in &self.queue.toasts {
            let position = item.meta.position.unwrap_or(default_position);
            positions
                .entry(position)
                .or_default()
                .push((item, 0, false));
        }
        for items in positions.values_mut() {
            for (index, (_, item_index, visible)) in items.iter_mut().enumerate() {
                *item_index = index;
                *visible = index < self.queue.config.visible_toasts;
            }
        }
        positions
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

/// Host-neutral input specification for [`resolve_toast_root_metrics`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ToastItemSpec {
    pub id: ToastId,
    pub phase: ToastPhase,
    pub index: usize,
    pub visible_limit: usize,
    pub generation: u64,
    pub content_generation: u64,
    pub raw_dom_index: Option<usize>,
    pub raw_visible_index: Option<Option<usize>>,
    pub raw_offset_y: Option<f64>,
    pub fallback_height: Option<f64>,
    pub fallback_front_height: Option<f64>,
}

impl ToastItemSpec {
    pub const fn new(id: ToastId) -> Self {
        Self {
            id,
            phase: ToastPhase::Active,
            index: 0,
            visible_limit: 3,
            generation: 0,
            content_generation: 0,
            raw_dom_index: None,
            raw_visible_index: None,
            raw_offset_y: None,
            fallback_height: None,
            fallback_front_height: None,
        }
    }
}

/// Shared host-neutral toast root metrics resolved from [`ToastStore`] + [`ToastItemSpec`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ResolvedToastRootMetrics {
    pub dom_index: usize,
    pub visible_index: Option<usize>,
    pub offset_y: f64,
    pub height: Option<f64>,
    pub generation: u64,
    pub content_generation: u64,
    pub visible_limit: usize,
    pub front_height: Option<f64>,
    pub has_anchor: bool,
}

/// Resolves canonical `Toast::Root` stack and anchor metrics from `store` and `spec`.
///
/// Prefers explicit raw layout offsets when provided by managed viewports, falling back to
/// `store.item_metrics(spec.id)`, `store.config.visible_toasts`, and `store.frontmost_height()`
/// so custom-children `Toast::Root` composition derives identical metrics across DOM and GPU.
pub fn resolve_toast_root_metrics<I>(
    store: &ToastStore<I>,
    spec: &ToastItemSpec,
) -> ResolvedToastRootMetrics {
    let store_item = store.queue.toasts.iter().find(|t| t.id == spec.id);
    let metrics = store.queue.item_metrics(spec.id);
    let front_height = store
        .queue
        .frontmost_height()
        .filter(|h| h.is_finite() && *h > 0.0)
        .or_else(|| spec.fallback_front_height.filter(|h| h.is_finite() && *h > 0.0));

    match store_item {
        Some(item) => {
            let dom_index = spec
                .raw_dom_index
                .or_else(|| metrics.map(|m| m.dom_index))
                .unwrap_or(spec.index);
            let visible_index = spec
                .raw_visible_index
                .unwrap_or_else(|| metrics.and_then(|m| m.visible_index));
            let offset_y = spec
                .raw_offset_y
                .or_else(|| metrics.map(|m| m.offset_y))
                .unwrap_or(0.0);
            let height = if item.height.is_finite() && item.height > 0.0 {
                Some(item.height)
            } else {
                store
                    .queue
                    .toast_height(spec.id)
                    .filter(|h| h.is_finite() && *h > 0.0)
                    .or_else(|| spec.fallback_height.filter(|h| h.is_finite() && *h > 0.0))
            };
            let has_anchor = item
                .meta
                .positioner_props
                .as_ref()
                .and_then(|p| p.anchor.as_deref())
                .is_some_and(|a| !a.is_empty());
            ResolvedToastRootMetrics {
                dom_index,
                visible_index,
                offset_y,
                height,
                generation: item.generation,
                content_generation: item.content_generation.max(spec.content_generation),
                visible_limit: store.queue.config.visible_toasts,
                front_height,
                has_anchor,
            }
        }
        None => ResolvedToastRootMetrics {
            dom_index: spec.raw_dom_index.unwrap_or(spec.index),
            visible_index: spec
                .raw_visible_index
                .unwrap_or_else(|| matches!(spec.phase, ToastPhase::Active).then_some(spec.index)),
            offset_y: spec.raw_offset_y.unwrap_or(0.0),
            height: spec.fallback_height.filter(|h| h.is_finite() && *h > 0.0),
            generation: spec.generation,
            content_generation: spec.content_generation,
            visible_limit: spec.visible_limit,
            front_height,
            has_anchor: false,
        },
    }
}

// ============================================================================
// Host-Neutral ClockHost-Backed Toast Timer Engine
// ============================================================================

struct ClockDelayState {
    ready: bool,
    waker: Option<Waker>,
}

/// Host-neutral async delay future backed by [`crate::host::ClockHost::set_timeout`].
///
/// Dropping the future automatically drops its [`HostGuard`], cancelling the underlying host timer.
pub struct ClockDelayFuture {
    state: Rc<RefCell<ClockDelayState>>,
    _guard: Option<HostGuard>,
}

/// Creates a cancellable async delay backed by `host.clock().set_timeout(...)`.
pub fn clock_delay(host: HostHandle, duration: Duration) -> ClockDelayFuture {
    if duration.is_zero() {
        return ClockDelayFuture {
            state: Rc::new(RefCell::new(ClockDelayState {
                ready: true,
                waker: None,
            })),
            _guard: None,
        };
    }

    let delay_ms = duration.as_millis().min(u64::MAX as u128).max(1) as u64;
    let state = Rc::new(RefCell::new(ClockDelayState {
        ready: false,
        waker: None,
    }));
    let state_cb = Rc::clone(&state);
    let guard = host.clock().set_timeout(
        delay_ms,
        Rc::new(move || {
            let waker = {
                let mut st = state_cb.borrow_mut();
                st.ready = true;
                st.waker.take()
            };
            if let Some(waker) = waker {
                waker.wake();
            }
        }),
    );

    if guard.is_none() {
        state.borrow_mut().ready = true;
    }

    ClockDelayFuture {
        state,
        _guard: guard,
    }
}

impl Future for ClockDelayFuture {
    type Output = ();

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        let mut st = self.state.borrow_mut();
        if st.ready {
            Poll::Ready(())
        } else {
            match st.waker.as_mut() {
                Some(existing) => existing.clone_from(cx.waker()),
                None => st.waker = Some(cx.waker().clone()),
            }
            Poll::Pending
        }
    }
}

/// Classification of a toast timer tracked by [`ToastTimerScheduler`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ToastTimerKind {
    Expiry,
    Exit,
}

struct ScheduledToastTimer {
    kind: ToastTimerKind,
    deadline_ms: Option<u64>,
    sequence: u64,
    _guard: HostGuard,
}

/// Host-neutral keyed timer scheduler for toast auto-dismiss (`Expiry`) and exit-unmount (`Exit`)
/// countdowns backed solely by [`HostHandle::clock`] and RAII [`HostGuard`] cancellation.
#[derive(Default)]
pub struct ToastTimerScheduler {
    sequence: u64,
    entries: BTreeMap<(ToastId, u64), ScheduledToastTimer>,
}

impl ToastTimerScheduler {
    /// Allocates a new shared [`ToastTimerScheduler`].
    pub fn new_shared() -> Rc<RefCell<Self>> {
        Rc::new(RefCell::new(Self::default()))
    }

    #[inline]
    pub fn sequence(&self) -> u64 {
        self.sequence
    }

    #[inline]
    pub fn bump_sequence(&mut self) -> u64 {
        self.sequence = self.sequence.wrapping_add(1).max(1);
        self.sequence
    }

    #[inline]
    pub fn active_timer_count(&self) -> usize {
        self.entries.len()
    }

    #[inline]
    pub fn contains(&self, key: (ToastId, u64)) -> bool {
        self.entries.contains_key(&key)
    }

    /// Cancels and drops any timer scheduled for `key` strictly outside the `RefCell` borrow.
    pub fn cancel(scheduler: &Rc<RefCell<Self>>, key: (ToastId, u64)) {
        let removed = scheduler.borrow_mut().entries.remove(&key);
        drop(removed);
    }

    /// Cancels and drops all scheduled timers strictly outside the `RefCell` borrow.
    pub fn cancel_all(scheduler: &Rc<RefCell<Self>>) {
        let removed = std::mem::take(&mut scheduler.borrow_mut().entries);
        drop(removed);
    }

    /// Schedules an `Expiry` timer for `(id, generation)` via `host.clock().set_timeout`.
    pub fn schedule_expiry(
        scheduler: &Rc<RefCell<Self>>,
        host: HostHandle,
        id: ToastId,
        generation: u64,
        delay_ms: u64,
        deadline_ms: u64,
        on_fire: impl FnOnce(ToastId, u64, Option<u64>) + 'static,
    ) -> bool {
        let key = (id, generation);
        Self::cancel(scheduler, key);
        let sequence = scheduler.borrow_mut().bump_sequence();
        let sched_weak = Rc::downgrade(scheduler);
        type ExpiryCb = Rc<RefCell<Option<Box<dyn FnOnce(ToastId, u64, Option<u64>)>>>>;
        let cb_cell: ExpiryCb = Rc::new(RefCell::new(Some(Box::new(on_fire))));
        let Some(guard) = host.clock().set_timeout(
            delay_ms,
            Rc::new(move || {
                let Some(sched) = sched_weak.upgrade() else {
                    return;
                };
                let matched_deadline = {
                    let mut st = sched.borrow_mut();
                    let matches = st.entries.get(&key).is_some_and(|entry| {
                        entry.kind == ToastTimerKind::Expiry && entry.sequence == sequence
                    });
                    if !matches {
                        return;
                    }
                    let removed = st.entries.remove(&key);
                    let dl = removed.as_ref().and_then(|e| e.deadline_ms);
                    // Drop the entry inside the local scope only after releasing `st`.
                    drop(st);
                    drop(removed);
                    dl
                };
                if let Some(cb) = cb_cell.borrow_mut().take() {
                    cb(id, generation, matched_deadline);
                }
            }),
        ) else {
            return false;
        };

        let replaced = scheduler.borrow_mut().entries.insert(
            key,
            ScheduledToastTimer {
                kind: ToastTimerKind::Expiry,
                deadline_ms: Some(deadline_ms),
                sequence,
                _guard: guard,
            },
        );
        drop(replaced);
        true
    }

    /// Schedules an `Exit` unmount timer for `(id, generation)` via `host.clock().set_timeout`.
    pub fn schedule_exit(
        scheduler: &Rc<RefCell<Self>>,
        host: HostHandle,
        id: ToastId,
        generation: u64,
        delay_ms: u64,
        on_fire: impl FnOnce(ToastId, u64) + 'static,
    ) -> bool {
        let key = (id, generation);
        Self::cancel(scheduler, key);
        let sequence = scheduler.borrow_mut().bump_sequence();
        let sched_weak = Rc::downgrade(scheduler);
        type ExitCb = Rc<RefCell<Option<Box<dyn FnOnce(ToastId, u64)>>>>;
        let cb_cell: ExitCb = Rc::new(RefCell::new(Some(Box::new(on_fire))));
        let Some(guard) = host.clock().set_timeout(
            delay_ms,
            Rc::new(move || {
                let Some(sched) = sched_weak.upgrade() else {
                    return;
                };
                {
                    let mut st = sched.borrow_mut();
                    let matches = st.entries.get(&key).is_some_and(|entry| {
                        entry.kind == ToastTimerKind::Exit && entry.sequence == sequence
                    });
                    if !matches {
                        return;
                    }
                    let removed = st.entries.remove(&key);
                    drop(st);
                    drop(removed);
                }
                if let Some(cb) = cb_cell.borrow_mut().take() {
                    cb(id, generation);
                }
            }),
        ) else {
            return false;
        };

        let replaced = scheduler.borrow_mut().entries.insert(
            key,
            ScheduledToastTimer {
                kind: ToastTimerKind::Exit,
                deadline_ms: None,
                sequence,
                _guard: guard,
            },
        );
        drop(replaced);
        true
    }

    /// Reconciles active expiry deadlines and dismissing exit keys against currently scheduled
    /// timers, cancelling stale entries and arming missing ones via `host.clock()`.
    #[allow(clippy::too_many_arguments)]
    pub fn reconcile(
        scheduler: &Rc<RefCell<Self>>,
        host: HostHandle,
        now_ms: u64,
        active: &BTreeMap<(ToastId, u64), u64>,
        dismissing: &BTreeSet<(ToastId, u64)>,
        exit_delay_ms: u64,
        on_expiry: impl Fn(ToastId, u64, Option<u64>) + Clone + 'static,
        on_exit: impl Fn(ToastId, u64) + Clone + 'static,
    ) {
        let stale_keys: Vec<(ToastId, u64)> = {
            let st = scheduler.borrow();
            st.entries
                .iter()
                .filter_map(|(key, entry)| {
                    let keep = match entry.kind {
                        ToastTimerKind::Expiry => active.get(key).copied() == entry.deadline_ms,
                        ToastTimerKind::Exit => dismissing.contains(key),
                    };
                    (!keep).then_some(*key)
                })
                .collect()
        };
        for key in stale_keys {
            Self::cancel(scheduler, key);
        }

        for (&key, &deadline_ms) in active {
            if !scheduler.borrow().contains(key) {
                let cb = on_expiry.clone();
                Self::schedule_expiry(
                    scheduler,
                    host,
                    key.0,
                    key.1,
                    deadline_ms.saturating_sub(now_ms),
                    deadline_ms,
                    cb,
                );
            }
        }

        for &key in dismissing {
            if !scheduler.borrow().contains(key) {
                let cb = on_exit.clone();
                Self::schedule_exit(scheduler, host, key.0, key.1, exit_delay_ms, cb);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    struct TestInstant(u64);

    impl ToastClockNow for TestInstant {
        fn now() -> Self {
            Self(42)
        }
    }

    impl ToastClockInstant for TestInstant {
        fn saturating_duration_since(&self, earlier: Self) -> Duration {
            Duration::from_millis(self.0.saturating_sub(earlier.0))
        }
    }

    #[test]
    fn toast_ids_options_updates_and_item_queue_roundtrip() {
        assert_eq!(normalize_toaster_id(None), None);
        assert_eq!(normalize_toaster_id(Some("")), None);
        assert_eq!(normalize_toaster_id(Some("scoped")), Some("scoped".into()));
        assert_eq!(toast_dom_id(None, ToastId(7)), "monoxus-toast-7");
        assert_eq!(
            toast_dom_id(Some("scoped"), ToastId(7)),
            "monoxus-toast-scoped-7"
        );

        let opts = ToastOptions::new()
            .with_toaster_id("scoped")
            .with_description("Saved")
            .with_priority(ToastPriority::High)
            .with_duration(Duration::from_secs(4));
        let update = ToastUpdate::new().with_options(opts.clone());
        assert_eq!(update.toaster_id.as_deref(), Some("scoped"));
        assert_eq!(update.priority, Some(ToastPriority::High));
        assert_eq!(update.description, Some(Some("Saved".to_string())));

        let promise: ToastPromiseState = "Loading...".into();
        assert_eq!(promise.description.as_deref(), Some("Loading..."));

        let item = ToastItem::<TestInstant>::new(
            ToastId(9),
            ToastType::Success,
            "Done",
            Duration::from_secs(3),
            opts,
        );
        assert_eq!(item.created_at, TestInstant(42));
        assert!(item.has_timer());

        let q: ToastQueueItem<ToastOptions, TestInstant> = item.into();
        let roundtrip: ToastItem<TestInstant> = q.into();
        assert_eq!(roundtrip.id, ToastId(9));
        assert_eq!(roundtrip.title, "Done");
        assert_eq!(roundtrip.description.as_deref(), Some("Saved"));
        assert_eq!(roundtrip.priority, ToastPriority::High);
    }

    #[test]
    fn toast_lifecycle_callbacks_accept_callback_unit_and_arg_closures() {
        use std::cell::Cell;

        let mut dom = VirtualDom::new(|| rsx! {});
        dom.rebuild_in_place();

        dom.in_scope(ScopeId::APP, || {
            let hits = Rc::new(Cell::new(0usize));

            let h1 = Rc::clone(&hits);
            let cb_explicit = Callback::new(move |()| h1.set(h1.get() + 1));

            let h2 = Rc::clone(&hits);
            let h3 = Rc::clone(&hits);
            let opts = ToastOptions::new()
                .with_on_dismiss(cb_explicit)
                .with_on_auto_close(move || h2.set(h2.get() + 10))
                .with_on_remove(move |()| h3.set(h3.get() + 100));

            opts.on_dismiss.unwrap().call(());
            opts.on_auto_close.unwrap().call(());
            opts.on_remove.unwrap().call(());
            assert_eq!(hits.get(), 111);

            // Async 0-arg & 1-arg closures compile and attach cleanly on ToastUpdate & ToastPromiseState.
            let update = ToastUpdate::new()
                .with_on_dismiss(|| async {})
                .with_on_auto_close(|()| async {})
                .with_on_remove(|| {});
            assert!(update.on_dismiss.flatten().is_some());
            assert!(update.on_auto_close.flatten().is_some());
            assert!(update.on_remove.flatten().is_some());

            let promise = ToastPromiseState::new()
                .with_on_dismiss(|| {})
                .with_on_auto_close(|()| {})
                .with_on_remove(|| async {});
            assert!(promise.on_dismiss.is_some());
            assert!(promise.on_auto_close.is_some());
            assert!(promise.on_remove.is_some());
        });
    }

    #[test]
    fn modifier_aware_landmark_hotkey_and_visibility_manager() {
        assert!(matches_landmark_hotkey("F6", "F6"));
        assert!(matches_landmark_hotkey("f6", "F6"));
        assert!(matches_landmark_hotkey("KeyF8", "F8"));
        assert!(matches_landmark_hotkey("t", "KeyT"));
        assert!(!matches_landmark_hotkey("F9", "F6"));
        assert!(!matches_landmark_hotkey("F6", ""));

        assert!(matches_landmark_hotkey_with_modifiers(
            "t", false, true, false, false, "Alt+T"
        ));
        assert!(!matches_landmark_hotkey_with_modifiers(
            "t", false, false, false, false, "Alt+T"
        ));
        assert!(matches_landmark_hotkey_with_modifiers(
            "F6", true, false, true, false, "Ctrl+Shift+F6"
        ));
        assert!(matches_landmark_hotkey_with_modifiers(
            "k", false, false, false, true, "Cmd+K"
        ));
        assert!(!matches_landmark_hotkey_with_modifiers(
            "k", false, false, false, true, "Bogus+K"
        ));

        assert_eq!(
            key_to_hotkey_name(&Key::Named(NamedKey::F6)).as_deref(),
            Some("F6")
        );
        assert_eq!(
            key_to_hotkey_name(&Key::Character("t".into())).as_deref(),
            Some("t")
        );
        assert_eq!(
            evaluate_landmark_hotkey("f6", "F6", "vp-1").as_deref(),
            Some("vp-1")
        );
        assert_eq!(evaluate_landmark_hotkey("Escape", "F6", "vp-1"), None);

        let mut vis = ToastVisibilityManager::new(true);
        assert_eq!(vis.handle_visibility_change(false), VisibilityTransition::Paused);
        assert_eq!(vis.handle_visibility_change(false), VisibilityTransition::Unchanged);
        assert_eq!(vis.handle_visibility_change(true), VisibilityTransition::Resumed);
        assert_eq!(vis.handle_visibility_change(true), VisibilityTransition::Unchanged);

        let mut vis_disabled = ToastVisibilityManager::new(false);
        assert_eq!(
            vis_disabled.handle_visibility_change(false),
            VisibilityTransition::Unchanged
        );
    }

    #[test]
    fn toast_store_monotonic_readd_generation_and_dirty_hook() {
        use std::sync::atomic::{AtomicUsize, Ordering as AtomicOrdering};

        static DIRTY_HITS: AtomicUsize = AtomicUsize::new(0);
        fn mark_dirty() {
            DIRTY_HITS.fetch_add(1, AtomicOrdering::Relaxed);
        }

        let before = DIRTY_HITS.load(AtomicOrdering::Relaxed);
        let mut store = ToastStore::<TestInstant>::new().with_timers_dirty_hook(mark_dirty);

        let first = ToastItem::<TestInstant>::new(
            ToastId(77),
            ToastType::Info,
            "First",
            Duration::from_secs(5),
            ToastOptions::new().with_id(ToastId(77)),
        );
        let out1 = store.add_toast_detailed(first);
        assert_eq!(out1.id, ToastId(77));
        let gen1 = out1.generation;
        assert!(DIRTY_HITS.load(AtomicOrdering::Relaxed) > before);

        let removed = store.remove_toast(ToastId(77));
        assert!(removed.is_some());

        // Re-adding the same explicit ID after removal must monotonically advance generation
        // so stale unmount/expiry timers from gen1 cannot evict the fresh toast.
        let second = ToastItem::<TestInstant>::new(
            ToastId(77),
            ToastType::Success,
            "Second",
            Duration::from_secs(5),
            ToastOptions::new().with_id(ToastId(77)),
        );
        let out2 = store.add_toast_detailed(second);
        assert_eq!(out2.id, ToastId(77));
        assert!(
            out2.generation > gen1,
            "re-added toast generation ({}) must exceed removed generation ({})",
            out2.generation,
            gen1
        );
    }

    #[test]
    fn toast_timer_scheduler_and_clock_delay_use_clock_host() {
        use std::cell::Cell;
        use std::task::Waker;

        use crate::host::{ClockHost, HostGuard, HostHandle, NOOP_HOST};

        type PendingClockTimers = BTreeMap<u64, (u64, Rc<dyn Fn()>)>;

        struct MockClock {
            now_ms: Cell<u64>,
            next_id: Cell<u64>,
            pending: RefCell<PendingClockTimers>,
        }

        impl MockClock {
            fn new() -> Self {
                Self {
                    now_ms: Cell::new(1_000),
                    next_id: Cell::new(1),
                    pending: RefCell::new(BTreeMap::new()),
                }
            }

            fn advance(&self, delta_ms: u64) {
                let target = self.now_ms.get().saturating_add(delta_ms);
                self.now_ms.set(target);
                loop {
                    let next_due = {
                        let map = self.pending.borrow();
                        map.iter()
                            .filter(|(_, (due, _))| *due <= target)
                            .min_by_key(|(id, (due, _))| (*due, **id))
                            .map(|(&id, _)| id)
                    };
                    let Some(id) = next_due else {
                        break;
                    };
                    let cb = self.pending.borrow_mut().remove(&id).map(|(_, cb)| cb);
                    if let Some(cb) = cb {
                        cb();
                    }
                }
            }
        }

        struct MockTimerGuard {
            id: u64,
            pending: Rc<MockClock>,
        }

        impl Drop for MockTimerGuard {
            fn drop(&mut self) {
                self.pending.pending.borrow_mut().remove(&self.id);
            }
        }

        struct MockClockHost {
            clock: Rc<MockClock>,
        }

        impl ClockHost for MockClockHost {
            fn now_ms(&self) -> Option<u64> {
                Some(self.clock.now_ms.get())
            }
            fn local_today_ymd(&self) -> (i32, u8, u8) {
                (2026, 12, 21)
            }
            fn set_timeout(&self, delay_ms: u64, on_fire: Rc<dyn Fn()>) -> Option<HostGuard> {
                let id = self.clock.next_id.get();
                self.clock.next_id.set(id + 1);
                let due = self.clock.now_ms.get().saturating_add(delay_ms);
                self.clock.pending.borrow_mut().insert(id, (due, on_fire));
                Some(HostGuard::new(MockTimerGuard {
                    id,
                    pending: Rc::clone(&self.clock),
                }))
            }
        }

        let clock = Rc::new(MockClock::new());
        let clock_host: &'static MockClockHost = Box::leak(Box::new(MockClockHost {
            clock: Rc::clone(&clock),
        }));
        let host = HostHandle::new(
            crate::host::next_host_lane_id(),
            NOOP_HOST.focus(),
            clock_host,
            NOOP_HOST.announce(),
        );

        // 1. ToastTimerScheduler reconcile + expiry + exit
        let scheduler = ToastTimerScheduler::new_shared();
        let expired = Rc::new(RefCell::new(Vec::<(ToastId, u64)>::new()));
        let exited = Rc::new(RefCell::new(Vec::<(ToastId, u64)>::new()));

        let mut active = BTreeMap::new();
        active.insert((ToastId(1), 1), 1_500);
        let dismissing = BTreeSet::new();

        let exp_cb = {
            let expired = Rc::clone(&expired);
            move |id, gen_id, _dl| expired.borrow_mut().push((id, gen_id))
        };
        let exit_cb = {
            let exited = Rc::clone(&exited);
            move |id, gen_id| exited.borrow_mut().push((id, gen_id))
        };

        ToastTimerScheduler::reconcile(
            &scheduler,
            host,
            1_000,
            &active,
            &dismissing,
            200,
            exp_cb.clone(),
            exit_cb.clone(),
        );
        assert_eq!(scheduler.borrow().active_timer_count(), 1);

        clock.advance(499);
        assert!(expired.borrow().is_empty());
        clock.advance(1);
        assert_eq!(*expired.borrow(), vec![(ToastId(1), 1)]);
        assert_eq!(scheduler.borrow().active_timer_count(), 0);

        // Transition to dismissing and reconcile exit timer.
        active.clear();
        let mut dismissing = BTreeSet::new();
        dismissing.insert((ToastId(1), 1));
        ToastTimerScheduler::reconcile(
            &scheduler,
            host,
            1_500,
            &active,
            &dismissing,
            200,
            exp_cb,
            exit_cb,
        );
        clock.advance(200);
        assert_eq!(*exited.borrow(), vec![(ToastId(1), 1)]);

        // 2. ClockDelayFuture resolves when ClockHost advances and cancels on Drop.
        let mut cx = Context::from_waker(Waker::noop());

        let mut fut = Box::pin(clock_delay(host, Duration::from_millis(50)));
        assert!(matches!(fut.as_mut().poll(&mut cx), Poll::Pending));
        clock.advance(50);
        assert!(matches!(fut.as_mut().poll(&mut cx), Poll::Ready(())));
    }

    #[test]
    fn resolve_toast_root_metrics_handles_stacked_and_anchored_toasts() {
        let config = ToastConfig {
            visible_toasts: 3,
            ..ToastConfig::default()
        };
        let mut store = ToastStore::<TestInstant>::with_config(config);

        let id1 = store.add_toast(ToastItem::<TestInstant>::new(
            ToastId(1),
            ToastType::Info,
            "First",
            Duration::from_secs(5),
            ToastOptions::new().with_id(ToastId(1)),
        ));
        let id2 = store.add_toast(ToastItem::<TestInstant>::new(
            ToastId(2),
            ToastType::Success,
            "Second",
            Duration::from_secs(5),
            ToastOptions::new().with_id(ToastId(2)),
        ));
        let id3 = store.add_toast(ToastItem::<TestInstant>::new(
            ToastId(3),
            ToastType::Default,
            "Anchored",
            Duration::from_secs(5),
            ToastOptions::new()
                .with_id(ToastId(3))
                .with_positioner_props(ToastPositionerConfig::new().with_anchor("copy-btn")),
        ));

        store.set_toast_height(id3, 50.0);
        store.set_toast_height(id2, 70.0);
        store.set_toast_height(id1, 60.0);

        // Frontmost toast is id3 (index 0, offset_y 0, anchored).
        let m3 = resolve_toast_root_metrics(&store, &ToastItemSpec::new(id3));
        assert_eq!(m3.dom_index, 0);
        assert_eq!(m3.visible_index, Some(0));
        assert_eq!(m3.offset_y, 0.0);
        assert_eq!(m3.height, Some(50.0));
        assert_eq!(m3.front_height, Some(50.0));
        assert_eq!(m3.visible_limit, 3);
        assert!(m3.has_anchor);

        // Second stacked toast is id2 (index 1, offset_y = 50.0, unanchored).
        let m2 = resolve_toast_root_metrics(&store, &ToastItemSpec::new(id2));
        assert_eq!(m2.dom_index, 1);
        assert_eq!(m2.visible_index, Some(1));
        assert_eq!(m2.offset_y, 50.0);
        assert_eq!(m2.height, Some(70.0));
        assert_eq!(m2.front_height, Some(50.0));
        assert_eq!(m2.visible_limit, 3);
        assert!(!m2.has_anchor);

        // Third stacked toast is id1 (index 2, offset_y = 50.0 + 70.0 = 120.0).
        let m1 = resolve_toast_root_metrics(&store, &ToastItemSpec::new(id1));
        assert_eq!(m1.dom_index, 2);
        assert_eq!(m1.visible_index, Some(2));
        assert_eq!(m1.offset_y, 120.0);
        assert_eq!(m1.height, Some(60.0));
        assert_eq!(m1.front_height, Some(50.0));
        assert_eq!(m1.visible_limit, 3);
        assert!(!m1.has_anchor);
    }
}
