use std::{borrow::Borrow, ops::Deref, rc::Rc};

use dioxus::prelude::*;
use monoxus_core::{
    host::{HostHandle, OverlayDismissReason},
    popover::{
        PopoverHostAdapter, PopoverOpenChangeHandler, lookup_detached_popover_runtime as lookup_core_detached_popover_runtime,
        use_popover_runtime_with_host,
    },
};

pub use monoxus_dom_foundation::foundation::compose::{
    MountedHandle as PopoverMountedHandle, compose_part_event_handlers, compose_part_refs,
    project_as_child,
};

use monoxus_dom_foundation::foundation::{
    browser::{
        FocusOptions, focus_element_sync_or_defer, focus_mounted_handle, get_tabbable_candidates,
        is_body_pointer_events_locked, is_element_focused_by_id,
    },
    host::dom_host,
    keyboard::{NavKey, is_escape_key, is_ime_composing_key, translate_nav_key},
    overlay::{
        AnyPopoverHandle, DismissBehavior, ModalLayerConfig, ModalLayerHandle, ModalShieldPolicy,
        OverlayLayerSpec, PlacementSide, PopupAutoResizeHandle, active_overlay_layers_snapshot,
        compute_dom_activation_direction, is_overlay_escape_consumed, is_topmost_overlay_layer,
        mark_outside_press_propagating, mark_overlay_escape_consumed, sync_overlay_layer_spec,
        use_modal_layer, use_popup_auto_resize, use_trigger_switch_transition,
    },
    state::{ControllableSignal, sync_signal},
};

use super::{state::Popover, types::PopoverInstantType};

struct DomPopoverHostAdapter;

impl PopoverHostAdapter for DomPopoverHostAdapter {
    fn sync_overlay_layer_spec(&self, spec: OverlayLayerSpec) {
        sync_overlay_layer_spec(spec);
    }

    fn is_overlay_escape_consumed(&self) -> bool {
        is_overlay_escape_consumed()
    }

    fn mark_overlay_escape_consumed(&self) {
        mark_overlay_escape_consumed();
    }

    fn is_topmost_overlay_layer(&self, id: &str) -> bool {
        is_topmost_overlay_layer(id)
    }

    fn active_overlay_layers_snapshot(&self) -> Vec<String> {
        active_overlay_layers_snapshot()
    }

    fn mark_outside_press_propagating(&self, id: &str) {
        mark_outside_press_propagating(id);
    }

    fn compute_activation_direction(
        &self,
        _host: HostHandle,
        prev_id: &str,
        next_id: &str,
    ) -> Option<String> {
        compute_dom_activation_direction(prev_id, next_id)
    }

    fn focus_mounted_handle(&self, handle: Option<PopoverMountedHandle>) -> bool {
        focus_mounted_handle(handle)
    }

    fn is_body_pointer_events_locked(&self) -> bool {
        is_body_pointer_events_locked()
    }
}

static DOM_POPOVER_HOST_ADAPTER: DomPopoverHostAdapter = DomPopoverHostAdapter;

pub(crate) fn lookup_detached_popover_runtime(
    handle: &AnyPopoverHandle,
) -> Option<PopoverRuntime> {
    lookup_core_detached_popover_runtime(dom_host().lane_id(), handle).map(PopoverRuntime::from_core)
}

#[derive(Clone)]
pub struct PopoverRuntime {
    core: monoxus_core::popover::PopoverRuntime,
    modal: Option<ModalLayerHandle>,
    auto_resize: Option<PopupAutoResizeHandle>,
}

impl PartialEq for PopoverRuntime {
    fn eq(&self, other: &Self) -> bool {
        self.core == other.core
    }
}

impl Deref for PopoverRuntime {
    type Target = monoxus_core::popover::PopoverRuntime;

    fn deref(&self) -> &Self::Target {
        &self.core
    }
}

impl Borrow<monoxus_core::popover::PopoverRuntime> for PopoverRuntime {
    fn borrow(&self) -> &monoxus_core::popover::PopoverRuntime {
        &self.core
    }
}

pub fn use_popover_runtime<F>(popover: Popover, on_open_change: F) -> PopoverRuntime
where
    F: Fn(bool) + 'static,
{
    use_popover_runtime_inner(popover, None, Rc::new(on_open_change), None, None)
}

