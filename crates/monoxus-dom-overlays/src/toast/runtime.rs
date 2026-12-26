use super::state::{ToastStore, fire_on_remove_if_needed};
use super::types::*;
use dioxus::prelude::*;
use monoxus_core::toast::{
    MANAGER_STORE_PREFIX, bind_toaster_options, clock_delay, next_toast_manager_id,
    promise_state_to_options, promise_state_to_update,
};
pub use monoxus_core::toast::TIME_BEFORE_UNMOUNT;
use monoxus_dom_foundation::foundation::browser::spawn_root_task;
use monoxus_dom_foundation::foundation::host::dom_host;
use serde::{Deserialize, Serialize};
use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::rc::Rc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

pub use oxidase::WatcherGuard;

const LOCAL_PROVIDER_STORE_PREFIX: &str = "__monoxus-toast-local-";

static NEXT_LOCAL_PROVIDER_ID: AtomicU64 = AtomicU64::new(1);

/// Options bag historically passed to browser monitor bindings.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ToastBrowserOptions {
    pub hotkey: String,
    pub viewport_id: String,
    pub gap: f64,
    pub swipe_threshold: f64,
    pub position: String,
    pub dir: String,
    pub swipe_directions: Vec<String>,
    pub offset_top: String,
    pub offset_right: String,
    pub offset_bottom: String,
    pub offset_left: String,
    pub mobile_offset_top: String,
    pub mobile_offset_right: String,
    pub mobile_offset_bottom: String,
    pub mobile_offset_left: String,
}

impl ToastBrowserOptions {
    pub fn from_config(config: &ToastConfig, viewport_id: &str) -> Self {
        let default_offset = "32px";
        let default_mobile = "16px";
        Self {
            hotkey: config.hotkey.clone(),
            viewport_id: viewport_id.to_string(),
            gap: config.gap,
            swipe_threshold: config.swipe_threshold,
            position: config.position.as_str().to_string(),
            dir: config.dir.as_str().to_string(),
            swipe_directions: config
                .effective_swipe_directions()
                .iter()
                .map(|d| d.as_str().to_string())
                .collect(),
            offset_top: config
                .offset
                .top
                .clone()
                .unwrap_or_else(|| default_offset.to_string()),
            offset_right: config
                .offset
                .right
                .clone()
                .unwrap_or_else(|| default_offset.to_string()),
            offset_bottom: config
                .offset
                .bottom
                .clone()
                .unwrap_or_else(|| default_offset.to_string()),
            offset_left: config
                .offset
                .left
                .clone()
                .unwrap_or_else(|| default_offset.to_string()),
            mobile_offset_top: config
                .mobile_offset
                .top
                .clone()
                .unwrap_or_else(|| default_mobile.to_string()),
            mobile_offset_right: config
                .mobile_offset
                .right
                .clone()
                .unwrap_or_else(|| default_mobile.to_string()),
            mobile_offset_bottom: config
                .mobile_offset
                .bottom
                .clone()
                .unwrap_or_else(|| default_mobile.to_string()),
            mobile_offset_left: config
                .mobile_offset
                .left
                .clone()
                .unwrap_or_else(|| default_mobile.to_string()),
        }
    }
}

/// Browser lifecycle and window event variants observed by the toast runtime.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum ToastEventPayload {
    /// Window/tab visibility state changed (`true` = visible, `false` = hidden).
    Visibility { visible: bool },
    /// Hotkey pressed (e.g. "F6" / "F8") navigating focus to/from the landmark viewport.
    Hotkey { key: String },
    /// Viewport hover state entered or left.
    Hover { hovered: bool },
    /// Viewport focus state entered or left.
    Focus { focused: bool },
    /// Active pointer swipe gesture started or ended.
    SwipeActive { swiping: bool },
    /// Pointer swipe gesture crossed dismiss threshold for specific toast ID.
    SwipeDismiss { id: u64 },
    /// Monitor gracefully shut down.
    Stopped,
}

pub type ToastBrowserEvent = ToastEventPayload;

/// Parses the typed JSON payload emitted for toast browser events.
pub fn parse_toast_browser_event(
    json: &str,
) -> Result<ToastBrowserEvent, oxidase::serde_json::Error> {
    oxidase::serde_json::from_str(json)
}

/// Launches the browser monitor for visibility change, symmetric window blur/focus, focus
/// tracking, `Escape` dismissal, and landmark hotkey (`F6`) toggle focus.
pub fn start_toast_browser_monitor(
    config: &ToastConfig,
    viewport_id: &str,
    on_event: impl FnMut(ToastBrowserEvent) + 'static,
) -> Option<WatcherGuard> {
    use oxidase::dom::observer::{
        CaptureEvent, CaptureEventKind, observe_capture_events, observe_visibility_change,
        observe_window_blur, observe_window_focus,
    };

    let runtime_weak = dioxus::core::Runtime::try_current().map(|rt| Rc::downgrade(&rt));
    let vp_id = viewport_id.to_string();
    let fallback_hotkey = config.hotkey.clone();
    let fallback_pause = config.pause_when_page_is_hidden;

    type ToastEventCallbackCell = Rc<RefCell<Box<dyn FnMut(ToastBrowserEvent)>>>;
    let on_event_cell: ToastEventCallbackCell = Rc::new(RefCell::new(Box::new(on_event)));

    let capture_guard = {
        let vp_id = vp_id.clone();
        let runtime_weak = runtime_weak.clone();
        let on_event_cell = on_event_cell.clone();
        observe_capture_events(move |event: CaptureEvent| {
            let handle = || match event.kind {
                CaptureEventKind::KeyDown { key, is_composing } => {
                    if is_composing {
                        return;
                    }
                    if dioxus::core::Runtime::try_current().is_some()
                        && TOAST_STORE.peek().pointer_down_in_viewport
                    {
                        TOAST_STORE.write().clear_viewport_pointer_press();
                    }

                    let active_hotkey = if dioxus::core::Runtime::try_current().is_some() {
                        TOAST_STORE.peek().config.hotkey.clone()
                    } else {
                        fallback_hotkey.clone()
                    };

                    let inside_viewport = event.path_ids.iter().any(|id| id == &vp_id);
                    if crate::toast::hotkey::matches_landmark_hotkey(&key, &active_hotkey) {
                        crate::toast::hotkey::handle_landmark_keydown_with_origin(
                            &key,
                            &active_hotkey,
                            &vp_id,
                            event.target_id.as_deref(),
                            inside_viewport,
                        );
                        if let Ok(mut cb) = on_event_cell.try_borrow_mut() {
                            cb(ToastBrowserEvent::Hotkey { key });
                        }
                    } else if key == "Escape" && dioxus::core::Runtime::try_current().is_some() {
                        if !inside_viewport
                            || monoxus_dom_foundation::foundation::overlay::is_overlay_escape_consumed()
                            || !monoxus_dom_foundation::foundation::overlay::active_overlay_layers_snapshot()
                                .is_empty()
                        {
                            return;
                        }

                        let focused_toast_id = event.path_ids.iter().find_map(|id| {
                            id.strip_prefix("monoxus-toast-")
                                .and_then(|raw| raw.parse::<u64>().ok())
                                .map(ToastId)
                        });

                        if let Some(tid) = focused_toast_id {
                            let can_dismiss = TOAST_STORE.peek().toasts.iter().any(|t| {
                                t.id == tid
                                    && t.phase == ToastPhase::Active
                                    && t.meta.dismissible != Some(false)
                                    && t.toast_type != ToastType::Loading
                            });
                            if can_dismiss {
                                monoxus_dom_foundation::foundation::overlay::mark_overlay_escape_consumed();
                                toast::dismiss(Some(tid));
                                crate::toast::hotkey::handle_post_dismiss_focus(Some(tid), &vp_id);
                            }
                        } else {
                            let front_dismissible = TOAST_STORE
                                .peek()
                                .toasts
                                .iter()
                                .find(|t| {
                                    t.phase == ToastPhase::Active
                                        && t.meta.dismissible != Some(false)
                                        && t.toast_type != ToastType::Loading
                                })
                                .map(|t| t.id);
                            if let Some(tid) = front_dismissible {
                                monoxus_dom_foundation::foundation::overlay::mark_overlay_escape_consumed();
                                toast::dismiss(Some(tid));
                                crate::toast::hotkey::handle_post_dismiss_focus(None, &vp_id);
                            }
                        }
                    }
                }
                CaptureEventKind::FocusIn => {
                    if dioxus::core::Runtime::try_current().is_none() {
                        return;
                    }
                    let inside_viewport = event.path_ids.iter().any(|id| id == &vp_id);
                    let currently_focused = TOAST_STORE.peek().interaction_state.focused;
                    if !currently_focused && inside_viewport {
                        if TOAST_STORE.peek().has_active_toasts()
                            && !TOAST_STORE.peek().pointer_down_in_viewport
                            && crate::toast::hotkey::is_active_element_focus_visible()
                        {
                            TOAST_STORE.write().set_focused(true);
                            if let Ok(mut cb) = on_event_cell.try_borrow_mut() {
                                cb(ToastBrowserEvent::Focus { focused: true });
                            }
                        }
                    } else if !inside_viewport && currently_focused {
                        {
                            let mut store = TOAST_STORE.write();
                            store.last_focused_element_id = None;
                            store.set_focused(false);
                        }
                        crate::toast::hotkey::clear_prev_focus_element(None);
                        if let Ok(mut cb) = on_event_cell.try_borrow_mut() {
                            cb(ToastBrowserEvent::Focus { focused: false });
                        }
                    }
                }
                CaptureEventKind::PointerDown { pointer_type, .. } => {
                    if dioxus::core::Runtime::try_current().is_none() {
                        return;
                    }
                    let inside_viewport = event.path_ids.iter().any(|id| id == &vp_id);
                    if inside_viewport {
                        TOAST_STORE.write().begin_viewport_pointer_press();
                    } else {
                        if TOAST_STORE.peek().pointer_down_in_viewport {
                            TOAST_STORE.write().clear_viewport_pointer_press();
                        }
                        if pointer_type == "touch" {
                            TOAST_STORE.write().handle_touch_outside();
                        }
                        if TOAST_STORE.peek().interaction_state.focused {
                            let vp_check = vp_id.clone();
                            let on_event_check = on_event_cell.clone();
                            spawn_root_task(async move {
                                let _ = oxidase::frame::next_frame().await;
                                if !crate::toast::hotkey::is_focus_within_element(&vp_check)
                                    && TOAST_STORE.peek().interaction_state.focused
                                {
                                    {
                                        let mut store = TOAST_STORE.write();
                                        store.last_focused_element_id = None;
                                        store.set_focused(false);
                                    }
                                    crate::toast::hotkey::clear_prev_focus_element(None);
                                    if let Ok(mut cb) = on_event_check.try_borrow_mut() {
                                        cb(ToastBrowserEvent::Focus { focused: false });
                                    }
                                }
                            });
                        }
                    }
                }
                CaptureEventKind::Click { .. } => {}
            };

            if let Some(rt) = runtime_weak.as_ref().and_then(|w| w.upgrade()) {
                rt.in_scope(dioxus::core::ScopeId::ROOT, handle);
            } else if runtime_weak.is_none() {
                handle();
            }
        })
        .unwrap_or_else(|_| WatcherGuard::noop())
    };

    let visibility_guard = {
        let runtime_for_vis = runtime_weak.clone();
        let on_event_for_vis = on_event_cell.clone();
        observe_visibility_change(move |visibility| {
            let visible = visibility.is_visible();
            let run = || {
                let should_pause = if dioxus::core::Runtime::try_current().is_some() {
                    TOAST_STORE.peek().config.pause_when_page_is_hidden
                } else {
                    fallback_pause
                };
                crate::toast::hotkey::apply_visibility_change(visible, should_pause);
                if let Ok(mut cb) = on_event_for_vis.try_borrow_mut() {
                    cb(ToastBrowserEvent::Visibility { visible });
                }
            };

            if let Some(rt) = runtime_for_vis.as_ref().and_then(|w| w.upgrade()) {
                rt.in_scope(dioxus::core::ScopeId::ROOT, run);
            } else if runtime_for_vis.is_none() {
                run();
            }
        })
        .unwrap_or_else(|_| WatcherGuard::noop())
    };

    let window_blur_guard = {
        let runtime_for_blur = runtime_weak.clone();
        observe_window_blur(move || {
            let run = || {
                if dioxus::core::Runtime::try_current().is_some() {
                    TOAST_STORE.write().set_window_focused(false);
                }
            };
            if let Some(rt) = runtime_for_blur.as_ref().and_then(|w| w.upgrade()) {
                rt.in_scope(dioxus::core::ScopeId::ROOT, run);
            } else if runtime_for_blur.is_none() {
                run();
            }
        })
        .unwrap_or_else(|_| WatcherGuard::noop())
    };

    let window_focus_guard = {
        let runtime_for_focus = runtime_weak.clone();
        observe_window_focus(move || {
            let run = || {
                if dioxus::core::Runtime::try_current().is_some() {
                    TOAST_STORE.write().set_window_focused(true);
                }
            };
            if let Some(rt) = runtime_for_focus.as_ref().and_then(|w| w.upgrade()) {
                rt.in_scope(dioxus::core::ScopeId::ROOT, run);
            } else if runtime_for_focus.is_none() {
                run();
            }
        })
        .unwrap_or_else(|_| WatcherGuard::noop())
    };

    Some(WatcherGuard::with_cleanup(
        "toast_browser_monitor",
        0,
        None,
        move || {
            let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                capture_guard.stop();
                visibility_guard.stop();
                window_blur_guard.stop();
                window_focus_guard.stop();
                if let Ok(mut cb) = on_event_cell.try_borrow_mut() {
                    cb(ToastBrowserEvent::Stopped);
                }
            }));
        },
    ))
}

