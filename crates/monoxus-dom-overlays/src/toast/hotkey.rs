use std::cell::RefCell;
use std::collections::BTreeMap;

use monoxus_dom_foundation::foundation::browser::{
    FocusOptions, blur_active_element, focus_element_sync_or_defer, is_element_focusable,
    is_element_focused_by_id, is_focus_within_element as foundation_is_focus_within_element,
    spawn_root_task,
};
use crate::toast::runtime::{
    TOAST_STORE, is_viewport_id_mounted, mounted_viewports_for_toaster, try_toast_store_signal,
};
use crate::toast::state::ToastStore;
use crate::toast::types::{ToastId, normalize_toaster_id, toast_dom_id};
use dioxus::prelude::*;

thread_local! {
    static POST_DISMISS_SEQ: std::cell::Cell<u64> = const { std::cell::Cell::new(0) };
    static PREV_FOCUS_ELEMENTS: RefCell<BTreeMap<Option<String>, oxidase::dom::Element>> =
        const { RefCell::new(BTreeMap::new()) };
}

pub(crate) fn clear_prev_focus_element(toaster_id: Option<&str>) {
    let key = normalize_toaster_id(toaster_id);
    let _ = PREV_FOCUS_ELEMENTS.try_with(|cell| {
        if let Ok(mut map) = cell.try_borrow_mut() {
            map.remove(&key);
        }
    });
}

pub(crate) fn has_prev_focus_for_toaster(toaster_id: Option<&str>) -> bool {
    let key = normalize_toaster_id(toaster_id);
    if dioxus::core::Runtime::try_current().is_some()
        && let Some(sig) = try_toast_store_signal(key.as_deref())
        && sig
            .try_peek()
            .is_ok_and(|s| s.last_focused_element_id.is_some())
    {
        return true;
    }
    PREV_FOCUS_ELEMENTS
        .try_with(|cell| cell.borrow().contains_key(&key))
        .unwrap_or(false)
}

/// Captures the currently focused element before moving focus into the toast viewport.
pub(crate) fn capture_prev_focus_for_toaster(
    toaster_id: Option<&str>,
    viewport_id: &str,
    origin_target_id: Option<&str>,
) {
    let key = normalize_toaster_id(toaster_id);
    let active_el = oxidase::dom::Document::current().and_then(|d| d.active_element());
    let prev_focus_id = active_el
        .as_ref()
        .and_then(|el| el.id().or_else(|| el.get_attribute("id")))
        .filter(|id| !id.is_empty() && id != viewport_id && !id.starts_with("monoxus-toast-"))
        .or_else(|| {
            origin_target_id.map(str::to_string).filter(|id| {
                !id.is_empty() && id != viewport_id && !id.starts_with("monoxus-toast-")
            })
        });

    if let Some(el) = active_el
        && el.is_connected()
        && !matches!(el.tag_name().as_deref(), Some("body" | "html"))
    {
        let _ = PREV_FOCUS_ELEMENTS.try_with(|cell| {
            if let Ok(mut map) = cell.try_borrow_mut() {
                map.insert(key.clone(), el);
            }
        });
    } else {
        clear_prev_focus_element(key.as_deref());
    }

    if dioxus::core::Runtime::try_current().is_some()
        && let Some(mut store_sig) = try_toast_store_signal(key.as_deref())
    {
        let _ = store_sig.try_write().map(|mut store| {
            store.last_focused_element_id = prev_focus_id;
        });
    }
}

