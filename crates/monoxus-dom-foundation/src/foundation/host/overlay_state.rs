//! Thread-local DOM overlay dismiss-layer and presence fill-mode state helpers.

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;

use monoxus_core::host::{
    OverlayDismissDecision, OverlayDismissReason, OverlayDismissRegistration,
};
use oxidase::WatcherGuard;
use oxidase::watcher::DismissOptions;
use ui_sdk::foundation::overlay::{
    coordinator::OverlayLayerSpec,
    dismiss::DismissBehavior,
    presence::PresenceCloseCycleId,
};

use crate::foundation::browser::{
    DocumentDismissEvent, PresenceMonitorEvent, is_element_animating,
    start_document_dismiss_monitor_with_options, start_presence_monitor,
};
use crate::foundation::overlay::{
    is_topmost_overlay_layer_for_outside_press, release_modal_pointer_lock,
    unregister_active_overlay_layer,
};

// ---------------------------------------------------------------------------
// DOM OverlayDismissHost state
// ---------------------------------------------------------------------------

pub(super) struct DomDismissLayerState {
    pub(super) alive: bool,
    pub(super) layer_id: String,
    pub(super) boundaries: Vec<String>,
    pub(super) modal: bool,
    pub(super) listen_escape: bool,
    pub(super) listen_pointer: bool,
    pub(super) listen_focusin: bool,
    pub(super) bubbles_escape: bool,
    pub(super) modal_pointer_lock: bool,
    pub(super) interaction_settled: bool,
    pub(super) watcher_gen: u64,
    pub(super) watcher: Option<WatcherGuard>,
    pub(super) on_dismiss: Rc<dyn Fn(OverlayDismissReason) -> OverlayDismissDecision>,
}

thread_local! {
    pub(super) static DOM_DISMISS_LAYERS: RefCell<HashMap<String, Rc<RefCell<DomDismissLayerState>>>> =
        RefCell::new(HashMap::new());
}

pub(super) struct DomDismissLayerGuard {
    pub(super) state: Rc<RefCell<DomDismissLayerState>>,
}

impl Drop for DomDismissLayerGuard {
    fn drop(&mut self) {
        let (layer_id, old_watcher, had_lock) = {
            let mut st = self.state.borrow_mut();
            st.alive = false;
            st.watcher_gen = st.watcher_gen.wrapping_add(1);
            let watcher = st.watcher.take();
            let had_lock = st.modal_pointer_lock;
            st.modal_pointer_lock = false;
            (st.layer_id.clone(), watcher, had_lock)
        };
        DOM_DISMISS_LAYERS.with(|map| {
            let mut map = map.borrow_mut();
            if map
                .get(&layer_id)
                .is_some_and(|entry| Rc::ptr_eq(entry, &self.state))
            {
                map.remove(&layer_id);
            }
        });
        drop(old_watcher);
        if had_lock {
            release_modal_pointer_lock();
        }
        if !layer_id.is_empty() {
            unregister_active_overlay_layer(&layer_id);
        }
    }
}

fn is_inside_dismiss_path(layer_id: &str, boundaries: &[String], path_ids: &[String]) -> bool {
    path_ids
        .iter()
        .any(|pid| pid == layer_id || boundaries.iter().any(|b| b == pid))
}

fn build_dismiss_options(
    layer_id: &str,
    boundaries: &[String],
    listen_pointer: bool,
    listen_focusin: bool,
) -> DismissOptions {
    let mut all_boundaries = Vec::with_capacity(1 + boundaries.len());
    if !layer_id.is_empty() {
        all_boundaries.push(layer_id.to_owned());
    }
    for b in boundaries {
        if !b.is_empty() && !all_boundaries.contains(b) {
            all_boundaries.push(b.clone());
        }
    }
    DismissOptions {
        boundary_ids: all_boundaries,
        listen_escape: false,
        listen_pointer,
        listen_focusin,
    }
}

pub(super) fn overlay_spec_from_registration(reg: &OverlayDismissRegistration) -> OverlayLayerSpec {
    let listen_escape = !matches!(reg.escape_behavior, DismissBehavior::Ignore);
    let listen_pointer = !matches!(reg.pointer_down_outside_behavior, DismissBehavior::Ignore);
    OverlayLayerSpec::new(reg.layer_id.clone())
        .with_modal(reg.modal)
        .with_dismiss_on_escape(listen_escape)
        .with_dismiss_on_outside_press(listen_pointer)
        .with_bubbles_escape(reg.escape_behavior.bubbles())
}

