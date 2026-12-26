//! DOM lane host capability adapter (`DomHostAdapter`) implementing `monoxus-core`'s
//! orthogonal [`FocusHost`], [`ClockHost`], [`AnnounceHost`], [`ScrollHost`],
//! [`OverlayPointerHost`], [`OverlayFocusHost`], [`OverlayDismissHost`],
//! [`OverlayPresenceHost`], [`OverlayFloatingHost`], and [`OverlayAnimatingHost`] traits.

use std::any::Any;
use std::cell::{Cell, RefCell};
use std::future::Future;
use std::pin::Pin;
use std::rc::{Rc, Weak};
use std::time::Duration;

use oxidase::dom::FocusOptions;
use ui_sdk::foundation::overlay::{
    dismiss::DismissBehavior,
    floating::{
        FloatingPlacement, FloatingPositionMethod, Size as FloatingSize, normalize_hoisted_z_index,
    },
    focus::CloseFocusLocation,
    grace::{Point2D, Rect2D},
    presence::PresenceCloseCycleId,
};

pub use monoxus_core::host::*;

use crate::foundation::browser::{
    DomChildrenSnapshot, FloatingAutoUpdateEvent, capture_children_snapshot,
    computed_z_index_for_element, get_element_box_padding_and_gap, get_element_computed_z_index,
    get_element_offset_rect, get_element_scroll_metrics, get_viewport_size,
    mount_children_snapshot, prefers_reduced_motion, scroll_element_to, set_element_style_property,
    start_document_pointer_stream, start_floating_auto_update_monitor, watch_animations_finish,
};
use crate::foundation::compose::MountedHandle;
use crate::foundation::overlay::{
    EscapeDispatchResult, FloatingMonitorSpec, OverlayAnchor, VirtualOverlayPositionConfig,
    acquire_modal_pointer_lock, compute_virtual_overlay_position,
    default_floating_position_method, ensure_active_overlay_layer, is_topmost_overlay_layer,
    is_topmost_overlay_layer_for_outside_press, mark_outside_press_propagating,
    register_overlay_escape_handler_with_result, release_modal_pointer_lock,
    replace_active_overlay_layer, resolve_effective_position_method, sync_overlay_layer_spec,
    unregister_overlay_escape_handler,
};

mod overlay_state;
#[cfg(test)]
pub(crate) use self::overlay_state::dom_dismiss_dispatch_pointer_down_outside;
pub(crate) use self::overlay_state::{dom_dismiss_reset_interaction, dom_dismiss_stop_watcher};
use self::overlay_state::{
    DOM_DISMISS_LAYERS, DomDismissLayerGuard, DomDismissLayerState, DomPresenceExitGuard,
    arm_dom_presence_monitor_recursive, dom_arm_exit_start_fill_mode_guard,
    dom_restore_fill_mode_immediately, dom_schedule_fill_mode_restore,
    overlay_spec_from_registration, rearm_dom_dismiss_watcher,
};

#[cfg(test)]
mod tests;

/// Dedicated lane identifier for the outer DOM (`monoxus`) lane.
pub const DOM_LANE_ID: u64 = 1;

struct DomTimerGuard {
    armed: Rc<Cell<bool>>,
    task: Option<dioxus::core::Task>,
    runtime: Weak<dioxus::core::Runtime>,
}

impl Drop for DomTimerGuard {
    fn drop(&mut self) {
        self.armed.set(false);
        if let Some(task) = self.task.take() {
            if dioxus::core::Runtime::try_current().is_some() {
                task.cancel();
            } else if let Some(rt) = self.runtime.upgrade() {
                rt.in_scope(dioxus::core::ScopeId::ROOT, || task.cancel());
            }
        }
    }
}

struct DomFrameGuard {
    armed: Rc<Cell<bool>>,
    _guard: oxidase::frame::FrameRequestGuard,
}

impl Drop for DomFrameGuard {
    fn drop(&mut self) {
        self.armed.set(false);
    }
}

/// Opaque DOM element handle stored inside [`HostFocusTarget::Opaque`].
#[derive(Clone, Debug)]
pub(crate) struct DomElementNode(pub(crate) oxidase::dom::Element);

impl HostFocusNode for DomElementNode {
    fn as_any(&self) -> &dyn Any {
        self
    }