/// Restores keyboard focus to the element captured prior to entering the toast viewport.
///
/// Returns `true` when focus was successfully moved back to the saved element.
pub(crate) fn restore_prev_focus_for_toaster(toaster_id: Option<&str>) -> bool {
    let key = normalize_toaster_id(toaster_id);
    let prev_id = if dioxus::core::Runtime::try_current().is_some()
        && let Some(mut store_sig) = try_toast_store_signal(key.as_deref())
    {
        store_sig
            .try_write()
            .ok()
            .and_then(|mut s| s.last_focused_element_id.take())
    } else {
        None
    };

    let prev_el = PREV_FOCUS_ELEMENTS
        .try_with(|cell| cell.try_borrow_mut().ok().and_then(|mut map| map.remove(&key)))
        .ok()
        .flatten();

    let focus_opts = FocusOptions::with_focus_visible(false, Some(true));
    let mut restored = false;

    if let Some(id) = prev_id.as_deref()
        && let Some(doc) = oxidase::dom::Document::current()
        && let Some(el) = doc.element_by_id(id)
        && is_element_focusable(&el)
    {
        let _ = el.focus_sync_with_options(focus_opts);
        restored = is_element_focused_by_id(id) || el.has_focus();
    }

    if !restored
        && let Some(el) = prev_el
        && is_element_focusable(&el)
    {
        let _ = el.focus_sync_with_options(focus_opts);
        restored = el.has_focus();
    }

    if restored
        && dioxus::core::Runtime::try_current().is_some()
        && let Some(mut store_sig) = try_toast_store_signal(key.as_deref())
    {
        let _ = store_sig.try_write().map(|mut store| {
            store.set_focused(false);
        });
    }

    restored
}

/// Checks whether active keyboard focus currently resides on or within `element_id`.
pub(crate) fn is_focus_within_element(element_id: &str) -> bool {
    foundation_is_focus_within_element(element_id)
}

/// Checks whether active keyboard focus resides within any mounted viewport belonging to
/// `toaster_id` (or `fallback_viewport_id`).
pub(crate) fn is_focus_within_any_viewport_for_toaster(
    toaster_id: Option<&str>,
    fallback_viewport_id: &str,
) -> bool {
    if is_focus_within_element(fallback_viewport_id) {
        return true;
    }
    mounted_viewports_for_toaster(toaster_id)
        .iter()
        .any(|vp_id| vp_id != fallback_viewport_id && is_focus_within_element(vp_id))
}

/// Checks whether the currently active DOM element matches `:focus-visible`.
pub(crate) fn is_active_element_focus_visible() -> bool {
    let Some(doc) = oxidase::dom::Document::current() else {
        return true;
    };
    if !doc.is_authoritative() {
        return true;
    }
    doc.active_element()
        .map(|el| el.matches_focus_visible())
        .unwrap_or(false)
}

fn is_focus_within_viewport_or_toast(toaster_id: Option<&str>, viewport_id: &str) -> bool {
    if is_focus_within_any_viewport_for_toaster(toaster_id, viewport_id) {
        return true;
    }
    let Some(doc) = oxidase::dom::Document::current() else {
        return false;
    };
    let Some(active) = doc.active_element() else {
        return false;
    };
    let normalized = normalize_toaster_id(toaster_id);
    if let Some(id) = active.id().or_else(|| active.get_attribute("id")) {
        let matches_prefix = match normalized.as_deref() {
            Some(tid) => id.starts_with(&format!("monoxus-toast-{tid}-")),
            None => id
                .strip_prefix("monoxus-toast-")
                .is_some_and(|rest| rest.chars().all(|c| c.is_ascii_digit()) && !rest.is_empty()),
        };
        if matches_prefix {
            return true;
        }
    }
    if let Some(vp) = active
        .closest("[data-sonner-toaster]")
        .or_else(|| active.closest("[role='region']"))
    {
        let vp_id = vp.id().or_else(|| vp.get_attribute("id"));
        let vp_tid = vp.get_attribute("data-toaster-id").filter(|s| !s.is_empty());
        if vp_id.as_deref().is_some_and(is_viewport_id_mounted) && vp_tid == normalized {
            return true;
        }
        if vp.has_attribute("data-sonner-toaster") && vp_tid == normalized {
            return true;
        }
    }
    if let Some(card) = active
        .closest("[data-sonner-toast]")
        .or_else(|| active.closest("[role='dialog'],[role='alertdialog']"))
    {
        let card_tid = card
            .get_attribute("data-toaster-id")
            .filter(|s| !s.is_empty());
        let is_toast_card = card.has_attribute("data-sonner-toast")
            || card
                .id()
                .or_else(|| card.get_attribute("id"))
                .is_some_and(|id| id.starts_with("monoxus-toast-"));
        if is_toast_card && card_tid == normalized {
            return true;
        }
    }
    false
}