/// Gracefully signals the browser monitor to unbind all DOM listeners and terminate.
pub fn stop_toast_browser_monitor(watcher: WatcherGuard) {
    watcher.stop();
}

/// Canonical global signal store powering imperative `toast::*` calls across the application
/// when no isolated `toaster_id` or `ToastManager` is specified.
pub static TOAST_STORE: GlobalSignal<ToastStore> = GlobalSignal::new(ToastStore::default);

#[derive(Default)]
struct NamedToastStoreRegistryState {
    stores: BTreeMap<String, Signal<ToastStore>>,
    mounted_providers: HashMap<Option<String>, usize>,
    timer_epochs: HashMap<Option<String>, u64>,
}

/// Per-`VirtualDom` registry holding isolated named [`Signal<ToastStore>`] instances keyed by
/// `toaster_id`, `ToastManager` ID, or provider-local ID, as well as per-`toaster_id`
/// `ToastProvider` mount counts and timer cancellation epochs.
#[derive(Clone, Default)]
struct NamedToastStoreRegistry(Rc<RefCell<NamedToastStoreRegistryState>>);

fn named_toast_store_registry() -> Option<NamedToastStoreRegistry> {
    let rt = dioxus::core::Runtime::try_current()?;
    Some(rt.in_scope(dioxus::core::ScopeId::ROOT, || {
        try_consume_context::<NamedToastStoreRegistry>()
            .unwrap_or_else(|| provide_context(NamedToastStoreRegistry::default()))
    }))
}

/// Allocates a unique isolated store key and [`Signal<ToastStore>`] for a provider-local
/// `ToastProvider` instance (when neither `toast_manager` nor `toaster_id` is supplied).
pub(crate) fn allocate_local_provider_store() -> (String, Signal<ToastStore>) {
    let seq = NEXT_LOCAL_PROVIDER_ID.fetch_add(1, Ordering::Relaxed);
    let local_id = format!("{LOCAL_PROVIDER_STORE_PREFIX}{seq}");
    let sig = if let Some(rt) = dioxus::core::Runtime::try_current() {
        rt.in_scope(dioxus::core::ScopeId::ROOT, || {
            Signal::new(ToastStore::with_toaster_id(local_id.clone()))
        })
    } else {
        Signal::new(ToastStore::with_toaster_id(local_id.clone()))
    };
    if let Some(reg) = named_toast_store_registry() {
        reg.0.borrow_mut().stores.insert(local_id.clone(), sig);
    }
    (local_id, sig)
}

/// Unregisters a provider-local store ID on `ToastProvider` unmount so background timers and
/// watchers stop addressing it cleanly.
pub(crate) fn unregister_local_provider_store(local_id: &str) {
    if let Some(reg) = named_toast_store_registry() {
        reg.0.borrow_mut().stores.remove(local_id);
    }
}

/// Registers a mounted `ToastProvider` instance for `toaster_id` (or `None` for the global store).
pub(crate) fn register_toast_provider_mount(toaster_id: Option<&str>) {
    let key = normalize_toaster_id(toaster_id);
    if let Some(reg) = named_toast_store_registry() {
        let mut state = reg.0.borrow_mut();
        *state.mounted_providers.entry(key).or_insert(0) += 1;
    }
}

/// Unregisters a mounted `ToastProvider` instance for `toaster_id`.
/// When the last provider for `toaster_id` unmounts (`1 -> 0`), advances its timer epoch and wakes
/// pending toast timers so in-flight auto-dismiss tasks abort cleanly without firing callbacks on
/// dropped component scopes.
pub(crate) fn unregister_toast_provider_mount(toaster_id: Option<&str>) {
    let key = normalize_toaster_id(toaster_id);
    let mut should_notify = false;
    if let Some(reg) = named_toast_store_registry() {
        let mut state = reg.0.borrow_mut();
        if let Some(count) = state.mounted_providers.get_mut(&key) {
            if *count > 1 {
                *count -= 1;
            } else {
                state.mounted_providers.remove(&key);
                let epoch = state.timer_epochs.entry(key).or_insert(0);
                *epoch = epoch.wrapping_add(1);
                should_notify = true;
            }
        }
    }
    if should_notify {
        notify_toast_timers();
    }
}

/// Returns the current timer cancellation epoch for `toaster_id` within the active `VirtualDom`.
pub(crate) fn current_timer_epoch(toaster_id: Option<&str>) -> u64 {
    let key = normalize_toaster_id(toaster_id);
    named_toast_store_registry()
        .and_then(|reg| reg.0.borrow().timer_epochs.get(&key).copied())
        .unwrap_or(0)
}

/// Resolves the reactive [`Signal<ToastStore>`] for `toaster_id` without lazily re-creating
/// an already-unregistered provider-local store.
pub(crate) fn try_toast_store_signal(toaster_id: Option<&str>) -> Option<Signal<ToastStore>> {
    dioxus::core::Runtime::try_current()?;
    let Some(tid) = normalize_toaster_id(toaster_id) else {
        return Some(TOAST_STORE.signal());
    };
    let reg = named_toast_store_registry()?;
    if let Some(&existing) = reg.0.borrow().stores.get(&tid) {
        return Some(existing);
    }
    if tid.starts_with(LOCAL_PROVIDER_STORE_PREFIX) {
        return None;
    }
    let sig = if let Some(rt) = dioxus::core::Runtime::try_current() {
        rt.in_scope(dioxus::core::ScopeId::ROOT, || {
            Signal::new(ToastStore::with_toaster_id(tid.clone()))
        })
    } else {
        Signal::new(ToastStore::with_toaster_id(tid.clone()))
    };
    reg.0.borrow_mut().stores.insert(tid, sig);
    Some(sig)
}

/// Resolves the reactive [`Signal<ToastStore>`] for the given optional `toaster_id`.
///
/// - `None` (or `Some("")`) resolves to the default global [`TOAST_STORE`].
/// - `Some(id)` resolves to (or lazily creates in `ScopeId::ROOT`) an isolated store keyed by `id`.
pub fn toast_store_signal(toaster_id: Option<&str>) -> Signal<ToastStore> {
    let Some(tid) = normalize_toaster_id(toaster_id) else {
        return TOAST_STORE.signal();
    };
    if let Some(reg) = named_toast_store_registry() {
        if let Some(&existing) = reg.0.borrow().stores.get(&tid) {
            return existing;
        }
        let sig = if let Some(rt) = dioxus::core::Runtime::try_current() {
            rt.in_scope(dioxus::core::ScopeId::ROOT, || {
                Signal::new(ToastStore::with_toaster_id(tid.clone()))
            })
        } else {
            Signal::new(ToastStore::with_toaster_id(tid.clone()))
        };
        reg.0.borrow_mut().stores.insert(tid, sig);
        return sig;
    }
    TOAST_STORE.signal()
}

/// Component hook helper resolving the reactive [`Signal<ToastStore>`] for `toaster_id`.
pub fn use_toast_store(toaster_id: Option<&str>) -> Signal<ToastStore> {
    toast_store_signal(toaster_id)
}