    fn eq_node(&self, other: &dyn HostFocusNode) -> bool {
        let Some(other) = other.as_any().downcast_ref::<DomElementNode>() else {
            return false;
        };
        if let (Some(a), Some(b)) = (self.0.id(), other.0.id())
            && !a.is_empty()
            && !b.is_empty()
        {
            return a == b;
        }
        self.0.contains(&other.0) && other.0.contains(&self.0)
    }
}

/// Zero-sized DOM lane adapter implementing all `monoxus-core` host capability traits.
pub struct DomHostAdapter;

impl FocusHost for DomHostAdapter {
    fn focus_by_id(&self, id: &str, request: FocusRequest) {
        crate::foundation::browser::focus::focus_element_sync_or_defer(
            id,
            FocusOptions::new(request.prevent_scroll),
        );
    }

    fn blur_by_id(&self, id: &str) {
        if id.is_empty() {
            return;
        }
        if let Some(doc) = oxidase::dom::Document::current()
            && let Some(el) = doc.element_by_id(id)
        {
            let _ = el.blur_sync();
        }
    }

    fn query_descendant_order(
        &self,
        root_id: &str,
        candidate_ids: &[&str],
    ) -> Option<Vec<String>> {
        crate::foundation::browser::floating_measure::query_descendant_order(
            root_id,
            candidate_ids,
        )
        .ok()
    }

    fn is_focus_within(&self, id: &str) -> bool {
        crate::foundation::browser::focus::is_focus_within_element(id)
    }
}

impl ClockHost for DomHostAdapter {
    fn now_ms(&self) -> Option<u64> {
        Some(oxidase::time::monotonic_now_ms().max(0.0) as u64)
    }

    fn now_ms_f64(&self) -> Option<f64> {
        Some(oxidase::time::monotonic_now_ms())
    }

    fn local_today_ymd(&self) -> (i32, u8, u8) {
        oxidase::time::local_today_ymd()
    }

    fn set_timeout(&self, delay_ms: u64, on_fire: Rc<dyn Fn()>) -> Option<HostGuard> {
        let live_scope = crate::foundation::browser::LiveScopeHandle::capture_current()?;
        let runtime_weak = live_scope.runtime_weak();
        let armed = Rc::new(Cell::new(true));
        let armed_for_task = Rc::clone(&armed);

        let task = crate::foundation::browser::spawn_root_task(async move {
            futures_timer::Delay::new(Duration::from_millis(delay_ms)).await;
            if !armed_for_task.get() {
                return;
            }
            armed_for_task.set(false);
            live_scope.run(|| on_fire());
        });

        Some(HostGuard::new(DomTimerGuard {
            armed,
            task: Some(task),
            runtime: runtime_weak,
        }))
    }

    fn schedule_next_frame(&self, on_fire: Rc<dyn Fn()>) -> Option<HostGuard> {
        let live_scope = crate::foundation::browser::LiveScopeHandle::capture_current();
        let armed = Rc::new(Cell::new(true));
        let armed_cb = Rc::clone(&armed);
        let guard = oxidase::frame::request_next_frame(move |_| {
            if !armed_cb.get() {
                return;
            }
            armed_cb.set(false);
            if let Some(scope) = &live_scope {
                scope.run(|| on_fire());
            } else {
                on_fire();
            }
        })
        .ok()?;
        Some(HostGuard::new(DomFrameGuard {
            armed,
            _guard: guard,
        }))
    }
}

impl AnnounceHost for DomHostAdapter {
    fn announce_polite(&self, text: &str) {
        crate::foundation::browser::announce::dispatch_dom_announce_polite(text);
    }
}

impl ScrollHost for DomHostAdapter {
    fn viewport_scroll_metrics(&self, id: &str) -> Option<ScrollMetrics> {
        if id.is_empty() {
            return None;
        }
        get_element_scroll_metrics(id)
    }

    fn node_box_padding_and_gap(&self, id: &str) -> Option<(f32, f32, f32)> {
        get_element_box_padding_and_gap(id)
    }

    fn scroll_to(&self, id: &str, x: f32, y: f32, smooth: bool) -> bool {
        scroll_element_to(id, f64::from(x), f64::from(y), smooth)
    }

    fn prefers_reduced_motion(&self) -> bool {
        prefers_reduced_motion()
    }
}

