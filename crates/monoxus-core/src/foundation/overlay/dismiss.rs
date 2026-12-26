//! Host-neutral overlay dismiss configuration, event dispatch, and layer lifecycle hook.

use std::rc::Rc;

use dioxus::prelude::*;
pub use ui_sdk::foundation::overlay::dismiss::*;
use ui_sdk::kernel::{ChangeContext, ChangeEvent, ChangeReason, ChangeSource};

use crate::foundation::shared::{
    EscapeKeyDownEvent, FocusOutsideEvent, InteractOutsideEvent, PointerDownOutsideEvent,
    PreventableEvent,
};
use crate::host::{
    HostHandle, OverlayDismissDecision, OverlayDismissReason, OverlayDismissRegistration,
};

use super::grace::{GuardSlot, use_guard_slot};

/// Result of dispatching an Escape keydown against an overlay dismiss layer.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct EscapeDispatchResult {
    /// `true` when the layer handled the Escape event.
    pub consumed: bool,
    /// `true` when `on_escape_key_down` prevented default or `on_dismiss_details` canceled the
    /// transition.
    pub canceled: bool,
    /// `true` when `on_dismiss_details` explicitly allowed propagation to ancestor layers via
    /// [`ChangeEvent::allow_propagation`].
    pub propagation_allowed: bool,
}

/// Optional callback set for overlay dismiss layers, stored in a non-reactive [`CopyValue`].
#[derive(Clone, Copy, Default, PartialEq)]
pub struct DismissCallbacks {
    pub on_escape_key_down: Option<EventHandler<EscapeKeyDownEvent>>,
    pub on_pointer_down_outside: Option<EventHandler<PointerDownOutsideEvent>>,
    pub on_focus_outside: Option<EventHandler<FocusOutsideEvent>>,
    pub on_interact_outside: Option<EventHandler<InteractOutsideEvent>>,
    pub on_dismiss: Option<EventHandler<DismissEvent>>,
}

/// Unified 4-way declarative dismiss configuration shared across DOM and Canvas hosts.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OverlayDismissConfig {
    pub layer_id: String,
    pub overlay_id: Option<String>,
    pub trigger_id: Option<String>,
    pub boundaries: Vec<String>,
    pub modal: bool,
    pub disable_outside_pointer_events: bool,
    pub escape_behavior: DismissBehavior,
    pub pointer_down_outside_behavior: DismissBehavior,
    pub focus_outside_behavior: DismissBehavior,
    pub dismiss_on_secondary_down_outside: bool,
    pub secondary_inside_id: Option<String>,
    /// Controls whether an `on_escape_key_down` `prevent_default()` preserves `default_bubbles`
    /// (`true` for Canvas host stack walks, `false` for DOM document Escape dispatch).
    pub escape_prevented_bubbles: bool,
}

impl OverlayDismissConfig {
    pub fn new(layer_id: impl Into<String>) -> Self {
        let layer_id = layer_id.into();
        Self {
            overlay_id: Some(layer_id.clone()),
            boundaries: vec![layer_id.clone()],
            layer_id,
            trigger_id: None,
            modal: false,
            disable_outside_pointer_events: false,
            escape_behavior: DismissBehavior::Close,
            pointer_down_outside_behavior: DismissBehavior::Close,
            focus_outside_behavior: DismissBehavior::Close,
            dismiss_on_secondary_down_outside: false,
            secondary_inside_id: None,
            escape_prevented_bubbles: false,
        }
    }

    pub fn with_overlay_id(mut self, overlay_id: Option<String>) -> Self {
        self.overlay_id = overlay_id;
        self
    }

    pub fn with_trigger_id(mut self, trigger_id: Option<String>) -> Self {
        self.trigger_id = trigger_id;
        self
    }

    pub fn with_boundaries(mut self, boundaries: Vec<String>) -> Self {
        self.boundaries = boundaries;
        self
    }

    pub fn with_modal(mut self, modal: bool) -> Self {
        self.modal = modal;
        self
    }