/// Restores keyboard focus to the enclosing toast viewport landmark when a focused toast
/// (or interactive control inside it) is dismissed, or exits focus cleanly when no active
/// toasts remain.
#[allow(dead_code)]
pub(crate) fn restore_viewport_focus_if_within_toast(
    toast_id: ToastId,
    fallback_viewport_id: &str,
) {
    handle_post_dismiss_focus(Some(toast_id), fallback_viewport_id);
}

/// Reconciles focus and interaction state after a toast (or the entire toast queue) is dismissed.
pub(crate) fn handle_post_dismiss_focus(
    dismissed_toast_id: Option<ToastId>,
    fallback_viewport_id: &str,
) {
    handle_post_dismiss_focus_for_toaster(None, dismissed_toast_id, fallback_viewport_id);
}

/// Scoped post-dismiss focus reconciliation targeting a specific `toaster_id` store.
pub(crate) fn handle_post_dismiss_focus_for_toaster(
    toaster_id: Option<&str>,
    dismissed_toast_id: Option<ToastId>,
    fallback_viewport_id: &str,
) {
    if dioxus::core::Runtime::try_current().is_none() {
        return;
    }

    let normalized_tid = normalize_toaster_id(toaster_id);
    let Some(mut store_sig) = try_toast_store_signal(normalized_tid.as_deref()) else {
        return;
    };

    let has_active_toasts = store_sig.peek().has_active_toasts();
    if has_active_toasts {
        let Some(toast_id) = dismissed_toast_id else {
            return;
        };
        let dom_id = toast_dom_id(normalized_tid.as_deref(), toast_id);
        let keyboard_focused = store_sig.peek().interaction_state.focused;
        if !keyboard_focused {
            if is_focus_within_element(&dom_id) {
                let _ = blur_active_element();
            }
            return;
        }
        if is_focus_within_element(&dom_id) {
            let viewport_id = resolve_enclosing_viewport_id(&dom_id)
                .unwrap_or_else(|| fallback_viewport_id.to_string());
            focus_landmark_viewport_for_toaster(normalized_tid.as_deref(), &viewport_id);
        } else if oxidase::dom::Document::current()
            .is_some_and(|doc| doc.element_by_id(fallback_viewport_id).is_none())
        {
            let fallback_vp = fallback_viewport_id.to_string();
            spawn_root_task(async move {
                let _ = oxidase::frame::next_frame().await;
                if store_sig
                    .try_peek()
                    .is_ok_and(|s| s.has_active_toasts())
                    && is_focus_within_element(&dom_id)
                {
                    let vp = resolve_enclosing_viewport_id(&dom_id).unwrap_or(fallback_vp);
                    let opts = FocusOptions::with_focus_visible(true, Some(true));
                    focus_element_sync_or_defer(&vp, opts);
                    if is_focus_within_element(&vp) {
                        let _ = store_sig.try_write().map(|mut s| s.set_focused(true));
                    }
                }
            });
        }
        return;
    }

    store_sig.write().clear_interaction_if_queue_empty();

    let viewport_id = dismissed_toast_id
        .and_then(|tid| resolve_enclosing_viewport_id(&toast_dom_id(normalized_tid.as_deref(), tid)))
        .unwrap_or_else(|| fallback_viewport_id.to_string());

    let seq = POST_DISMISS_SEQ.with(|c| {
        let next = c.get().wrapping_add(1);
        c.set(next);
        next
    });

    if is_focus_within_viewport_or_toast(normalized_tid.as_deref(), &viewport_id) {
        let prev_id = store_sig.peek().last_focused_element_id.clone();
        let focus_opts = FocusOptions::with_focus_visible(false, Some(false));
        let restored_sync = if let Some(prev) = prev_id.as_deref() {
            if let Some(doc) = oxidase::dom::Document::current()
                && let Some(el) = doc.element_by_id(prev)
            {
                let _ = el.focus_sync_with_options(focus_opts);
            }
            is_element_focused_by_id(prev)
        } else {
            let prev_el = PREV_FOCUS_ELEMENTS
                .try_with(|cell| cell.borrow().get(&normalized_tid).cloned())
                .ok()
                .flatten();
            if let Some(el) = prev_el
                && is_element_focusable(&el)
            {
                let _ = el.focus_sync_with_options(focus_opts);
                el.has_focus()
            } else {
                let _ = blur_active_element();
                !is_focus_within_viewport_or_toast(normalized_tid.as_deref(), &viewport_id)
            }
        };
        if restored_sync {
            store_sig.write().last_focused_element_id = None;
            clear_prev_focus_element(normalized_tid.as_deref());
        }
    }

    let vp_id = viewport_id;
    let tid_for_task = normalized_tid;
    spawn_root_task(async move {
        let _ = oxidase::frame::next_frame().await;
        if POST_DISMISS_SEQ.with(|c| c.get()) != seq {
            return;
        }
        let Ok(has_active) = store_sig.try_peek().map(|s| s.has_active_toasts()) else {
            return;
        };
        if !has_active {
            let _ = store_sig
                .try_write()
                .map(|mut s| s.clear_interaction_if_queue_empty());
            if is_focus_within_viewport_or_toast(tid_for_task.as_deref(), &vp_id) {
                let prev_id = store_sig
                    .try_write()
                    .ok()
                    .and_then(|mut s| s.last_focused_element_id.take());
                let prev_el = PREV_FOCUS_ELEMENTS
                    .try_with(|cell| {
                        cell.try_borrow_mut()
                            .ok()
                            .and_then(|mut map| map.remove(&tid_for_task))
                    })
                    .ok()
                    .flatten();
                let focus_opts = FocusOptions::with_focus_visible(false, Some(false));
                if let Some(prev) = prev_id.as_deref()
                    && let Some(doc) = oxidase::dom::Document::current()
                    && let Some(el) = doc.element_by_id(prev)
                {
                    let _ = el.focus_with_options(focus_opts).await;
                } else if let Some(el) = prev_el
                    && is_element_focusable(&el)
                {
                    let _ = el.focus_with_options(focus_opts).await;
                } else {
                    let _ = blur_active_element();
                }
            } else {
                let _ = store_sig
                    .try_write()
                    .map(|mut s| s.last_focused_element_id = None);
                clear_prev_focus_element(tid_for_task.as_deref());
            }
        }
    });
}