impl OverlayPointerHost for DomHostAdapter {
    fn subscribe_pointer_move(
        &self,
        on_move: Rc<dyn Fn(Point2D, OverlayPointerKind)>,
    ) -> Option<HostGuard> {
        let guard =
            start_document_pointer_stream(move |point| on_move(point, OverlayPointerKind::Mouse))
                .into_watcher_guard();
        Some(HostGuard::new(guard))
    }

    fn element_rect(&self, id: &str) -> Option<Rect2D> {
        crate::foundation::browser::floating_measure::get_element_client_rect(id)
    }
}

impl OverlayFocusHost for DomHostAdapter {
    fn capture_active_target(&self, container_id: &str) -> Option<HostFocusTarget> {
        crate::foundation::browser::focus::ensure_dom_keyboard_modality_tracker();
        let doc = oxidase::dom::Document::current()?;
        let active = doc.active_element()?;
        if !active.is_connected() || matches!(active.tag_name().as_deref(), Some("body" | "html")) {
            return None;
        }
        if !container_id.is_empty()
            && let Some(container) = doc.element_by_id(container_id)
            && container.contains(&active)
        {
            return None;
        }
        let dom_id = active.id().filter(|id| !id.is_empty());
        Some(HostFocusTarget::Opaque {
            node: Rc::new(DomElementNode(active)),
            dom_id,
        })
    }

    fn classify_close_location(&self, container_id: &str) -> CloseFocusLocation {
        let Some(doc) = oxidase::dom::Document::current() else {
            return CloseFocusLocation::LostToBody;
        };
        let Some(active) = doc.active_element() else {
            return CloseFocusLocation::LostToBody;
        };
        if !active.is_connected() || matches!(active.tag_name().as_deref(), Some("body" | "html")) {
            return CloseFocusLocation::LostToBody;
        }
        if !container_id.is_empty()
            && (crate::foundation::browser::focus::is_focus_within_element(container_id)
                || doc
                    .element_by_id(container_id)
                    .is_some_and(|container| container.contains(&active)))
        {
            return CloseFocusLocation::Inside;
        }
        CloseFocusLocation::Outside
    }

    fn is_target_eligible(&self, target: &HostFocusTarget) -> bool {
        match target {
            HostFocusTarget::Opaque { node, .. } => node
                .as_any()
                .downcast_ref::<DomElementNode>()
                .is_some_and(|n| crate::foundation::browser::focus::is_element_focusable(&n.0)),
            HostFocusTarget::Id(id) => {
                !id.is_empty()
                    && oxidase::dom::Document::current()
                        .and_then(|doc| doc.element_by_id(id))
                        .is_some_and(|el| {
                            crate::foundation::browser::focus::is_element_focusable(&el)
                        })
            }
        }
    }

    fn is_target_within(&self, container_id: &str, target: &HostFocusTarget) -> bool {
        if container_id.is_empty() {
            return false;
        }
        let Some(doc) = oxidase::dom::Document::current() else {
            return false;
        };
        let Some(container) = doc.element_by_id(container_id) else {
            return false;
        };
        match target {
            HostFocusTarget::Opaque { node, .. } => node
                .as_any()
                .downcast_ref::<DomElementNode>()
                .is_some_and(|n| container.contains(&n.0)),
            HostFocusTarget::Id(id) => {
                !id.is_empty()
                    && doc
                        .element_by_id(id)
                        .is_some_and(|el| container.contains(&el))
            }
        }
    }

    fn is_element_mounted(&self, id: &str) -> bool {
        !id.is_empty()
            && oxidase::dom::Document::current()
                .and_then(|doc| doc.element_by_id(id))
                .is_some_and(|el| {
                    el.is_connected() && !matches!(el.tag_name().as_deref(), Some("body" | "html"))
                })
    }

    fn is_active_focus_in_another_overlay(&self, container_id: &str) -> bool {
        if container_id.is_empty() {
            return false;
        }
        let Some(doc) = oxidase::dom::Document::current() else {
            return false;
        };
        let Some(container_el) = doc.element_by_id(container_id) else {
            return false;
        };
        crate::foundation::browser::focus::focus_moved_into_another_active_overlay(
            &doc,
            &container_el,
        )
    }