pub(crate) fn all_toast_store_signals() -> Vec<(Option<String>, Signal<ToastStore>)> {
    let mut stores = Vec::new();
    if dioxus::core::Runtime::try_current().is_some() {
        stores.push((None, TOAST_STORE.signal()));
        if let Some(reg) = named_toast_store_registry() {
            for (tid, &sig) in reg.0.borrow().stores.iter() {
                stores.push((Some(tid.clone()), sig));
            }
        }
    }
    stores
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct ViewportRegistration {
    toaster_id: Option<String>,
    position: Option<ToastPosition>,
}

struct ToastWatcherState {
    mounted_viewports: BTreeSet<String>,
    viewport_meta: BTreeMap<String, ViewportRegistration>,
    guard: Option<WatcherGuard>,
}

impl ToastWatcherState {
    const fn new() -> Self {
        Self {
            mounted_viewports: BTreeSet::new(),
            viewport_meta: BTreeMap::new(),
            guard: None,
        }
    }
}

struct ToastTimerNotifyState {
    seq: u64,
    wakers: BTreeMap<u64, std::task::Waker>,
    next_waiter_id: u64,
}

impl ToastTimerNotifyState {
    const fn new() -> Self {
        Self {
            seq: 0,
            wakers: BTreeMap::new(),
            next_waiter_id: 0,
        }
    }
}

thread_local! {
    static TOAST_WATCHER: RefCell<ToastWatcherState> = const { RefCell::new(ToastWatcherState::new()) };
    static TOAST_TIMER_NOTIFY: RefCell<ToastTimerNotifyState> =
        const { RefCell::new(ToastTimerNotifyState::new()) };
}

fn parse_toast_dom_id_for_toaster(dom_id: &str, toaster_id: Option<&str>) -> Option<ToastId> {
    match normalize_toaster_id(toaster_id) {
        Some(tid) => {
            let prefix = format!("monoxus-toast-{tid}-");
            dom_id
                .strip_prefix(&prefix)
                .and_then(|raw| raw.parse::<u64>().ok())
                .map(ToastId)
        }
        None => dom_id
            .strip_prefix("monoxus-toast-")
            .and_then(|raw| raw.parse::<u64>().ok())
            .map(ToastId),
    }
}

fn start_multi_viewport_toast_monitor() -> Option<WatcherGuard> {
    use oxidase::dom::observer::{
        CaptureEvent, CaptureEventKind, observe_capture_events, observe_visibility_change,
        observe_window_blur, observe_window_focus,
    };

    let runtime_weak = dioxus::core::Runtime::try_current().map(|rt| Rc::downgrade(&rt));

    let capture_guard = {
        let runtime_weak = runtime_weak.clone();
        observe_capture_events(move |event: CaptureEvent| {
            let handle = || {
                if dioxus::core::Runtime::try_current().is_none() {
                    return;
                }

                let (mounted_viewports, viewport_meta) = TOAST_WATCHER
                    .try_with(|cell| {
                        let state = cell.borrow();
                        (state.mounted_viewports.clone(), state.viewport_meta.clone())
                    })
                    .unwrap_or_default();

                if mounted_viewports.is_empty() {
                    return;
                }

                let matched_vp: Option<(String, ViewportRegistration)> = event
                    .path_ids
                    .iter()
                    .find(|id| mounted_viewports.contains(*id))
                    .map(|vp_id| {
                        let reg = viewport_meta.get(vp_id).cloned().unwrap_or(
                            ViewportRegistration {
                                toaster_id: None,
                                position: None,
                            },
                        );
                        (vp_id.clone(), reg)
                    });

                match event.kind {
                    CaptureEventKind::KeyDown { key, is_composing } => {
                        if is_composing {
                            return;
                        }
                        for (_, mut store_sig) in all_toast_store_signals() {
                            if store_sig
                                .try_peek()
                                .is_ok_and(|s| s.pointer_down_in_viewport)
                            {
                                let _ = store_sig
                                    .try_write()
                                    .map(|mut s| s.clear_viewport_pointer_press());
                            }
                        }

                        // 1. Landmark hotkey routing across mounted viewports (toggle-in and toggle-back).
                        let hotkey_target: Option<(String, ViewportRegistration, String)> =
                            if let Some((ref vp_id, ref reg)) = matched_vp {
                                if let Some(store_sig) =
                                    try_toast_store_signal(reg.toaster_id.as_deref())
                                    && let Ok(hotkey) =
                                        store_sig.try_peek().map(|s| s.config.hotkey.clone())
                                    && crate::toast::hotkey::matches_landmark_hotkey(&key, &hotkey)
                                {
                                    Some((vp_id.clone(), reg.clone(), hotkey))
                                } else {
                                    None
                                }
                            } else {
                                let mut fallback: Option<(String, ViewportRegistration, String)> =
                                    None;
                                let mut active_hit: Option<(String, ViewportRegistration, String)> =
                                    None;
                                for vp_id in &mounted_viewports {
                                    let reg = viewport_meta.get(vp_id).cloned().unwrap_or(
                                        ViewportRegistration {
                                            toaster_id: None,
                                            position: None,
                                        },
                                    );
                                    let Some(store_sig) =
                                        try_toast_store_signal(reg.toaster_id.as_deref())
                                    else {
                                        continue;
                                    };
                                    let Ok(store) = store_sig.try_peek() else {
                                        continue;
                                    };
                                    let hotkey = store.config.hotkey.clone();
                                    if !crate::toast::hotkey::matches_landmark_hotkey(&key, &hotkey)
                                    {
                                        continue;
                                    }
                                    let has_matching_active = match reg.position {
                                        Some(pos) => {
                                            let default_pos = store.config.position;
                                            store.toasts.iter().any(|t| {
                                                t.phase == ToastPhase::Active
                                                    && t.meta.position.unwrap_or(default_pos) == pos
                                            })
                                        }
                                        None => store.has_active_toasts(),
                                    };
                                    if has_matching_active {
                                        active_hit = Some((vp_id.clone(), reg, hotkey));
                                        break;
                                    }
                                    if fallback.is_none() {
                                        fallback = Some((vp_id.clone(), reg, hotkey));
                                    }
                                }
                                active_hit.or(fallback)
                            };

                        if let Some((target_vp, reg, active_hotkey)) = hotkey_target {
                            let origin_inside = matched_vp
                                .as_ref()
                                .is_some_and(|(vp, _)| vp == &target_vp);
                            crate::toast::hotkey::handle_landmark_keydown_with_origin_for_toaster(
                                reg.toaster_id.as_deref(),
                                &key,
                                &active_hotkey,
                                &target_vp,
                                event.target_id.as_deref(),
                                origin_inside,
                            );
                        } else if key == "Escape" {
                            let Some((vp_id, reg)) = matched_vp else {
                                return;
                            };
                            if monoxus_dom_foundation::foundation::overlay::is_overlay_escape_consumed()
                                || !monoxus_dom_foundation::foundation::overlay::active_overlay_layers_snapshot()
                                    .is_empty()
                            {
                                return;
                            }

                            let tid = reg.toaster_id.as_deref();
                            let Some(store_sig) = try_toast_store_signal(tid) else {
                                return;
                            };
                            let focused_toast_id = event
                                .path_ids
                                .iter()
                                .find_map(|id| parse_toast_dom_id_for_toaster(id, tid));

                            if let Some(target_toast_id) = focused_toast_id {
                                let can_dismiss = store_sig.try_peek().is_ok_and(|store| {
                                    store.toasts.iter().any(|t| {
                                        t.id == target_toast_id
                                            && t.phase == ToastPhase::Active
                                            && t.meta.dismissible != Some(false)
                                            && t.toast_type != ToastType::Loading
                                    })
                                });
                                if can_dismiss {
                                    monoxus_dom_foundation::foundation::overlay::mark_overlay_escape_consumed();
                                    toast::dismiss_for_toaster(tid, Some(target_toast_id));
                                    crate::toast::hotkey::handle_post_dismiss_focus_for_toaster(
                                        tid,
                                        Some(target_toast_id),
                                        &vp_id,
                                    );
                                }
                            } else {
                                let front_dismissible = store_sig.try_peek().ok().and_then(|store| {
                                    let default_pos = store.config.position;
                                    store
                                        .toasts
                                        .iter()
                                        .find(|t| {
                                            t.phase == ToastPhase::Active
                                                && t.meta.dismissible != Some(false)
                                                && t.toast_type != ToastType::Loading
                                                && reg.position.is_none_or(|pos| {
                                                    t.meta.position.unwrap_or(default_pos) == pos
                                                })
                                        })
                                        .map(|t| t.id)
                                });
                                if let Some(target_toast_id) = front_dismissible {
                                    monoxus_dom_foundation::foundation::overlay::mark_overlay_escape_consumed();
                                    toast::dismiss_for_toaster(tid, Some(target_toast_id));
                                    crate::toast::hotkey::handle_post_dismiss_focus_for_toaster(
                                        tid,
                                        None,
                                        &vp_id,
                                    );
                                }
                            }
                        }
                    }
                    CaptureEventKind::FocusIn => {
                        let matched_tid: Option<Option<String>> =
                            matched_vp.as_ref().map(|(_, reg)| reg.toaster_id.clone());
                        for (store_tid, mut store_sig) in all_toast_store_signals() {
                            let Ok((currently_focused, has_active, pointer_down)) =
                                store_sig.try_peek().map(|s| {
                                    (
                                        s.interaction_state.focused,
                                        s.has_active_toasts(),
                                        s.pointer_down_in_viewport,
                                    )
                                })
                            else {
                                continue;
                            };
                            let inside_this_store = matched_tid.as_ref() == Some(&store_tid);
                            if !currently_focused && inside_this_store {
                                if has_active
                                    && !pointer_down
                                    && crate::toast::hotkey::is_active_element_focus_visible()
                                {
                                    let _ = store_sig.try_write().map(|mut s| s.set_focused(true));
                                }
                            } else if !inside_this_store && currently_focused {
                                let _ = store_sig.try_write().map(|mut store| {
                                    store.last_focused_element_id = None;
                                    store.set_focused(false);
                                });
                                crate::toast::hotkey::clear_prev_focus_element(
                                    store_tid.as_deref(),
                                );
                            }
                        }
                    }
                    CaptureEventKind::PointerDown { pointer_type, .. } => {
                        let matched_tid: Option<Option<String>> =
                            matched_vp.as_ref().map(|(_, reg)| reg.toaster_id.clone());
                        let is_touch = pointer_type == "touch";
                        for (store_tid, mut store_sig) in all_toast_store_signals() {
                            if matched_tid.as_ref() == Some(&store_tid) {
                                let _ = store_sig
                                    .try_write()
                                    .map(|mut s| s.begin_viewport_pointer_press());
                            } else {
                                let Ok((pointer_down, is_focused)) = store_sig.try_peek().map(|s| {
                                    (s.pointer_down_in_viewport, s.interaction_state.focused)
                                }) else {
                                    continue;
                                };
                                if pointer_down {
                                    let _ = store_sig
                                        .try_write()
                                        .map(|mut s| s.clear_viewport_pointer_press());
                                }
                                if is_touch {
                                    let _ = store_sig
                                        .try_write()
                                        .map(|mut s| s.handle_touch_outside());
                                    crate::toast::hotkey::clear_prev_focus_element(
                                        store_tid.as_deref(),
                                    );
                                }
                                if is_focused {
                                    let fallback_vp =
                                        default_fallback_viewport_id(store_tid.as_deref());
                                    let tid_check = store_tid.clone();
                                    spawn_root_task(async move {
                                        let _ = oxidase::frame::next_frame().await;
                                        if !crate::toast::hotkey::is_focus_within_any_viewport_for_toaster(
                                            tid_check.as_deref(),
                                            &fallback_vp,
                                        ) && store_sig
                                            .try_peek()
                                            .is_ok_and(|s| s.interaction_state.focused)
                                        {
                                            let _ = store_sig.try_write().map(|mut store| {
                                                store.last_focused_element_id = None;
                                                store.set_focused(false);
                                            });
                                            crate::toast::hotkey::clear_prev_focus_element(
                                                tid_check.as_deref(),
                                            );
                                        }
                                    });
                                }
                            }
                        }
                    }
                    CaptureEventKind::Click { .. } => {}
                }
            };

            if let Some(rt) = runtime_weak.as_ref().and_then(|w| w.upgrade()) {
                rt.in_scope(dioxus::core::ScopeId::ROOT, handle);
            } else if runtime_weak.is_none() {
                handle();
            }
        })
        .unwrap_or_else(|_| WatcherGuard::noop())
    };

    let visibility_guard = {
        let runtime_for_vis = runtime_weak.clone();
        observe_visibility_change(move |visibility| {
            let visible = visibility.is_visible();
            let run = || {
                for (_, store_sig) in all_toast_store_signals() {
                    let Ok(should_pause) = store_sig
                        .try_peek()
                        .map(|s| s.config.pause_when_page_is_hidden)
                    else {
                        continue;
                    };
                    crate::toast::hotkey::apply_visibility_change_for_store(
                        store_sig,
                        visible,
                        should_pause,
                    );
                }
            };

            if let Some(rt) = runtime_for_vis.as_ref().and_then(|w| w.upgrade()) {
                rt.in_scope(dioxus::core::ScopeId::ROOT, run);
            } else if runtime_for_vis.is_none() {
                run();
            }
        })
        .unwrap_or_else(|_| WatcherGuard::noop())
    };

    let window_blur_guard = {
        let runtime_for_blur = runtime_weak.clone();
        observe_window_blur(move || {
            let run = || {
                for (_, mut store_sig) in all_toast_store_signals() {
                    let _ = store_sig
                        .try_write()
                        .map(|mut s| s.set_window_focused(false));
                }
            };
            if let Some(rt) = runtime_for_blur.as_ref().and_then(|w| w.upgrade()) {
                rt.in_scope(dioxus::core::ScopeId::ROOT, run);
            } else if runtime_for_blur.is_none() {
                run();
            }
        })
        .unwrap_or_else(|_| WatcherGuard::noop())
    };

    let window_focus_guard = {
        let runtime_for_focus = runtime_weak.clone();
        observe_window_focus(move || {
            let run = || {
                for (_, mut store_sig) in all_toast_store_signals() {
                    let _ = store_sig
                        .try_write()
                        .map(|mut s| s.set_window_focused(true));
                }
            };
            if let Some(rt) = runtime_for_focus.as_ref().and_then(|w| w.upgrade()) {
                rt.in_scope(dioxus::core::ScopeId::ROOT, run);
            } else if runtime_for_focus.is_none() {
                run();
            }
        })
        .unwrap_or_else(|_| WatcherGuard::noop())
    };

    Some(WatcherGuard::with_cleanup(
        "toast_browser_monitor",
        0,
        None,
        move || {
            let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                capture_guard.stop();
                visibility_guard.stop();
                window_blur_guard.stop();
                window_focus_guard.stop();
            }));
        },
    ))
}