    pub fn with_disable_outside_pointer_events(mut self, disable: bool) -> Self {
        self.disable_outside_pointer_events = disable;
        self
    }

    pub fn with_escape_behavior(mut self, behavior: DismissBehavior) -> Self {
        self.escape_behavior = behavior;
        self
    }

    pub fn with_interact_outside_behavior(mut self, behavior: DismissBehavior) -> Self {
        self.pointer_down_outside_behavior = behavior;
        self.focus_outside_behavior = behavior;
        self
    }

    pub fn with_pointer_down_outside_behavior(mut self, behavior: DismissBehavior) -> Self {
        self.pointer_down_outside_behavior = behavior;
        self
    }

    pub fn with_focus_outside_behavior(mut self, behavior: DismissBehavior) -> Self {
        self.focus_outside_behavior = behavior;
        self
    }

    pub fn with_dismiss_on_secondary_down_outside(mut self, enabled: bool) -> Self {
        self.dismiss_on_secondary_down_outside = enabled;
        self
    }

    pub fn with_secondary_inside_id(mut self, secondary_inside_id: Option<String>) -> Self {
        self.secondary_inside_id = secondary_inside_id;
        self
    }

    pub fn with_escape_prevented_bubbles(mut self, bubbles: bool) -> Self {
        self.escape_prevented_bubbles = bubbles;
        self
    }

    #[inline]
    pub const fn default_bubbles_for_reason(&self, reason: &OverlayDismissReason) -> bool {
        match reason {
            OverlayDismissReason::Escape => self.escape_behavior.bubbles(),
            OverlayDismissReason::PointerDownOutside { .. } => {
                self.pointer_down_outside_behavior.bubbles()
            }
            OverlayDismissReason::FocusOutside { .. } => self.focus_outside_behavior.bubbles(),
        }
    }

    /// Builds an [`OverlayDismissRegistration`] merging `self.boundaries` with `extra_boundaries`.
    pub fn to_registration(&self, extra_boundaries: &[String]) -> OverlayDismissRegistration {
        let mut boundaries = self.boundaries.clone();
        for b in extra_boundaries {
            if !b.is_empty() && !boundaries.contains(b) {
                boundaries.push(b.clone());
            }
        }
        OverlayDismissRegistration {
            layer_id: self.layer_id.clone(),
            overlay_id: self.overlay_id.clone(),
            trigger_id: self.trigger_id.clone(),
            boundaries,
            modal: self.modal,
            disable_outside_pointer_events: self.disable_outside_pointer_events,
            escape_behavior: self.escape_behavior,
            pointer_down_outside_behavior: self.pointer_down_outside_behavior,
            focus_outside_behavior: self.focus_outside_behavior,
            dismiss_on_secondary_down_outside: self.dismiss_on_secondary_down_outside,
            secondary_inside_id: self.secondary_inside_id.clone(),
        }
    }
}

/// Maps an [`OverlayDismissReason`] to the canonical [`DismissEvent`].
#[inline]
pub const fn dismiss_event_from_reason(reason: &OverlayDismissReason) -> DismissEvent {
    match reason {
        OverlayDismissReason::Escape => DismissEvent::Escape,
        OverlayDismissReason::PointerDownOutside { .. } => DismissEvent::PointerDownOutside,
        OverlayDismissReason::FocusOutside { .. } => DismissEvent::FocusOutside,
    }
}

/// Maps an [`OverlayDismissReason`] to the canonical [`ChangeContext`].
#[inline]
pub const fn change_context_for_dismiss_reason(reason: &OverlayDismissReason) -> ChangeContext {
    match reason {
        OverlayDismissReason::Escape => {
            ChangeContext::new(ChangeReason::EscapeKey, ChangeSource::Keyboard)
        }
        OverlayDismissReason::PointerDownOutside { .. } => {
            ChangeContext::new(ChangeReason::OutsidePress, ChangeSource::Mouse)
        }
        OverlayDismissReason::FocusOutside { .. } => {
            ChangeContext::new(ChangeReason::FocusOut, ChangeSource::Programmatic)
        }
    }
}