    fn is_target_in_another_overlay(&self, target: &HostFocusTarget) -> bool {
        let Some(doc) = oxidase::dom::Document::current() else {
            return false;
        };
        match target {
            HostFocusTarget::Opaque { node, .. } => node
                .as_any()
                .downcast_ref::<DomElementNode>()
                .is_some_and(|n| {
                    crate::foundation::browser::focus::focus_moved_into_another_active_overlay(
                        &doc, &n.0,
                    )
                }),
            HostFocusTarget::Id(id) => {
                !id.is_empty()
                    && doc.element_by_id(id).is_some_and(|el| {
                        crate::foundation::browser::focus::focus_moved_into_another_active_overlay(
                            &doc, &el,
                        )
                    })
            }
        }
    }

    fn focus_target(&self, target: &HostFocusTarget, request: OverlayFocusRequest) -> bool {
        let options =
            FocusOptions::with_focus_visible(request.request.prevent_scroll, request.focus_visible);
        match target {
            HostFocusTarget::Opaque { node, .. } => {
                let Some(dom_node) = node.as_any().downcast_ref::<DomElementNode>() else {
                    return false;
                };
                crate::foundation::browser::focus::focus_element_with_options(&dom_node.0, options);
                true
            }
            HostFocusTarget::Id(id) => {
                if id.is_empty() {
                    return false;
                }
                crate::foundation::browser::focus::focus_element_sync_or_defer(id, options);
                true
            }
        }
    }

    fn restore_focus_target(&self, target: &HostFocusTarget, request: OverlayFocusRequest) -> bool {
        let options =
            FocusOptions::with_focus_visible(request.request.prevent_scroll, request.focus_visible);
        match target {
            HostFocusTarget::Opaque { node, .. } => {
                let Some(dom_node) = node.as_any().downcast_ref::<DomElementNode>() else {
                    return false;
                };
                crate::foundation::browser::focus::restore_focus_element_with_options(
                    &dom_node.0,
                    options,
                );
                true
            }
            HostFocusTarget::Id(id) => {
                if id.is_empty() {
                    return false;
                }
                crate::foundation::browser::focus::restore_focus_element_by_id_with_options(
                    id, options,
                );
                true
            }
        }
    }

    fn schedule_deferred_return(&self, on_fire: Rc<dyn Fn()>) -> Option<HostGuard> {
        <Self as ClockHost>::schedule_next_frame(self, on_fire)
    }

    fn try_focus_container(
        &self,
        container_id: &str,
        preferred_id: Option<&str>,
        selector: Option<&str>,
    ) -> bool {
        crate::foundation::browser::focus::ensure_dom_keyboard_modality_tracker();
        let sel = selector.unwrap_or(crate::foundation::browser::focus::DEFAULT_FOCUSABLE_SELECTOR);
        let Some(doc) = oxidase::dom::Document::current() else {
            return false;
        };
        let options = FocusOptions::new(true);

        if let Some(pid) = preferred_id
            && let Some(el) = doc.element_by_id(pid)
        {
            if el.has_focus() || crate::foundation::browser::focus::is_focus_within_element(pid) {
                return true;
            }
            let _ = el.focus_sync_with_options(options);
            if el.has_focus() || crate::foundation::browser::focus::is_focus_within_element(pid) {
                return true;
            }
        }

        let Some(root) = doc.element_by_id(container_id) else {
            return false;
        };
        if !root.has_focus()
            && crate::foundation::browser::focus::is_focus_within_element(container_id)
        {
            return true;
        }
        let target = if root.matches(sel) {
            root.clone()
        } else {
            root.query_selector(sel).unwrap_or_else(|| root.clone())
        };
        if target.id() == root.id() && !root.has_attribute("tabindex") {
            root.set_attribute("tabindex", "-1");
        }
        let _ = target.focus_sync_with_options(options);
        target.has_focus()
            || crate::foundation::browser::focus::is_focus_within_element(container_id)
    }

    fn prefers_deferred_pointer_return(&self) -> bool {
        cfg!(target_arch = "wasm32")
    }

    fn had_keyboard_modality(&self) -> bool {
        crate::foundation::browser::focus::ensure_dom_keyboard_modality_tracker();
        crate::foundation::browser::focus::dom_had_keyboard_modality()
    }