pub(crate) fn current_toast_timer_seq() -> u64 {
    TOAST_TIMER_NOTIFY
        .try_with(|cell| cell.borrow().seq)
        .unwrap_or(0)
}

pub(crate) fn notify_toast_timers() {
    let wakers: Vec<std::task::Waker> = TOAST_TIMER_NOTIFY
        .try_with(|cell| {
            if let Ok(mut state) = cell.try_borrow_mut() {
                state.seq = state.seq.wrapping_add(1);
                std::mem::take(&mut state.wakers).into_values().collect()
            } else {
                Vec::new()
            }
        })
        .unwrap_or_default();
    for waker in wakers {
        waker.wake();
    }
}

pub(crate) struct ToastTimerChangeFuture {
    seen_seq: u64,
    waiter_id: Option<u64>,
}

pub(crate) fn wait_toast_timer_change(seen_seq: u64) -> ToastTimerChangeFuture {
    ToastTimerChangeFuture {
        seen_seq,
        waiter_id: None,
    }
}

impl std::future::Future for ToastTimerChangeFuture {
    type Output = u64;

    fn poll(
        mut self: std::pin::Pin<&mut Self>,
        cx: &mut std::task::Context<'_>,
    ) -> std::task::Poll<Self::Output> {
        let this = self.as_mut().get_mut();
        TOAST_TIMER_NOTIFY
            .try_with(|cell| {
                let mut state = cell.borrow_mut();
                if state.seq != this.seen_seq {
                    if let Some(id) = this.waiter_id.take() {
                        state.wakers.remove(&id);
                    }
                    std::task::Poll::Ready(state.seq)
                } else {
                    let id = *this.waiter_id.get_or_insert_with(|| {
                        state.next_waiter_id = state.next_waiter_id.wrapping_add(1);
                        state.next_waiter_id
                    });
                    match state.wakers.get_mut(&id) {
                        Some(existing) => existing.clone_from(cx.waker()),
                        None => {
                            state.wakers.insert(id, cx.waker().clone());
                        }
                    }
                    std::task::Poll::Pending
                }
            })
            .unwrap_or(std::task::Poll::Ready(this.seen_seq))
    }
}

impl Drop for ToastTimerChangeFuture {
    fn drop(&mut self) {
        if let Some(id) = self.waiter_id.take() {
            let _ = TOAST_TIMER_NOTIFY.try_with(|cell| {
                if let Ok(mut state) = cell.try_borrow_mut() {
                    state.wakers.remove(&id);
                }
            });
        }
    }
}

/// Reactive runtime handle for observing and managing toast notifications.
#[derive(Clone, Copy, Debug, Default)]
pub struct ToastRuntime;

impl ToastRuntime {
    pub fn store(&self) -> &'static GlobalSignal<ToastStore> {
        &TOAST_STORE
    }

    pub fn toasts(&self) -> Vec<ToastItem> {
        TOAST_STORE
            .read()
            .toasts
            .iter()
            .cloned()
            .map(ToastItem::from)
            .collect()
    }

    pub fn is_paused(&self) -> bool {
        TOAST_STORE.read().paused
    }

    pub fn pause_all(&self) {
        TOAST_STORE.write().pause_all();
    }

    pub fn resume_all(&self) {
        TOAST_STORE.write().resume_all();
    }

    pub fn dismiss(&self, id: Option<ToastId>) {
        toast::dismiss(id);
    }

    pub fn dismiss_toast(&self, id: ToastId) {
        toast::dismiss(Some(id));
    }

    pub fn handle_swipe_action(&self, action: crate::toast::gesture::SwipeAction) {
        match action {
            crate::toast::gesture::SwipeAction::Dismiss(id) => {
                toast::dismiss(Some(ToastId(id)));
            }
            crate::toast::gesture::SwipeAction::SnapBack
            | crate::toast::gesture::SwipeAction::Update { .. } => {}
        }
    }
}

/// Returns current monotonic timestamp in milliseconds across Web and Native hosts.
pub fn toast_now_ms() -> f64 {
    oxidase::time::monotonic_now_ms()
}

/// Registers a mounted `ToastViewport` ID in the ref-counted `TOAST_WATCHER` set,
/// starting the shared global hotkey/visibility/window-focus watcher if not already active.
pub fn ensure_toast_watcher(viewport_id: &str) {
    ensure_toast_watcher_for(viewport_id, None, None);
}

pub(crate) fn ensure_toast_watcher_for(
    viewport_id: &str,
    toaster_id: Option<&str>,
    position: Option<ToastPosition>,
) {
    if dioxus::core::Runtime::try_current().is_none() {
        return;
    }

    let normalized_tid = normalize_toaster_id(toaster_id);

    TOAST_WATCHER.with(|slot| {
        let mut state = slot.borrow_mut();
        state.mounted_viewports.insert(viewport_id.to_string());
        state.viewport_meta.insert(
            viewport_id.to_string(),
            ViewportRegistration {
                toaster_id: normalized_tid,
                position,
            },
        );
        if state.guard.is_none() {
            state.guard = start_multi_viewport_toast_monitor();
        }
    });
}

/// Unregisters a `ToastViewport` ID from the ref-counted `TOAST_WATCHER` set.
///
/// Only tears down the global hotkey/visibility/window-focus watcher once the last mounted
/// viewport unmounts.
pub fn release_toast_watcher(viewport_id: &str) {
    let _ = TOAST_WATCHER.try_with(|slot| {
        if let Ok(mut state) = slot.try_borrow_mut() {
            state.mounted_viewports.remove(viewport_id);
            state.viewport_meta.remove(viewport_id);
            if state.mounted_viewports.is_empty()
                && let Some(watcher) = state.guard.take()
            {
                watcher.stop();
            }
        }
    });
}

/// Returns a snapshot of currently registered `ToastViewport` IDs tracked by `TOAST_WATCHER`.
pub fn mounted_toast_viewport_ids() -> BTreeSet<String> {
    TOAST_WATCHER
        .try_with(|slot| slot.borrow().mounted_viewports.clone())
        .unwrap_or_default()
}

/// Returns whether the global toast hotkey/visibility/window-focus watcher is currently active.
pub fn is_toast_watcher_active() -> bool {
    TOAST_WATCHER
        .try_with(|slot| slot.borrow().guard.is_some())
        .unwrap_or(false)
}

pub(crate) fn is_viewport_id_mounted(viewport_id: &str) -> bool {
    TOAST_WATCHER
        .try_with(|slot| slot.borrow().mounted_viewports.contains(viewport_id))
        .unwrap_or(false)
}

pub(crate) fn mounted_viewports_for_toaster(toaster_id: Option<&str>) -> Vec<String> {
    let target = normalize_toaster_id(toaster_id);
    TOAST_WATCHER
        .try_with(|slot| {
            let state = slot.borrow();
            state
                .mounted_viewports
                .iter()
                .filter(|vp_id| {
                    state
                        .viewport_meta
                        .get(*vp_id)
                        .map(|reg| reg.toaster_id == target)
                        .unwrap_or(target.is_none())
                })
                .cloned()
                .collect()
        })
        .unwrap_or_default()
}

pub(crate) fn has_mounted_viewport_for_toaster(toaster_id: Option<&str>) -> bool {
    !mounted_viewports_for_toaster(toaster_id).is_empty()
}