pub(super) fn dispatch_dom_pointer_down_outside(
    state_rc: &Rc<RefCell<DomDismissLayerState>>,
    path_ids: &[String],
) {
    let on_dismiss = {
        let mut st = state_rc.borrow_mut();
        if !st.alive
            || !is_topmost_overlay_layer_for_outside_press(&st.layer_id)
            || is_inside_dismiss_path(&st.layer_id, &st.boundaries, path_ids)
        {
            return;
        }
        // Capture-start flush (`bits#2111/#2229`): settle rapid sequential outside PointerDown
        // events synchronously before dispatching callbacks so follow-up Click deduplicates cleanly.
        st.interaction_settled = true;
        Rc::clone(&st.on_dismiss)
    };
    let _ = on_dismiss(OverlayDismissReason::PointerDownOutside {
        target_id: path_ids.first().cloned(),
    });
}

fn dispatch_dom_click_outside(
    state_rc: &Rc<RefCell<DomDismissLayerState>>,
    path_ids: &[String],
) {
    let was_settled = {
        let mut st = state_rc.borrow_mut();
        std::mem::replace(&mut st.interaction_settled, false)
    };
    if was_settled {
        return;
    }
    dispatch_dom_pointer_down_outside(state_rc, path_ids);
    state_rc.borrow_mut().interaction_settled = false;
}

fn dispatch_dom_focus_outside(
    state_rc: &Rc<RefCell<DomDismissLayerState>>,
    path_ids: &[String],
) {
    let on_dismiss = {
        let st = state_rc.borrow();
        if !st.alive
            || !is_topmost_overlay_layer_for_outside_press(&st.layer_id)
            || is_inside_dismiss_path(&st.layer_id, &st.boundaries, path_ids)
        {
            return;
        }
        Rc::clone(&st.on_dismiss)
    };
    let _ = on_dismiss(OverlayDismissReason::FocusOutside {
        target_id: path_ids.first().cloned(),
    });
}

pub(super) fn rearm_dom_dismiss_watcher(state_rc: &Rc<RefCell<DomDismissLayerState>>) {
    let (old_watcher, opts, expected_gen) = {
        let mut st = state_rc.borrow_mut();
        st.watcher_gen = st.watcher_gen.wrapping_add(1);
        st.interaction_settled = false;
        let old = st.watcher.take();
        if !st.alive || (!st.listen_pointer && !st.listen_focusin) {
            (old, None, st.watcher_gen)
        } else {
            let opts = build_dismiss_options(
                &st.layer_id,
                &st.boundaries,
                st.listen_pointer,
                st.listen_focusin,
            );
            (old, Some(opts), st.watcher_gen)
        }
    };
    drop(old_watcher);

    let Some(options) = opts else {
        return;
    };
    let state_cb = Rc::clone(state_rc);
    let guard = start_document_dismiss_monitor_with_options(options, move |event| {
        let still_valid = state_cb
            .try_borrow()
            .is_ok_and(|st| st.alive && st.watcher_gen == expected_gen);
        if !still_valid {
            return;
        }
        match event {
            DocumentDismissEvent::Escape => {}
            DocumentDismissEvent::PointerDown { path_ids } => {
                dispatch_dom_pointer_down_outside(&state_cb, &path_ids);
            }
            DocumentDismissEvent::Click { path_ids } => {
                dispatch_dom_click_outside(&state_cb, &path_ids);
            }
            DocumentDismissEvent::FocusIn { path_ids } => {
                dispatch_dom_focus_outside(&state_cb, &path_ids);
            }
        }
    });

    let stale = {
        let mut st = state_rc.borrow_mut();
        if st.alive && st.watcher_gen == expected_gen {
            st.watcher = Some(guard);
            None
        } else {
            Some(guard)
        }
    };
    if let Some(extra) = stale {
        extra.stop();
    }
}

pub(crate) fn dom_dismiss_reset_interaction(layer_id: &str) {
    DOM_DISMISS_LAYERS.with(|map| {
        if let Some(st) = map.borrow().get(layer_id) {
            st.borrow_mut().interaction_settled = false;
        }
    });
}

