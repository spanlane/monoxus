use std::{borrow::Borrow, ops::Deref};

use dioxus::prelude::*;
use monoxus_core::{
    dialog::{DialogHostAdapter, use_dialog_runtime_with_host},
    host::OverlayDismissReason,
};
use monoxus_dom_foundation::foundation::{
    browser::{
        FocusOptions, focus_element_sync_or_defer, get_tabbable_candidates,
        is_body_pointer_events_locked, is_element_focused_by_id,
    },
    host::dom_host,
    keyboard::{NavKey, is_escape_key, is_ime_composing_key, translate_nav_key},
    overlay::{
        ModalLayerConfig, ModalLayerHandle, ModalShieldPolicy, OverlayLayerSpec,
        is_overlay_escape_consumed, mark_overlay_escape_consumed, sync_overlay_layer_spec,
        use_modal_layer_with_scroll_lock,
    },
};

pub use monoxus_dom_foundation::foundation::compose::{
    compose_part_event_handlers, compose_part_refs, project_as_child,
};

use super::state::Dialog;

struct DomDialogHostAdapter;

impl DialogHostAdapter for DomDialogHostAdapter {
    fn is_body_pointer_events_locked(&self) -> bool {
        is_body_pointer_events_locked()
    }

    fn is_element_focused_by_id(&self, id: &str) -> bool {
        is_element_focused_by_id(id)
    }

    fn sync_overlay_layer_spec(&self, spec: OverlayLayerSpec) {
        sync_overlay_layer_spec(spec);
    }
}

static DOM_DIALOG_HOST_ADAPTER: DomDialogHostAdapter = DomDialogHostAdapter;

#[derive(Clone)]
pub struct DialogRuntime {
    core: monoxus_core::dialog::DialogRuntime,
    modal_layer: ModalLayerHandle,
}

impl Deref for DialogRuntime {
    type Target = monoxus_core::dialog::DialogRuntime;

    fn deref(&self) -> &Self::Target {
        &self.core
    }
}

impl Borrow<monoxus_core::dialog::DialogRuntime> for DialogRuntime {
    fn borrow(&self) -> &monoxus_core::dialog::DialogRuntime {
        &self.core
    }
}

pub fn use_dialog_runtime(dialog: Dialog) -> DialogRuntime {
    let core = use_dialog_runtime_with_host(dialog.clone(), dom_host(), &DOM_DIALOG_HOST_ADAPTER);

    let is_open = dialog.is_open();
    let effective_content_id = core.content_element_id();
    let effective_overlay_id = core.overlay_element_id();
    let effective_viewport_id = core.viewport_element_id();
    let portal_id = dialog.relationships().scope().qualify("portal");

    let mut keep_ids = vec![
        effective_content_id,
        effective_overlay_id,
        effective_viewport_id,
        portal_id,
    ];
    for branch in dialog.lifecycle().dismiss_layer().branches() {
        if !keep_ids.contains(branch) {
            keep_ids.push(branch.clone());
        }
    }
    for branch in core.branches_signal().read().iter() {
        if !keep_ids.contains(branch) {
            keep_ids.push(branch.clone());
        }
    }

    let effective_scroll_lock = (*core.state.scroll_lock_override.read())
        .unwrap_or_else(|| *dialog.lifecycle().scroll_lock_policy());
    let effective_pbpe = core
        .state
        .prevent_body_pointer_events_override
        .read()
        .unwrap_or_else(|| effective_scroll_lock.prevent_body_pointer_events());

    let mode = dialog.lifecycle().mode();
    let scroll_lock_active = if effective_scroll_lock.restore_delay().is_some() {
        is_open && mode.locks_scroll()
    } else {
        core.state.content_presence.is_open_or_exiting() && mode.locks_scroll()
    };
    let modal_layer = use_modal_layer_with_scroll_lock(
        is_open && mode.is_modal(),
        scroll_lock_active,
        ModalLayerConfig {
            lock_id: dialog.relationships().root_id().to_string(),
            keep_ids,
            shield_policy: ModalShieldPolicy::InertAndAriaHidden,
            prevent_scroll: effective_scroll_lock.is_enabled(),
            prevent_body_pointer_events: effective_pbpe,
            restore_delay: effective_scroll_lock.restore_delay(),
        },
    );

    DialogRuntime { core, modal_layer }
}

impl DialogRuntime {
    pub fn should_render_portal(&self) -> bool {
        self.core.should_render_portal()
    }

    pub fn should_render_overlay(&self) -> bool {
        self.core.should_render_overlay()
    }

    pub fn should_render_content(&self) -> bool {
        self.core.should_render_content()
    }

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
        let escape_behavior = self.core.effective_escape_behavior();
        let listen_escape = escape_behavior.dismisses();
        if !listen_escape
            || is_overlay_escape_consumed()
            || !self.core.state.dismiss_layer.is_topmost()
        {
            return false;
        }

        let bubbles_escape = escape_behavior.bubbles();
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

#[cfg(test)]
mod tests {
    use monoxus_dom_foundation::foundation::overlay::{
        Presence, PresenceController, PresenceState,
    };

    #[test]
    fn phase_3_7_step_4_dialog_presence_lane_keeps_portal_alive_until_both_roots_unmount() {
        let presence = Presence::new(true).with_retained_mount(true);
        let mut overlay = PresenceController::new(presence.desired_present())
            .with_retained_mount(presence.retain_mount());
        let mut content = PresenceController::new(presence.desired_present())
            .with_retained_mount(presence.retain_mount());

        let overlay_close = overlay.sync(false);
        let content_close = content.sync(false);
        let overlay_cycle = overlay_close.started_close_cycle().unwrap();
        let content_cycle = content_close.started_close_cycle().unwrap();

        assert_eq!(overlay_close.state(), PresenceState::Suspended);
        assert_eq!(content_close.state(), PresenceState::Suspended);
        assert!(overlay.should_render() || content.should_render());
        assert!(overlay.should_render());
        assert!(content.should_render());

        assert!(overlay.complete_close_cycle(overlay_cycle));
        assert!(overlay.should_render() || content.should_render());
        assert!(!overlay.should_render());
        assert!(content.should_render());

        assert!(content.complete_close_cycle(content_cycle));
        assert!(!(overlay.should_render() || content.should_render()));
        assert!(!overlay.should_render());
        assert!(!content.should_render());
    }
}