pub(crate) fn default_fallback_viewport_id(toaster_id: Option<&str>) -> String {
    if let Some(vp) = mounted_viewports_for_toaster(toaster_id).into_iter().next() {
        return vp;
    }
    match normalize_toaster_id(toaster_id) {
        Some(tid) => format!("monoxus-toast-viewport-{tid}"),
        None => "monoxus-toast-viewport".to_string(),
    }
}

/// Reactive hook subscribing to toast notifications and ensuring the viewport monitor is bound.
pub fn use_toast_runtime() -> ToastRuntime {
    ensure_toast_watcher("monoxus-toast-viewport");
    ToastRuntime
}

/// Reactive hook returning a [`ScopedToaster`] handle bound to `toaster_id`.
pub fn use_toast_runtime_for(toaster_id: Option<&str>) -> ScopedToaster {
    let normalized = normalize_toaster_id(toaster_id);
    if normalized.is_none() {
        ensure_toast_watcher("monoxus-toast-viewport");
    }
    ScopedToaster {
        toaster_id: normalized,
    }
}

/// Resets the active toast watcher handle and clears all mounted viewport registrations,
/// disconnecting global browser listeners.
pub fn reset_toast_watcher() {
    let _ = TOAST_WATCHER.try_with(|slot| {
        if let Ok(mut state) = slot.try_borrow_mut() {
            state.mounted_viewports.clear();
            state.viewport_meta.clear();
            if let Some(watcher) = state.guard.take() {
                watcher.stop();
            }
        }
    });
}

/// First-class imperative & reactive toast queue manager (Base UI `ToastManager` parity).
///
/// Created via [`create_toast_manager`] for external/module-level dispatch (bound into a
/// `<ToastProvider toast_manager: manager>`) or resolved from enclosing context via
/// [`use_toast_manager`].
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ToastManager {
    toaster_id: Option<String>,
}

/// Allocates a new isolated [`ToastManager`] backed by a unique atomic ID in
/// `NamedToastStoreRegistry`.
#[must_use]
pub fn create_toast_manager() -> ToastManager {
    let id = next_toast_manager_id();
    ToastManager {
        toaster_id: Some(format!("{MANAGER_STORE_PREFIX}{id}")),
    }
}

/// Reactive hook returning a [`ToastManager`] bound to the enclosing [`crate::toast::ToastProvider`]
/// store (`toast_manager` -> `toaster_id` -> provider-local isolated store), or falling back to
/// [`ToastManager::global`] when called outside a `ToastProvider`.
#[must_use]
pub fn use_toast_manager() -> ToastManager {
    if let Some(provider_ctx) =
        try_use_context::<crate::toast::components::provider::ToastProviderContext>()
    {
        return ToastManager {
            toaster_id: provider_ctx.toaster_id.read().clone(),
        };
    }
    if let Some(vp_ctx) =
        try_use_context::<crate::toast::components::viewport::ToastViewportContext>()
    {
        return ToastManager {
            toaster_id: vp_ctx.toaster_id.read().clone(),
        };
    }
    ToastManager::global()
}

impl ToastManager {
    /// Returns a [`ToastManager`] bound to the default global [`TOAST_STORE`].
    #[must_use]
    pub const fn global() -> Self {
        Self { toaster_id: None }
    }

    /// Returns a [`ToastManager`] bound to an explicit named `toaster_id` store.
    #[must_use]
    pub fn for_toaster(toaster_id: impl Into<String>) -> Self {
        Self {
            toaster_id: normalize_toaster_id(Some(&toaster_id.into())),
        }
    }

    /// Returns the isolation store identifier bound to this manager (`None` = global `TOAST_STORE`).
    #[inline]
    pub fn toaster_id(&self) -> Option<&str> {
        self.toaster_id.as_deref()
    }

    fn bind_options(&self, options: Option<ToastOptions>) -> Option<ToastOptions> {
        bind_toaster_options(self.toaster_id.as_deref(), options)
    }

    /// Returns the reactive [`Signal<ToastStore>`] backing this manager.
    pub fn store_signal(&self) -> Signal<ToastStore> {
        toast_store_signal(self.toaster_id.as_deref())
    }

    /// Returns a reactive snapshot of queued toasts in this manager's store.
    pub fn toasts(&self) -> Vec<ToastItem> {
        self.store_signal()
            .read()
            .toasts
            .iter()
            .cloned()
            .map(ToastItem::from)
            .collect()
    }

    /// Dispatches a default toast notification.
    pub fn add(&self, title: impl Into<String>, options: Option<ToastOptions>) -> ToastId {
        toast::show(title, self.bind_options(options))
    }

    /// Alias for [`Self::add`].
    pub fn show(&self, title: impl Into<String>, options: Option<ToastOptions>) -> ToastId {
        self.add(title, options)
    }

    /// Dispatches a default informational toast notification.
    pub fn message(&self, title: impl Into<String>, options: Option<ToastOptions>) -> ToastId {
        toast::message(title, self.bind_options(options))
    }

    /// Dispatches a success toast notification.
    pub fn success(&self, title: impl Into<String>, options: Option<ToastOptions>) -> ToastId {
        toast::success(title, self.bind_options(options))
    }

    /// Dispatches an informational toast notification.
    pub fn info(&self, title: impl Into<String>, options: Option<ToastOptions>) -> ToastId {
        toast::info(title, self.bind_options(options))
    }

    /// Dispatches a warning toast notification.
    pub fn warning(&self, title: impl Into<String>, options: Option<ToastOptions>) -> ToastId {
        toast::warning(title, self.bind_options(options))
    }

    /// Dispatches an error toast notification.
    pub fn error(&self, title: impl Into<String>, options: Option<ToastOptions>) -> ToastId {
        toast::error(title, self.bind_options(options))
    }

    /// Dispatches a persistent loading toast notification.
    pub fn loading(&self, title: impl Into<String>, options: Option<ToastOptions>) -> ToastId {
        toast::loading(title, self.bind_options(options))
    }

    /// Dispatches a custom-rendered toast notification.
    pub fn custom(
        &self,
        renderer: impl Fn(ToastId) -> Element + 'static,
        options: Option<ToastOptions>,
    ) -> ToastId {
        toast::custom(renderer, self.bind_options(options))
    }

    /// Dismisses an active toast by ID, or all active toasts when `None`.
    pub fn close(&self, id: Option<ToastId>) {
        toast::dismiss_for_toaster(self.toaster_id.as_deref(), id);
    }

    /// Alias for [`Self::close`].
    pub fn dismiss(&self, id: Option<ToastId>) {
        self.close(id);
    }

    /// Updates an existing active toast in place. Strict no-op for missing or `Dismissing` toasts.
    pub fn update(&self, id: ToastId, mut patch: ToastUpdate) -> bool {
        patch.toaster_id = self.toaster_id.clone();
        toast::update(id, patch)
    }

    /// Updates an existing active toast using a closure receiving the current [`ToastItem`].
    ///
    /// Strict no-op (never invokes `updater`) when the toast is missing or `Dismissing`.
    pub fn update_with<F: FnOnce(&ToastItem) -> ToastUpdate>(
        &self,
        id: ToastId,
        updater: F,
    ) -> bool {
        toast::update_with_for_toaster(self.toaster_id.as_deref(), id, updater)
    }

    /// Tracks an asynchronous future with full Base UI [`ToastPromiseState`] option patches.
    ///
    /// - Initial state always sets `ToastType::Loading`.
    /// - Plain `&str` / `String` values map to `description`.
    /// - Resolved `success`/`error` state passes explicit `timeout` (or store default duration),
    ///   never inheriting `loading`'s timeout.
    /// - Dismissing a pending promise toast before completion prevents resolution from reopening it.
    pub async fn promise_options<T, E, F, L, S, R, ErrFn, ErrR>(
        &self,
        future: F,
        loading: L,
        success: S,
        error: ErrFn,
    ) -> Result<T, E>
    where
        F: std::future::Future<Output = Result<T, E>>,
        L: Into<ToastPromiseState>,
        S: FnOnce(&T) -> R,
        R: Into<ToastPromiseState>,
        ErrFn: FnOnce(&E) -> ErrR,
        ErrR: Into<ToastPromiseState>,
    {
        toast::promise_options_for_toaster(
            self.toaster_id.as_deref(),
            future,
            loading,
            success,
            error,
        )
        .await
    }

    /// Tracks an asynchronous future with custom [`ToastOptions`].
    pub async fn promise_with_options<T, E, F, S, ErrMsg>(
        &self,
        future: F,
        loading_msg: impl Into<String>,
        success_fn: S,
        error_fn: ErrMsg,
        options: Option<ToastOptions>,
    ) -> Result<T, E>
    where
        F: std::future::Future<Output = Result<T, E>>,
        S: FnOnce(&T) -> String,
        ErrMsg: FnOnce(&E) -> String,
    {
        toast::promise_with_options(
            future,
            loading_msg,
            success_fn,
            error_fn,
            self.bind_options(options),
        )
        .await
    }

    /// Tracks an asynchronous future with default options.
    pub async fn promise<T, E, F, S, ErrMsg>(
        &self,
        future: F,
        loading_msg: impl Into<String>,
        success_fn: S,
        error_fn: ErrMsg,
    ) -> Result<T, E>
    where
        F: std::future::Future<Output = Result<T, E>>,
        S: FnOnce(&T) -> String,
        ErrMsg: FnOnce(&E) -> String,
    {
        self.promise_with_options(future, loading_msg, success_fn, error_fn, None)
            .await
    }

    pub fn is_paused(&self) -> bool {
        self.store_signal().read().paused
    }

    pub fn pause_all(&self) {
        self.store_signal().write().pause_all();
    }

    pub fn resume_all(&self) {
        self.store_signal().write().resume_all();
    }

    pub fn set_position(&self, position: ToastPosition) {
        toast::set_position_for_toaster(self.toaster_id.as_deref(), position);
    }

    pub fn configure<F: FnOnce(&mut ToastConfig)>(&self, updater: F) {
        toast::configure_for_toaster(self.toaster_id.as_deref(), updater);
    }
}

/// Scoped imperative handle routing all toast operations to a specific `toaster_id` store
/// (or the default global store when `toaster_id` is `None`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ScopedToaster {
    toaster_id: Option<String>,
}

impl ScopedToaster {
    pub fn new(toaster_id: Option<String>) -> Self {
        Self {
            toaster_id: normalize_toaster_id(toaster_id.as_deref()),
        }
    }

    #[inline]
    pub fn toaster_id(&self) -> Option<&str> {
        self.toaster_id.as_deref()
    }

    /// Converts this scoped handle into a [`ToastManager`].
    #[must_use]
    pub fn manager(&self) -> ToastManager {
        ToastManager {
            toaster_id: self.toaster_id.clone(),
        }
    }

    fn bind_options(&self, options: Option<ToastOptions>) -> Option<ToastOptions> {
        bind_toaster_options(self.toaster_id.as_deref(), options)
    }