    fn set_tab_order_suppressed(&self, container_id: &str, suppressed: bool) {
        if container_id.is_empty() {
            return;
        }
        if suppressed {
            crate::foundation::browser::focus::remove_from_tab_order(container_id);
        } else {
            crate::foundation::browser::focus::restore_tab_order(container_id);
        }
    }
}

impl OverlayDismissHost for DomHostAdapter {
    fn register_layer(
        &self,
        registration: &OverlayDismissRegistration,
        on_dismiss: Rc<dyn Fn(OverlayDismissReason) -> OverlayDismissDecision>,
    ) -> Option<HostGuard> {
        crate::foundation::browser::focus::ensure_dom_keyboard_modality_tracker();
        if registration.layer_id.is_empty() {
            return None;
        }
        let listen_escape = !matches!(registration.escape_behavior, DismissBehavior::Ignore);
        let listen_pointer = !matches!(
            registration.pointer_down_outside_behavior,
            DismissBehavior::Ignore
        );
        let listen_focusin = !matches!(
            registration.focus_outside_behavior,
            DismissBehavior::Ignore
        );
        let bubbles_escape = registration.escape_behavior.bubbles();
        let wants_pointer_lock = registration.modal && registration.disable_outside_pointer_events;

        ensure_active_overlay_layer(&registration.layer_id);
        let spec = overlay_spec_from_registration(registration);
        if listen_escape {
            let esc_cb = Rc::clone(&on_dismiss);
            register_overlay_escape_handler_with_result(&registration.layer_id, spec, move || {
                let decision = esc_cb(OverlayDismissReason::Escape);
                EscapeDispatchResult {
                    consumed: decision.consumed,
                    canceled: decision.canceled,
                    propagation_allowed: decision.allow_propagation,
                }
            });
        } else {
            sync_overlay_layer_spec(spec);
        }

        if wants_pointer_lock {
            acquire_modal_pointer_lock();
        }

        let state = Rc::new(RefCell::new(DomDismissLayerState {
            alive: true,
            layer_id: registration.layer_id.clone(),
            boundaries: registration.boundaries.clone(),
            modal: registration.modal,
            listen_escape,
            listen_pointer,
            listen_focusin,
            bubbles_escape,
            modal_pointer_lock: wants_pointer_lock,
            interaction_settled: false,
            watcher_gen: 0,
            watcher: None,
            on_dismiss,
        }));

        DOM_DISMISS_LAYERS.with(|map| {
            map.borrow_mut()
                .insert(registration.layer_id.clone(), Rc::clone(&state));
        });
        rearm_dom_dismiss_watcher(&state);

        Some(HostGuard::new(DomDismissLayerGuard { state }))
    }

    fn update_layer(&self, registration: &OverlayDismissRegistration) {
        if registration.layer_id.is_empty() {
            return;
        }
        let Some(state_rc) =
            DOM_DISMISS_LAYERS.with(|map| map.borrow().get(&registration.layer_id).cloned())
        else {
            return;
        };

        let listen_escape = !matches!(registration.escape_behavior, DismissBehavior::Ignore);
        let listen_pointer = !matches!(
            registration.pointer_down_outside_behavior,
            DismissBehavior::Ignore
        );
        let listen_focusin = !matches!(
            registration.focus_outside_behavior,
            DismissBehavior::Ignore
        );
        let bubbles_escape = registration.escape_behavior.bubbles();
        let wants_pointer_lock = registration.modal && registration.disable_outside_pointer_events;

        let (spec_changed, escape_changed, lock_delta, watcher_changed, on_dismiss) = {
            let mut st = state_rc.borrow_mut();
            let spec_changed = st.modal != registration.modal
                || st.listen_escape != listen_escape
                || st.listen_pointer != listen_pointer
                || st.bubbles_escape != bubbles_escape;
            let escape_changed = st.listen_escape != listen_escape;
            let lock_delta = if wants_pointer_lock && !st.modal_pointer_lock {
                1i8
            } else if !wants_pointer_lock && st.modal_pointer_lock {
                -1i8
            } else {
                0i8
            };
            let watcher_changed = st.boundaries != registration.boundaries
                || st.listen_pointer != listen_pointer
                || st.listen_focusin != listen_focusin;

            st.modal = registration.modal;
            st.listen_escape = listen_escape;
            st.listen_pointer = listen_pointer;
            st.listen_focusin = listen_focusin;
            st.bubbles_escape = bubbles_escape;
            st.modal_pointer_lock = wants_pointer_lock;
            if watcher_changed {
                st.boundaries = registration.boundaries.clone();
            }
            (
                spec_changed,
                escape_changed,
                lock_delta,
                watcher_changed,
                Rc::clone(&st.on_dismiss),
            )
        };

        if lock_delta > 0 {
            acquire_modal_pointer_lock();
        } else if lock_delta < 0 {
            release_modal_pointer_lock();
        }

        // Only update `OVERLAY_COORDINATOR` / `ESCAPE_HANDLERS` when spec fields actually changed
        // so primitive-specific `sync_overlay_layer_spec(...)` overrides (e.g. `parent`,
        // `bubbles_escape`) are never clobbered by boundary-only updates.
        if spec_changed || escape_changed {
            let spec = overlay_spec_from_registration(registration);
            if listen_escape {
                register_overlay_escape_handler_with_result(
                    &registration.layer_id,
                    spec,
                    move || {
                        let decision = on_dismiss(OverlayDismissReason::Escape);
                        EscapeDispatchResult {
                            consumed: decision.consumed,
                            canceled: decision.canceled,
                            propagation_allowed: decision.allow_propagation,
                        }
                    },
                );
            } else {
                unregister_overlay_escape_handler(&registration.layer_id);
                sync_overlay_layer_spec(spec);
            }
        }

        if watcher_changed {
            rearm_dom_dismiss_watcher(&state_rc);
        }
    }