pub(crate) fn resolve_enclosing_viewport_id(toast_dom_id: &str) -> Option<String> {
    let doc = oxidase::dom::Document::current()?;
    let toast_el = doc.element_by_id(toast_dom_id)?;
    let vp_el = toast_el
        .closest("[role='region']")
        .or_else(|| toast_el.closest("[data-sonner-toaster]"))?;
    vp_el
        .id()
        .or_else(|| vp_el.get_attribute("id"))
        .filter(|s| !s.is_empty())
}

/// Checks if a keyboard event key matches the configured landmark hotkey.
///
/// Supports exact and case-insensitive matching (e.g. "F6" matches "f6" or "F6").
pub fn matches_landmark_hotkey(pressed_key: &str, configured_hotkey: &str) -> bool {
    if pressed_key.eq_ignore_ascii_case(configured_hotkey) {
        return true;
    }
    let stripped_pressed = pressed_key.strip_prefix("Key").unwrap_or(pressed_key);
    let stripped_config = configured_hotkey
        .strip_prefix("Key")
        .unwrap_or(configured_hotkey);
    stripped_pressed.eq_ignore_ascii_case(stripped_config)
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
    if matches_landmark_hotkey(pressed_key, configured_hotkey) {
        Some(viewport_id.to_string())
    } else {
        None
    }
}