    pub fn store_signal(&self) -> Signal<ToastStore> {
        toast_store_signal(self.toaster_id.as_deref())
    }

    pub fn toasts(&self) -> Vec<ToastItem> {
        self.store_signal()
            .read()
            .toasts
            .iter()
            .cloned()
            .map(ToastItem::from)
            .collect()
    }

    pub fn is_paused(&self) -> bool {
        self.store_signal().read().paused
    }

    pub fn pause_all(&self) {
        self.store_signal().write().pause_all();
    }

    pub fn resume_all(&self) {
        self.store_signal().write().resume_all();
    }

    pub fn show(&self, title: impl Into<String>, options: Option<ToastOptions>) -> ToastId {
        toast::show(title, self.bind_options(options))
    }

    pub fn message(&self, title: impl Into<String>, options: Option<ToastOptions>) -> ToastId {
        toast::message(title, self.bind_options(options))
    }

    pub fn success(&self, title: impl Into<String>, options: Option<ToastOptions>) -> ToastId {
        toast::success(title, self.bind_options(options))
    }

    pub fn info(&self, title: impl Into<String>, options: Option<ToastOptions>) -> ToastId {
        toast::info(title, self.bind_options(options))
    }

    pub fn warning(&self, title: impl Into<String>, options: Option<ToastOptions>) -> ToastId {
        toast::warning(title, self.bind_options(options))
    }

    pub fn error(&self, title: impl Into<String>, options: Option<ToastOptions>) -> ToastId {
        toast::error(title, self.bind_options(options))
    }

    pub fn loading(&self, title: impl Into<String>, options: Option<ToastOptions>) -> ToastId {
        toast::loading(title, self.bind_options(options))
    }

    pub fn custom(
        &self,
        renderer: impl Fn(ToastId) -> Element + 'static,
        options: Option<ToastOptions>,
    ) -> ToastId {
        toast::custom(renderer, self.bind_options(options))
    }

    pub fn update(&self, id: ToastId, mut patch: ToastUpdate) -> bool {
        patch.toaster_id = self.toaster_id.clone();
        toast::update(id, patch)
    }

    pub fn update_with<F: FnOnce(&ToastItem) -> ToastUpdate>(
        &self,
        id: ToastId,
        updater: F,
    ) -> bool {
        toast::update_with_for_toaster(self.toaster_id.as_deref(), id, updater)
    }

    pub fn dismiss(&self, id: Option<ToastId>) {
        toast::dismiss_for_toaster(self.toaster_id.as_deref(), id);
    }

    pub async fn promise_options<T, E, F, L, S, R, ErrFn, ErrR>(
        &self,
        future: F,
        loading: L,
        success: S,
        error: ErrFn,
    ) -> Result<T, E>
    where
        F: std::future::Future<Output = Result<T, E>>,
        L: Into<ToastPromiseState>,
        S: FnOnce(&T) -> R,
        R: Into<ToastPromiseState>,
        ErrFn: FnOnce(&E) -> ErrR,
        ErrR: Into<ToastPromiseState>,
    {
        toast::promise_options_for_toaster(
            self.toaster_id.as_deref(),
            future,
            loading,
            success,
            error,
        )
        .await
    }

    pub async fn promise_with_options<T, E, F, S, ErrMsg>(
        &self,
        future: F,
        loading_msg: impl Into<String>,
        success_fn: S,
        error_fn: ErrMsg,
        options: Option<ToastOptions>,
    ) -> Result<T, E>
    where
        F: std::future::Future<Output = Result<T, E>>,
        S: FnOnce(&T) -> String,
        ErrMsg: FnOnce(&E) -> String,
    {
        toast::promise_with_options(
            future,
            loading_msg,
            success_fn,
            error_fn,
            self.bind_options(options),
        )
        .await
    }

    pub async fn promise<T, E, F, S, ErrMsg>(
        &self,
        future: F,
        loading_msg: impl Into<String>,
        success_fn: S,
        error_fn: ErrMsg,
    ) -> Result<T, E>
    where
        F: std::future::Future<Output = Result<T, E>>,
        S: FnOnce(&T) -> String,
        ErrMsg: FnOnce(&E) -> String,
    {
        self.promise_with_options(future, loading_msg, success_fn, error_fn, None)
            .await
    }

    pub fn set_position(&self, position: ToastPosition) {
        toast::set_position_for_toaster(self.toaster_id.as_deref(), position);
    }

    pub fn configure<F: FnOnce(&mut ToastConfig)>(&self, updater: F) {
        toast::configure_for_toaster(self.toaster_id.as_deref(), updater);
    }
}

/// Imperative toast dispatch API.
pub mod toast {
    use super::*;

    async fn wait_for_unmount_delay() {
        #[cfg(target_arch = "wasm32")]
        let unmount_delay = Duration::from_millis(600);
        #[cfg(not(target_arch = "wasm32"))]
        let unmount_delay = TIME_BEFORE_UNMOUNT;

        if oxidase::frame::is_host_driven() {
            clock_delay(dom_host(), unmount_delay).await;
            return;
        }

        let mut delay = Box::pin(clock_delay(dom_host(), unmount_delay));
        let mut accumulated = Duration::ZERO;
        while accumulated < unmount_delay {
            match futures_util::future::select(
                Box::pin(oxidase::frame::next_frame()),
                delay.as_mut(),
            )
            .await
            {
                futures_util::future::Either::Left((frame, _)) => {
                    accumulated = accumulated.saturating_add(frame.delta);
                }
                futures_util::future::Either::Right(((), _)) => {
                    break;
                }
            }
        }
    }

    fn dispatch_typed(
        toast_type: ToastType,
        title: impl Into<String>,
        options: Option<ToastOptions>,
    ) -> ToastId {
        let options = options.unwrap_or_default();
        let toaster_id = normalize_toaster_id(options.toaster_id.as_deref());
        let mut store_sig = toast_store_signal(toaster_id.as_deref());
        let mut store = store_sig.write();
        let duration = options.duration.unwrap_or(store.config.duration);
        let id_hint = options.id.unwrap_or(ToastId(0));
        let item = ToastItem::new(id_hint, toast_type, title, duration, options);
        let outcome = store.add_toast_detailed(item);
        let id = outcome.id;
        let generation = outcome.generation;
        let has_timer = store
            .toasts
            .iter()
            .find(|t| t.id == id)
            .is_some_and(|t| t.has_timer());
        drop(store);

        // FM-T1: Only arm a countdown timer when `has_timer()` is true
        // (`toast_type != Loading && duration > Duration::ZERO`).
        if has_timer {
            spawn_toast_timer(toaster_id, id, generation);
        }

        id
    }

    enum TimerPollStep {
        Exit,
        WaitPaused,
        Expire,
        WaitRemaining(Duration),
    }

    fn inspect_toast_timer(
        toaster_id: Option<&str>,
        id: ToastId,
        generation: u64,
    ) -> TimerPollStep {
        let Some(store_sig) = try_toast_store_signal(toaster_id) else {
            return TimerPollStep::Exit;
        };
        let Ok(store) = store_sig.try_peek() else {
            return TimerPollStep::Exit;
        };
        let Some(item) = store.toasts.iter().find(|t| t.id == id) else {
            return TimerPollStep::Exit;
        };
        // FM-T1: `Duration::ZERO` and `ToastType::Loading` return `has_timer() == false` -> exit.
        if item.generation != generation || !item.has_timer() {
            return TimerPollStep::Exit;
        }
        if store.paused {
            return TimerPollStep::WaitPaused;
        }
        let now = ToastInstant::now();
        let elapsed = now.saturating_duration_since(item.last_started_at);
        let rem = item.remaining_duration.saturating_sub(elapsed);
        if rem.is_zero() {
            TimerPollStep::Expire
        } else {
            TimerPollStep::WaitRemaining(rem)
        }
    }

    fn expire_in_store(
        store: &mut ToastStore,
        id: ToastId,
    ) -> (bool, Option<Callback<()>>) {
        let (_, on_dismiss_cb) = store.dismiss_toast_collecting(id);
        let emptied = !store.has_active_toasts();
        if emptied {
            store.clear_interaction_if_queue_empty();
        }
        (emptied, on_dismiss_cb)
    }

    fn finalize_expired_toast(
        toaster_id: Option<String>,
        id: ToastId,
        generation: u64,
        emptied: bool,
        spawn_epoch: u64,
    ) {
        if emptied {
            let fallback_vp = default_fallback_viewport_id(toaster_id.as_deref());
            crate::toast::hotkey::handle_post_dismiss_focus_for_toaster(
                toaster_id.as_deref(),
                Some(id),
                &fallback_vp,
            );
        }
        spawn_root_task(async move {
            wait_for_unmount_delay().await;
            if current_timer_epoch(toaster_id.as_deref()) != spawn_epoch {
                return;
            }
            let removed = try_toast_store_signal(toaster_id.as_deref())
                .and_then(|mut sig| {
                    sig.try_write()
                        .ok()
                        .and_then(|mut s| s.remove_toast_if_dismissing_generation(id, generation))
                });
            fire_on_remove_if_needed(&removed);
        });
    }

    enum ExpireAttempt {
        Expired,
        Retry,
        Abort,
    }

    fn try_expire_toast(
        toaster_id: Option<&str>,
        id: ToastId,
        generation: u64,
        spawn_epoch: u64,
    ) -> ExpireAttempt {
        if current_timer_epoch(toaster_id) != spawn_epoch {
            return ExpireAttempt::Abort;
        }
        let Some(mut store_sig) = try_toast_store_signal(toaster_id) else {
            return ExpireAttempt::Abort;
        };
        let Ok(mut store) = store_sig.try_write() else {
            return ExpireAttempt::Abort;
        };
        if store.paused {
            return ExpireAttempt::Retry;
        }
        let now = ToastInstant::now();
        let Some(item) = store.toasts.iter_mut().find(|t| t.id == id) else {
            return ExpireAttempt::Abort;
        };
        if item.generation != generation || !item.has_timer() {
            return ExpireAttempt::Abort;
        }
        let elapsed = now.saturating_duration_since(item.last_started_at);
        let remaining_duration = item.remaining_duration.saturating_sub(elapsed);
        if !remaining_duration.is_zero() {
            return ExpireAttempt::Retry;
        }
        item.remaining_duration = Duration::ZERO;
        item.last_started_at = now;
        let auto_close_cb = item.meta.on_auto_close;
        let (emptied, on_dismiss_cb) = expire_in_store(&mut store, id);
        drop(store);

        if let Some(cb) = auto_close_cb {
            cb.call(());
        }
        if let Some(cb) = on_dismiss_cb {
            cb.call(());
        }
        finalize_expired_toast(
            normalize_toaster_id(toaster_id),
            id,
            generation,
            emptied,
            spawn_epoch,
        );
        ExpireAttempt::Expired
    }