/// Evaluates an [`OverlayDismissReason`] against `callbacks` and `on_dismiss_details`, returning
/// the [`OverlayDismissDecision`] consumed by the host overlay stack walk.
pub fn dispatch_dismiss_event(
    reason: &OverlayDismissReason,
    default_bubbles: bool,
    escape_prevented_bubbles: bool,
    callbacks: DismissCallbacks,
    on_dismiss_details: Option<EventHandler<(DismissEvent, ChangeEvent<bool>)>>,
) -> OverlayDismissDecision {
    let dismiss_event = dismiss_event_from_reason(reason);
    let change_ctx = change_context_for_dismiss_reason(reason);

    let default_prevented = match reason {
        OverlayDismissReason::Escape => {
            let esc_evt: EscapeKeyDownEvent = PreventableEvent::empty();
            if let Some(handler) = callbacks.on_escape_key_down {
                handler.call(esc_evt.clone());
            }
            esc_evt.is_default_prevented()
        }
        OverlayDismissReason::PointerDownOutside { target_id } => {
            let out_evt: PointerDownOutsideEvent = PreventableEvent::new(target_id.clone());
            if let Some(handler) = callbacks.on_pointer_down_outside {
                handler.call(out_evt.clone());
            }
            if let Some(handler) = callbacks.on_interact_outside {
                handler.call(out_evt.clone());
            }
            out_evt.is_default_prevented()
        }
        OverlayDismissReason::FocusOutside { target_id } => {
            let out_evt: FocusOutsideEvent = PreventableEvent::new(target_id.clone());
            if let Some(handler) = callbacks.on_focus_outside {
                handler.call(out_evt.clone());
            }
            if let Some(handler) = callbacks.on_interact_outside {
                handler.call(out_evt.clone());
            }
            out_evt.is_default_prevented()
        }
    };

    if default_prevented {
        let allow_propagation = match reason {
            OverlayDismissReason::Escape => default_bubbles && escape_prevented_bubbles,
            OverlayDismissReason::PointerDownOutside { .. }
            | OverlayDismissReason::FocusOutside { .. } => default_bubbles,
        };
        return OverlayDismissDecision {
            consumed: true,
            canceled: true,
            allow_propagation,
        };
    }

    let change_event = ChangeEvent::new(false, change_ctx);
    if let Some(details_handler) = on_dismiss_details {
        details_handler.call((dismiss_event, change_event.clone()));
    } else if let Some(dismiss_handler) = callbacks.on_dismiss {
        dismiss_handler.call(dismiss_event);
    }

    OverlayDismissDecision {
        consumed: true,
        canceled: change_event.is_canceled(),
        allow_propagation: default_bubbles || change_event.is_propagation_allowed(),
    }
}

/// Zero-overhead `Copy` overlay dismiss layer handle backed by [`crate::host::OverlayDismissHost`].
#[derive(Clone, Copy, PartialEq)]
pub struct OverlayDismissLayerHandle {
    host: HostHandle,
    active: CopyValue<bool>,
    alive: CopyValue<bool>,
    layer_guard: GuardSlot,
    registered_layer_id: CopyValue<Option<String>>,
    config: CopyValue<OverlayDismissConfig>,
    extra_boundaries: CopyValue<Vec<String>>,
    callbacks: CopyValue<DismissCallbacks>,
    #[allow(clippy::type_complexity)]
    on_dismiss_details: CopyValue<Option<EventHandler<(DismissEvent, ChangeEvent<bool>)>>>,
}

impl OverlayDismissLayerHandle {
    #[inline]
    pub fn is_alive(&self) -> bool {
        self.alive.try_read().map(|g| *g).unwrap_or(false)
    }

    #[inline]
    pub fn host(&self) -> HostHandle {
        self.host
    }

    /// Updates the context-aware dismissal callback without disturbing LIFO registration order.
    pub fn set_on_dismiss_details(
        &self,
        handler: Option<EventHandler<(DismissEvent, ChangeEvent<bool>)>>,
    ) {
        let mut slot = self.on_dismiss_details;
        let _ = slot.try_write().map(|mut w| *w = handler);
    }