pub(crate) fn use_popover_runtime_with_ctl(
    popover: Popover,
    open_ctl: ControllableSignal<bool>,
    handle_active_trigger_id: Option<String>,
    handle_active_trigger_mounted: Option<PopoverMountedHandle>,
) -> PopoverRuntime {
    let fallback: PopoverOpenChangeHandler = Rc::new(move |next_open: bool| {
        open_ctl.set(next_open);
    });
    use_popover_runtime_inner(
        popover,
        Some(open_ctl),
        fallback,
        handle_active_trigger_id,
        handle_active_trigger_mounted,
    )
}

fn use_popover_runtime_inner(
    popover: Popover,
    open_ctl: Option<ControllableSignal<bool>>,
    synced_open_change: PopoverOpenChangeHandler,
    handle_active_trigger_id: Option<String>,
    handle_active_trigger_mounted: Option<PopoverMountedHandle>,
) -> PopoverRuntime {
    let core = use_popover_runtime_with_host(
        popover.clone(),
        open_ctl,
        synced_open_change,
        handle_active_trigger_id,
        handle_active_trigger_mounted,
        dom_host(),
        &DOM_POPOVER_HOST_ADAPTER,
    );

    let effective_content_id = core.content_element_id();
    let effective_trigger_id = core.effective_trigger_id();
    let effective_wrapper_id = core.effective_wrapper_id();
    let registered_positioner_id = core
        .state
        .positioner_id
        .read()
        .clone()
        .filter(|id| !id.is_empty());
    let floating_content_target_id = registered_positioner_id
        .clone()
        .unwrap_or_else(|| effective_content_id.clone());

    let is_modal = popover.lifecycle().is_modal();
    let dynamic_branches = core.branches_signal().read().clone();
    let portal_id = popover.relationships().scope().qualify("portal");
    let mut modal_keep_ids = vec![
        effective_wrapper_id,
        effective_content_id.clone(),
        portal_id,
    ];
    if !effective_trigger_id.is_empty() && !modal_keep_ids.contains(&effective_trigger_id) {
        modal_keep_ids.push(effective_trigger_id.clone());
    }
    if !is_modal {
        for tid in core.state.registered_trigger_ids.read().iter() {
            if !modal_keep_ids.contains(tid) {
                modal_keep_ids.push(tid.clone());
            }
        }
        if let Ok(guard) = core.state.attached_handle.try_read()
            && let Some((ref handle, _)) = *guard
        {
            for tid in handle.registered_trigger_ids() {
                if !modal_keep_ids.contains(&tid) {
                    modal_keep_ids.push(tid);
                }
            }
        }
    }
    for branch in popover.lifecycle().dismiss_layer().branches() {
        if !modal_keep_ids.contains(branch) {
            modal_keep_ids.push(branch.clone());
        }
    }
    for branch in &dynamic_branches {
        if !modal_keep_ids.contains(branch) {
            modal_keep_ids.push(branch.clone());
        }
    }

    let effective_scroll_lock = (*core.state.scroll_lock_override.read())
        .unwrap_or_else(|| *popover.lifecycle().scroll_lock_policy());
    let effective_pbpe = core
        .state
        .prevent_body_pointer_events_override
        .read()
        .unwrap_or(true);
    let wants_scroll_lock = effective_scroll_lock.is_enabled();
    let modal_layer_active = popover.is_open() && (is_modal || wants_scroll_lock);
    let modal = use_modal_layer(
        modal_layer_active,
        ModalLayerConfig {
            lock_id: popover.relationships().root_id().to_owned(),
            keep_ids: modal_keep_ids,
            shield_policy: if is_modal {
                ModalShieldPolicy::InertAndAriaHidden
            } else {
                ModalShieldPolicy::None
            },
            prevent_scroll: wants_scroll_lock,
            prevent_body_pointer_events: is_modal && effective_pbpe,
            restore_delay: effective_scroll_lock.restore_delay(),
        },
    );

    let (vp_current_id, vp_previous_id) = core
        .state
        .viewport_ids
        .read()
        .clone()
        .map(|(c, p)| (Some(c), Some(p)))
        .unwrap_or((None, None));
    let auto_resize = use_popup_auto_resize(
        popover.is_open(),
        core.should_render_content() && !core.is_hidden(),
        core.content_key(),
        effective_content_id,
        registered_positioner_id,
        vp_previous_id,
        vp_current_id,
        Some(core.state.floating),
    );
    {
        let it_clear = core.state.instant_type;
        let it_restore = core.state.instant_type;
        use_trigger_switch_transition(
            popover.is_open(),
            effective_trigger_id,
            floating_content_target_id,
            Rc::new(move || {
                let mut it = it_clear;
                if it
                    .try_peek()
                    .is_ok_and(|v| *v != Some(PopoverInstantType::Dismiss))
                {
                    sync_signal(&mut it, None);
                }
            }),
            Rc::new(move || {
                let mut it = it_restore;
                sync_signal(&mut it, Some(PopoverInstantType::TriggerChange));
            }),
        );
    }

    let is_open_now = popover.is_open();
    let should_render_now = core.should_render_content();
    use_effect(use_reactive(
        (&is_open_now, &should_render_now),
        move |(open_now, render_now)| {
            if !open_now && !render_now {
                auto_resize.reset();
            }
        },
    ));

    PopoverRuntime {
        core,
        modal: Some(modal),
        auto_resize: Some(auto_resize),
    }
}