pub(crate) fn dom_dismiss_stop_watcher(layer_id: &str) {
    let old_watcher = DOM_DISMISS_LAYERS.with(|map| {
        let map = map.borrow();
        let st = map.get(layer_id)?;
        let mut st = st.borrow_mut();
        st.watcher_gen = st.watcher_gen.wrapping_add(1);
        st.interaction_settled = false;
        st.watcher.take()
    });
    drop(old_watcher);
}

#[cfg(test)]
pub(crate) fn dom_dismiss_dispatch_pointer_down_outside(layer_id: &str, path_ids: &[String]) {
    let entry = DOM_DISMISS_LAYERS.with(|map| map.borrow().get(layer_id).cloned());
    if let Some(state_rc) = entry {
        dispatch_dom_pointer_down_outside(&state_rc, path_ids);
    }
}

// ---------------------------------------------------------------------------
// DOM OverlayPresenceHost `animation-fill-mode: forwards` flash guard
// ---------------------------------------------------------------------------

struct DomFillModeGuardEntry {
    generation: u64,
    prior_value: Option<String>,
    restore_frame: Option<oxidase::frame::FrameRequestGuard>,
}

thread_local! {
    static DOM_FILL_MODE_GUARDS: RefCell<HashMap<String, DomFillModeGuardEntry>> =
        RefCell::new(HashMap::new());
}

pub(super) fn extract_inline_style_property(inline_style: &str, property: &str) -> Option<String> {
    let mut found = None;
    for decl in inline_style.split(';') {
        let Some((name, val)) = decl.split_once(':') else {
            continue;
        };
        if name.trim().eq_ignore_ascii_case(property) {
            let trimmed = val.trim();
            if !trimmed.is_empty() {
                found = Some(trimmed.to_owned());
            }
        }
    }
    found
}

pub(super) fn inline_fill_mode_holds_end(inline_style: &str) -> bool {
    if let Some(fill) = extract_inline_style_property(inline_style, "animation-fill-mode") {
        let mut parts = fill.split(',').peekable();
        return parts.peek().is_some()
            && parts.all(|part| {
                let lower = part.trim().to_ascii_lowercase();
                matches!(lower.as_str(), "forwards" | "both")
            });
    }
    if let Some(anim) = extract_inline_style_property(inline_style, "animation") {
        let mut layers = anim.split(',').peekable();
        return layers.peek().is_some()
            && layers.all(|layer| {
                layer.split_ascii_whitespace().any(|tok| {
                    let lower = tok.to_ascii_lowercase();
                    matches!(lower.as_str(), "forwards" | "both")
                })
            });
    }
    false
}

fn restore_element_fill_mode(element_id: &str, prior_value: Option<&str>) {
    if element_id.is_empty() {
        return;
    }
    if let Some(doc) = oxidase::dom::Document::current()
        && let Some(el) = doc.element_by_id(element_id)
    {
        match prior_value {
            Some(prev) => {
                let _ = el.set_style_property("animation-fill-mode", prev);
            }
            None => {
                let _ = el.remove_style_property("animation-fill-mode");
            }
        }
    }
}

pub(super) fn dom_arm_exit_start_fill_mode_guard(element_id: &str) {
    if element_id.is_empty() {
        return;
    }
    let Some(doc) = oxidase::dom::Document::current() else {
        return;
    };
    let Some(el) = doc.element_by_id(element_id) else {
        return;
    };

    let raw_style = el.get_attribute("style");
    if raw_style.as_deref().is_some_and(inline_fill_mode_holds_end) {
        return;
    }

    let old_frame = DOM_FILL_MODE_GUARDS.with(|map| {
        let mut map = map.borrow_mut();
        if let Some(entry) = map.get_mut(element_id) {
            entry.generation = entry.generation.wrapping_add(1);
            entry.restore_frame.take()
        } else {
            let captured = raw_style
                .as_deref()
                .and_then(|s| extract_inline_style_property(s, "animation-fill-mode"));
            map.insert(
                element_id.to_owned(),
                DomFillModeGuardEntry {
                    generation: 1,
                    prior_value: captured,
                    restore_frame: None,
                },
            );
            None
        }
    });
    drop(old_frame);

    let _ = el.set_style_property("animation-fill-mode", "forwards");
}

pub(super) fn dom_restore_fill_mode_immediately(element_id: &str) {
    if element_id.is_empty() {
        return;
    }
    let removed = DOM_FILL_MODE_GUARDS.with(|map| map.borrow_mut().remove(element_id));
    if let Some(entry) = removed {
        drop(entry.restore_frame);
        restore_element_fill_mode(element_id, entry.prior_value.as_deref());
    }
}