    /// Updates extra boundary/branch IDs (e.g. from [`super::branch::OverlayBranchContext`]) in
    /// place without triggering a VDOM re-render or disturbing LIFO stack order.
    pub fn update_boundaries(&self, boundaries: &[String]) {
        if !self.is_alive() {
            return;
        }
        let mut slot = self.extra_boundaries;
        let changed = slot.try_read().is_ok_and(|cur| cur.as_slice() != boundaries);
        if changed {
            let _ = slot.try_write().map(|mut w| *w = boundaries.to_vec());
        }
        if self.active.try_read().is_ok_and(|a| *a)
            && let Ok(cfg) = self.config.try_read().map(|c| c.clone())
            && !cfg.layer_id.is_empty()
        {
            let reg = cfg.to_registration(boundaries);
            self.host
                .overlay_dismiss()
                .update_layer_boundaries(&reg.layer_id, &reg.boundaries);
            self.host.overlay_dismiss().update_layer(&reg);
        }
    }

    /// Synchronously renames the active layer ID in place (preserving LIFO stack position).
    pub fn rename(&self, new_id: &str) {
        if new_id.is_empty() {
            return;
        }
        let mut cfg_slot = self.config;
        if let Ok(mut cfg) = cfg_slot.try_write() {
            if cfg.layer_id != new_id {
                cfg.layer_id = new_id.to_owned();
            }
            if !cfg.boundaries.iter().any(|b| b == new_id) {
                cfg.boundaries.push(new_id.to_owned());
            }
        }
        let mut reg_slot = self.registered_layer_id;
        let prev = reg_slot.try_read().ok().and_then(|g| g.clone());
        if let Some(old_id) = prev
            && old_id != new_id
        {
            self.host.overlay_dismiss().rename_layer(&old_id, new_id);
            let _ = reg_slot
                .try_write()
                .map(|mut w| *w = Some(new_id.to_owned()));
        }
    }

    /// Evaluates live LIFO topmost membership via [`crate::host::OverlayDismissHost::is_topmost`].
    pub fn is_topmost(&self) -> bool {
        self.config
            .try_read()
            .map(|cfg| self.host.overlay_dismiss().is_topmost(&cfg.layer_id))
            .unwrap_or(false)
    }

    /// Evaluates live LIFO topmost membership for outside-press dispatch.
    pub fn is_topmost_for_outside_press(&self) -> bool {
        self.config
            .try_read()
            .map(|cfg| {
                self.host
                    .overlay_dismiss()
                    .is_topmost_for_outside_press(&cfg.layer_id)
            })
            .unwrap_or(false)
    }

    /// Dispatches `reason` directly through this layer's callbacks and returns the decision.
    pub fn dispatch_reason(&self, reason: OverlayDismissReason) -> OverlayDismissDecision {
        if !self.is_alive() {
            return OverlayDismissDecision {
                consumed: false,
                canceled: false,
                allow_propagation: true,
            };
        }
        let (layer_id, default_bubbles, escape_prevented_bubbles) = self
            .config
            .try_read()
            .map(|c| {
                (
                    c.layer_id.clone(),
                    c.default_bubbles_for_reason(&reason),
                    c.escape_prevented_bubbles,
                )
            })
            .unwrap_or((String::new(), false, false));
        let cbs = self.callbacks.try_read().map(|g| *g).unwrap_or_default();
        let details = self.on_dismiss_details.try_read().ok().and_then(|g| *g);
        let decision = dispatch_dismiss_event(
            &reason,
            default_bubbles,
            escape_prevented_bubbles,
            cbs,
            details,
        );
        if decision.allow_propagation
            && matches!(
                reason,
                OverlayDismissReason::PointerDownOutside { .. }
                    | OverlayDismissReason::FocusOutside { .. }
            )
            && !layer_id.is_empty()
        {
            self.host
                .overlay_dismiss()
                .mark_outside_press_propagating(&layer_id);
        }
        decision
    }