impl PopoverRuntime {
    fn from_core(core: monoxus_core::popover::PopoverRuntime) -> Self {
        Self {
            core,
            modal: None,
            auto_resize: None,
        }
    }

    pub fn should_render_portal(&self) -> bool {
        self.core.should_render_portal()
    }

    pub fn should_render_content(&self) -> bool {
        self.core.should_render_content()
    }

    pub fn should_force_pointer_events_auto(&self) -> bool {
        self.core.should_force_pointer_events_auto()
            || self
                .modal
                .is_some_and(|modal| modal.should_force_pointer_events_auto())
    }

    pub fn mount_anchor(&self) -> impl FnMut(MountedEvent) + 'static {
        self.core.mount_anchor()
    }

    pub fn placement(&self) -> Option<monoxus_dom_foundation::foundation::overlay::FloatingPlacement> {
        self.core.placement()
    }

    pub fn outside_pointer_down(&self) -> impl FnMut(Event<PointerData>) + 'static {
        self.core.outside_pointer_down()
    }

    pub fn outside_focus_in(&self) -> impl FnMut(Event<FocusData>) + 'static {
        self.core.outside_focus_in()
    }

    pub fn popup_size(&self) -> Option<(f32, f32)> {
        self.auto_resize
            .and_then(|ar| ar.committed_size().map(|s| (s.width(), s.height())))
            .or_else(|| self.core.popup_size())
    }

    pub fn previous_popup_size(&self) -> Option<(f32, f32)> {
        self.auto_resize
            .and_then(|ar| ar.previous_size().map(|s| (s.width(), s.height())))
            .or_else(|| self.core.previous_popup_size())
    }

    pub fn popup_size_vars(&self) -> Option<String> {
        self.auto_resize.and_then(|ar| ar.popup_size_vars())
    }

    pub fn positioner_size_vars(&self) -> Option<String> {
        self.auto_resize.and_then(|ar| ar.positioner_size_vars())
    }

    pub fn popup_anchoring_style(&self, side: PlacementSide, is_rtl: bool) -> Option<&'static str> {
        let has_viewport = self.core.state.viewport_ids.read().is_some();
        self.auto_resize
            .and_then(|ar| ar.anchoring_style(side, is_rtl, has_viewport))
    }

    pub fn auto_resize(&self) -> PopupAutoResizeHandle {
        self.auto_resize
            .expect("PopoverRuntime::auto_resize requires a root-mounted PopoverRuntime")
    }

    pub fn measure_popup_size(&self, popup_id: &str) {
        let Some(ar) = self.auto_resize else {
            return;
        };
        let pos_id = self
            .core
            .state
            .positioner_id
            .try_peek()
            .ok()
            .and_then(|g| g.clone());
        let (cur_id, prev_id) = self
            .core
            .state
            .viewport_ids
            .try_peek()
            .ok()
            .and_then(|g| g.clone())
            .map(|(c, p)| (Some(c), Some(p)))
            .unwrap_or((None, None));
        ar.measure_and_transition(
            popup_id,
            pos_id.as_deref(),
            prev_id.as_deref(),
            cur_id.as_deref(),
            Some(self.core.state.floating),
        );
    }

    pub fn clear_popup_size(&self) {
        if let Some(ar) = self.auto_resize {
            ar.reset();
        }
        self.core.clear_popup_size();
    }

    pub fn escape_keydown(&self) -> impl FnMut(Event<KeyboardData>) + 'static {
        let runtime = self.clone();
        move |event| {
            if is_ime_composing_key(&event) {
                return;
            }
            if runtime.handle_tab_keydown(&event) {
                return;
            }
            let _ = runtime.handle_escape_keydown(&event);
        }
    }

    fn handle_escape_keydown(&self, evt: &KeyboardEvent) -> bool {
        if !self.core.state.dismiss.is_alive()
            || is_ime_composing_key(evt)
            || !is_escape_key(&evt.key())
        {
            return false;
        }
        let escape_behavior = self
            .core
            .state
            .escape_key_down_behavior
            .try_peek()
            .ok()
            .and_then(|b| *b)
            .unwrap_or(DismissBehavior::Close);
        if !escape_behavior.dismisses()
            || is_overlay_escape_consumed()
            || !self.core.state.dismiss.is_topmost()
        {
            return false;
        }

        let bubbles_escape = escape_behavior.bubbles();
        let decision = self
            .core
            .state
            .dismiss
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

    fn handle_tab_keydown(&self, evt: &KeyboardEvent) -> bool {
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
pub(crate) fn popover_document_path_is_outside(popover: &Popover, path_ids: &[String]) -> bool {
    !popover_document_path_is_inside(popover, path_ids)
}

#[cfg(test)]
pub(crate) fn popover_document_path_is_inside(popover: &Popover, path_ids: &[String]) -> bool {
    let relationships = popover.relationships();
    let focus_guards = popover.lifecycle().focus_guards();
    let dismiss_layer = popover.lifecycle().dismiss_layer();

    path_ids.iter().any(|id| {
        id == relationships.content_id()
            || id == relationships.trigger_id()
            || id == relationships.anchor_id()
            || id == focus_guards.before()
            || id == focus_guards.after()
            || dismiss_layer.branches().iter().any(|branch| branch == id)
    })
}

#[cfg(test)]
mod tests {
    use monoxus_core::popover::popover_content_css_variables;
    use monoxus_dom_foundation::foundation::overlay::{
        GeometryVars, Presence, PresenceController, PresenceState, serialize_css_custom_properties,
    };

    #[test]
    fn phase_3_7_step_4_popover_presence_lane_retains_content_until_close_completion() {
        let presence = Presence::new(true).with_retained_mount(true);
        let mut controller = PresenceController::new(presence.desired_present())
            .with_retained_mount(presence.retain_mount());

        let close = controller.sync(false);
        let cycle_id = close.started_close_cycle().unwrap();

        assert_eq!(close.state(), PresenceState::Suspended);
        assert!(controller.should_render());

        assert!(controller.complete_close_cycle(cycle_id));
        assert!(!controller.should_render());
    }

    #[test]
    fn popover_content_css_variables_include_monoxus_and_radix_compatibility_names() {
        let default_geometry = GeometryVars::new(
            "popover", 24.0, 44.0, 26.0, 0.0, 120.0, 80.0, 40.0, 16.0, 30.0, 12.0,
        );
        assert_eq!(
            default_geometry.css_get("--ui-popover-floating-x"),
            Some("24px".to_string())
        );

        let geometry = default_geometry.with_css_prefix("monoxus");
        let variables = popover_content_css_variables(&geometry);
        let serialized = serialize_css_custom_properties(&variables);

        assert!(serialized.contains("--monoxus-popover-floating-x: 24px;"));
        assert!(serialized.contains("--monoxus-popover-content-transform-origin: 26px 0px;"));
        assert!(serialized.contains("--monoxus-popover-content-available-width: 120px;"));
        assert!(serialized.contains("--monoxus-popover-content-available-height: 80px;"));
        assert!(serialized.contains("--radix-popover-content-transform-origin: 26px 0px;"));
        assert!(serialized.contains("--radix-popover-trigger-height: 16px;"));
    }

    #[test]
    fn popover_readiness_guard_requires_positive_content_dimensions() {
        let zero_geom = GeometryVars::new(
            "popover", 0.0, 0.0, 0.0, 0.0, 100.0, 100.0, 50.0, 20.0, 0.0, 0.0,
        );
        assert!(!(zero_geom.content_width() > 0.0 && zero_geom.content_height() > 0.0));

        let non_zero_geom = GeometryVars::new(
            "popover", 0.0, 0.0, 0.0, 0.0, 100.0, 100.0, 50.0, 20.0, 100.0, 50.0,
        );
        assert!(non_zero_geom.content_width() > 0.0 && non_zero_geom.content_height() > 0.0);
    }
}
