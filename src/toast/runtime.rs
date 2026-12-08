use super::state::ToastStore;
use super::types::*;
use dioxus::prelude::*;
use serde::{Deserialize, Serialize};
use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};
use std::rc::Rc;
use std::time::Duration;

pub use oxidase::WatcherGuard;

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
    /// Hotkey pressed (e.g. "F8") navigating focus to the landmark viewport.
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

/// Launches the browser monitor for visibility change, focus tracking, `Escape` dismissal,
/// and landmark hotkey (`F8`) focus.
///
/// Uses `oxidase::dom::observer::{observe_capture_events, observe_visibility_change}` across
/// Web and Blitz Native substrates without custom JS files or target-conditional branches.
pub fn start_toast_browser_monitor(
    config: &ToastConfig,
    viewport_id: &str,
    on_event: impl FnMut(ToastBrowserEvent) + 'static,
) -> Option<WatcherGuard> {
    use oxidase::dom::observer::{
        CaptureEvent, CaptureEventKind, observe_capture_events, observe_visibility_change,
    };
    use std::rc::Rc;

    let runtime_weak = dioxus::core::Runtime::try_current().map(|rt| std::rc::Rc::downgrade(&rt));
    let vp_id = viewport_id.to_string();
    let fallback_hotkey = config.hotkey.clone();
    let fallback_pause = config.pause_when_page_is_hidden;

    let on_event_cell: Rc<RefCell<Box<dyn FnMut(ToastBrowserEvent)>>> =
        Rc::new(RefCell::new(Box::new(on_event)));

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
                            || crate::foundation::overlay::is_overlay_escape_consumed()
                            || !crate::foundation::overlay::active_overlay_layers_snapshot()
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
                                crate::foundation::overlay::mark_overlay_escape_consumed();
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
                                crate::foundation::overlay::mark_overlay_escape_consumed();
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
                        if let Ok(mut cb) = on_event_cell.try_borrow_mut() {
                            cb(ToastBrowserEvent::Focus { focused: false });
                        }
                    }
                }
                CaptureEventKind::PointerDown { .. } => {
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

    Some(WatcherGuard::with_cleanup(
        "toast_browser_monitor",
        0,
        None,
        move || {
            let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                capture_guard.stop();
                visibility_guard.stop();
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

/// Delay duration before evicted toast is removed from store to allow exit animations.
pub const TIME_BEFORE_UNMOUNT: Duration = Duration::from_millis(200);

/// Canonical global signal store powering imperative `toast::*` calls across the application
/// when no isolated `toaster_id` is specified.
pub static TOAST_STORE: GlobalSignal<ToastStore> = GlobalSignal::new(ToastStore::default);

/// Per-`VirtualDom` registry holding isolated named [`Signal<ToastStore>`] instances keyed by `toaster_id`.
#[derive(Clone, Default)]
struct NamedToastStoreRegistry(Rc<RefCell<BTreeMap<String, Signal<ToastStore>>>>);

fn named_toast_store_registry() -> Option<NamedToastStoreRegistry> {
    let rt = dioxus::core::Runtime::try_current()?;
    Some(rt.in_scope(dioxus::core::ScopeId::ROOT, || {
        try_consume_context::<NamedToastStoreRegistry>()
            .unwrap_or_else(|| provide_context(NamedToastStoreRegistry::default()))
    }))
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
        if let Some(&existing) = reg.0.borrow().get(&tid) {
            return existing;
        }
        let sig = if let Some(rt) = dioxus::core::Runtime::try_current() {
            rt.in_scope(dioxus::core::ScopeId::ROOT, || {
                Signal::new(ToastStore::with_toaster_id(tid.clone()))
            })
        } else {
            Signal::new(ToastStore::with_toaster_id(tid.clone()))
        };
        reg.0.borrow_mut().insert(tid, sig);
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
            for (tid, &sig) in reg.0.borrow().iter() {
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
                            if store_sig.peek().pointer_down_in_viewport {
                                store_sig.write().clear_viewport_pointer_press();
                            }
                        }

                        // 1. Landmark hotkey routing across mounted viewports.
                        let hotkey_target: Option<(String, ViewportRegistration, String)> =
                            if let Some((ref vp_id, ref reg)) = matched_vp {
                                let hotkey = toast_store_signal(reg.toaster_id.as_deref())
                                    .peek()
                                    .config
                                    .hotkey
                                    .clone();
                                if crate::toast::hotkey::matches_landmark_hotkey(&key, &hotkey) {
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
                                    let store_sig = toast_store_signal(reg.toaster_id.as_deref());
                                    let store = store_sig.peek();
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
                            if crate::foundation::overlay::is_overlay_escape_consumed()
                                || !crate::foundation::overlay::active_overlay_layers_snapshot()
                                    .is_empty()
                            {
                                return;
                            }

                            let tid = reg.toaster_id.as_deref();
                            let store_sig = toast_store_signal(tid);
                            let focused_toast_id = event
                                .path_ids
                                .iter()
                                .find_map(|id| parse_toast_dom_id_for_toaster(id, tid));

                            if let Some(target_toast_id) = focused_toast_id {
                                let can_dismiss = store_sig.peek().toasts.iter().any(|t| {
                                    t.id == target_toast_id
                                        && t.phase == ToastPhase::Active
                                        && t.meta.dismissible != Some(false)
                                        && t.toast_type != ToastType::Loading
                                });
                                if can_dismiss {
                                    crate::foundation::overlay::mark_overlay_escape_consumed();
                                    toast::dismiss_for_toaster(tid, Some(target_toast_id));
                                    crate::toast::hotkey::handle_post_dismiss_focus_for_toaster(
                                        tid,
                                        Some(target_toast_id),
                                        &vp_id,
                                    );
                                }
                            } else {
                                let front_dismissible = {
                                    let store = store_sig.peek();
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
                                };
                                if let Some(target_toast_id) = front_dismissible {
                                    crate::foundation::overlay::mark_overlay_escape_consumed();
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
                            let inside_this_store = matched_tid.as_ref() == Some(&store_tid);
                            let currently_focused = store_sig.peek().interaction_state.focused;
                            if !currently_focused && inside_this_store {
                                if store_sig.peek().has_active_toasts()
                                    && !store_sig.peek().pointer_down_in_viewport
                                {
                                    store_sig.write().set_focused(true);
                                }
                            } else if !inside_this_store && currently_focused {
                                let mut store = store_sig.write();
                                store.last_focused_element_id = None;
                                store.set_focused(false);
                            }
                        }
                    }
                    CaptureEventKind::PointerDown { .. } => {
                        let matched_tid: Option<Option<String>> =
                            matched_vp.as_ref().map(|(_, reg)| reg.toaster_id.clone());
                        for (store_tid, mut store_sig) in all_toast_store_signals() {
                            if matched_tid.as_ref() == Some(&store_tid) {
                                store_sig.write().begin_viewport_pointer_press();
                            } else {
                                if store_sig.peek().pointer_down_in_viewport {
                                    store_sig.write().clear_viewport_pointer_press();
                                }
                                if store_sig.peek().interaction_state.focused {
                                    let fallback_vp =
                                        default_fallback_viewport_id(store_tid.as_deref());
                                    let tid_check = store_tid.clone();
                                    spawn_root_task(async move {
                                        let _ = oxidase::frame::next_frame().await;
                                        if !crate::toast::hotkey::is_focus_within_any_viewport_for_toaster(
                                            tid_check.as_deref(),
                                            &fallback_vp,
                                        ) && store_sig.peek().interaction_state.focused
                                        {
                                            let mut store = store_sig.write();
                                            store.last_focused_element_id = None;
                                            store.set_focused(false);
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
                    let should_pause = store_sig.peek().config.pause_when_page_is_hidden;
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

    Some(WatcherGuard::with_cleanup(
        "toast_browser_monitor",
        0,
        None,
        move || {
            let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                capture_guard.stop();
                visibility_guard.stop();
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

use crate::foundation::browser::spawn_root_task;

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
/// starting the shared global hotkey/visibility watcher if not already active.
///
/// Mounting additional viewports never tears down peer watchers.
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
/// Only tears down the global hotkey/visibility watcher once the last mounted viewport unmounts.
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

/// Returns whether the global toast hotkey/visibility watcher is currently active.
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
///
/// Primarily designed for deterministic test isolation between test runs.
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

    fn bind_options(&self, options: Option<ToastOptions>) -> Option<ToastOptions> {
        match &self.toaster_id {
            Some(tid) => {
                let mut opts = options.unwrap_or_default();
                opts.toaster_id = Some(tid.clone());
                Some(opts)
            }
            None => options,
        }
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

    pub fn dismiss(&self, id: Option<ToastId>) {
        toast::dismiss_for_toaster(self.toaster_id.as_deref(), id);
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
        if oxidase::frame::is_host_driven() {
            futures_timer::Delay::new(TIME_BEFORE_UNMOUNT).await;
            return;
        }

        let mut delay = Box::pin(futures_timer::Delay::new(TIME_BEFORE_UNMOUNT));
        let mut accumulated = Duration::ZERO;
        while accumulated < TIME_BEFORE_UNMOUNT {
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
        let mut item = ToastItem::new(id_hint, toast_type, title, duration, options);
        if store.paused {
            item.paused_at = Some(item.created_at);
        }
        let id = store.add_toast(item);
        let generation = store
            .toasts
            .iter()
            .find(|t| t.id == id)
            .map(|t| t.generation)
            .unwrap_or(0);
        drop(store);

        if toast_type != ToastType::Loading {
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
        let store_sig = toast_store_signal(toaster_id);
        let store = store_sig.peek();
        let Some(item) = store.toasts.iter().find(|t| t.id == id) else {
            return TimerPollStep::Exit;
        };
        if item.generation != generation
            || item.phase != ToastPhase::Active
            || item.toast_type == ToastType::Loading
        {
            return TimerPollStep::Exit;
        }
        if store.paused {
            return TimerPollStep::WaitPaused;
        }
        let now = ToastInstant::now();
        let elapsed = now.saturating_duration_since(item.last_started_at);
        let rem = item.remaining_duration.saturating_sub(elapsed);
        if rem.is_zero() || item.duration.is_zero() {
            TimerPollStep::Expire
        } else {
            TimerPollStep::WaitRemaining(rem)
        }
    }

    fn expire_in_store(
        store: &mut ToastStore,
        id: ToastId,
        auto_close_cb: Option<Callback<()>>,
    ) -> bool {
        if let Some(cb) = auto_close_cb {
            cb.call(());
        }
        store.dismiss_toast(id);
        let emptied = !store.has_active_toasts();
        if emptied {
            store.clear_interaction_if_queue_empty();
        }
        emptied
    }

    fn finalize_expired_toast(
        toaster_id: Option<String>,
        id: ToastId,
        generation: u64,
        emptied: bool,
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
            toast_store_signal(toaster_id.as_deref())
                .write()
                .remove_toast_if_dismissing_generation(id, generation);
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
    ) -> ExpireAttempt {
        let mut store_sig = toast_store_signal(toaster_id);
        let mut store = store_sig.write();
        if store.paused {
            return ExpireAttempt::Retry;
        }
        let now = ToastInstant::now();
        let Some(item) = store.toasts.iter_mut().find(|t| t.id == id) else {
            return ExpireAttempt::Abort;
        };
        if item.generation != generation
            || item.phase != ToastPhase::Active
            || item.toast_type == ToastType::Loading
        {
            return ExpireAttempt::Abort;
        }
        let elapsed = now.saturating_duration_since(item.last_started_at);
        let remaining_duration = item.remaining_duration.saturating_sub(elapsed);
        if !remaining_duration.is_zero() && !item.duration.is_zero() {
            return ExpireAttempt::Retry;
        }
        item.remaining_duration = Duration::ZERO;
        item.last_started_at = now;
        let auto_close_cb = item.meta.on_auto_close;
        let emptied = expire_in_store(&mut store, id, auto_close_cb);
        drop(store);
        finalize_expired_toast(
            normalize_toaster_id(toaster_id),
            id,
            generation,
            emptied,
        );
        ExpireAttempt::Expired
    }

    fn spawn_toast_timer(toaster_id: Option<String>, id: ToastId, generation: u64) {
        spawn_root_task(async move {
            loop {
                let seen_seq = current_toast_timer_seq();
                let step = inspect_toast_timer(toaster_id.as_deref(), id, generation);

                if oxidase::frame::is_host_driven() {
                    match step {
                        TimerPollStep::Exit => break,
                        TimerPollStep::WaitPaused => {
                            wait_toast_timer_change(seen_seq).await;
                        }
                        TimerPollStep::Expire => {
                            match try_expire_toast(toaster_id.as_deref(), id, generation) {
                                ExpireAttempt::Expired | ExpireAttempt::Abort => break,
                                ExpireAttempt::Retry => continue,
                            }
                        }
                        TimerPollStep::WaitRemaining(rem) => {
                            futures_util::future::select(
                                Box::pin(futures_timer::Delay::new(rem)),
                                Box::pin(wait_toast_timer_change(seen_seq)),
                            )
                            .await;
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
                        }
                        TimerPollStep::Expire => {
                            match try_expire_toast(toaster_id.as_deref(), id, generation) {
                                ExpireAttempt::Expired | ExpireAttempt::Abort => break,
                                ExpireAttempt::Retry => continue,
                            }
                        }
                        TimerPollStep::WaitRemaining(rem) => {
                            let timer_or_change = futures_util::future::select(
                                Box::pin(futures_timer::Delay::new(rem)),
                                Box::pin(wait_toast_timer_change(seen_seq)),
                            );
                            match futures_util::future::select(
                                Box::pin(oxidase::frame::next_frame()),
                                timer_or_change,
                            )
                            .await
                            {
                                futures_util::future::Either::Left((frame, _)) => {
                                    let mut store_sig = toast_store_signal(toaster_id.as_deref());
                                    let mut store = store_sig.write();
                                    if store.paused {
                                        continue;
                                    }
                                    let now = ToastInstant::now();
                                    let Some(item) = store.toasts.iter_mut().find(|t| t.id == id)
                                    else {
                                        break;
                                    };
                                    if item.generation != generation
                                        || item.phase != ToastPhase::Active
                                        || item.toast_type == ToastType::Loading
                                    {
                                        break;
                                    }
                                    item.last_started_at = now;
                                    item.remaining_duration =
                                        item.remaining_duration.saturating_sub(frame.delta);
                                    if item.remaining_duration.is_zero() || item.duration.is_zero()
                                    {
                                        let auto_close_cb = item.meta.on_auto_close;
                                        let emptied =
                                            expire_in_store(&mut store, id, auto_close_cb);
                                        drop(store);
                                        finalize_expired_toast(
                                            toaster_id.clone(),
                                            id,
                                            generation,
                                            emptied,
                                        );
                                        break;
                                    }
                                }
                                futures_util::future::Either::Right(_) => {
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

    /// Dispatches a warning toast notification (`role="alert"`).
    pub fn warning(title: impl Into<String>, options: Option<ToastOptions>) -> ToastId {
        dispatch_typed(ToastType::Warning, title, options)
    }

    /// Dispatches an error toast notification (`role="alert"`, assertive live region).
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
        opts.custom_renderer = Some(std::rc::Rc::new(renderer));
        dispatch_typed(ToastType::Default, "", Some(opts))
    }

    /// Updates an existing toast in place, incrementing `content_generation` and re-arming
    /// the auto-dismiss countdown timer when transitioning out of `ToastType::Loading`
    /// or modifying its `duration`.
    ///
    /// Routes to `patch.toaster_id` (default store when `None`). Returns `true` if the toast existed.
    pub fn update(id: ToastId, patch: ToastUpdate) -> bool {
        let toaster_id = normalize_toaster_id(patch.toaster_id.as_deref());
        let mut store_sig = toast_store_signal(toaster_id.as_deref());
        let outcome = store_sig.write().update(id, patch);
        if outcome.updated && outcome.should_arm_timer {
            spawn_toast_timer(toaster_id, id, outcome.generation);
        }
        outcome.updated
    }

    /// Dismisses an active toast by ID (or all active toasts when `None`) in the specified toaster store.
    pub fn dismiss_for_toaster(toaster_id: Option<&str>, id: Option<ToastId>) {
        let normalized_tid = normalize_toaster_id(toaster_id);
        let fallback_vp = default_fallback_viewport_id(normalized_tid.as_deref());
        let mut store_sig = toast_store_signal(normalized_tid.as_deref());
        let mut store = store_sig.write();
        if let Some(target_id) = id {
            let generation = store
                .toasts
                .iter()
                .find(|t| t.id == target_id && t.phase == ToastPhase::Active)
                .map(|t| t.generation);
            if let Some(generation) = generation
                && store.dismiss_toast(target_id)
            {
                let emptied = !store.has_active_toasts();
                if emptied {
                    store.clear_interaction_if_queue_empty();
                }
                drop(store);
                if emptied {
                    crate::toast::hotkey::handle_post_dismiss_focus_for_toaster(
                        normalized_tid.as_deref(),
                        id,
                        &fallback_vp,
                    );
                }
                spawn_root_task(async move {
                    wait_for_unmount_delay().await;
                    toast_store_signal(normalized_tid.as_deref())
                        .write()
                        .remove_toast_if_dismissing_generation(target_id, generation);
                });
            }
        } else {
            let active_targets: Vec<(ToastId, u64)> = store
                .toasts
                .iter()
                .filter(|t| t.phase == ToastPhase::Active)
                .map(|t| (t.id, t.generation))
                .collect();
            store.dismiss_all();
            let emptied = !store.has_active_toasts();
            if emptied {
                store.clear_interaction_if_queue_empty();
            }
            drop(store);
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
                    toast_store_signal(tid_task.as_deref())
                        .write()
                        .remove_toast_if_dismissing_generation(active_id, generation);
                });
            }
        }
    }

    /// Dismisses an active toast by ID, or all toasts if ID is omitted, in the default store.
    pub fn dismiss(id: Option<ToastId>) {
        dismiss_for_toaster(None, id);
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
        let id = loading(loading_msg, options);
        let outcome = future.await;
        let (next_type, next_title) = match &outcome {
            Ok(data) => (ToastType::Success, success_fn(data)),
            Err(err) => (ToastType::Error, error_fn(err)),
        };

        let mut patch = ToastUpdate::new()
            .with_type(next_type)
            .with_title(next_title);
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
            parse_toast_browser_event(r#"{"kind":"hotkey","key":"F8"}"#).unwrap(),
            ToastBrowserEvent::Hotkey {
                key: "F8".to_string()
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

        // 1. Cancelled select waiter must remove its waker on Drop (zero leak)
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

        // 2. Active waiter wakes upon notify_toast_timers() and resolves next sequence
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