    fn update_layer_boundaries(&self, layer_id: &str, boundaries: &[String]) {
        if layer_id.is_empty() {
            return;
        }
        let Some(state_rc) = DOM_DISMISS_LAYERS.with(|map| map.borrow().get(layer_id).cloned())
        else {
            return;
        };
        let changed = {
            let mut st = state_rc.borrow_mut();
            if st.boundaries.as_slice() != boundaries {
                st.boundaries = boundaries.to_vec();
                true
            } else {
                false
            }
        };
        if changed {
            rearm_dom_dismiss_watcher(&state_rc);
        }
    }

    fn rename_layer(&self, old_id: &str, new_id: &str) {
        replace_active_overlay_layer(old_id, new_id);
        let moved = DOM_DISMISS_LAYERS.with(|map| {
            let mut map = map.borrow_mut();
            let entry = map.remove(old_id)?;
            if !new_id.is_empty() {
                map.insert(new_id.to_owned(), Rc::clone(&entry));
            }
            Some(entry)
        });
        if let Some(state_rc) = moved {
            {
                let mut st = state_rc.borrow_mut();
                st.layer_id = new_id.to_owned();
                if !new_id.is_empty() && !st.boundaries.iter().any(|b| b == new_id) {
                    st.boundaries.push(new_id.to_owned());
                }
            }
            rearm_dom_dismiss_watcher(&state_rc);
        }
    }

    fn is_topmost(&self, layer_id: &str) -> bool {
        is_topmost_overlay_layer(layer_id)
    }

    fn is_topmost_for_outside_press(&self, layer_id: &str) -> bool {
        is_topmost_overlay_layer_for_outside_press(layer_id)
    }

    fn mark_outside_press_propagating(&self, layer_id: &str) {
        mark_outside_press_propagating(layer_id);
    }
}

impl OverlayPresenceHost for DomHostAdapter {
    fn enter_frame_count(&self) -> u8 {
        #[cfg(all(not(target_arch = "wasm32"), feature = "native"))]
        {
            1
        }
        #[cfg(not(all(not(target_arch = "wasm32"), feature = "native")))]
        {
            2
        }
    }

    fn deferred_ending_frame_count(&self) -> u8 {
        self.enter_frame_count()
    }

    fn arms_deferred_exit_in_effect(&self) -> bool {
        true
    }

    fn arm_exit_settlement(
        &self,
        element_id: &str,
        cycle_id: PresenceCloseCycleId,
        on_settled: Rc<dyn Fn(PresenceCloseCycleId)>,
    ) -> Option<HostGuard> {
        if element_id.is_empty() {
            return None;
        }
        let active = Rc::new(Cell::new(true));
        let watcher = Rc::new(RefCell::new(None));
        arm_dom_presence_monitor_recursive(
            element_id.to_owned(),
            cycle_id,
            Rc::clone(&active),
            Rc::clone(&watcher),
            on_settled,
        );
        Some(HostGuard::new(DomPresenceExitGuard { active, watcher }))
    }