    /// Unregisters this layer from the host dismiss stack if currently registered.
    pub fn unregister(&self) {
        let mut reg_slot = self.registered_layer_id;
        let _ = reg_slot.try_write().map(|mut w| w.take());
        self.layer_guard.clear();
    }

    fn sync_registration(&self) {
        let Ok(cfg) = self.config.try_read().map(|c| c.clone()) else {
            return;
        };
        if cfg.layer_id.is_empty() {
            self.unregister();
            return;
        }
        let extra = self
            .extra_boundaries
            .try_read()
            .map(|e| e.clone())
            .unwrap_or_default();
        let reg = cfg.to_registration(&extra);

        let prev_id = self
            .registered_layer_id
            .try_read()
            .ok()
            .and_then(|g| g.clone());

        match prev_id {
            Some(old_id) if old_id == reg.layer_id => {
                // In-place update preserves LIFO stack order (`bits#2143`).
                self.host.overlay_dismiss().update_layer(&reg);
            }
            Some(old_id) => {
                self.host
                    .overlay_dismiss()
                    .rename_layer(&old_id, &reg.layer_id);
                self.host.overlay_dismiss().update_layer(&reg);
                let mut reg_slot = self.registered_layer_id;
                let _ = reg_slot
                    .try_write()
                    .map(|mut w| *w = Some(reg.layer_id.clone()));
            }
            None => {
                let handle = *self;
                let runtime = dioxus::core::Runtime::try_current();
                let on_dismiss: Rc<dyn Fn(OverlayDismissReason) -> OverlayDismissDecision> =
                    Rc::new(move |reason| {
                        let _rt_guard = runtime
                            .as_ref()
                            .map(|rt| dioxus::core::RuntimeGuard::new(rt.clone()));
                        handle.dispatch_reason(reason)
                    });
                let new_id = reg.layer_id.clone();
                self.layer_guard.arm_with(|_| {
                    self.host
                        .overlay_dismiss()
                        .register_layer(&reg, on_dismiss)
                });
                let mut reg_slot = self.registered_layer_id;
                let _ = reg_slot.try_write().map(|mut w| *w = Some(new_id));
            }
        }
    }
}

/// Shared host-neutral overlay dismiss-layer hook backed by [`HostHandle::overlay_dismiss`].
///
/// Synchronously registers on `active = true`, performs in-place updates on subsequent renders
/// without disturbing LIFO stack order (`bits#2143`), unregisters on `active = false`, and cleans
/// up automatically on `use_drop`.
pub fn use_overlay_dismiss_layer_with_host(
    host: HostHandle,
    active: bool,
    config: OverlayDismissConfig,
    callbacks: DismissCallbacks,
    on_dismiss_details: Option<EventHandler<(DismissEvent, ChangeEvent<bool>)>>,
) -> OverlayDismissLayerHandle {
    let mut active_slot = use_hook(|| CopyValue::new(active));
    let mut alive = use_hook(|| CopyValue::new(true));
    let layer_guard = use_guard_slot();
    let registered_layer_id = use_hook(|| CopyValue::new(Option::<String>::None));
    let mut config_slot = use_hook(|| CopyValue::new(config.clone()));
    let extra_boundaries = use_hook(|| CopyValue::new(Vec::<String>::new()));
    let mut callbacks_slot = use_hook(|| CopyValue::new(callbacks));
    let mut details_slot = use_hook(|| CopyValue::new(on_dismiss_details));

    active_slot.set(active);
    config_slot.set(config);
    callbacks_slot.set(callbacks);
    details_slot.set(on_dismiss_details);

    let handle = OverlayDismissLayerHandle {
        host,
        active: active_slot,
        alive,
        layer_guard,
        registered_layer_id,
        config: config_slot,
        extra_boundaries,
        callbacks: callbacks_slot,
        on_dismiss_details: details_slot,
    };

    if active {
        handle.sync_registration();
    } else {
        handle.unregister();
    }

    use_drop(move || {
        if let Ok(mut flag) = alive.try_write() {
            *flag = false;
        }
        handle.unregister();
    });

    handle
}