/// Focuses the landmark viewport container element by ID.
///
/// Dispatches immediate focus where supported and schedules next-frame confirmation
/// when running inside an active Dioxus runtime.
pub fn focus_landmark_viewport(viewport_id: &str) -> bool {
    focus_landmark_viewport_for_toaster(None, viewport_id)
}

pub(crate) fn focus_landmark_viewport_for_toaster(
    toaster_id: Option<&str>,
    viewport_id: &str,
) -> bool {
    let opts = FocusOptions::with_focus_visible(true, Some(true));

    if dioxus::core::Runtime::try_current().is_some()
        && let Some(mut store_sig) = try_toast_store_signal(toaster_id)
    {
        let _ = store_sig
            .try_write()
            .map(|mut s| s.clear_viewport_pointer_press());
    }

    focus_element_sync_or_defer(viewport_id, opts);

    if dioxus::core::Runtime::try_current().is_some()
        && let Some(mut store_sig) = try_toast_store_signal(toaster_id)
    {
        if is_focus_within_element(viewport_id)
            && store_sig.try_peek().is_ok_and(|s| s.has_active_toasts())
        {
            let _ = store_sig.try_write().map(|mut s| s.set_focused(true));
        }
        let target_id = viewport_id.to_string();
        spawn_root_task(async move {
            for _ in 0..5 {
                let _ = oxidase::frame::next_frame().await;
                let Ok((has_active, is_empty)) = store_sig
                    .try_peek()
                    .map(|s| (s.has_active_toasts(), s.toasts.is_empty()))
                else {
                    break;
                };
                if !has_active && !is_empty {
                    break;
                }
                let doc = oxidase::dom::Document::current().unwrap_or_else(oxidase::document);
                if let Some(el) = doc.element_by_id(&target_id)
                    && el.focus_with_options(opts).await.is_ok()
                {
                    if is_focus_within_element(&target_id)
                        && store_sig.try_peek().is_ok_and(|s| s.has_active_toasts())
                    {
                        let _ = store_sig.try_write().map(|mut s| s.set_focused(true));
                    }
                    break;
                }
            }
        });
    }

    true
}

/// Handles a keydown event for toast landmark navigation.
///
/// If `pressed_key` matches `configured_hotkey`, toggles focus into `viewport_id` (or back to
/// `prev_focus_element` when already inside the viewport) and returns `true`.
pub fn handle_landmark_keydown(
    pressed_key: &str,
    configured_hotkey: &str,
    viewport_id: &str,
) -> bool {
    handle_landmark_keydown_with_origin(pressed_key, configured_hotkey, viewport_id, None, false)
}

pub(crate) fn handle_landmark_keydown_with_origin(
    pressed_key: &str,
    configured_hotkey: &str,
    viewport_id: &str,
    origin_target_id: Option<&str>,
    origin_inside_viewport: bool,
) -> bool {
    handle_landmark_keydown_with_origin_for_toaster(
        None,
        pressed_key,
        configured_hotkey,
        viewport_id,
        origin_target_id,
        origin_inside_viewport,
    )
}