    fn spawn_toast_timer(toaster_id: Option<String>, id: ToastId, generation: u64) {
        let spawn_epoch = current_timer_epoch(toaster_id.as_deref());
        spawn_root_task(async move {
            loop {
                if current_timer_epoch(toaster_id.as_deref()) != spawn_epoch {
                    break;
                }
                let seen_seq = current_toast_timer_seq();
                let step = inspect_toast_timer(toaster_id.as_deref(), id, generation);

                if oxidase::frame::is_host_driven() {
                    match step {
                        TimerPollStep::Exit => break,
                        TimerPollStep::WaitPaused => {
                            wait_toast_timer_change(seen_seq).await;
                            if current_timer_epoch(toaster_id.as_deref()) != spawn_epoch {
                                break;
                            }
                        }
                        TimerPollStep::Expire => {
                            match try_expire_toast(
                                toaster_id.as_deref(),
                                id,
                                generation,
                                spawn_epoch,
                            ) {
                                ExpireAttempt::Expired | ExpireAttempt::Abort => break,
                                ExpireAttempt::Retry => continue,
                            }
                        }
                        TimerPollStep::WaitRemaining(rem) => {
                            futures_util::future::select(
                                Box::pin(clock_delay(dom_host(), rem)),
                                Box::pin(wait_toast_timer_change(seen_seq)),
                            )
                            .await;
                            if current_timer_epoch(toaster_id.as_deref()) != spawn_epoch {
                                break;
                            }
                        }
                    }
                } else {
                    match step {
                        TimerPollStep::Exit => break,
                        TimerPollStep::WaitPaused => {
                            futures_util::future::select(
                                Box::pin(oxidase::frame::next_frame()),
                                Box::pin(wait_toast_timer_change(seen_seq)),
                            )
                            .await;
                            if current_timer_epoch(toaster_id.as_deref()) != spawn_epoch {
                                break;
                            }
                        }
                        TimerPollStep::Expire => {
                            match try_expire_toast(
                                toaster_id.as_deref(),
                                id,
                                generation,
                                spawn_epoch,
                            ) {
                                ExpireAttempt::Expired | ExpireAttempt::Abort => break,
                                ExpireAttempt::Retry => continue,
                            }
                        }
                        TimerPollStep::WaitRemaining(rem) => {
                            let timer_or_change = futures_util::future::select(
                                Box::pin(clock_delay(dom_host(), rem)),
                                Box::pin(wait_toast_timer_change(seen_seq)),
                            );
                            match futures_util::future::select(
                                Box::pin(oxidase::frame::next_frame()),
                                timer_or_change,
                            )
                            .await
                            {
                                futures_util::future::Either::Left((frame, _)) => {
                                    if current_timer_epoch(toaster_id.as_deref()) != spawn_epoch {
                                        break;
                                    }
                                    let Some(mut store_sig) =
                                        try_toast_store_signal(toaster_id.as_deref())
                                    else {
                                        break;
                                    };
                                    let Ok(mut store) = store_sig.try_write() else {
                                        break;
                                    };
                                    if store.paused {
                                        continue;
                                    }
                                    let now = ToastInstant::now();
                                    let Some(item) = store.toasts.iter_mut().find(|t| t.id == id)
                                    else {
                                        break;
                                    };
                                    if item.generation != generation || !item.has_timer() {
                                        break;
                                    }
                                    item.last_started_at = now;
                                    item.remaining_duration =
                                        item.remaining_duration.saturating_sub(frame.delta);
                                    if item.remaining_duration.is_zero() {
                                        let auto_close_cb = item.meta.on_auto_close;
                                        let (emptied, on_dismiss_cb) =
                                            expire_in_store(&mut store, id);
                                        drop(store);
                                        if let Some(cb) = auto_close_cb {
                                            cb.call(());
                                        }
                                        if let Some(cb) = on_dismiss_cb {
                                            cb.call(());
                                        }
                                        finalize_expired_toast(
                                            toaster_id.clone(),
                                            id,
                                            generation,
                                            emptied,
                                            spawn_epoch,
                                        );
                                        break;
                                    }
                                }
                                futures_util::future::Either::Right(_) => {
                                    if current_timer_epoch(toaster_id.as_deref()) != spawn_epoch {
                                        break;
                                    }
                                    continue;
                                }
                            }
                        }
                    }
                }
            }
        });
    }

    /// Returns a scoped imperative handle routing all toast operations to `toaster_id`.
    pub fn for_toaster(toaster_id: impl Into<String>) -> ScopedToaster {
        ScopedToaster::new(Some(toaster_id.into()))
    }

    /// Dispatches a default toast notification (alias for [`message`]).
    pub fn show(title: impl Into<String>, options: Option<ToastOptions>) -> ToastId {
        dispatch_typed(ToastType::Default, title, options)
    }

    /// Dispatches a default informational toast notification.
    pub fn message(title: impl Into<String>, options: Option<ToastOptions>) -> ToastId {
        dispatch_typed(ToastType::Default, title, options)
    }

    /// Dispatches a success toast notification.
    pub fn success(title: impl Into<String>, options: Option<ToastOptions>) -> ToastId {
        dispatch_typed(ToastType::Success, title, options)
    }

    /// Dispatches an informational toast notification.
    pub fn info(title: impl Into<String>, options: Option<ToastOptions>) -> ToastId {
        dispatch_typed(ToastType::Info, title, options)
    }

    /// Dispatches a warning toast notification.
    pub fn warning(title: impl Into<String>, options: Option<ToastOptions>) -> ToastId {
        dispatch_typed(ToastType::Warning, title, options)
    }

    /// Dispatches an error toast notification.
    pub fn error(title: impl Into<String>, options: Option<ToastOptions>) -> ToastId {
        dispatch_typed(ToastType::Error, title, options)
    }

    /// Dispatches a persistent loading toast notification with infinite lifespan until updated.
    pub fn loading(title: impl Into<String>, options: Option<ToastOptions>) -> ToastId {
        dispatch_typed(ToastType::Loading, title, options)
    }

    /// Dispatches a custom-styled toast notification with arbitrary RSX rendering.
    pub fn custom(
        renderer: impl Fn(ToastId) -> Element + 'static,
        options: Option<ToastOptions>,
    ) -> ToastId {
        let mut opts = options.unwrap_or_default();
        opts.custom_renderer = Some(Rc::new(renderer));
        dispatch_typed(ToastType::Default, "", Some(opts))
    }

    /// Updates an existing active toast in place, incrementing `content_generation` and
    /// `update_key` and re-arming the auto-dismiss countdown timer when transitioning out of
    /// `ToastType::Loading` or supplying `duration`.
    ///
    /// Strict no-op when the toast is missing or `Dismissing`.
    pub fn update(id: ToastId, patch: ToastUpdate) -> bool {
        let toaster_id = normalize_toaster_id(patch.toaster_id.as_deref());
        let Some(mut store_sig) = try_toast_store_signal(toaster_id.as_deref()) else {
            return false;
        };
        let Ok(outcome) = store_sig.try_write().map(|mut s| s.update(id, patch)) else {
            return false;
        };
        if outcome.updated && outcome.should_arm_timer {
            spawn_toast_timer(toaster_id, id, outcome.generation);
        }
        outcome.updated
    }

    /// Updates an existing active toast using a closure receiving the previous [`ToastItem`].
    ///
    /// Never invokes `updater` when the target toast is missing or `Dismissing`.
    pub fn update_with_for_toaster<F: FnOnce(&ToastItem) -> ToastUpdate>(
        toaster_id: Option<&str>,
        id: ToastId,
        updater: F,
    ) -> bool {
        let normalized_tid = normalize_toaster_id(toaster_id);
        let Some(mut store_sig) = try_toast_store_signal(normalized_tid.as_deref()) else {
            return false;
        };
        let Ok(outcome) = store_sig
            .try_write()
            .map(|mut s| s.update_with(id, updater))
        else {
            return false;
        };
        if outcome.updated && outcome.should_arm_timer {
            spawn_toast_timer(normalized_tid, id, outcome.generation);
        }
        outcome.updated
    }

    /// Updates an existing active toast in the default global store using a closure.
    pub fn update_with<F: FnOnce(&ToastItem) -> ToastUpdate>(id: ToastId, updater: F) -> bool {
        update_with_for_toaster(None, id, updater)
    }

    /// Dismisses an active toast by ID (or all active toasts when `None`) in the specified toaster store.
    pub fn dismiss_for_toaster(toaster_id: Option<&str>, id: Option<ToastId>) {
        let normalized_tid = normalize_toaster_id(toaster_id);
        let fallback_vp = default_fallback_viewport_id(normalized_tid.as_deref());
        let Some(mut store_sig) = try_toast_store_signal(normalized_tid.as_deref()) else {
            return;
        };
        let Ok(mut store) = store_sig.try_write() else {
            return;
        };
        if let Some(target_id) = id {
            let generation = store
                .toasts
                .iter()
                .find(|t| t.id == target_id && t.phase == ToastPhase::Active)
                .map(|t| t.generation);
            if let Some(generation) = generation {
                let (dismissed, on_dismiss_cb) = store.dismiss_toast_collecting(target_id);
                if dismissed {
                    let emptied = !store.has_active_toasts();
                    if emptied {
                        store.clear_interaction_if_queue_empty();
                    }
                    drop(store);
                    if let Some(cb) = on_dismiss_cb {
                        cb.call(());
                    }
                    if emptied {
                        crate::toast::hotkey::handle_post_dismiss_focus_for_toaster(
                            normalized_tid.as_deref(),
                            id,
                            &fallback_vp,
                        );
                    }
                    spawn_root_task(async move {
                        wait_for_unmount_delay().await;
                        let removed = try_toast_store_signal(normalized_tid.as_deref())
                            .and_then(|mut sig| {
                                sig.try_write().ok().and_then(|mut s| {
                                    s.remove_toast_if_dismissing_generation(target_id, generation)
                                })
                            });
                        fire_on_remove_if_needed(&removed);
                    });
                }
            }
        } else {
            let active_targets: Vec<(ToastId, u64)> = store
                .toasts
                .iter()
                .filter(|t| t.phase == ToastPhase::Active)
                .map(|t| (t.id, t.generation))
                .collect();
            let callbacks = store.dismiss_all_collecting();
            let emptied = !store.has_active_toasts();
            if emptied {
                store.clear_interaction_if_queue_empty();
            }
            drop(store);
            for cb in callbacks {
                cb.call(());
            }
            if emptied {
                crate::toast::hotkey::handle_post_dismiss_focus_for_toaster(
                    normalized_tid.as_deref(),
                    None,
                    &fallback_vp,
                );
            }
            for (active_id, generation) in active_targets {
                let tid_task = normalized_tid.clone();
                spawn_root_task(async move {
                    wait_for_unmount_delay().await;
                    let removed = try_toast_store_signal(tid_task.as_deref()).and_then(|mut sig| {
                        sig.try_write().ok().and_then(|mut s| {
                            s.remove_toast_if_dismissing_generation(active_id, generation)
                        })
                    });
                    fire_on_remove_if_needed(&removed);
                });
            }
        }
    }

