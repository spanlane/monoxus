use std::{borrow::Borrow, ops::Deref};

use dioxus::prelude::*;
pub use monoxus_core::drawer::{
    DRAWER_MOUSE_SLOP_PX, DRAWER_TOUCH_SLOP_PX, DrawerDragMoveOutcome, DrawerMountedHandle,
    DrawerSwipeReleaseResult, DrawerVisualMetrics, SwipeReleaseGuardState,
};
use monoxus_core::{
    drawer::{DrawerHostAdapter, use_drawer_runtime_with_host},
    host::OverlayDismissReason,
};
use monoxus_dom_foundation::foundation::{
    browser::{
        FocusOptions, focus_element_sync_or_defer, get_element_client_rect, get_root_font_size,
        get_tabbable_candidates, get_viewport_size_sync, is_body_pointer_events_locked,
        is_element_focused_by_id,
    },
    host::dom_host,
    keyboard::{NavKey, is_escape_key, is_ime_composing_key, translate_nav_key},
    overlay::{
        ModalLayerConfig, ModalLayerHandle, ModalShieldPolicy, OverlayLayerSpec,
        is_overlay_escape_consumed, mark_overlay_escape_consumed, sync_overlay_layer_spec,
        use_modal_layer_with_scroll_lock,
    },
};
use ui_sdk::drawer::DrawerState;

struct DomDrawerHostAdapter;

impl DrawerHostAdapter for DomDrawerHostAdapter {
    fn viewport_extent(&self, is_vertical: bool) -> Option<f64> {
        get_viewport_size_sync().map(|(w, h)| if is_vertical { h } else { w })
    }

    fn root_font_size(&self) -> f64 {
        get_root_font_size()
    }

    fn element_extent(&self, id: &str, is_vertical: bool) -> Option<f64> {
        if let Some(doc) = oxidase::dom::Document::current()
            && let Some(el) = doc.element_by_id(id)
            && let Some(rect) = el.offset_rect()
        {
            let size = if is_vertical { rect.height } else { rect.width };
            if size.is_finite() && size > 0.0 {
                return Some(size);
            }
        }
        if let Some(rect) = get_element_client_rect(id) {
            let size = if is_vertical { rect.height } else { rect.width };
            if size.is_finite() && size > 0.0 {
                return Some(size);
            }
        }
        None
    }

    fn is_body_pointer_events_locked(&self) -> bool {
        is_body_pointer_events_locked()
    }

    fn sync_overlay_layer_spec(&self, spec: OverlayLayerSpec) {
        sync_overlay_layer_spec(spec);
    }

    fn on_swipe_dismiss_begin(&self, popup_id: &str, backdrop_id: &str) {
        if let Some(doc) = oxidase::dom::Document::current() {
            if let Some(popup_el) = doc.element_by_id(popup_id) {
                popup_el.set_attribute("data-swipe-dismiss", "");
                popup_el.set_attribute("data-ending-style", "");
            }
            if let Some(backdrop_el) = doc.element_by_id(backdrop_id) {
                backdrop_el.set_attribute("data-swipe-dismiss", "");
            }
        }
    }

    fn on_swipe_dismiss_revert(&self, popup_id: &str, backdrop_id: &str) {
        if let Some(doc) = oxidase::dom::Document::current() {
            if let Some(popup_el) = doc.element_by_id(popup_id) {
                popup_el.remove_attribute("data-swipe-dismiss");
                popup_el.remove_attribute("data-ending-style");
            }
            if let Some(backdrop_el) = doc.element_by_id(backdrop_id) {
                backdrop_el.remove_attribute("data-swipe-dismiss");
                backdrop_el.remove_attribute("data-ending-style");
            }
        }
    }
}

static DOM_DRAWER_HOST_ADAPTER: DomDrawerHostAdapter = DomDrawerHostAdapter;

#[derive(Clone)]
pub struct DrawerRuntime {
    core: monoxus_core::drawer::DrawerRuntime,
    modal_layer: ModalLayerHandle,
}

impl Deref for DrawerRuntime {
    type Target = monoxus_core::drawer::DrawerRuntime;

    fn deref(&self) -> &Self::Target {
        &self.core
    }
}

impl Borrow<monoxus_core::drawer::DrawerRuntime> for DrawerRuntime {
    fn borrow(&self) -> &monoxus_core::drawer::DrawerRuntime {
        &self.core
    }
}