pub(super) fn dom_schedule_fill_mode_restore(element_id: &str) {
    if element_id.is_empty() {
        return;
    }
    let expected_gen = DOM_FILL_MODE_GUARDS.with(|map| {
        let mut map = map.borrow_mut();
        let entry = map.get_mut(element_id)?;
        if entry.restore_frame.is_some() {
            return None;
        }
        entry.generation = entry.generation.wrapping_add(1);
        Some(entry.generation)
    });
    let Some(expected_gen) = expected_gen else {
        return;
    };

    let eid = element_id.to_owned();
    match oxidase::frame::request_next_frame(move |_| {
        let removed = DOM_FILL_MODE_GUARDS.with(|map| {
            let mut map = map.borrow_mut();
            if map
                .get(&eid)
                .is_some_and(|entry| entry.generation == expected_gen)
            {
                map.remove(&eid)
            } else {
                None
            }
        });
        if let Some(entry) = removed {
            drop(entry.restore_frame);
            restore_element_fill_mode(&eid, entry.prior_value.as_deref());
        }
    }) {
        Ok(guard) => {
            let stale = DOM_FILL_MODE_GUARDS.with(|map| {
                let mut map = map.borrow_mut();
                if let Some(entry) = map.get_mut(element_id)
                    && entry.generation == expected_gen
                {
                    entry.restore_frame = Some(guard);
                    None
                } else {
                    Some(guard)
                }
            });
            drop(stale);
        }
        Err(_) => {
            dom_restore_fill_mode_immediately(element_id);
        }
    }
}

pub(super) struct DomPresenceExitGuard {
    pub(super) active: Rc<Cell<bool>>,
    pub(super) watcher: Rc<RefCell<Option<WatcherGuard>>>,
}

impl Drop for DomPresenceExitGuard {
    fn drop(&mut self) {
        self.active.set(false);
        let old = self.watcher.borrow_mut().take();
        drop(old);
    }
}

pub(super) fn arm_dom_presence_monitor_recursive(
    element_id: String,
    cycle_id: PresenceCloseCycleId,
    active: Rc<Cell<bool>>,
    watcher_slot: Rc<RefCell<Option<WatcherGuard>>>,
    on_settled: Rc<dyn Fn(PresenceCloseCycleId)>,
) {
    let cid_cb = element_id.clone();
    let active_cb = Rc::clone(&active);
    let slot_cb = Rc::clone(&watcher_slot);
    let on_settled_cb = Rc::clone(&on_settled);

    let guard = start_presence_monitor(&element_id, cycle_id, move |event| {
        if !active_cb.get() {
            return;
        }
        match event {
            PresenceMonitorEvent::AnimationEnd {
                cycle_id: event_cycle,
                ..
            } => {
                if is_element_animating(&cid_cb) {
                    arm_dom_presence_monitor_recursive(
                        cid_cb.clone(),
                        event_cycle,
                        Rc::clone(&active_cb),
                        Rc::clone(&slot_cb),
                        Rc::clone(&on_settled_cb),
                    );
                } else {
                    dom_arm_exit_start_fill_mode_guard(&cid_cb);
                    dom_schedule_fill_mode_restore(&cid_cb);
                    active_cb.set(false);
                    on_settled_cb(event_cycle);
                }
            }
            PresenceMonitorEvent::AnimationCancel {
                cycle_id: event_cycle,
                ..
            }
            | PresenceMonitorEvent::TransitionEnd {
                cycle_id: event_cycle,
                ..
            }
            | PresenceMonitorEvent::TransitionCancel {
                cycle_id: event_cycle,
                ..
            } => {
                if is_element_animating(&cid_cb) {
                    arm_dom_presence_monitor_recursive(
                        cid_cb.clone(),
                        event_cycle,
                        Rc::clone(&active_cb),
                        Rc::clone(&slot_cb),
                        Rc::clone(&on_settled_cb),
                    );
                } else {
                    active_cb.set(false);
                    on_settled_cb(event_cycle);
                }
            }
            PresenceMonitorEvent::Fallback {
                cycle_id: event_cycle,
                ..
            } => {
                active_cb.set(false);
                on_settled_cb(event_cycle);
            }
            PresenceMonitorEvent::Stopped { .. } => {}
        }
    });

    if active.get() {
        let old = watcher_slot.borrow_mut().replace(guard);
        drop(old);
    } else {
        guard.stop();
    }
}