pub(crate) fn handle_landmark_keydown_with_origin_for_toaster(
    toaster_id: Option<&str>,
    pressed_key: &str,
    configured_hotkey: &str,
    viewport_id: &str,
    origin_target_id: Option<&str>,
    origin_inside_viewport: bool,
) -> bool {
    if evaluate_landmark_hotkey(pressed_key, configured_hotkey, viewport_id).is_some() {
        let already_inside = origin_inside_viewport
            || is_focus_within_any_viewport_for_toaster(toaster_id, viewport_id);
        if already_inside {
            if restore_prev_focus_for_toaster(toaster_id) {
                return true;
            }
            return false;
        }
        if dioxus::core::Runtime::try_current().is_some() {
            capture_prev_focus_for_toaster(toaster_id, viewport_id, origin_target_id);
        }
        focus_landmark_viewport_for_toaster(toaster_id, viewport_id);
        true
    } else {
        false
    }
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

/// Applies a document visibility change directly to a target store signal.
pub(crate) fn apply_visibility_change_for_store(
    mut store_sig: Signal<ToastStore>,
    is_visible: bool,
    pause_when_page_is_hidden: bool,
) -> VisibilityTransition {
    let Ok(currently_hidden) = store_sig
        .try_peek()
        .map(|s| s.interaction_state.page_hidden)
    else {
        return VisibilityTransition::Unchanged;
    };
    let mut manager = ToastVisibilityManager::new(pause_when_page_is_hidden)
        .with_hidden(currently_hidden);

    let transition = manager.handle_visibility_change(is_visible);
    if transition != VisibilityTransition::Unchanged {
        let _ = store_sig
            .try_write()
            .map(|mut s| s.set_page_hidden(!is_visible));
    }
    transition
}

/// Applies a document visibility change directly to the global `TOAST_STORE`.
pub fn apply_visibility_change(
    is_visible: bool,
    pause_when_page_is_hidden: bool,
) -> VisibilityTransition {
    apply_visibility_change_for_store(TOAST_STORE.signal(), is_visible, pause_when_page_is_hidden)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_landmark_hotkey_matching() {
        assert!(matches_landmark_hotkey("F6", "F6"));
        assert!(matches_landmark_hotkey("f6", "F6"));
        assert!(matches_landmark_hotkey("F6", "f6"));
        assert!(matches_landmark_hotkey("F8", "F8"));
        assert!(matches_landmark_hotkey("f8", "F8"));
        assert!(matches_landmark_hotkey("F8", "f8"));
        assert!(matches_landmark_hotkey("KeyF8", "F8"));
        assert!(matches_landmark_hotkey("F8", "KeyF8"));

        assert!(!matches_landmark_hotkey("F9", "F6"));
        assert!(!matches_landmark_hotkey("Escape", "F6"));
        assert!(!matches_landmark_hotkey("Enter", "F6"));

        assert!(matches_landmark_hotkey("KeyT", "KeyT"));
        assert!(matches_landmark_hotkey("t", "KeyT"));
        assert!(!matches_landmark_hotkey("k", "KeyT"));
    }

    #[test]
    fn test_landmark_hotkey_evaluation() {
        let viewport_id = "custom-viewport-landmark";
        assert_eq!(
            evaluate_landmark_hotkey("F6", "F6", viewport_id),
            Some(viewport_id.to_string())
        );
        assert_eq!(
            evaluate_landmark_hotkey("f6", "F6", viewport_id),
            Some(viewport_id.to_string())
        );
        assert_eq!(evaluate_landmark_hotkey("F9", "F6", viewport_id), None);
    }

    #[test]
    fn test_visibility_state_transitions() {
        let mut manager = ToastVisibilityManager::new(true);
        assert!(!manager.page_hidden);

        let trans1 = manager.handle_visibility_change(false);
        assert_eq!(trans1, VisibilityTransition::Paused);
        assert!(manager.page_hidden);

        let trans2 = manager.handle_visibility_change(false);
        assert_eq!(trans2, VisibilityTransition::Unchanged);

        let trans3 = manager.handle_visibility_change(true);
        assert_eq!(trans3, VisibilityTransition::Resumed);
        assert!(!manager.page_hidden);

        let trans4 = manager.handle_visibility_change(true);
        assert_eq!(trans4, VisibilityTransition::Unchanged);
    }

    #[test]
    fn test_visibility_pause_disabled() {
        let mut manager = ToastVisibilityManager::new(false);

        let trans1 = manager.handle_visibility_change(false);
        assert_eq!(trans1, VisibilityTransition::Unchanged);
        assert!(manager.page_hidden);

        let trans2 = manager.handle_visibility_change(true);
        assert_eq!(trans2, VisibilityTransition::Unchanged);
        assert!(!manager.page_hidden);
    }
}