    /// Dismisses an active toast by ID, or all toasts if ID is omitted, in the default store.
    pub fn dismiss(id: Option<ToastId>) {
        dismiss_for_toaster(None, id);
    }

    /// Base UI `promise_options` tracking an asynchronous future on a target store.
    ///
    /// - Initial state always dispatches `ToastType::Loading`.
    /// - Plain strings map to `description` (`ToastPromiseState::from`).
    /// - Resolution explicitly sets `duration` to `resolved.timeout.unwrap_or(store_default_duration)`
    ///   so `loading`'s timeout is never inherited (`G-09`).
    /// - Dismissing the pending loading toast before completion prevents resolution from reopening it (`FM-T2`).
    pub async fn promise_options_for_toaster<T, E, F, L, S, R, ErrFn, ErrR>(
        toaster_id: Option<&str>,
        future: F,
        loading_state: L,
        success_fn: S,
        error_fn: ErrFn,
    ) -> Result<T, E>
    where
        F: std::future::Future<Output = Result<T, E>>,
        L: Into<ToastPromiseState>,
        S: FnOnce(&T) -> R,
        R: Into<ToastPromiseState>,
        ErrFn: FnOnce(&E) -> ErrR,
        ErrR: Into<ToastPromiseState>,
    {
        let normalized_tid = normalize_toaster_id(toaster_id);
        let default_duration = try_toast_store_signal(normalized_tid.as_deref())
            .and_then(|sig| sig.try_peek().ok().map(|s| s.config.duration))
            .unwrap_or_else(|| ToastConfig::default().duration);
        let (_, loading_title, loading_opts) = promise_state_to_options(
            loading_state.into(),
            normalized_tid.as_deref(),
            default_duration,
        );

        let id = dispatch_typed(ToastType::Loading, loading_title, Some(loading_opts));
        let outcome = future.await;

        let store_default_duration = try_toast_store_signal(normalized_tid.as_deref())
            .and_then(|sig| sig.try_peek().ok().map(|s| s.config.duration))
            .unwrap_or_else(|| ToastConfig::default().duration);

        let is_still_active = try_toast_store_signal(normalized_tid.as_deref()).is_some_and(|sig| {
            sig.try_peek().is_ok_and(|s| {
                s.toasts.iter().any(|t| {
                    t.id == id
                        && t.phase == ToastPhase::Active
                        && t.transition_status != ToastTransitionStatus::Ending
                })
            })
        });

        if !is_still_active {
            return outcome;
        }

        let (default_type, resolved): (ToastType, ToastPromiseState) = match &outcome {
            Ok(data) => (ToastType::Success, success_fn(data).into()),
            Err(err) => (ToastType::Error, error_fn(err).into()),
        };

        // Explicitly supply `duration` so `loading`'s timeout is NEVER inherited.
        let patch =
            promise_state_to_update(resolved, default_type, store_default_duration, normalized_tid);

        update(id, patch);
        outcome
    }

    /// Base UI `promise_options` targeting the default global store.
    pub async fn promise_options<T, E, F, L, S, R, ErrFn, ErrR>(
        future: F,
        loading_state: L,
        success_fn: S,
        error_fn: ErrFn,
    ) -> Result<T, E>
    where
        F: std::future::Future<Output = Result<T, E>>,
        L: Into<ToastPromiseState>,
        S: FnOnce(&T) -> R,
        R: Into<ToastPromiseState>,
        ErrFn: FnOnce(&E) -> ErrR,
        ErrR: Into<ToastPromiseState>,
    {
        promise_options_for_toaster(None, future, loading_state, success_fn, error_fn).await
    }

    /// Automatically tracks an asynchronous future with optional toast options,
    /// showing a loading notification and transitioning to success or error state upon completion,
    /// and resuming the auto-dismiss countdown lifecycle.
    pub async fn promise_with_options<T, E, F, S, ErrMsg>(
        future: F,
        loading_msg: impl Into<String>,
        success_fn: S,
        error_fn: ErrMsg,
        options: Option<ToastOptions>,
    ) -> Result<T, E>
    where
        F: std::future::Future<Output = Result<T, E>>,
        S: FnOnce(&T) -> String,
        ErrMsg: FnOnce(&E) -> String,
    {
        let toaster_id = options
            .as_ref()
            .and_then(|o| normalize_toaster_id(o.toaster_id.as_deref()));
        let explicit_duration = options.as_ref().and_then(|o| o.duration);
        let id = loading(loading_msg, options);
        let outcome = future.await;
        let (next_type, next_title) = match &outcome {
            Ok(data) => (ToastType::Success, success_fn(data)),
            Err(err) => (ToastType::Error, error_fn(err)),
        };

        let mut patch = ToastUpdate::new()
            .with_type(next_type)
            .with_title(next_title);
        if let Some(dur) = explicit_duration {
            patch = patch.with_duration(dur);
        }
        patch.toaster_id = toaster_id;
        update(id, patch);

        outcome
    }

    /// Automatically tracks an asynchronous future, showing a loading notification
    /// and transitioning to success or error state upon completion with default options.
    pub async fn promise<T, E, F, S, ErrMsg>(
        future: F,
        loading_msg: impl Into<String>,
        success_fn: S,
        error_fn: ErrMsg,
    ) -> Result<T, E>
    where
        F: std::future::Future<Output = Result<T, E>>,
        S: FnOnce(&T) -> String,
        ErrMsg: FnOnce(&E) -> String,
    {
        promise_with_options(future, loading_msg, success_fn, error_fn, None).await
    }

    /// Dynamically updates the default toast position for the specified toaster store.
    pub fn set_position_for_toaster(toaster_id: Option<&str>, position: ToastPosition) {
        let mut store_sig = toast_store_signal(toaster_id);
        store_sig.write().config.position = position;
    }

    /// Dynamically updates the global default toast position.
    pub fn set_position(position: ToastPosition) {
        set_position_for_toaster(None, position);
    }

    /// Dynamically updates toast configuration settings for the specified toaster store.
    pub fn configure_for_toaster<F: FnOnce(&mut ToastConfig)>(
        toaster_id: Option<&str>,
        updater: F,
    ) {
        let mut store_sig = toast_store_signal(toaster_id);
        let mut store = store_sig.write();
        updater(&mut store.config);
    }

    /// Dynamically updates global toast configuration settings.
    pub fn configure<F: FnOnce(&mut ToastConfig)>(updater: F) {
        configure_for_toaster(None, updater);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_browser_events() {
        assert_eq!(
            parse_toast_browser_event(r#"{"kind":"visibility","visible":true}"#).unwrap(),
            ToastBrowserEvent::Visibility { visible: true }
        );
        assert_eq!(
            parse_toast_browser_event(r#"{"kind":"visibility","visible":false}"#).unwrap(),
            ToastBrowserEvent::Visibility { visible: false }
        );
        assert_eq!(
            parse_toast_browser_event(r#"{"kind":"hotkey","key":"F6"}"#).unwrap(),
            ToastBrowserEvent::Hotkey {
                key: "F6".to_string()
            }
        );
        assert_eq!(
            parse_toast_browser_event(r#"{"kind":"hover","hovered":true}"#).unwrap(),
            ToastBrowserEvent::Hover { hovered: true }
        );
        assert_eq!(
            parse_toast_browser_event(r#"{"kind":"hover","hovered":false}"#).unwrap(),
            ToastBrowserEvent::Hover { hovered: false }
        );
        assert_eq!(
            parse_toast_browser_event(r#"{"kind":"focus","focused":true}"#).unwrap(),
            ToastBrowserEvent::Focus { focused: true }
        );
        assert_eq!(
            parse_toast_browser_event(r#"{"kind":"focus","focused":false}"#).unwrap(),
            ToastBrowserEvent::Focus { focused: false }
        );
        assert_eq!(
            parse_toast_browser_event(r#"{"kind":"swipe_active","swiping":true}"#).unwrap(),
            ToastBrowserEvent::SwipeActive { swiping: true }
        );
        assert_eq!(
            parse_toast_browser_event(r#"{"kind":"swipe_active","swiping":false}"#).unwrap(),
            ToastBrowserEvent::SwipeActive { swiping: false }
        );
        assert_eq!(
            parse_toast_browser_event(r#"{"kind":"swipe_dismiss","id":42}"#).unwrap(),
            ToastBrowserEvent::SwipeDismiss { id: 42 }
        );
        assert_eq!(
            parse_toast_browser_event(r#"{"kind":"stopped"}"#).unwrap(),
            ToastBrowserEvent::Stopped
        );
    }

    #[test]
    fn timer_notify_wakes_and_drop_removes_cancelled_waiter() {
        use std::future::Future;
        use std::pin::pin;
        use std::sync::Arc;
        use std::sync::atomic::{AtomicUsize, Ordering};
        use std::task::{Context, Poll, Wake, Waker};

        struct CountWaker(AtomicUsize);
        impl Wake for CountWaker {
            fn wake(self: Arc<Self>) {
                self.0.fetch_add(1, Ordering::SeqCst);
            }
            fn wake_by_ref(self: &Arc<Self>) {
                self.0.fetch_add(1, Ordering::SeqCst);
            }
        }

        let initial_seq = current_toast_timer_seq();
        let counter = Arc::new(CountWaker(AtomicUsize::new(0)));
        let waker = Waker::from(counter.clone());
        let mut cx = Context::from_waker(&waker);

        {
            let mut cancelled_fut = pin!(wait_toast_timer_change(initial_seq));
            assert_eq!(cancelled_fut.as_mut().poll(&mut cx), Poll::Pending);
            let waker_count = TOAST_TIMER_NOTIFY.with(|c| c.borrow().wakers.len());
            assert_eq!(waker_count, 1);
        }
        let after_drop_count = TOAST_TIMER_NOTIFY.with(|c| c.borrow().wakers.len());
        assert_eq!(
            after_drop_count, 0,
            "Dropping ToastTimerChangeFuture must remove registered waker"
        );

        let mut active_fut = pin!(wait_toast_timer_change(initial_seq));
        assert_eq!(active_fut.as_mut().poll(&mut cx), Poll::Pending);
        notify_toast_timers();
        assert_eq!(counter.0.load(Ordering::SeqCst), 1);
        assert_eq!(
            active_fut.as_mut().poll(&mut cx),
            Poll::Ready(initial_seq.wrapping_add(1))
        );
        assert_eq!(TOAST_TIMER_NOTIFY.with(|c| c.borrow().wakers.len()), 0);
    }
}