    fn on_ending_committed(&self, element_id: &str) {
        dom_arm_exit_start_fill_mode_guard(element_id);
    }

    fn on_exit_cleanup(&self, element_id: &str, defer_one_frame: bool) {
        if defer_one_frame {
            dom_schedule_fill_mode_restore(element_id);
        } else {
            dom_restore_fill_mode_immediately(element_id);
        }
    }
}

impl OverlayFloatingHost for DomHostAdapter {
    fn default_position_method(&self) -> FloatingPositionMethod {
        default_floating_position_method()
    }

    fn resolve_effective_position_method(
        &self,
        requested: Option<FloatingPositionMethod>,
    ) -> FloatingPositionMethod {
        resolve_effective_position_method(requested)
    }

    fn wrapper_coordinate_mode(&self) -> FloatingWrapperCoordinateMode {
        FloatingWrapperCoordinateMode::TransformTranslate
    }

    fn compute_position(
        &self,
        spec: &FloatingMonitorSpec,
        effective_arrow_id: Option<&str>,
    ) -> Option<FloatingPlacement> {
        let anchor = match &spec.virtual_anchor {
            Some((x, y, width, height, ctx_id)) => OverlayAnchor::VirtualPoint {
                x: *x,
                y: *y,
                width: *width,
                height: *height,
                context_element_id: ctx_id.as_deref(),
            },
            None => OverlayAnchor::Element(spec.anchor_id.as_str()),
        };

        let config = VirtualOverlayPositionConfig {
            anchor,
            content_id: spec.effective_measurement_id(),
            wrapper_id: spec.wrapper_id.as_deref(),
            arrow_id: effective_arrow_id,
            boundary_id: spec.boundary_id.as_deref(),
            side: spec.side,
            align: spec.align,
            side_offset: spec.side_offset,
            align_offset: spec.align_offset,
            avoid_collisions: spec.avoid_collisions,
            collision_padding: spec.collision_padding,
            arrow_padding: spec.arrow_padding,
            hide_when_detached: spec.hide_when_detached,
            sticky: spec.sticky,
            namespace: spec.namespace.as_deref(),
            position_method: spec.position_method,
            collision_avoidance: spec.collision_avoidance,
            shift_root_boundary: spec.shift_root_boundary.clone(),
            limit_shift: spec.limit_shift,
            adaptive_origin: spec.adaptive_origin,
            emit_unprefixed_vars: spec.emit_unprefixed_vars,
            include_arrow_height_in_offset: spec.include_arrow_height_in_offset,
        };

        compute_virtual_overlay_position(&config)
    }

    fn read_hoisted_z_index(&self, measurement_id: &str, content_id: &str) -> Option<String> {
        normalize_hoisted_z_index(get_element_computed_z_index(measurement_id).as_deref()).or_else(
            || {
                (content_id != measurement_id)
                    .then(|| {
                        normalize_hoisted_z_index(
                            get_element_computed_z_index(content_id).as_deref(),
                        )
                    })
                    .flatten()
            },
        )
    }

    fn read_hoisted_z_index_from_mounted(&self, handle: &MountedHandle) -> Option<String> {
        let el = oxidase::Element::from_mounted(handle.clone());
        normalize_hoisted_z_index(computed_z_index_for_element(&el).as_deref())
    }

    fn fetch_viewport_size(&self) -> Pin<Box<dyn Future<Output = Option<FloatingSize>>>> {
        Box::pin(async {
            get_viewport_size()
                .await
                .ok()
                .map(|vp| FloatingSize::new(vp[0] as f32, vp[1] as f32))
        })
    }