pub fn use_drawer_runtime(drawer: DrawerState) -> DrawerRuntime {
    let core = use_drawer_runtime_with_host(drawer.clone(), dom_host(), &DOM_DRAWER_HOST_ADAPTER);

    let is_open = drawer.is_open();
    let is_modal_layer = drawer.effective_mode().is_modal();
    let effective_popup_id = core.popup_element_id();
    let effective_viewport_id = core.viewport_element_id();
    let effective_backdrop_id = core.backdrop_element_id();
    let portal_id = drawer.relationships().scope().qualify("portal");

    let mut keep_ids = vec![
        effective_popup_id,
        effective_viewport_id,
        effective_backdrop_id,
        portal_id,
    ];
    for branch in drawer.dismiss_layer().branches() {
        if !keep_ids.contains(branch) {
            keep_ids.push(branch.clone());
        }
    }
    for branch in core.branches_signal().read().iter() {
        if !keep_ids.contains(branch) {
            keep_ids.push(branch.clone());
        }
    }

    // Modal shielding, scroll lock, and body pointer lock engage strictly on `DrawerMode::Modal`.
    // Hold scroll lock while popup or backdrop is exiting so the scrollbar does not reappear
    // mid-close transition, while releasing inert shielding and body pointer-events immediately.
    let scroll_lock_active = is_modal_layer
        && (core.state.popup_presence.is_open_or_exiting()
            || core.state.backdrop_presence.is_open_or_exiting());
    let modal_layer = use_modal_layer_with_scroll_lock(
        is_open && is_modal_layer,
        scroll_lock_active,
        ModalLayerConfig {
            lock_id: drawer.relationships().root_id().to_string(),
            keep_ids,
            shield_policy: ModalShieldPolicy::InertAndAriaHidden,
            prevent_scroll: true,
            prevent_body_pointer_events: true,
            restore_delay: None,
        },
    );

    DrawerRuntime { core, modal_layer }
}

impl DrawerRuntime {
    pub fn should_force_pointer_events_auto(&self) -> bool {
        self.modal_layer.should_force_pointer_events_auto() || is_body_pointer_events_locked()
    }

    pub(crate) fn handle_escape_keydown(&self, evt: &KeyboardEvent) -> bool {
        if !self.core.state.dismiss_layer.is_alive()
            || is_ime_composing_key(evt)
            || !is_escape_key(&evt.key())
        {
            return false;
        }
        let listen_escape = self.core.is_dismissible();
        if !listen_escape
            || is_overlay_escape_consumed()
            || !self.core.state.dismiss_layer.is_topmost()
        {
            return false;
        }

        let bubbles_escape = false;
        let decision = self
            .core
            .state
            .dismiss_layer
            .dispatch_reason(OverlayDismissReason::Escape);
        if !decision.consumed {
            return false;
        }
        if !decision.canceled {
            evt.prevent_default();
        }
        if !bubbles_escape && !decision.allow_propagation {
            evt.stop_propagation();
            mark_overlay_escape_consumed();
        }
        true
    }

    pub(crate) fn handle_tab_keydown(&self, evt: &KeyboardEvent) -> bool {
        if !self.core.state.focus_scope.is_alive() || is_ime_composing_key(evt) {
            return false;
        }
        if translate_nav_key(&evt.key()) != Some(NavKey::Tab) {
            return false;
        }
        let Some(cfg) = self.core.state.focus_scope.config() else {
            return false;
        };
        if !cfg.trap_focus || !cfg.loop_focus || cfg.container_id.is_empty() {
            return false;
        }

        let candidates = get_tabbable_candidates(&cfg.container_id);
        if candidates.is_empty() {
            evt.prevent_default();
            focus_element_sync_or_defer(&cfg.container_id, FocusOptions::new(true));
            return true;
        }

        let shift = evt.modifiers().shift();
        let active_idx = candidates.iter().position(|id| is_element_focused_by_id(id));

        let next_target = match (active_idx, shift) {
            (Some(0), true) => candidates.last(),
            (Some(idx), false) if idx + 1 == candidates.len() => candidates.first(),
            (None, true) => candidates.last(),
            (None, false) => candidates.first(),
            _ => None,
        };

        if let Some(target_id) = next_target {
            evt.prevent_default();
            focus_element_sync_or_defer(
                target_id,
                FocusOptions::with_focus_visible(true, Some(true)),
            );
            true
        } else {
            false
        }
    }
}