    fn start_auto_update(
        &self,
        spec: &FloatingMonitorSpec,
        _effective_arrow_id: Option<&str>,
        on_event: Rc<dyn Fn(OverlayFloatingAutoUpdateEvent)>,
        _on_host_resolved: Rc<dyn Fn(FloatingPlacement)>,
    ) -> Option<HostGuard> {
        let anchor_ids: Vec<&str> = match &spec.virtual_anchor {
            Some((_, _, _, _, Some(ctx_id))) if !ctx_id.is_empty() => vec![ctx_id.as_str()],
            Some(_) => Vec::new(),
            None if !spec.anchor_id.is_empty() => vec![spec.anchor_id.as_str()],
            None => Vec::new(),
        };
        let content_id = spec.effective_measurement_id();
        let guard = start_floating_auto_update_monitor(&anchor_ids, content_id, move |event| {
            let mapped = match event {
                FloatingAutoUpdateEvent::Scroll => OverlayFloatingAutoUpdateEvent::Scroll,
                FloatingAutoUpdateEvent::Update => OverlayFloatingAutoUpdateEvent::Update,
            };
            on_event(mapped);
        });
        Some(HostGuard::new(guard))
    }

    fn schedule_next_frame(&self, on_fire: Rc<dyn Fn()>) -> Option<HostGuard> {
        <Self as ClockHost>::schedule_next_frame(self, on_fire)
    }
}

impl OverlayAnimatingHost for DomHostAdapter {
    fn element_offset_size(&self, id: &str) -> Option<FloatingSize> {
        get_element_offset_rect(id).map(|r| FloatingSize::new(r.width(), r.height()))
    }

    fn set_style_property(&self, id: &str, property: &str, value: &str) {
        set_element_style_property(id, property, value);
    }

    fn remove_style_property(&self, id: &str, property: &str) {
        if let Some(doc) = oxidase::dom::Document::current()
            && let Some(el) = doc.element_by_id(id)
        {
            let _ = el.remove_style_property(property);
        }
    }

    fn watch_animations_finish(
        &self,
        id: &str,
        on_finish: Rc<dyn Fn()>,
    ) -> Option<HostGuard> {
        if id.is_empty() {
            return None;
        }
        let watcher = watch_animations_finish(id, move || on_finish());
        Some(HostGuard::new(watcher))
    }

    fn measure_popup_unconstrained(
        &self,
        popup_id: &str,
        positioner_id: Option<&str>,
        previous_id: Option<&str>,
        current_id: Option<&str>,
    ) -> Option<FloatingSize> {
        crate::foundation::overlay::animating::measure_popup_unconstrained(
            popup_id,
            positioner_id,
            previous_id,
            current_id,
        )
    }

    fn capture_children_snapshot(&self, source_id: &str) -> Option<HostSubtreeSnapshot> {
        capture_children_snapshot(source_id)
            .filter(|snap| !snap.is_empty())
            .map(HostSubtreeSnapshot::new)
    }

    fn mount_children_snapshot(
        &self,
        target_id: &str,
        snapshot: &HostSubtreeSnapshot,
    ) -> bool {
        snapshot
            .downcast_ref::<DomChildrenSnapshot>()
            .is_some_and(|dom_snap| mount_children_snapshot(target_id, dom_snap))
    }

    fn clear_children_snapshot(&self, target_id: &str) {
        if !target_id.is_empty() {
            let _ = mount_children_snapshot(target_id, &DomChildrenSnapshot::default());
        }
    }
}

/// Static DOM host adapter singleton.
pub static DOM_HOST_ADAPTER: DomHostAdapter = DomHostAdapter;

/// Default [`HostHandle`] for the outer DOM (`monoxus`) lane.
pub const DOM_HOST: HostHandle = HostHandle::new(
    DOM_LANE_ID,
    &DOM_HOST_ADAPTER,
    &DOM_HOST_ADAPTER,
    &DOM_HOST_ADAPTER,
)
.with_scroll(&DOM_HOST_ADAPTER)
.with_overlay_pointer(&DOM_HOST_ADAPTER)
.with_overlay_focus(&DOM_HOST_ADAPTER)
.with_overlay_dismiss(&DOM_HOST_ADAPTER)
.with_overlay_presence(&DOM_HOST_ADAPTER)
.with_overlay_floating(&DOM_HOST_ADAPTER)
.with_overlay_animating(&DOM_HOST_ADAPTER);

/// Resolves the active [`MonoxusHostContext`] or falls back to [`DOM_HOST`].
#[inline]
pub fn dom_host() -> HostHandle {
    monoxus_core::host::use_monoxus_host_or(DOM_HOST)
}
