//! Host-neutral shared [`TooltipProviderRuntime`] and [`TooltipRuntime`] orchestration over
//! [`HostHandle`], [`OverlayHoverBridge`], [`FloatingHandle`], [`PresenceHandle`],
//! [`OverlayDismissLayerHandle`], and [`GuardSlot`].

use std::{cell::RefCell, collections::HashMap, rc::Rc};

use dioxus::prelude::*;
use ui_sdk::foundation::overlay::coordinator::OverlayLayerSpec;
use ui_sdk::foundation::overlay::floating::{
    FloatingCollisionAvoidance, FloatingLayer, FloatingPlacement, FloatingPositionMethod,
    FloatingReadiness, GeometryVars, PlacementAlign, PlacementSide, Rect, Size, StickyStrategy,
    serialize_css_custom_properties,
};
use ui_sdk::foundation::overlay::grace::{GraceTransit, GraceTransitStatus, Point2D, Rect2D};
use ui_sdk::foundation::overlay::presence::PresenceState;
use ui_sdk::foundation::overlay::viewport::compute_activation_direction_from_centers;
use ui_sdk::foundation::shared::Direction;
use ui_sdk::kernel::{ChangeContext, ChangeEvent, ChangeReason, ChangeSource};
use ui_sdk::tooltip::{
    TOOLTIP_GEOMETRY_NAMESPACE, TOOLTIP_HOVER_TRANSFER_GRACE_MS, Tooltip, TooltipArrowAttributes,
    TooltipContentAttributes, TooltipDelayGroupState, TooltipInstantTransition,
    TooltipInstantTransitionInput, TooltipLifecycle, TooltipPopupAttributes,
    TooltipPortalAttributes, TooltipPositionerAttributes, TooltipProvider, TooltipRelationships,
    TooltipRootAttributes, TooltipTrackCursorAxis, TooltipTriggerAttributes,
    TooltipViewportAttributes, resolve_tooltip_instant_type,
};

use crate::{
    foundation::{
        compose::MountedHandle,
        keyboard::{is_escape_key, is_ime_composing_key},
        overlay::{
            AnyTooltipHandle, CancellableDelay, DismissBehavior, DismissCallbacks, DismissEvent,
            FloatingHandle, FloatingMonitorSpec, FloatingScrollPolicy, GraceCorridorOutcome,
            GuardSlot, OverlayDismissConfig, OverlayDismissLayerHandle, OverlayHoverBridge,
            PresenceHandle, use_cancellable_delay_with_host, use_floating_layer_with_host,
            use_guard_slot, use_overlay_dismiss_layer_with_host,
            use_overlay_hover_bridge_with_host, use_presence_with_keep_mounted_and_host,
        },
        shared::{
            EscapeKeyDownEvent, InteractOutsideEvent, PointerDownOutsideEvent, PreventableEvent,
        },
        state::{ControllableSignal, DataState, sync_signal},
    },
    host::{FloatingUpdateMode, HostGuard, HostHandle, OverlayDismissReason},
};

/// Mounted element handle captured by tooltip parts.
pub type TooltipMountedHandle = MountedHandle;

/// Callback invoked when tooltip open state changes without a [`ControllableSignal`].
pub type TooltipOpenChangeHandler = Rc<dyn Fn(bool)>;

/// Radix compatibility CSS custom property prefix for tooltip.
pub const TOOLTIP_RADIX_COMPATIBILITY_PREFIX: &str = "radix-tooltip";

/// Radix compatibility anchor label for tooltip.
pub const TOOLTIP_RADIX_ANCHOR_LABEL: &str = "trigger";

/// Default hover grace corridor stall timeout in milliseconds.
pub const TOOLTIP_TRANSIT_INTENT_TIMEOUT_MS: u64 = 180;

thread_local! {
    static DETACHED_ROOT_RUNTIMES: RefCell<Vec<(u64, AnyTooltipHandle, String, TooltipRuntime)>> =
        const { RefCell::new(Vec::new()) };
}

/// Registers a detached [`TooltipRuntime`] scoped to `(lane_id, handle, root_id)` for FM-A2
/// dual-lane isolation.
pub fn register_detached_tooltip_runtime(
    lane_id: u64,
    handle: AnyTooltipHandle,
    root_id: String,
    runtime: TooltipRuntime,
) {
    DETACHED_ROOT_RUNTIMES.with(|cell| {
        let mut entries = cell.borrow_mut();
        entries.retain(|(_, _, _, rt)| rt.is_alive());
        if let Some(entry) = entries
            .iter_mut()
            .find(|(lid, h, rid, _)| *lid == lane_id && h == &handle && rid == &root_id)
        {
            entry.3 = runtime;
        } else {
            entries.push((lane_id, handle, root_id, runtime));
        }
    });
}

/// Unregisters a detached [`TooltipRuntime`] for `(lane_id, handle, root_id)`.
pub fn unregister_detached_tooltip_runtime(
    lane_id: u64,
    handle: &AnyTooltipHandle,
    root_id: &str,
) {
    DETACHED_ROOT_RUNTIMES.with(|cell| {
        let mut entries = cell.borrow_mut();
        entries.retain(|(lid, h, rid, rt)| {
            !(*lid == lane_id && h == handle && rid == root_id) && rt.is_alive()
        });
    });
}

/// Looks up the most recently registered live detached [`TooltipRuntime`] for
/// `(lane_id, handle)`.
pub fn lookup_detached_tooltip_runtime(
    lane_id: u64,
    handle: &AnyTooltipHandle,
) -> Option<TooltipRuntime> {
    DETACHED_ROOT_RUNTIMES.with(|cell| {
        let entries = cell.borrow();
        entries
            .iter()
            .rev()
            .find(|(lid, h, _, rt)| *lid == lane_id && h == handle && rt.is_alive())
            .map(|(_, _, _, rt)| rt.clone())
    })
}

/// Phase-1 handle returned by [`use_tooltip_handle_attachment`] for completing Phase-2 runtime
/// registration and trigger synchronization after `use_tooltip_runtime_with_host`.
#[derive(Clone)]
pub struct TooltipHandleAttachment {
    lane_id: u64,
    handle: Option<AnyTooltipHandle>,
    root_id: String,
    applied_default_trigger: CopyValue<bool>,
}

impl TooltipHandleAttachment {
    /// Phase 2 (after creating [`TooltipRuntime`]): registers `runtime` in the detached runtime
    /// table and synchronizes controlled `trigger_id` / once-only `default_trigger_id`.
    pub fn sync_runtime(
        &self,
        runtime: &TooltipRuntime,
        trigger_id: Option<&str>,
        default_trigger_id: Option<&str>,
    ) {
        if let Some(ref any_handle) = self.handle {
            register_detached_tooltip_runtime(
                self.lane_id,
                any_handle.clone(),
                self.root_id.clone(),
                runtime.clone(),
            );
        }

        if let Some(tid) = trigger_id
            && !tid.is_empty()
        {
            if let Some(ref any_handle) = self.handle
                && any_handle.active_trigger_id().as_deref() != Some(tid)
            {
                any_handle.activate_trigger(tid, false);
            }
            runtime.activate_inline_trigger(tid);
        } else if !self
            .applied_default_trigger
            .try_read()
            .map(|g| *g)
            .unwrap_or(false)
        {
            let mut applied = self.applied_default_trigger;
            if let Ok(mut w) = applied.try_write() {
                *w = true;
            }
            if let Some(tid) = default_trigger_id
                && !tid.is_empty()
            {
                if let Some(ref any_handle) = self.handle
                    && any_handle.active_trigger_id().is_none()
                    && !any_handle.opened_without_trigger()
                {
                    any_handle.activate_trigger(tid, false);
                }
                runtime.activate_inline_trigger(tid);
            }
        }
    }
}

/// Phase-1 host-neutral detached [`AnyTooltipHandle`] root attachment, `disabled`-guarded
/// reader/setter wiring, open-state synchronization, and `use_drop` unregister/detach cleanup
/// shared across DOM and GPU `Tooltip` roots.
pub fn use_tooltip_handle_attachment(
    lane_id: u64,
    handle: Option<AnyTooltipHandle>,
    root_id: String,
    is_open: bool,
    disabled: bool,
    open_ctl: ControllableSignal<bool>,
) -> TooltipHandleAttachment {
    let mut disabled_slot = use_hook(|| CopyValue::new(disabled));
    disabled_slot.set(disabled);
    let attached_handle: Rc<RefCell<Option<(AnyTooltipHandle, String)>>> =
        use_hook(|| Rc::new(RefCell::new(None)));
    let applied_default_trigger: CopyValue<bool> = use_hook(|| CopyValue::new(false));

    {
        let mut slot = attached_handle.borrow_mut();
        let needs_rebind = match (&*slot, handle.as_ref()) {
            (Some((prev, prev_rid)), Some(next)) => prev != next || prev_rid != &root_id,
            (Some(_), None) | (None, Some(_)) => true,
            (None, None) => false,
        };
        if needs_rebind {
            if let Some((prev, prev_rid)) = slot.take() {
                unregister_detached_tooltip_runtime(lane_id, &prev, &prev_rid);
                prev.detach_root(&prev_rid);
            }
            if let Some(ref next) = handle {
                let reader_ctl = open_ctl;
                let reader_ctl_for_setter = open_ctl;
                let setter_ctl = open_ctl;
                let disabled_for_handle = disabled_slot;
                next.attach_root(
                    root_id.clone(),
                    Rc::new(move || {
                        if disabled_for_handle.try_read().is_ok_and(|d| *d) {
                            false
                        } else {
                            reader_ctl.try_peek_cloned().unwrap_or(false)
                        }
                    }),
                    Rc::new(move |next_open| {
                        if next_open && disabled_for_handle.try_read().is_ok_and(|d| *d) {
                            return;
                        }
                        let already_open =
                            reader_ctl_for_setter.try_peek_cloned().unwrap_or(false);
                        let ctx = ChangeContext::new(
                            ChangeReason::Programmatic,
                            ChangeSource::Programmatic,
                        );
                        if next_open && already_open {
                            setter_ctl.set_by_with_context(next_open, ctx, |_, _| false);
                        } else {
                            setter_ctl.set_with_context(next_open, ctx);
                        }
                    }),
                );
                *slot = Some((next.clone(), root_id.clone()));
            }
        }
    }

    let attached_for_drop = Rc::clone(&attached_handle);
    use_drop(move || {
        if let Some((prev, prev_rid)) = attached_for_drop.borrow_mut().take() {
            unregister_detached_tooltip_runtime(lane_id, &prev, &prev_rid);
            prev.detach_root(&prev_rid);
        }
    });

    if let Some(ref any_handle) = handle {
        any_handle.sync_open_state_for_root(&root_id, is_open);
    }

    TooltipHandleAttachment {
        lane_id,
        handle,
        root_id,
        applied_default_trigger,
    }
}

/// Looks up registered trigger IDs for any detached handle bound to `(lane_id, root_id)`.
pub fn lookup_detached_handle_trigger_ids_for_root(lane_id: u64, root_id: &str) -> Vec<String> {
    DETACHED_ROOT_RUNTIMES.with(|cell| {
        let entries = cell.borrow();
        entries
            .iter()
            .rev()
            .find(|(lid, _, rid, rt)| *lid == lane_id && rid == root_id && rt.is_alive())
            .map(|(_, h, _, _)| h.registered_trigger_ids())
            .unwrap_or_default()
    })
}

/// Shared reactive state bag for [`TooltipProviderRuntime`].
#[derive(Clone, Copy)]
pub struct TooltipProviderRuntimeState {
    pub open_tooltip_id: Signal<Option<String>>,
    pub delay_group: Signal<TooltipDelayGroupState>,
    pub displaced_tooltip_id: Signal<Option<String>>,
    pub pending_open_tooltip_id: Signal<Option<String>>,
    pub open_delay: CancellableDelay,
    pub skip_delay: CancellableDelay,
    pub alive: CopyValue<bool>,
}

/// Host-neutral shared tooltip provider runtime coordinating delay groups, instant-phase
/// transitions, and sibling tooltip displacement across tooltips.
#[derive(Clone)]
pub struct TooltipProviderRuntime {
    provider: TooltipProvider,
    host: HostHandle,
    pub state: TooltipProviderRuntimeState,
}

impl PartialEq for TooltipProviderRuntime {
    fn eq(&self, other: &Self) -> bool {
        self.state.alive == other.state.alive
            && self.provider == other.provider
            && self.host == other.host
    }
}

/// Initializes a host-neutral [`TooltipProviderRuntime`] over `host`.
pub fn use_tooltip_provider_runtime_with_host(
    provider: TooltipProvider,
    host: HostHandle,
) -> TooltipProviderRuntime {
    let open_tooltip_id = use_signal(|| None::<String>);
    let mut delay_group = use_signal(|| provider.delay_group_state());
    let displaced_tooltip_id = use_signal(|| None::<String>);
    let pending_open_tooltip_id = use_signal(|| None::<String>);
    let open_delay = use_cancellable_delay_with_host(host);
    let skip_delay = use_cancellable_delay_with_host(host);
    let mut alive = use_hook(|| CopyValue::new(true));

    // Keep idle delay_group config in sync with provider prop updates without clobbering
    // an active or warm delay-group window.
    if delay_group
        .try_peek()
        .is_ok_and(|g| g.active_tooltip_id().is_none())
    {
        let next_group = provider.delay_group_state();
        if delay_group.try_peek().is_ok_and(|g| *g != next_group) {
            let _ = delay_group.try_write().map(|mut g| *g = next_group);
        }
    }

    use_drop(move || {
        if let Ok(mut flag) = alive.try_write() {
            *flag = false;
        }
        open_delay.cancel();
        skip_delay.cancel();
    });

    TooltipProviderRuntime {
        provider,
        host,
        state: TooltipProviderRuntimeState {
            open_tooltip_id,
            delay_group,
            displaced_tooltip_id,
            pending_open_tooltip_id,
            open_delay,
            skip_delay,
            alive,
        },
    }
}

impl TooltipProviderRuntime {
    pub const fn host(&self) -> HostHandle {
        self.host
    }

    pub fn provider(&self) -> &TooltipProvider {
        &self.provider
    }

    /// Returns a derived [`TooltipProviderRuntime`] with per-root configuration overrides
    /// while preserving the parent provider's shared delay-group and active-tooltip state (`LD-09`).
    pub fn with_overrides(
        &self,
        delay_duration: Option<u64>,
        skip_delay_duration: Option<u64>,
        disable_hoverable_content: Option<bool>,
        close_on_trigger_click: Option<bool>,
        ignore_non_keyboard_focus: Option<bool>,
    ) -> Self {
        let mut provider = self.provider.clone();
        if let Some(delay) = delay_duration {
            provider = provider.with_delay_duration_ms(delay);
        }
        if let Some(skip) = skip_delay_duration {
            provider = provider.with_skip_delay_duration_ms(skip);
        }
        if let Some(dhc) = disable_hoverable_content {
            provider = provider.with_disable_hoverable_content(dhc);
        }
        if let Some(cotc) = close_on_trigger_click {
            provider = provider.with_close_on_trigger_click(cotc);
        }
        if let Some(inkf) = ignore_non_keyboard_focus {
            provider = provider.with_ignore_non_keyboard_focus(inkf);
        }
        Self {
            provider,
            host: self.host,
            state: self.state,
        }
    }

    pub fn is_alive(&self) -> bool {
        self.state.alive.try_read().is_ok_and(|a| *a)
    }

    pub fn active_tooltip_id(&self) -> Option<String> {
        if self.is_alive() {
            self.state.open_tooltip_id.cloned()
        } else {
            None
        }
    }

    pub fn active_tooltip_id_peek(&self) -> Option<String> {
        if self.is_alive() {
            self.state
                .open_tooltip_id
                .try_peek()
                .ok()
                .and_then(|g| g.clone())
        } else {
            None
        }
    }

    pub fn pending_open_tooltip_id(&self) -> Option<String> {
        if self.is_alive() {
            self.state.pending_open_tooltip_id.cloned()
        } else {
            None
        }
    }

    pub fn opens_instantly(&self) -> bool {
        if self.is_alive() {
            let group = self.state.delay_group.read();
            group.active_tooltip_id().is_some() && group.effective_open_delay_ms() == 0
        } else {
            false
        }
    }

    pub fn opens_instantly_peek(&self) -> bool {
        if self.is_alive() {
            self.state.delay_group.try_peek().is_ok_and(|group| {
                group.active_tooltip_id().is_some() && group.effective_open_delay_ms() == 0
            })
        } else {
            false
        }
    }

    pub fn is_instant_phase(&self) -> bool {
        if self.is_alive() {
            self.state.delay_group.read().is_instant_phase()
        } else {
            false
        }
    }

    pub fn was_displaced_for_sibling(&self, tooltip_id: &str) -> bool {
        if self.is_alive() {
            self.state
                .displaced_tooltip_id
                .try_peek()
                .is_ok_and(|d| d.as_deref() == Some(tooltip_id))
        } else {
            false
        }
    }

    pub fn clear_displaced_if_matches(&self, tooltip_id: &str) {
        if !self.is_alive() {
            return;
        }
        let mut displaced = self.state.displaced_tooltip_id;
        if displaced
            .try_peek()
            .is_ok_and(|d| d.as_deref() == Some(tooltip_id))
            && let Ok(mut w) = displaced.try_write()
        {
            *w = None;
        }
    }

    pub fn request_open(&self, tooltip_id: impl Into<String>, immediate: bool) {
        self.request_open_with_delay(tooltip_id, immediate, None);
    }

    pub fn request_open_with_delay(
        &self,
        tooltip_id: impl Into<String>,
        immediate: bool,
        delay_override: Option<u64>,
    ) {
        if !self.is_alive() {
            return;
        }
        let tooltip_id = tooltip_id.into();
        let delay_ms = if immediate
            || self.opens_instantly_peek()
            || self.active_tooltip_id_peek().is_some()
        {
            0
        } else {
            delay_override.unwrap_or_else(|| self.provider.delay_duration_ms())
        };

        if delay_ms == 0 {
            self.commit_open(tooltip_id);
            return;
        }

        let mut pending = self.state.pending_open_tooltip_id;
        let _ = pending
            .try_write()
            .map(|mut p| *p = Some(tooltip_id.clone()));

        let provider_runtime = self.clone();
        self.state.open_delay.schedule(delay_ms, move || {
            if !provider_runtime.is_alive() {
                return;
            }
            if provider_runtime
                .state
                .pending_open_tooltip_id
                .try_peek()
                .is_ok_and(|p| p.as_deref() == Some(tooltip_id.as_str()))
            {
                provider_runtime.commit_open(tooltip_id);
            }
        });
    }

    pub fn request_close(&self, tooltip_id: &str) {
        if !self.is_alive() {
            return;
        }
        let mut open_tooltip_id = self.state.open_tooltip_id;
        let was_active = open_tooltip_id
            .try_peek()
            .is_ok_and(|active| active.as_deref() == Some(tooltip_id));
        let was_pending = self
            .state
            .pending_open_tooltip_id
            .try_peek()
            .is_ok_and(|pending| pending.as_deref() == Some(tooltip_id));

        if was_pending {
            self.clear_pending_open();
            self.state.open_delay.cancel();
        }

        if was_active {
            // Clear `open_tooltip_id` immediately so `timeout > 0` warm delay-group windows
            // never cause close-reopen loops in TooltipRuntime's sync effect.
            let _ = open_tooltip_id
                .try_write()
                .map(|mut active| *active = None);

            let mut dg = self.state.delay_group;
            let handoff = dg
                .try_write()
                .ok()
                .map(|mut group| group.on_tooltip_close(tooltip_id));

            if let Some(handoff) = handoff {
                if handoff.cancel_reset_timeout {
                    self.state.skip_delay.cancel();
                }
                if let Some(timeout_ms) = handoff.schedule_reset_timeout_ms {
                    self.state.skip_delay.cancel();
                    let closing_id = tooltip_id.to_owned();
                    let provider_runtime = self.clone();
                    self.state.skip_delay.schedule(timeout_ms, move || {
                        if !provider_runtime.is_alive() {
                            return;
                        }
                        let still_open = provider_runtime.active_tooltip_id_peek().as_deref()
                            == Some(closing_id.as_str());
                        let mut dg = provider_runtime.state.delay_group;
                        let _ = dg
                            .try_write()
                            .map(|mut group| group.on_group_timeout(&closing_id, still_open));
                    });
                }
            }
        }
    }

    pub fn unregister_tooltip(&self, tooltip_id: &str) {
        if !self.is_alive() {
            return;
        }
        if self
            .state
            .pending_open_tooltip_id
            .try_peek()
            .is_ok_and(|p| p.as_deref() == Some(tooltip_id))
        {
            self.clear_pending_open();
            self.state.open_delay.cancel();
        }
        let mut open_tooltip_id = self.state.open_tooltip_id;
        if open_tooltip_id
            .try_peek()
            .is_ok_and(|active| active.as_deref() == Some(tooltip_id))
        {
            let _ = open_tooltip_id.try_write().map(|mut active| *active = None);
        }
    }

    fn commit_open(&self, tooltip_id: String) {
        if !self.is_alive() {
            return;
        }
        self.clear_pending_open();
        self.state.open_delay.cancel();
        self.state.skip_delay.cancel();

        let mut dg = self.state.delay_group;
        let handoff = dg
            .try_write()
            .ok()
            .map(|mut group| group.on_tooltip_open(tooltip_id.clone()));

        let mut displaced = self.state.displaced_tooltip_id;
        let prev_to_close = handoff.and_then(|h| h.previous_tooltip_to_close);
        let _ = displaced.try_write().map(|mut d| *d = prev_to_close);

        let mut open_tooltip_id = self.state.open_tooltip_id;
        let _ = open_tooltip_id
            .try_write()
            .map(|mut active| *active = Some(tooltip_id));
    }

    fn clear_pending_open(&self) {
        let mut pending = self.state.pending_open_tooltip_id;
        let _ = pending.try_write().map(|mut p| *p = None);
    }
}

/// Safe-polygon grace transit helper for tooltip trigger <-> content hover transfers.
#[derive(Clone, Debug, PartialEq)]
pub struct TooltipGraceTransit {
    inner: GraceTransit,
    pub exit_point: Point2D,
    pub trigger_rect: Rect2D,
    pub content_rect: Rect2D,
    pub corridor: Vec<Point2D>,
}

impl TooltipGraceTransit {
    pub fn new(
        exit_point: Point2D,
        trigger_rect: Rect2D,
        content_rect: Rect2D,
        padding: Option<f64>,
    ) -> Self {
        let inner = GraceTransit::new(exit_point, trigger_rect, content_rect, padding, false);
        Self {
            corridor: inner.corridor.clone(),
            inner,
            exit_point,
            trigger_rect,
            content_rect,
        }
    }

    pub fn inspect_point(&self, point: Point2D) -> GraceTransitStatus {
        self.inner.inspect_point(point)
    }
}

/// Dedicated floating root context for Tooltip (`LD-08`), isolated from general
/// `FloatingRootContext` so composing `TooltipTrigger` with `PopoverTrigger` or
/// `MenuTrigger` on a shared element never clobbers the outer overlay anchor.
#[derive(Clone, Copy, PartialEq)]
pub struct FloatingTooltipRootContext {
    pub trigger_id: Signal<Option<String>>,
    pub custom_anchor_id: Signal<Option<String>>,
    pub trigger_handle: Signal<Option<TooltipMountedHandle>>,
}

impl FloatingTooltipRootContext {
    pub fn register_trigger_id(&self, id: impl Into<String>) {
        let mut sig = self.trigger_id;
        sync_signal(&mut sig, Some(id.into()));
    }

    pub fn unregister_trigger_id(&self, id: &str) {
        let mut sig = self.trigger_id;
        if sig.try_peek().is_ok_and(|c| c.as_deref() == Some(id))
            && let Ok(mut w) = sig.try_write()
        {
            *w = None;
        }
    }

    pub fn set_custom_anchor(&self, id: Option<String>) {
        let normalized = id.filter(|s| !s.is_empty());
        let mut sig = self.custom_anchor_id;
        sync_signal(&mut sig, normalized);
    }

    pub fn effective_anchor_id(&self, default_trigger_id: &str) -> String {
        if let Ok(Some(anchor)) = self.custom_anchor_id.try_peek().map(|g| g.clone())
            && !anchor.is_empty()
        {
            return anchor;
        }
        if let Ok(Some(trigger)) = self.trigger_id.try_peek().map(|g| g.clone())
            && !trigger.is_empty()
        {
            return trigger;
        }
        default_trigger_id.to_owned()
    }

    pub fn set_trigger_handle(&self, handle: TooltipMountedHandle) {
        let mut sig = self.trigger_handle;
        let _ = sig.try_write().map(|mut w| *w = Some(handle));
    }

    pub fn trigger_handle(&self) -> Option<TooltipMountedHandle> {
        self.trigger_handle.try_peek().ok().and_then(|h| h.clone())
    }
}

/// Floating placement overrides supplied by `TooltipPositioner`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TooltipFloatingOverrides {
    pub side: Option<PlacementSide>,
    pub side_offset: Option<f32>,
    pub align: Option<PlacementAlign>,
    pub align_offset: Option<f32>,
    pub avoid_collisions: Option<bool>,
    pub collision_boundary: Option<String>,
    pub collision_padding: Option<f32>,
    pub collision_avoidance: Option<FloatingCollisionAvoidance>,
    pub arrow_padding: Option<f32>,
    pub sticky: Option<StickyStrategy>,
    pub hide_when_detached: Option<bool>,
    pub custom_anchor: Option<String>,
    pub position_method: Option<FloatingPositionMethod>,
    pub dir: Option<Direction>,
    pub positioner_id: Option<String>,
    pub adaptive_origin: bool,
    pub include_arrow_height_in_offset: Option<bool>,
    pub emit_unprefixed_vars: bool,
    pub disable_anchor_tracking: bool,
}

/// Outside-interaction and Escape dismissal configuration supplied by `TooltipPopup`.
#[derive(Clone, Copy, Default, PartialEq)]
pub struct TooltipDismissConfig {
    pub escape_key_down_behavior: DismissBehavior,
    pub interact_outside_behavior: DismissBehavior,
    pub on_escape_key_down: Option<EventHandler<EscapeKeyDownEvent>>,
    pub on_pointer_down_outside: Option<EventHandler<PointerDownOutsideEvent>>,
    pub on_interact_outside: Option<EventHandler<InteractOutsideEvent>>,
}

/// Narrow substrate adapter for host-specific tooltip operations.
pub trait TooltipHostAdapter {
    /// Floating auto-update dispatch mode (`Pull` on DOM, `HostPush` on Canvas).
    fn floating_update_mode(&self) -> FloatingUpdateMode {
        FloatingUpdateMode::Pull
    }

    /// Whether `FloatingMonitorSpec::content_id` targets the positioner element when registered
    /// (`true` on DOM; `false` on Canvas where `wrapper_id` is the positioner and `content_id`
    /// is the popup).
    fn use_positioner_as_floating_content_id(&self) -> bool {
        true
    }

    /// Whether floating stays active whenever `presence.should_render()` is true (Canvas keeps
    /// floating registration live during exit animations).
    fn keep_floating_active_while_rendered(&self) -> bool {
        false
    }

    /// Whether `use_tooltip_runtime_with_host` registers a root-level
    /// [`OverlayDismissLayerHandle`] (`true` on DOM; `false` on Canvas where `TooltipPopup`
    /// registers its own dismiss layer).
    fn register_root_dismiss_layer(&self) -> bool {
        true
    }

    /// Whether `is_open()` reads reactive `open_ctl` / `desired_open` + `is_disabled()` (`true`
    /// on Canvas; `false` on DOM where `tooltip.is_open()` is the snapshot).
    fn uses_reactive_open(&self) -> bool {
        false
    }

    /// Whether the hover grace corridor enforces directional intent (`true` on DOM; `false` on
    /// Canvas where trough/opposite-side exits govern immediate close).
    fn hover_grace_require_intent(&self) -> bool {
        true
    }

    /// Optional stall timeout for the hover grace corridor (`Some(TOOLTIP_TRANSIT_INTENT_TIMEOUT_MS)`
    /// on DOM; `None` on Canvas).
    fn hover_grace_stall_timeout_ms(&self) -> Option<u64> {
        Some(TOOLTIP_TRANSIT_INTENT_TIMEOUT_MS)
    }

    /// Whether a synchronous `ExitedCorridor` during pointer-leave defers close via the hover
    /// transfer grace timer (`true` on DOM; `false` on Canvas for immediate opposite-side /
    /// landed-content exit).
    fn defer_sync_grace_exit_close(&self) -> bool {
        true
    }

    /// Returns `true` when the trigger element currently holds focus.
    fn is_trigger_focused(
        &self,
        _trigger_id: &str,
        _trigger_handle: Option<TooltipMountedHandle>,
    ) -> bool {
        false
    }

    /// Returns whether the trigger element matches `:focus-visible` (`None` when indeterminate).
    fn is_trigger_focus_visible(
        &self,
        _trigger_id: &str,
        _trigger_handle: Option<TooltipMountedHandle>,
    ) -> Option<bool> {
        None
    }

    /// Arms a document/canvas-level `pointerup` listener and returns an RAII [`HostGuard`].
    fn arm_pointer_up_listener(&self, _on_up: Rc<dyn Fn()>) -> Option<HostGuard> {
        None
    }

    /// Returns `true` when the host's latest observed pointer modality was touch.
    fn host_pointer_is_touch(&self) -> bool {
        false
    }

    /// Synchronizes the DOM overlay coordinator layer spec (no-op on Canvas).
    fn sync_overlay_layer_spec(&self, _spec: OverlayLayerSpec) {}

    /// Returns `true` when another overlay already consumed the current Escape press.
    fn is_overlay_escape_consumed(&self) -> bool {
        false
    }

    /// Marks the current Escape press as consumed.
    fn mark_overlay_escape_consumed(&self) {}

    /// Returns `true` when `id` is the topmost overlay layer.
    fn is_topmost_overlay_layer(&self, _id: &str) -> bool {
        true
    }

    /// Returns the snapshot of active overlay layer IDs.
    fn active_overlay_layers_snapshot(&self) -> Vec<String> {
        Vec::new()
    }

    /// Marks outside-press propagation for `id`.
    fn mark_outside_press_propagating(&self, _id: &str) {}

    /// Computes trigger-switch activation direction between `prev_id` and `next_id`.
    fn compute_activation_direction(
        &self,
        host: HostHandle,
        prev_id: &str,
        next_id: &str,
    ) -> Option<String> {
        if prev_id.is_empty() || next_id.is_empty() || prev_id == next_id {
            return None;
        }
        let prev = host.overlay_pointer().element_rect(prev_id)?;
        let next = host.overlay_pointer().element_rect(next_id)?;
        compute_activation_direction_from_centers(
            (prev.x + prev.width / 2.0) as f32,
            (prev.y + prev.height / 2.0) as f32,
            (next.x + next.width / 2.0) as f32,
            (next.y + next.height / 2.0) as f32,
        )
    }
}

/// Default no-op [`TooltipHostAdapter`] for headless tests and SSR.
#[derive(Clone, Copy, Debug, Default)]
pub struct NoopTooltipHost;

impl TooltipHostAdapter for NoopTooltipHost {}

/// Shared static [`NoopTooltipHost`] instance.
pub static NOOP_TOOLTIP_HOST: NoopTooltipHost = NoopTooltipHost;

/// Shared reactive and non-reactive state bag for [`TooltipRuntime`].
#[derive(Clone, Copy)]
pub struct TooltipRuntimeState {
    pub open_ctl: Option<ControllableSignal<bool>>,
    pub pending_change_ctx: CopyValue<Option<ChangeContext>>,
    pub live_tooltip: Signal<Tooltip>,
    pub desired_open: Signal<bool>,
    pub last_controlled_open: Signal<bool>,
    pub last_open: CopyValue<bool>,
    pub trigger_handle: Signal<Option<TooltipMountedHandle>>,
    pub content_handle: Signal<Option<TooltipMountedHandle>>,
    pub presence: PresenceHandle,
    pub floating: FloatingHandle,
    pub host_push_guard: GuardSlot,
    pub last_host_push_spec: CopyValue<Option<FloatingMonitorSpec>>,
    pub dismiss: OverlayDismissLayerHandle,
    pub hover: OverlayHoverBridge,
    pub hover_transfer_delay: CancellableDelay,
    pub close_delay: CancellableDelay,
    pub pointer_up_guard: GuardSlot,
    pub pointer_down_inside: CopyValue<bool>,
    pub trigger_hovered: CopyValue<bool>,
    pub content_hovered: CopyValue<bool>,
    pub pending_standalone_open: CopyValue<bool>,
    pub opened_via_focus: CopyValue<bool>,
    pub last_pointer_type: CopyValue<Option<String>>,
    pub handle_trigger_id: Signal<Option<String>>,
    pub registered_trigger_id: Signal<Option<String>>,
    pub registered_trigger_ids: Signal<Vec<String>>,
    pub inline_trigger_handles: Signal<HashMap<String, TooltipMountedHandle>>,
    pub active_inline_trigger_id: Signal<Option<String>>,
    pub previous_trigger_id: Signal<Option<String>>,
    pub activation_direction: Signal<Option<String>>,
    pub popup_size: Signal<Option<(f32, f32)>>,
    pub previous_popup_size: Signal<Option<(f32, f32)>>,
    pub viewport_transitioning: Signal<bool>,
    pub viewport_transition_delay: CancellableDelay,
    pub viewport_ids: Signal<Option<(String, String)>>,
    pub content_key: Signal<String>,
    pub instant_type: Signal<Option<TooltipInstantTransition>>,
    pub active_close_delay_override: CopyValue<Option<u64>>,
    pub track_cursor_axis: Signal<TooltipTrackCursorAxis>,
    pub cursor_point: Signal<Option<(f32, f32)>>,
    pub anchor_locked_once: CopyValue<bool>,
    pub positioner_id: Signal<Option<String>>,
    pub custom_anchor_id: Signal<Option<String>>,
    pub content_id: Signal<Option<String>>,
    pub arrow_id: Signal<Option<String>>,
    pub branches: Signal<Vec<String>>,
    pub arrow_dimensions: Signal<(f32, f32)>,
    pub measurement_id: Signal<Option<String>>,
    pub floating_overrides: Signal<TooltipFloatingOverrides>,
    pub dismiss_config: CopyValue<TooltipDismissConfig>,
    pub keep_mounted: Signal<bool>,
    pub disabled: CopyValue<bool>,
    pub trigger_disabled: Signal<bool>,
    pub content_hidden: Signal<bool>,
    pub alive: CopyValue<bool>,
}

/// Host-neutral tooltip runtime managing provider delay-group sync, presence, floating placement,
/// hover intent, safe-polygon grace corridor, dismiss layering, focus scroll guard, cursor
/// tracking, and detached handles.
#[derive(Clone)]
pub struct TooltipRuntime {
    tooltip: Tooltip,
    provider_runtime: Option<TooltipProviderRuntime>,
    on_open_change: CopyValue<TooltipOpenChangeHandler>,
    host: HostHandle,
    adapter: &'static dyn TooltipHostAdapter,
    pub state: TooltipRuntimeState,
}

impl PartialEq for TooltipRuntime {
    fn eq(&self, other: &Self) -> bool {
        self.state.alive == other.state.alive
            && self.tooltip == other.tooltip
            && self.host == other.host
    }
}

fn propose_tooltip_open(
    open_ctl: Option<ControllableSignal<bool>>,
    on_open_change: CopyValue<TooltipOpenChangeHandler>,
    next_open: bool,
    event: &ChangeEvent<bool>,
) -> bool {
    if let Some(ctl) = open_ctl {
        ctl.set_with_event(next_open, event).is_accepted()
    } else {
        if let Ok(cb) = on_open_change.try_read().map(|g| Rc::clone(&*g)) {
            cb(next_open);
        }
        true
    }
}

fn propose_tooltip_open_force_notify(
    open_ctl: Option<ControllableSignal<bool>>,
    on_open_change: CopyValue<TooltipOpenChangeHandler>,
    next_open: bool,
    event: &ChangeEvent<bool>,
) -> bool {
    if let Some(ctl) = open_ctl {
        ctl.set_by_with_event(next_open, event, |_, _| false)
            .is_accepted()
    } else {
        if let Ok(cb) = on_open_change.try_read().map(|g| Rc::clone(&*g)) {
            cb(next_open);
        }
        true
    }
}

/// Initializes a host-neutral [`TooltipRuntime`] over `host` and `adapter`.
#[allow(clippy::too_many_arguments)]
pub fn use_tooltip_runtime_with_host(
    tooltip: Tooltip,
    provider_runtime: Option<TooltipProviderRuntime>,
    open_ctl: Option<ControllableSignal<bool>>,
    synced_open_change: TooltipOpenChangeHandler,
    on_open_change_complete: Option<EventHandler<bool>>,
    disabled: bool,
    handle_active_trigger_id: Option<String>,
    handle_active_trigger_mounted: Option<TooltipMountedHandle>,
    handle_trigger_ids: Vec<String>,
    track_cursor_axis_prop: TooltipTrackCursorAxis,
    host: HostHandle,
    adapter: &'static dyn TooltipHostAdapter,
) -> TooltipRuntime {
    let mut on_open_change_slot = use_hook(|| CopyValue::new(Rc::clone(&synced_open_change)));
    on_open_change_slot.set(synced_open_change);

    let pending_change_ctx = use_hook(|| CopyValue::new(Option::<ChangeContext>::None));

    let mut live_tooltip = use_signal(|| tooltip.clone());
    let mut desired_open = use_signal(|| tooltip.is_open());
    let mut last_controlled_open = use_signal(|| tooltip.is_open());
    sync_signal(&mut live_tooltip, tooltip.clone());
    if adapter.uses_reactive_open() {
        let was_controlled_open = *last_controlled_open.peek();
        if tooltip.is_open() != was_controlled_open {
            sync_signal(&mut desired_open, tooltip.is_open());
            sync_signal(&mut last_controlled_open, tooltip.is_open());
        }
    } else {
        sync_signal(&mut desired_open, tooltip.is_open());
    }

    let trigger_handle = use_signal(|| None::<TooltipMountedHandle>);
    let content_handle = use_signal(|| None::<TooltipMountedHandle>);
    let pointer_down_inside = use_hook(|| CopyValue::new(false));
    let trigger_hovered = use_hook(|| CopyValue::new(false));
    let content_hovered = use_hook(|| CopyValue::new(false));
    let pending_standalone_open = use_hook(|| CopyValue::new(false));
    let opened_via_focus = use_hook(|| CopyValue::new(false));
    let last_pointer_type = use_hook(|| CopyValue::new(Option::<String>::None));
    let mut handle_trigger_id = use_signal(|| handle_active_trigger_id.clone());
    sync_signal(&mut handle_trigger_id, handle_active_trigger_id.clone());
    let registered_trigger_id = use_signal(|| None::<String>);
    let registered_trigger_ids = use_signal(Vec::<String>::new);
    let inline_trigger_handles = use_signal(HashMap::<String, TooltipMountedHandle>::new);
    let active_inline_trigger_id = use_signal(|| None::<String>);
    let mut previous_trigger_id = use_signal(|| None::<String>);
    let mut activation_direction = use_signal(|| None::<String>);
    let popup_size = use_signal(|| None::<(f32, f32)>);
    let previous_popup_size = use_signal(|| None::<(f32, f32)>);
    let viewport_transitioning = use_signal(|| false);
    let viewport_transition_delay = use_cancellable_delay_with_host(host);
    let viewport_ids = use_signal(|| Option::<(String, String)>::None);
    let mut content_key_sig = use_signal(String::new);
    let mut instant_type = use_signal(|| None::<TooltipInstantTransition>);
    let active_close_delay_override = use_hook(|| CopyValue::new(Option::<u64>::None));
    let mut track_cursor_axis = use_signal(|| track_cursor_axis_prop);
    sync_signal(&mut track_cursor_axis, track_cursor_axis_prop);
    let cursor_point = use_signal(|| None::<(f32, f32)>);
    let mut anchor_locked_once = use_hook(|| CopyValue::new(false));
    let positioner_id = use_signal(|| None::<String>);
    let custom_anchor_id = use_signal(|| None::<String>);
    let content_id = use_signal(|| None::<String>);
    let arrow_id = use_signal(|| None::<String>);
    let branches = use_signal(Vec::<String>::new);
    let arrow_dimensions = use_signal(|| (10.0_f32, 5.0_f32));
    let measurement_id = use_signal(|| None::<String>);
    let floating_overrides = use_signal(TooltipFloatingOverrides::default);
    let dismiss_config_slot = use_hook(|| CopyValue::new(TooltipDismissConfig::default()));
    let keep_mounted = use_signal(|| false);
    let mut disabled_slot = use_hook(|| CopyValue::new(disabled));
    disabled_slot.set(disabled);
    let trigger_disabled = use_signal(|| false);
    let content_hidden = use_signal(|| false);
    let mut alive = use_hook(|| CopyValue::new(true));

    let is_open_now = if adapter.uses_reactive_open() {
        if disabled || *trigger_disabled.read() {
            false
        } else if let Some(ctl) = open_ctl {
            ctl.get()
        } else {
            *desired_open.read()
        }
    } else {
        tooltip.is_open()
    };
    let last_open = use_hook(|| CopyValue::new(is_open_now));

    let effective_trigger_id = handle_active_trigger_id
        .clone()
        .filter(|id| !id.is_empty())
        .or_else(|| {
            active_inline_trigger_id
                .read()
                .clone()
                .filter(|id| !id.is_empty())
        })
        .or_else(|| registered_trigger_id.read().clone())
        .unwrap_or_else(|| tooltip.relationships().trigger_id().to_owned());

    // Detect trigger switches while open (covers both detached-handle and inline multi-trigger).
    {
        let prev = previous_trigger_id.peek().clone();
        if is_open_now {
            if let Some(ref prev_id) = prev
                && prev_id != &effective_trigger_id
            {
                let dir =
                    adapter.compute_activation_direction(host, prev_id, &effective_trigger_id);
                sync_signal(&mut activation_direction, dir);
                sync_signal(&mut previous_trigger_id, Some(effective_trigger_id.clone()));
            } else if prev.is_none() {
                sync_signal(&mut previous_trigger_id, Some(effective_trigger_id.clone()));
            }
        }
    }
    let current_content_key = effective_trigger_id.clone();
    sync_signal(&mut content_key_sig, current_content_key);

    let overrides = floating_overrides.read().clone();
    let effective_anchor_id = custom_anchor_id
        .read()
        .clone()
        .filter(|id| !id.is_empty())
        .or_else(|| overrides.custom_anchor.clone().filter(|id| !id.is_empty()))
        .unwrap_or_else(|| effective_trigger_id.clone());
    let effective_content_id = content_id
        .read()
        .clone()
        .unwrap_or_else(|| tooltip.relationships().content_id().to_owned());
    let effective_arrow_id = arrow_id
        .read()
        .clone()
        .unwrap_or_else(|| tooltip.relationships().arrow_id().to_owned());
    let registered_positioner_id = positioner_id
        .read()
        .clone()
        .filter(|id| !id.is_empty())
        .or_else(|| overrides.positioner_id.clone().filter(|id| !id.is_empty()));
    let effective_wrapper_id = registered_positioner_id
        .clone()
        .unwrap_or_else(|| tooltip.content().wrapper_id().to_owned());
    let floating_content_target_id = if adapter.use_positioner_as_floating_content_id() {
        registered_positioner_id
            .clone()
            .unwrap_or_else(|| effective_content_id.clone())
    } else {
        effective_content_id.clone()
    };
    let effective_measurement_id = if registered_positioner_id.is_some() {
        None
    } else {
        measurement_id.read().clone()
    };
    let presence_target_id = effective_measurement_id
        .as_deref()
        .filter(|id| !id.is_empty())
        .unwrap_or(effective_content_id.as_str());

    let presence = use_presence_with_keep_mounted_and_host(
        host,
        is_open_now,
        presence_target_id,
        tooltip.lifecycle().presence().retain_mount(),
        *keep_mounted.read(),
        on_open_change_complete,
    );

    let mut provider_slot = use_hook(|| CopyValue::new(provider_runtime.clone()));
    provider_slot.set(provider_runtime.clone());
    let root_id_for_close = tooltip.relationships().root_id().to_owned();
    let mut root_id_slot = use_hook(|| CopyValue::new(root_id_for_close.clone()));
    if root_id_slot
        .try_read()
        .is_ok_and(|cur| cur.as_str() != root_id_for_close.as_str())
    {
        root_id_slot.set(root_id_for_close.clone());
    }

    let on_scroll_close = use_hook(move || {
        EventHandler::new(move |()| {
            let change_event = ChangeEvent::new(
                false,
                ChangeContext::new(ChangeReason::Programmatic, ChangeSource::Programmatic),
            );
            if !propose_tooltip_open(open_ctl, on_open_change_slot, false, &change_event) {
                return;
            }
            let mut desired = desired_open;
            let _ = desired.try_write().map(|mut w| *w = false);
            if let Ok(Some(prov)) = provider_slot.try_read().map(|g| g.clone()) {
                let rid = root_id_slot
                    .try_read()
                    .map(|g| g.clone())
                    .unwrap_or_default();
                prov.request_close(&rid);
            }
        })
    });

    let effective_floating = compute_effective_tooltip_floating_layer(&tooltip, &overrides);
    let effective_position_method = host
        .overlay_floating()
        .resolve_effective_position_method(overrides.position_method);

    let mut floating_spec = FloatingMonitorSpec::new_with_host(
        host,
        effective_anchor_id.clone(),
        &floating_content_target_id,
    );
    floating_spec.wrapper_id = Some(effective_wrapper_id);
    floating_spec.position_method = effective_position_method;
    floating_spec.measurement_id = effective_measurement_id;
    floating_spec.arrow_id = Some(effective_arrow_id);
    floating_spec.boundary_id = overrides.collision_boundary.clone();
    floating_spec.side = effective_floating.side();
    floating_spec.align = effective_floating.align();
    floating_spec.direction = effective_floating.direction();
    floating_spec.side_offset = effective_floating.side_offset();
    floating_spec.align_offset = effective_floating.align_offset();
    floating_spec.avoid_collisions = effective_floating.avoid_collisions();
    floating_spec.collision_padding = effective_floating.collision_padding();
    floating_spec.collision_avoidance = overrides.collision_avoidance;
    floating_spec.arrow_padding = overrides.arrow_padding.unwrap_or(4.0);
    floating_spec.hide_when_detached = effective_floating.hide_when_detached();
    floating_spec.sticky = effective_floating.sticky() == StickyStrategy::Always;
    floating_spec.namespace = Some(TOOLTIP_GEOMETRY_NAMESPACE.to_owned());
    floating_spec.emit_unprefixed_vars = overrides.emit_unprefixed_vars;
    floating_spec.adaptive_origin = overrides.adaptive_origin;
    floating_spec.include_arrow_height_in_offset =
        overrides.include_arrow_height_in_offset.unwrap_or(true);
    floating_spec.scroll_policy = FloatingScrollPolicy::CloseOnScrollUnlessGuarded;
    floating_spec.update_mode = adapter.floating_update_mode();
    floating_spec.arrow_dimensions = Some(*arrow_dimensions.read());

    let axis_now = *track_cursor_axis.read();
    if axis_now != TooltipTrackCursorAxis::None
        && let Some((cx, cy)) = *cursor_point.read()
    {
        let pointer_host = host.overlay_pointer();
        let virtual_anchor = match axis_now {
            TooltipTrackCursorAxis::Both => (cx, cy, 0.0, 0.0, Some(effective_anchor_id.clone())),
            TooltipTrackCursorAxis::X => {
                let (ay, ah) = pointer_host
                    .element_rect(&effective_anchor_id)
                    .map(|r| (r.y as f32, r.height as f32))
                    .unwrap_or((cy, 0.0));
                (cx, ay, 0.0, ah, Some(effective_anchor_id.clone()))
            }
            TooltipTrackCursorAxis::Y => {
                let (ax, aw) = pointer_host
                    .element_rect(&effective_anchor_id)
                    .map(|r| (r.x as f32, r.width as f32))
                    .unwrap_or((cx, 0.0));
                (ax, cy, aw, 0.0, Some(effective_anchor_id.clone()))
            }
            TooltipTrackCursorAxis::None => unreachable!(),
        };
        floating_spec.virtual_anchor = Some(virtual_anchor);
    }

    let disable_tracking = overrides.disable_anchor_tracking;
    let active_floating = if adapter.floating_update_mode() == FloatingUpdateMode::HostPush {
        false
    } else if adapter.keep_floating_active_while_rendered() {
        presence.should_render()
            && (!disable_tracking || !anchor_locked_once.try_read().is_ok_and(|v| *v))
    } else {
        is_open_now
            && presence.should_render()
            && (!disable_tracking || !anchor_locked_once.try_read().is_ok_and(|v| *v))
    };
    let floating =
        use_floating_layer_with_host(host, active_floating, floating_spec, Some(on_scroll_close));
    let host_push_guard = use_guard_slot();
    let last_host_push_spec = use_hook(|| CopyValue::new(Option::<FloatingMonitorSpec>::None));
    if floating.readiness() == FloatingReadiness::Ready {
        let _ = anchor_locked_once.try_write().map(|mut w| *w = true);
    } else if !is_open_now || !presence.should_render() {
        let _ = anchor_locked_once.try_write().map(|mut w| *w = false);
    }
    if let Some(mounted) = handle_active_trigger_mounted {
        floating.capture_anchor(mounted);
    }

    let hover = use_overlay_hover_bridge_with_host(host, None);
    let hover_transfer_delay = use_cancellable_delay_with_host(host);
    let close_delay = use_cancellable_delay_with_host(host);
    let pointer_up_guard = use_guard_slot();

    let on_escape_bridge = use_hook(move || {
        EventHandler::new(move |evt: EscapeKeyDownEvent| {
            let cfg = dismiss_config_slot
                .try_read()
                .map(|g| *g)
                .unwrap_or_default();
            if let Some(handler) = cfg.on_escape_key_down {
                handler.call(evt.clone());
            }
            if !cfg.escape_key_down_behavior.dismisses() {
                evt.prevent_default();
            }
        })
    });
    let on_ptr_down_bridge = use_hook(move || {
        EventHandler::new(move |evt: PointerDownOutsideEvent| {
            let cfg = dismiss_config_slot
                .try_read()
                .map(|g| *g)
                .unwrap_or_default();
            if let Some(handler) = cfg.on_pointer_down_outside {
                handler.call(evt.clone());
            }
            if !cfg.interact_outside_behavior.dismisses() {
                evt.prevent_default();
            }
        })
    });
    let on_interact_bridge = use_hook(move || {
        EventHandler::new(move |evt: InteractOutsideEvent| {
            let cfg = dismiss_config_slot
                .try_read()
                .map(|g| *g)
                .unwrap_or_default();
            if let Some(handler) = cfg.on_interact_outside {
                handler.call(evt.clone());
            }
            if !cfg.interact_outside_behavior.dismisses() {
                evt.prevent_default();
            }
        })
    });

    let on_dismiss_details_bridge = use_hook(move || {
        EventHandler::new(
            move |(_event, change_event): (DismissEvent, ChangeEvent<bool>)| {
                if !alive.try_read().is_ok_and(|a| *a) {
                    return;
                }
                let tracking = track_cursor_axis
                    .try_peek()
                    .is_ok_and(|a| *a != TooltipTrackCursorAxis::None);
                let dismissed = matches!(
                    change_event.reason(),
                    ChangeReason::EscapeKey | ChangeReason::Activation
                );
                sync_signal(
                    &mut instant_type,
                    resolve_tooltip_instant_type(TooltipInstantTransitionInput {
                        next_open: false,
                        tracking_cursor: tracking,
                        is_instant_phase: false,
                        is_ending: true,
                        closed_for_sibling: false,
                        opened_via_focus: false,
                        dismissed_by_escape_or_press: dismissed,
                    }),
                );
                if !propose_tooltip_open(open_ctl, on_open_change_slot, false, &change_event) {
                    return;
                }
                let mut desired = desired_open;
                let _ = desired.try_write().map(|mut w| *w = false);
                let mut ovf = opened_via_focus;
                let _ = ovf.try_write().map(|mut w| *w = false);
                hover_transfer_delay.cancel();
                close_delay.cancel();
                hover.record_close();
                let mut pending = pending_standalone_open;
                let _ = pending.try_write().map(|mut w| *w = false);
                if let Ok(Some(prov)) = provider_slot.try_read().map(|g| g.clone()) {
                    let rid = root_id_slot
                        .try_read()
                        .map(|g| g.clone())
                        .unwrap_or_default();
                    prov.request_close(&rid);
                }
            },
        )
    });

    let mut dismiss_boundaries = vec![effective_content_id.clone()];
    if !effective_trigger_id.is_empty() && !dismiss_boundaries.contains(&effective_trigger_id) {
        dismiss_boundaries.push(effective_trigger_id);
    }
    for tid in handle_trigger_ids {
        if !tid.is_empty() && !dismiss_boundaries.contains(&tid) {
            dismiss_boundaries.push(tid);
        }
    }
    for tid in registered_trigger_ids.read().iter() {
        if !tid.is_empty() && !dismiss_boundaries.contains(tid) {
            dismiss_boundaries.push(tid.clone());
        }
    }
    for branch in tooltip.lifecycle().dismiss_layer().branches() {
        if !dismiss_boundaries.contains(branch) {
            dismiss_boundaries.push(branch.clone());
        }
    }
    for branch in branches.read().iter() {
        if !dismiss_boundaries.contains(branch) {
            dismiss_boundaries.push(branch.clone());
        }
    }
    let dismiss_config = OverlayDismissConfig::new(effective_content_id.clone())
        .with_boundaries(dismiss_boundaries)
        .with_modal(false)
        .with_escape_behavior(DismissBehavior::Close)
        .with_pointer_down_outside_behavior(DismissBehavior::Close)
        .with_focus_outside_behavior(DismissBehavior::Ignore);

    let dismiss = use_overlay_dismiss_layer_with_host(
        host,
        is_open_now && adapter.register_root_dismiss_layer(),
        dismiss_config,
        DismissCallbacks {
            on_escape_key_down: Some(on_escape_bridge),
            on_pointer_down_outside: Some(on_ptr_down_bridge),
            on_focus_outside: None,
            on_interact_outside: Some(on_interact_bridge),
            on_dismiss: None,
        },
        Some(on_dismiss_details_bridge),
    );

    if is_open_now && !effective_content_id.is_empty() {
        let cfg = dismiss_config_slot
            .try_read()
            .map(|g| *g)
            .unwrap_or_default();
        adapter.sync_overlay_layer_spec(
            OverlayLayerSpec::new(&effective_content_id)
                .with_modal(false)
                .with_escape_behavior(cfg.escape_key_down_behavior)
                .with_outside_press_behavior(cfg.interact_outside_behavior),
        );
    }

    let state = TooltipRuntimeState {
        open_ctl,
        pending_change_ctx,
        live_tooltip,
        desired_open,
        last_controlled_open,
        last_open,
        trigger_handle,
        content_handle,
        presence,
        floating,
        host_push_guard,
        last_host_push_spec,
        dismiss,
        hover,
        hover_transfer_delay,
        close_delay,
        pointer_up_guard,
        pointer_down_inside,
        trigger_hovered,
        content_hovered,
        pending_standalone_open,
        opened_via_focus,
        last_pointer_type,
        handle_trigger_id,
        registered_trigger_id,
        registered_trigger_ids,
        inline_trigger_handles,
        active_inline_trigger_id,
        previous_trigger_id,
        activation_direction,
        popup_size,
        previous_popup_size,
        viewport_transitioning,
        viewport_transition_delay,
        viewport_ids,
        content_key: content_key_sig,
        instant_type,
        active_close_delay_override,
        track_cursor_axis,
        cursor_point,
        anchor_locked_once,
        positioner_id,
        custom_anchor_id,
        content_id,
        arrow_id,
        branches,
        arrow_dimensions,
        measurement_id,
        floating_overrides,
        dismiss_config: dismiss_config_slot,
        keep_mounted,
        disabled: disabled_slot,
        trigger_disabled,
        content_hidden,
        alive,
    };

    let provider_active_tooltip_id = provider_runtime
        .as_ref()
        .and_then(TooltipProviderRuntime::active_tooltip_id);
    let has_provider = provider_runtime.is_some();
    let should_render_now = presence.should_render();
    let is_presence_hidden_now = presence.is_hidden();
    let disable_hoverable = tooltip
        .provider()
        .map(TooltipProvider::disable_hoverable_content)
        .unwrap_or(false);

    let root_id_for_effect = root_id_for_close.clone();
    use_effect(use_reactive(
        (
            &is_open_now,
            &should_render_now,
            &is_presence_hidden_now,
            &provider_active_tooltip_id,
            &disable_hoverable,
        ),
        move |(open_now, render_now, presence_hidden, active_id, disable_hover)| {
            let was_open = state.last_open.try_read().map(|g| *g).unwrap_or(false);
            if was_open != open_now {
                let mut lo = state.last_open;
                let _ = lo.try_write().map(|mut w| *w = open_now);
            }

            let mut opening_from_provider = false;
            if has_provider {
                let next_open = active_id.as_deref() == Some(root_id_for_effect.as_str());
                let is_disabled_now = state.disabled.try_read().is_ok_and(|d| *d)
                    || state.trigger_disabled.try_peek().is_ok_and(|d| *d);
                if next_open && is_disabled_now {
                    if let Ok(Some(prov)) = provider_slot.try_read().map(|g| g.clone()) {
                        prov.request_close(&root_id_for_effect);
                    }
                } else if next_open != open_now {
                    let mut pctx = state.pending_change_ctx;
                    let ctx = pctx
                        .try_write()
                        .ok()
                        .and_then(|mut slot| slot.take())
                        .unwrap_or_else(|| {
                            ChangeContext::new(
                                ChangeReason::Programmatic,
                                ChangeSource::Programmatic,
                            )
                        });
                    let tracking = state
                        .track_cursor_axis
                        .try_peek()
                        .is_ok_and(|a| *a != TooltipTrackCursorAxis::None);
                    let (is_instant_phase, closed_for_sibling) = provider_slot
                        .try_read()
                        .ok()
                        .and_then(|g| g.clone())
                        .map(|prov| {
                            let displaced =
                                !next_open && prov.was_displaced_for_sibling(&root_id_for_effect);
                            if displaced {
                                prov.clear_displaced_if_matches(&root_id_for_effect);
                            }
                            (prov.is_instant_phase(), displaced)
                        })
                        .unwrap_or((false, false));
                    let via_focus = state.opened_via_focus.try_read().is_ok_and(|f| *f);
                    let dismissed = !next_open
                        && matches!(
                            ctx.reason,
                            ChangeReason::EscapeKey | ChangeReason::Activation
                        );
                    let mut it = state.instant_type;
                    sync_signal(
                        &mut it,
                        resolve_tooltip_instant_type(TooltipInstantTransitionInput {
                            next_open,
                            tracking_cursor: tracking,
                            is_instant_phase,
                            is_ending: !next_open,
                            closed_for_sibling,
                            opened_via_focus: via_focus,
                            dismissed_by_escape_or_press: dismissed,
                        }),
                    );
                    let change_event = ChangeEvent::new(next_open, ctx);
                    let accepted = propose_tooltip_open(
                        open_ctl,
                        on_open_change_slot,
                        next_open,
                        &change_event,
                    );
                    if accepted {
                        let mut desired = state.desired_open;
                        let _ = desired.try_write().map(|mut w| *w = next_open);
                        if next_open {
                            opening_from_provider = true;
                        }
                    }
                    if !accepted && let Ok(Some(prov)) = provider_slot.try_read().map(|g| g.clone())
                    {
                        if next_open {
                            prov.request_close(&root_id_for_effect);
                        } else {
                            prov.request_open(root_id_for_effect.clone(), true);
                        }
                    }
                }
            }

            if !open_now || disable_hover {
                state.hover.grace().clear();
            }

            if !open_now && !opening_from_provider {
                let mut ch = state.content_hovered;
                let _ = ch.try_write().map(|mut w| *w = false);
                let mut acd = state.active_close_delay_override;
                let _ = acd.try_write().map(|mut w| *w = None);
                let mut alo = state.anchor_locked_once;
                let _ = alo.try_write().map(|mut w| *w = false);
                state.viewport_transition_delay.cancel();
                // Do NOT cancel an in-flight `hover.open_delay` on initial closed flush when
                // `!was_open && !state.hover.opened_via_hover()`.
                if was_open || state.hover.opened_via_hover() {
                    state.hover.record_close();
                } else {
                    state.hover.grace().clear();
                }
                // Gate `floating.clear()` + popup-dimension reset strictly on
                // `!open_now && (!render_now || presence_hidden)` so CSS exit animations
                // (`data-ending-style`) are preserved while still clearing cleanly under
                // `keep_mounted = true`.
                if !render_now || presence_hidden {
                    let mut ps = state.popup_size;
                    if ps.try_peek().is_ok_and(|v| v.is_some())
                        && let Ok(mut w) = ps.try_write()
                    {
                        *w = None;
                    }
                    let mut pps = state.previous_popup_size;
                    if pps.try_peek().is_ok_and(|v| v.is_some())
                        && let Ok(mut w) = pps.try_write()
                    {
                        *w = None;
                    }
                    let mut vt = state.viewport_transitioning;
                    if vt.try_peek().is_ok_and(|v| *v)
                        && let Ok(mut w) = vt.try_write()
                    {
                        *w = false;
                    }
                    let mut ad = state.activation_direction;
                    if ad.try_peek().is_ok_and(|v| v.is_some())
                        && let Ok(mut w) = ad.try_write()
                    {
                        *w = None;
                    }
                    let mut pt = state.previous_trigger_id;
                    if pt.try_peek().is_ok_and(|v| v.is_some())
                        && let Ok(mut w) = pt.try_write()
                    {
                        *w = None;
                    }
                    let mut it = state.instant_type;
                    if it.try_peek().is_ok_and(|v| v.is_some())
                        && let Ok(mut w) = it.try_write()
                    {
                        *w = None;
                    }
                    let mut content_h = state.content_handle;
                    if content_h.try_peek().is_ok_and(|h| h.is_some())
                        && let Ok(mut w) = content_h.try_write()
                    {
                        *w = None;
                    }
                    state.floating.clear();
                    state.host_push_guard.clear();
                    let mut lhps = state.last_host_push_spec;
                    let _ = lhps.try_write().map(|mut w| *w = None);
                }
            }
        },
    ));

    let provider_for_drop = provider_runtime.clone();
    let root_id_for_drop = root_id_for_close;
    use_drop(move || {
        if let Ok(mut flag) = alive.try_write() {
            *flag = false;
        }
        hover_transfer_delay.cancel();
        close_delay.cancel();
        viewport_transition_delay.cancel();
        pointer_up_guard.clear();
        host_push_guard.clear();
        hover.cancel_all();
        if let Some(provider) = &provider_for_drop {
            provider.unregister_tooltip(&root_id_for_drop);
        }
    });

    TooltipRuntime {
        tooltip,
        provider_runtime,
        on_open_change: on_open_change_slot,
        host,
        adapter,
        state,
    }
}

impl TooltipRuntime {
    pub const fn host(&self) -> HostHandle {
        self.host
    }

    pub fn is_alive(&self) -> bool {
        self.state.alive.try_read().is_ok_and(|a| *a)
    }

    pub fn tooltip(&self) -> &Tooltip {
        &self.tooltip
    }

    pub fn is_open(&self) -> bool {
        if self.adapter.uses_reactive_open() {
            if self.is_disabled_reactive() {
                return false;
            }
            if let Some(ctl) = self.state.open_ctl {
                return ctl.get();
            }
            self.state
                .desired_open
                .try_read()
                .map(|v| *v)
                .unwrap_or_else(|_| self.tooltip.is_open())
        } else {
            self.tooltip.is_open()
        }
    }

    pub fn is_exiting(&self) -> bool {
        matches!(self.state.presence.state(), PresenceState::Suspended)
    }

    pub fn presence_state(&self) -> PresenceState {
        self.state.presence.state()
    }

    pub fn is_hidden(&self) -> bool {
        self.state.presence.is_hidden()
    }

    pub fn data_state(&self) -> DataState {
        if self.is_open() {
            DataState::Open
        } else {
            DataState::Closed
        }
    }

    pub fn relationships(&self) -> &TooltipRelationships {
        self.tooltip.relationships()
    }

    pub fn lifecycle(&self) -> &TooltipLifecycle {
        self.tooltip.lifecycle()
    }

    pub fn provider(&self) -> Option<&TooltipProvider> {
        self.tooltip.provider()
    }

    pub fn provider_runtime(&self) -> Option<&TooltipProviderRuntime> {
        self.provider_runtime.as_ref()
    }

    pub fn root(&self) -> TooltipRootAttributes {
        let mut attrs = self.tooltip.root();
        attrs.data_state = self.data_state();
        attrs
    }

    pub fn trigger(&self) -> TooltipTriggerAttributes {
        let mut trigger = self.tooltip.trigger();
        trigger.data_state = self.data_state();
        trigger.disabled = self.is_disabled_reactive();
        trigger.aria_describedby = if self.is_open() && !self.is_content_hidden() {
            let content_id = self
                .state
                .content_id
                .read()
                .clone()
                .unwrap_or_else(|| self.relationships().content_id().to_string());
            Some(content_id)
        } else {
            None
        };
        trigger
    }

    pub fn is_disabled(&self) -> bool {
        self.state.disabled.try_read().is_ok_and(|d| *d)
            || self.state.trigger_disabled.try_peek().is_ok_and(|d| *d)
    }

    fn is_disabled_reactive(&self) -> bool {
        self.state.disabled.try_read().is_ok_and(|d| *d) || *self.state.trigger_disabled.read()
    }

    pub fn set_trigger_disabled(&self, disabled: bool) {
        let mut sig = self.state.trigger_disabled;
        if sig.try_peek().is_ok_and(|d| *d != disabled) {
            let _ = sig.try_write().map(|mut w| *w = disabled);
            if disabled {
                self.request_close();
            }
        }
    }

    pub fn is_content_hidden(&self) -> bool {
        *self.state.content_hidden.read()
    }

    pub fn set_content_hidden(&self, hidden: bool) {
        let mut sig = self.state.content_hidden;
        sync_signal(&mut sig, hidden);
    }

    pub fn suppress_for_disabled(&self) {
        let mut ovf = self.state.opened_via_focus;
        let _ = ovf.try_write().map(|mut w| *w = false);
        self.cancel_hover_transfer();
        self.stop_grace_monitor();
        let mut pending = self.state.pending_standalone_open;
        let _ = pending.try_write().map(|mut w| *w = false);
        self.state.hover.cancel_all();
        if let Some(provider_runtime) = &self.provider_runtime {
            provider_runtime.request_close(self.relationships().root_id());
        }
    }

    pub fn portal(&self) -> TooltipPortalAttributes {
        self.tooltip.portal()
    }

    pub fn should_render_portal(&self) -> bool {
        self.state.presence.should_render()
    }

    pub fn should_render_content(&self) -> bool {
        self.state.presence.should_render()
    }

    pub fn data_starting_style(&self) -> Option<&'static str> {
        self.state.presence.data_starting_style()
    }

    pub fn data_ending_style(&self) -> Option<&'static str> {
        self.state.presence.data_ending_style()
    }

    pub fn is_presence_hidden(&self) -> bool {
        self.state.presence.is_hidden()
    }

    pub fn set_keep_mounted(&self, keep_mounted: bool) {
        let mut sig = self.state.keep_mounted;
        sync_signal(&mut sig, keep_mounted);
    }

    pub fn set_custom_anchor(&self, custom_anchor: Option<String>) {
        let mut sig = self.state.custom_anchor_id;
        sync_signal(&mut sig, custom_anchor.filter(|s| !s.is_empty()));
        self.sync_host_push_floating();
    }

    pub fn floating_tooltip_context(&self) -> FloatingTooltipRootContext {
        FloatingTooltipRootContext {
            trigger_id: self.state.registered_trigger_id,
            custom_anchor_id: self.state.custom_anchor_id,
            trigger_handle: self.state.trigger_handle,
        }
    }

    pub fn set_floating_overrides(&self, overrides: TooltipFloatingOverrides) {
        let mut anchor_sig = self.state.custom_anchor_id;
        sync_signal(
            &mut anchor_sig,
            overrides.custom_anchor.clone().filter(|s| !s.is_empty()),
        );
        let mut sig = self.state.floating_overrides;
        sync_signal(&mut sig, overrides);
        self.sync_host_push_floating();
    }

    pub fn set_dismiss_config(&self, config: TooltipDismissConfig) {
        let mut slot = self.state.dismiss_config;
        let _ = slot.try_write().map(|mut w| *w = config);
    }

    pub fn effective_arrow_padding(&self) -> f32 {
        self.state
            .floating_overrides
            .read()
            .arrow_padding
            .unwrap_or(4.0)
    }

    pub fn positioner(&self) -> TooltipPositionerAttributes {
        let mut positioner = self.tooltip.positioner();
        positioner.data_state = self.data_state();
        if let Some(placement) = self.placement() {
            positioner.data_side = placement.side().as_str();
            positioner.data_align = placement.align().as_str();
            positioner.anchor_hidden = placement.reference_hidden();
        } else {
            let overrides = self.state.floating_overrides.read().clone();
            let effective = compute_effective_tooltip_floating_layer(&self.tooltip, &overrides);
            positioner.data_side = effective.data_side();
            positioner.data_align = effective.data_align();
        }
        positioner
    }

    pub fn popup(&self) -> TooltipPopupAttributes {
        let mut popup = self.tooltip.popup();
        popup.data_state = self.data_state();
        if let Some(placement) = self.placement() {
            popup.data_side = placement.side().as_str();
            popup.data_align = placement.align().as_str();
        } else {
            let overrides = self.state.floating_overrides.read().clone();
            let effective = compute_effective_tooltip_floating_layer(&self.tooltip, &overrides);
            popup.data_side = effective.data_side();
            popup.data_align = effective.data_align();
        }
        popup.instant = *self.state.instant_type.read();
        popup
    }

    pub fn viewport(&self) -> TooltipViewportAttributes {
        let mut viewport = self.tooltip.viewport();
        viewport.data_state = self.data_state();
        viewport.transitioning = *self.state.viewport_transitioning.read();
        viewport.instant = *self.state.instant_type.read();
        viewport
    }

    pub fn data_instant(&self) -> Option<&'static str> {
        (*self.state.instant_type.read()).map(TooltipInstantTransition::as_str)
    }

    pub fn popup_size(&self) -> Option<(f32, f32)> {
        *self.state.popup_size.read()
    }

    pub fn previous_popup_size(&self) -> Option<(f32, f32)> {
        *self.state.previous_popup_size.read()
    }

    pub fn clear_popup_size(&self) {
        let mut sig = self.state.popup_size;
        sync_signal(&mut sig, None);
    }

    pub fn content_key(&self) -> String {
        self.state.content_key.read().clone()
    }

    pub fn floating_readiness(&self) -> FloatingReadiness {
        self.state.floating.readiness()
    }

    pub fn register_viewport_ids(&self, current_id: String, previous_id: String) {
        let mut sig = self.state.viewport_ids;
        sync_signal(&mut sig, Some((current_id, previous_id)));
    }

    pub fn unregister_viewport_ids(&self) {
        let mut sig = self.state.viewport_ids;
        sync_signal(&mut sig, None);
    }

    pub fn set_viewport_transitioning(&self, transitioning: bool) {
        let mut sig = self.state.viewport_transitioning;
        sync_signal(&mut sig, transitioning);
    }

    pub fn activation_direction(&self) -> Option<String> {
        self.state.activation_direction.read().clone()
    }

    pub fn is_viewport_transitioning(&self) -> bool {
        *self.state.viewport_transitioning.read()
    }

    pub fn track_cursor_axis(&self) -> TooltipTrackCursorAxis {
        *self.state.track_cursor_axis.read()
    }

    pub fn is_hoverable_disabled(&self) -> bool {
        self.disable_hoverable_content()
    }

    pub fn hoverable_content_enabled(&self) -> bool {
        !self.disable_hoverable_content()
    }

    pub fn interactive_pointer_events(&self) -> bool {
        self.is_open() && !self.is_exiting() && self.hoverable_content_enabled()
    }

    pub fn floating_handle(&self) -> FloatingHandle {
        self.state.floating
    }

    pub fn capture_positioner(&self, mounted: TooltipMountedHandle) {
        self.state.floating.capture_content(mounted);
    }

    pub fn register_positioner_id(&self, id: impl Into<String>) {
        let id = id.into();
        if id.is_empty() {
            return;
        }
        let mut sig = self.state.positioner_id;
        sync_signal(&mut sig, Some(id));
    }

    pub fn unregister_positioner_id(&self, id: &str) {
        let mut sig = self.state.positioner_id;
        if sig.try_peek().is_ok_and(|c| c.as_deref() == Some(id))
            && let Ok(mut w) = sig.try_write()
        {
            *w = None;
        }
        if self.adapter.floating_update_mode() == FloatingUpdateMode::HostPush {
            self.state.host_push_guard.clear();
            let mut lhps = self.state.last_host_push_spec;
            let _ = lhps.try_write().map(|mut w| *w = None);
        }
    }

    pub fn register_inline_trigger(&self, id: impl Into<String>) {
        let id = id.into();
        if id.is_empty() {
            return;
        }
        let mut list = self.state.registered_trigger_ids;
        let already = list
            .try_peek()
            .is_ok_and(|items| items.iter().any(|existing| existing == &id));
        if !already
            && let Ok(mut w) = list.try_write()
        {
            w.push(id.clone());
        }
        let mut tid = self.state.registered_trigger_id;
        if tid.try_peek().is_ok_and(|cur| cur.is_none()) {
            sync_signal(&mut tid, Some(id));
        }
    }

    pub fn unregister_inline_trigger(&self, id: &str) {
        let mut list = self.state.registered_trigger_ids;
        if list
            .try_peek()
            .is_ok_and(|items| items.iter().any(|existing| existing == id))
            && let Ok(mut w) = list.try_write()
        {
            w.retain(|existing| existing != id);
        }
        let mut handles = self.state.inline_trigger_handles;
        if handles.try_peek().is_ok_and(|map| map.contains_key(id))
            && let Ok(mut w) = handles.try_write()
        {
            w.remove(id);
        }
        let mut active = self.state.active_inline_trigger_id;
        if active.try_peek().is_ok_and(|cur| cur.as_deref() == Some(id))
            && let Ok(mut w) = active.try_write()
        {
            *w = None;
        }
        self.unregister_trigger_id(id);
    }

    pub fn capture_inline_trigger(&self, id: &str, mounted: TooltipMountedHandle) {
        let mut handles = self.state.inline_trigger_handles;
        if let Ok(mut map) = handles.try_write() {
            map.insert(id.to_owned(), mounted.clone());
        }
        let active_id = self.effective_trigger_id();
        let is_first_or_active = active_id == id
            || self
                .state
                .trigger_handle
                .try_peek()
                .is_ok_and(|h| h.is_none());
        if is_first_or_active {
            let mut trigger_handle = self.state.trigger_handle;
            let _ = trigger_handle
                .try_write()
                .map(|mut w| *w = Some(mounted.clone()));
            self.state.floating.capture_anchor(mounted);
        }
    }

    pub fn activate_inline_trigger(&self, id: &str) {
        let mut active = self.state.active_inline_trigger_id;
        sync_signal(&mut active, Some(id.to_owned()));
        let mut tid = self.state.registered_trigger_id;
        sync_signal(&mut tid, Some(id.to_owned()));
        if let Some(mounted) = self
            .state
            .inline_trigger_handles
            .try_peek()
            .ok()
            .and_then(|map| map.get(id).cloned())
        {
            let mut trigger_handle = self.state.trigger_handle;
            let _ = trigger_handle
                .try_write()
                .map(|mut w| *w = Some(mounted.clone()));
            self.state.floating.capture_anchor(mounted);
        }
    }

    pub fn is_trigger_active(&self, id: &str) -> bool {
        self.is_open() && self.effective_trigger_id() == id
    }

    pub fn register_branch(&self, branch: String) {
        if branch.is_empty() {
            return;
        }
        let mut sig = self.state.branches;
        let already = sig
            .try_peek()
            .is_ok_and(|items| items.iter().any(|existing| existing == &branch));
        if !already
            && let Ok(mut w) = sig.try_write()
        {
            w.push(branch);
        }
        if let Ok(list) = sig.try_peek() {
            self.state.dismiss.update_boundaries(&list);
        }
    }

    pub fn unregister_branch(&self, branch: &str) {
        let mut sig = self.state.branches;
        if sig
            .try_peek()
            .is_ok_and(|items| items.iter().any(|existing| existing == branch))
            && let Ok(mut w) = sig.try_write()
        {
            w.retain(|existing| existing != branch);
        }
        if let Ok(list) = sig.try_peek() {
            self.state.dismiss.update_boundaries(&list);
        }
    }

    pub fn content(&self) -> TooltipContentAttributes {
        let mut content = self.tooltip.content();
        content.data_state = self.data_state();
        if let Some(placement) = self.placement() {
            content.data_side = placement.side().as_str();
            content.data_align = placement.align().as_str();
        } else {
            let overrides = self.state.floating_overrides.read().clone();
            let effective = compute_effective_tooltip_floating_layer(&self.tooltip, &overrides);
            content.data_side = effective.data_side();
            content.data_align = effective.data_align();
        }
        content
    }

    pub fn arrow(&self) -> TooltipArrowAttributes {
        let mut arrow = self.tooltip.arrow();
        arrow.data_state = self.data_state();
        if let Some(placement) = self.placement() {
            arrow.data_side = placement.side().as_str();
            arrow.data_align = placement.align().as_str();
            arrow.uncentered = placement.arrow().uncentered();
        } else {
            let overrides = self.state.floating_overrides.read().clone();
            let effective = compute_effective_tooltip_floating_layer(&self.tooltip, &overrides);
            arrow.data_side = effective.data_side();
            arrow.data_align = effective.data_align();
        }
        arrow
    }

    pub fn geometry_vars(&self, anchor: Rect, content: Size) -> GeometryVars {
        self.tooltip.geometry_vars(anchor, content)
    }

    pub fn content_readiness(&self) -> FloatingReadiness {
        self.state.floating.readiness()
    }

    pub fn content_positioning_state(&self) -> &'static str {
        self.content_readiness().positioning_state()
    }

    pub fn content_css_variables(&self) -> Vec<(String, String)> {
        self.placement()
            .map(|placement| tooltip_content_css_variables(placement.geometry()))
            .unwrap_or_default()
    }

    pub fn content_css_custom_properties(&self) -> String {
        if self.adapter.floating_update_mode() == FloatingUpdateMode::HostPush {
            serialize_css_custom_properties(&self.content_css_variables())
        } else {
            self.state.floating.css_custom_properties(Some((
                TOOLTIP_RADIX_COMPATIBILITY_PREFIX,
                TOOLTIP_RADIX_ANCHOR_LABEL,
            )))
        }
    }

    pub fn wrapper_style(&self) -> String {
        self.state.floating.wrapper_style()
    }

    pub fn clear_content_z_index(&self) {
        self.state.floating.clear_z_index();
    }

    pub fn placement(&self) -> Option<FloatingPlacement> {
        self.state.floating.placement()
    }

    pub fn trigger_handle(&self) -> Option<TooltipMountedHandle> {
        self.state.trigger_handle.cloned()
    }

    pub fn content_handle(&self) -> Option<TooltipMountedHandle> {
        self.state.content_handle.cloned()
    }

    pub fn capture_trigger(&self, mounted: TooltipMountedHandle) {
        let mut sig = self.state.trigger_handle;
        let _ = sig.try_write().map(|mut w| *w = Some(mounted.clone()));
        self.state.floating.capture_anchor(mounted);
    }

    pub fn capture_content(&self, mounted: TooltipMountedHandle) {
        let mut sig = self.state.content_handle;
        let _ = sig.try_write().map(|mut w| *w = Some(mounted.clone()));
        self.state.floating.capture_content(mounted);
    }

    pub fn register_content_id(&self, id: impl Into<String>) {
        let id = id.into();
        let mut sig = self.state.content_id;
        sync_signal(&mut sig, Some(id.clone()));
        self.state.dismiss.rename(&id);
        self.sync_host_push_floating();
    }

    pub fn unregister_content_id(&self, id: &str) {
        let mut sig = self.state.content_id;
        if sig.try_peek().is_ok_and(|c| c.as_deref() == Some(id))
            && let Ok(mut w) = sig.try_write()
        {
            *w = None;
        }
    }

    pub fn register_trigger_id(&self, id: impl Into<String>) {
        let mut sig = self.state.registered_trigger_id;
        sync_signal(&mut sig, Some(id.into()));
    }

    pub fn set_trigger_id(&self, id: impl Into<String>) {
        self.register_trigger_id(id);
    }

    pub fn unregister_trigger_id(&self, id: &str) {
        let mut sig = self.state.registered_trigger_id;
        if sig.try_peek().is_ok_and(|c| c.as_deref() == Some(id))
            && let Ok(mut w) = sig.try_write()
        {
            *w = None;
        }
    }

    pub fn register_arrow_id(&self, id: impl Into<String>) {
        let id = id.into();
        let mut sig = self.state.arrow_id;
        sync_signal(&mut sig, Some(id.clone()));
        self.state.floating.register_arrow_id(id);
        self.sync_host_push_floating();
    }

    pub fn unregister_arrow_id(&self, id: &str) {
        let mut sig = self.state.arrow_id;
        if sig.try_peek().is_ok_and(|c| c.as_deref() == Some(id))
            && let Ok(mut w) = sig.try_write()
        {
            *w = None;
        }
        self.state.floating.unregister_arrow_id(id);
    }

    pub fn set_arrow_dimensions(&self, width: f32, height: f32) {
        let mut sig = self.state.arrow_dimensions;
        sync_signal(&mut sig, (width, height));
        self.sync_host_push_floating();
    }

    pub fn trigger_id(&self) -> String {
        self.effective_trigger_id()
    }

    pub fn effective_trigger_id(&self) -> String {
        self.state
            .handle_trigger_id
            .try_peek()
            .ok()
            .and_then(|id| id.clone())
            .filter(|id| !id.is_empty())
            .or_else(|| {
                self.state
                    .active_inline_trigger_id
                    .try_peek()
                    .ok()
                    .and_then(|id| id.clone())
                    .filter(|id| !id.is_empty())
            })
            .or_else(|| {
                self.state
                    .registered_trigger_id
                    .try_peek()
                    .ok()
                    .and_then(|id| id.clone())
            })
            .unwrap_or_else(|| self.tooltip.relationships().trigger_id().to_owned())
    }

    pub fn anchor_id(&self, custom_anchor: Option<&str>) -> String {
        if let Some(custom) = custom_anchor.filter(|s| !s.is_empty()) {
            return custom.to_owned();
        }
        if let Ok(Some(custom)) = self.state.custom_anchor_id.try_peek().map(|g| g.clone())
            && !custom.is_empty()
        {
            return custom;
        }
        if let Ok(Some(custom)) = self
            .state
            .floating_overrides
            .try_peek()
            .map(|o| o.custom_anchor.clone())
            && !custom.is_empty()
        {
            return custom;
        }
        self.effective_trigger_id()
    }

    pub fn content_id(&self) -> String {
        self.effective_content_id()
    }

    pub fn arrow_id(&self) -> String {
        self.state
            .arrow_id
            .try_peek()
            .ok()
            .and_then(|id| id.clone())
            .unwrap_or_else(|| self.relationships().arrow_id().to_owned())
    }

    pub fn resync_positioning_if_open(&self) {
        if self.is_live_open() {
            self.state.floating.refresh();
        }
    }

    pub fn sync_host_push_floating(&self) {
        if self.adapter.floating_update_mode() != FloatingUpdateMode::HostPush {
            return;
        }
        if !self.is_live_open() && !self.is_exiting() {
            self.state.host_push_guard.clear();
            let mut lhps = self.state.last_host_push_spec;
            let _ = lhps.try_write().map(|mut w| *w = None);
            let mut alo = self.state.anchor_locked_once;
            let _ = alo.try_write().map(|mut w| *w = false);
            return;
        }
        let overrides = self
            .state
            .floating_overrides
            .try_peek()
            .map(|o| o.clone())
            .unwrap_or_default();
        let disable_tracking = overrides.disable_anchor_tracking;
        if disable_tracking
            && self
                .state
                .anchor_locked_once
                .try_read()
                .is_ok_and(|v| *v)
        {
            self.state.host_push_guard.clear();
            return;
        }
        let wrapper_id = self
            .state
            .positioner_id
            .try_peek()
            .ok()
            .and_then(|g| g.clone())
            .filter(|id| !id.is_empty())
            .or_else(|| overrides.positioner_id.clone().filter(|id| !id.is_empty()));
        let Some(wrapper_id) = wrapper_id else {
            return;
        };
        let effective_floating = compute_effective_tooltip_floating_layer(&self.tooltip, &overrides);
        let anchor_id = self.anchor_id(None);
        let content_id = self.effective_content_id();
        let arrow_id = self.arrow_id();
        let arrow_dims = self
            .state
            .arrow_dimensions
            .try_peek()
            .map(|d| *d)
            .unwrap_or((10.0, 5.0));

        let mut spec = FloatingMonitorSpec::new_with_host(self.host, anchor_id, &content_id);
        spec.wrapper_id = Some(wrapper_id);
        spec.position_method = self
            .host
            .overlay_floating()
            .resolve_effective_position_method(overrides.position_method);
        spec.arrow_id = Some(arrow_id.clone());
        spec.boundary_id = overrides.collision_boundary.clone();
        spec.side = effective_floating.side();
        spec.align = effective_floating.align();
        spec.direction = effective_floating.direction();
        spec.side_offset = effective_floating.side_offset();
        spec.align_offset = effective_floating.align_offset();
        spec.avoid_collisions = effective_floating.avoid_collisions();
        spec.collision_padding = effective_floating.collision_padding();
        spec.collision_avoidance = overrides.collision_avoidance;
        spec.arrow_padding = overrides.arrow_padding.unwrap_or(effective_floating.arrow_padding());
        spec.hide_when_detached = effective_floating.hide_when_detached();
        spec.sticky = effective_floating.sticky() == StickyStrategy::Always;
        spec.namespace = Some(TOOLTIP_GEOMETRY_NAMESPACE.to_owned());
        spec.emit_unprefixed_vars = overrides.emit_unprefixed_vars;
        spec.adaptive_origin = overrides.adaptive_origin;
        spec.include_arrow_height_in_offset =
            overrides.include_arrow_height_in_offset.unwrap_or(true);
        spec.update_mode = FloatingUpdateMode::HostPush;
        spec.arrow_dimensions = Some(arrow_dims);

        let axis_now = self
            .state
            .track_cursor_axis
            .try_peek()
            .map(|g| *g)
            .unwrap_or(TooltipTrackCursorAxis::None);
        if axis_now != TooltipTrackCursorAxis::None
            && let Some((cx, cy)) = self.state.cursor_point.try_peek().ok().and_then(|g| *g)
        {
            let pointer_host = self.host.overlay_pointer();
            let virtual_anchor = match axis_now {
                TooltipTrackCursorAxis::Both => (cx, cy, 0.0, 0.0, Some(spec.anchor_id.clone())),
                TooltipTrackCursorAxis::X => {
                    let (ay, ah) = pointer_host
                        .element_rect(&spec.anchor_id)
                        .map(|r| (r.y as f32, r.height as f32))
                        .unwrap_or((cy, 0.0));
                    (cx, ay, 0.0, ah, Some(spec.anchor_id.clone()))
                }
                TooltipTrackCursorAxis::Y => {
                    let (ax, aw) = pointer_host
                        .element_rect(&spec.anchor_id)
                        .map(|r| (r.x as f32, r.width as f32))
                        .unwrap_or((cx, 0.0));
                    (ax, cy, aw, 0.0, Some(spec.anchor_id.clone()))
                }
                TooltipTrackCursorAxis::None => unreachable!(),
            };
            spec.virtual_anchor = Some(virtual_anchor);
        }

        if self
            .state
            .last_host_push_spec
            .try_read()
            .is_ok_and(|prev| prev.as_ref() == Some(&spec))
            && self.state.host_push_guard.is_armed()
        {
            return;
        }
        let mut lhps = self.state.last_host_push_spec;
        let _ = lhps.try_write().map(|mut w| *w = Some(spec.clone()));

        let host = self.host;
        let floating = self.state.floating;
        let alive = self.state.alive;
        let guard_slot = self.state.host_push_guard;
        let anchor_locked_once = self.state.anchor_locked_once;
        let runtime = dioxus::core::Runtime::try_current();
        guard_slot.arm_with(move |expected_gen| {
            let rt_resolved = runtime.clone();
            host.overlay_floating().start_auto_update(
                &spec,
                (!arrow_id.is_empty()).then_some(arrow_id.as_str()),
                Rc::new(|_| {}),
                Rc::new(move |placement| {
                    let _rt_guard = rt_resolved
                        .as_ref()
                        .map(|rt| dioxus::core::RuntimeGuard::new(rt.clone()));
                    if !alive.try_read().is_ok_and(|a| *a)
                        || guard_slot.generation() != expected_gen
                    {
                        return;
                    }
                    let is_ready = floating.apply_placement(placement);
                    if is_ready && disable_tracking {
                        let mut alo = anchor_locked_once;
                        let _ = alo.try_write().map(|mut w| *w = true);
                        guard_slot.clear();
                    }
                }),
            )
        });
    }

    pub fn set_collision_boundary(&self, boundary: Option<String>) {
        let mut sig = self.state.floating_overrides;
        if sig
            .try_peek()
            .is_ok_and(|cur| cur.collision_boundary != boundary)
            && let Ok(mut w) = sig.try_write()
        {
            w.collision_boundary = boundary;
        }
    }

    pub fn set_collision_padding(&self, padding: Option<f32>) {
        let mut sig = self.state.floating_overrides;
        if sig
            .try_peek()
            .is_ok_and(|cur| cur.collision_padding != padding)
            && let Ok(mut w) = sig.try_write()
        {
            w.collision_padding = padding;
        }
    }

    pub fn set_measurement_id(&self, id: Option<String>) {
        let mut sig = self.state.measurement_id;
        sync_signal(&mut sig, id);
    }

    pub fn trigger_has_focus(&self) -> bool {
        let handle = self
            .state
            .trigger_handle
            .try_peek()
            .ok()
            .and_then(|h| h.clone());
        let trigger_id = self.effective_trigger_id();
        self.adapter.is_trigger_focused(&trigger_id, handle)
    }

    pub fn host_pointer_is_touch(&self) -> bool {
        self.adapter.host_pointer_is_touch()
    }

    pub fn has_active_grace_monitor(&self) -> bool {
        self.state.hover.grace().is_active()
    }

    pub fn stop_grace_monitor(&self) {
        self.state.hover.grace().clear();
    }

    pub fn start_hover_grace_corridor(
        &self,
        exit_point: Point2D,
        from_trigger: bool,
        close_delay_override: Option<u64>,
    ) -> bool {
        if self.disable_hoverable_content() || !self.is_live_open() {
            return false;
        }

        let pointer_host = self.host.overlay_pointer();
        let trigger_id = self.effective_trigger_id();
        if from_trigger {
            let over_sibling_trigger = self
                .state
                .registered_trigger_ids
                .try_peek()
                .ok()
                .is_some_and(|ids| {
                    ids.iter().any(|tid| {
                        tid != &trigger_id
                            && pointer_host
                                .element_rect(tid)
                                .is_some_and(|rect| rect.contains_point(exit_point))
                    })
                })
                || lookup_detached_handle_trigger_ids_for_root(
                    self.host.lane_id(),
                    self.relationships().root_id(),
                )
                .into_iter()
                .any(|tid| {
                    tid != trigger_id
                        && pointer_host
                            .element_rect(&tid)
                            .is_some_and(|rect| rect.contains_point(exit_point))
                });
            if over_sibling_trigger {
                self.stop_grace_monitor();
                return true;
            }
        }

        let target_content_id = self
            .state
            .measurement_id
            .try_peek()
            .ok()
            .and_then(|id| id.clone())
            .filter(|id| !id.is_empty())
            .unwrap_or_else(|| self.effective_content_id());

        let anchor_id = self.anchor_id(None);
        let (Some(trigger_rect), Some(content_rect)) = (
            pointer_host.element_rect(&anchor_id),
            pointer_host.element_rect(&target_content_id),
        ) else {
            return false;
        };

        let effective_close_delay = close_delay_override
            .or_else(|| {
                self.state
                    .active_close_delay_override
                    .try_read()
                    .ok()
                    .and_then(|v| *v)
            })
            .unwrap_or_else(|| self.close_delay_ms());

        let require_intent = self.adapter.hover_grace_require_intent();
        let stall_timeout_ms = self.adapter.hover_grace_stall_timeout_ms();
        let defer_sync_exit = self.adapter.defer_sync_grace_exit_close();

        let transit = GraceTransit::new(
            exit_point,
            trigger_rect,
            content_rect,
            Some(5.0),
            require_intent,
        )
        .with_has_landed(!from_trigger);
        let runtime = self.clone();
        let sync_leave = Rc::new(std::cell::Cell::new(true));
        let sync_leave_cb = Rc::clone(&sync_leave);
        let _ = self.state.hover.grace().start_with_exit_point(
            exit_point,
            transit,
            stall_timeout_ms,
            move |outcome| {
                if !runtime.is_alive() {
                    return;
                }
                match outcome {
                    GraceCorridorOutcome::InTransit(_) => {
                        runtime.cancel_hover_transfer();
                    }
                    GraceCorridorOutcome::ReachedTarget(_) => {
                        runtime.cancel_hover_transfer();
                    }
                    GraceCorridorOutcome::ExitedCorridor(_) | GraceCorridorOutcome::Stalled => {
                        if (defer_sync_exit && sync_leave_cb.get()) || effective_close_delay > 0 {
                            runtime.schedule_hover_transfer_close_with_delay(effective_close_delay);
                        } else {
                            runtime.request_close();
                        }
                    }
                }
            },
        );
        sync_leave.set(false);
        true
    }

    pub fn mount_trigger(&self) -> impl FnMut(MountedEvent) + 'static {
        let runtime = self.clone();
        move |event| {
            runtime.capture_trigger(event.data());
        }
    }

    pub fn mount_content(&self) -> impl FnMut(MountedEvent) + 'static {
        let runtime = self.clone();
        move |event| {
            runtime.capture_content(event.data());
        }
    }

    /// Stores the mounted content element handle without binding it as the floating
    /// positioning target (used by `TooltipPopup` inside `TooltipPositionerContext`).
    pub fn mount_content_static(&self) -> impl FnMut(MountedEvent) + 'static {
        let runtime = self.clone();
        move |event| {
            let mut content_handle = runtime.state.content_handle;
            let _ = content_handle
                .try_write()
                .map(|mut w| *w = Some(event.data()));
        }
    }

    pub fn handle_escape_keydown(&self, event: &Event<KeyboardData>) {
        if !self.state.dismiss.is_alive()
            || is_ime_composing_key(event)
            || !is_escape_key(&event.key())
        {
            return;
        }
        let cfg = self
            .state
            .dismiss_config
            .try_read()
            .map(|c| *c)
            .unwrap_or_default();
        if !cfg.escape_key_down_behavior.dismisses()
            || self.adapter.is_overlay_escape_consumed()
            || !self.state.dismiss.is_topmost()
        {
            return;
        }
        let decision = self
            .state
            .dismiss
            .dispatch_reason(OverlayDismissReason::Escape);
        if !decision.consumed {
            return;
        }
        if !decision.canceled {
            event.prevent_default();
        }
        if !cfg.escape_key_down_behavior.bubbles() && !decision.allow_propagation {
            event.stop_propagation();
            self.adapter.mark_overlay_escape_consumed();
        }
    }

    pub fn escape_keydown(&self) -> impl FnMut(Event<KeyboardData>) + 'static {
        let runtime = self.clone();
        move |event| {
            runtime.handle_escape_keydown(&event);
        }
    }

    pub fn dismiss_escape(&self) -> bool {
        if self.adapter.is_overlay_escape_consumed() {
            return false;
        }
        let active_cid = self.effective_content_id();
        if !self.adapter.is_topmost_overlay_layer(&active_cid) {
            return false;
        }
        let stack = self.dismiss_stack();
        let should_dismiss = self.state.live_tooltip.with_peek(|t| {
            let mut layer = t.lifecycle().dismiss_layer().clone();
            layer.set_id(active_cid.clone());
            layer.should_dismiss_escape(&stack)
        }) || {
            let mut layer = self.lifecycle().dismiss_layer().clone();
            layer.set_id(active_cid);
            layer.should_dismiss_escape(&stack)
        };
        if !should_dismiss {
            return false;
        }
        let cfg = self
            .state
            .dismiss_config
            .try_read()
            .map(|c| *c)
            .unwrap_or_default();
        let esc_evt: EscapeKeyDownEvent = PreventableEvent::empty();
        if let Some(handler) = cfg.on_escape_key_down {
            handler.call(esc_evt.clone());
        }
        if cfg.escape_key_down_behavior.dismisses() && !esc_evt.is_default_prevented() {
            let change_event = ChangeEvent::new(
                false,
                ChangeContext::new(ChangeReason::EscapeKey, ChangeSource::Keyboard),
            );
            if !self.request_close_with_event(&change_event) {
                return false;
            }
            if !cfg.escape_key_down_behavior.bubbles() && !change_event.is_propagation_allowed() {
                self.adapter.mark_overlay_escape_consumed();
            }
            return true;
        }
        false
    }

    pub fn dismiss_outside_pointer(&self, target: Option<&str>) -> bool {
        let target_owned = target.map(str::to_owned);
        let stack = self.dismiss_stack();
        let active_cid = self.effective_content_id();
        let should_dismiss = self.state.live_tooltip.with_peek(|t| {
            let mut layer = t.lifecycle().dismiss_layer().clone();
            layer.set_id(active_cid.clone());
            layer.should_dismiss_outside_pointer(target_owned.as_ref(), &stack)
        }) || {
            let mut layer = self.lifecycle().dismiss_layer().clone();
            layer.set_id(active_cid.clone());
            layer.should_dismiss_outside_pointer(target_owned.as_ref(), &stack)
        };
        if should_dismiss {
            let change_event = ChangeEvent::new(
                false,
                ChangeContext::new(ChangeReason::OutsidePress, ChangeSource::Mouse),
            );
            if !self.request_close_with_event(&change_event) {
                return false;
            }
            if change_event.is_propagation_allowed() {
                self.adapter.mark_outside_press_propagating(&active_cid);
            }
            return true;
        }
        false
    }

    pub fn dismiss_outside_focus(&self, target: Option<&str>) -> bool {
        let target_owned = target.map(str::to_owned);
        let stack = self.dismiss_stack();
        let active_cid = self.effective_content_id();
        let should_dismiss = self.state.live_tooltip.with_peek(|t| {
            let mut layer = t.lifecycle().dismiss_layer().clone();
            layer.set_id(active_cid.clone());
            layer.should_dismiss_outside_focus(target_owned.as_ref(), &stack)
        }) || {
            let mut layer = self.lifecycle().dismiss_layer().clone();
            layer.set_id(active_cid.clone());
            layer.should_dismiss_outside_focus(target_owned.as_ref(), &stack)
        };
        if should_dismiss {
            let change_event = ChangeEvent::new(
                false,
                ChangeContext::new(ChangeReason::FocusOut, ChangeSource::Programmatic),
            );
            if !self.request_close_with_event(&change_event) {
                return false;
            }
            if change_event.is_propagation_allowed() {
                self.adapter.mark_outside_press_propagating(&active_cid);
            }
            return true;
        }
        false
    }

    pub fn handle_trigger_pointer_down_raw(
        &self,
        close_on_click: Option<bool>,
        pointer_type: &str,
    ) {
        if close_on_click.unwrap_or_else(|| self.close_on_trigger_click()) {
            self.request_close_with_context(ChangeContext::new(
                ChangeReason::Activation,
                ChangeSource::Mouse,
            ));
        }
        let mut pdi = self.state.pointer_down_inside;
        let _ = pdi.try_write().map(|mut w| *w = true);
        let mut lpt = self.state.last_pointer_type;
        let _ = lpt
            .try_write()
            .map(|mut w| *w = Some(pointer_type.to_owned()));
        self.arm_pointer_up_reset();
    }

    pub fn handle_trigger_pointer_down(
        &self,
        close_on_click: Option<bool>,
        event: &Event<PointerData>,
    ) {
        self.handle_trigger_pointer_down_raw(close_on_click, &event.data().pointer_type());
    }

    pub fn trigger_pointer_down(&self) -> impl FnMut(Event<PointerData>) + 'static {
        let runtime = self.clone();
        move |event| {
            runtime.handle_trigger_pointer_down(None, &event);
        }
    }

    pub fn handle_trigger_pointer_cancel(&self) {
        self.clear_pointer_down_inside();
        self.state.pointer_up_guard.clear();
    }

    pub fn trigger_pointer_cancel(&self) -> impl FnMut(Event<PointerData>) + 'static {
        let runtime = self.clone();
        move |_| {
            runtime.handle_trigger_pointer_cancel();
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub fn handle_trigger_pointer_enter_raw(
        &self,
        trigger_id: Option<&str>,
        handle: Option<&AnyTooltipHandle>,
        item_disabled: bool,
        delay: Option<u64>,
        close_delay: Option<u64>,
        pointer_type: &str,
        cursor_coords: Option<(f32, f32)>,
    ) {
        if pointer_type == "touch" {
            let mut lpt = self.state.last_pointer_type;
            let _ = lpt.try_write().map(|mut w| *w = Some("touch".to_owned()));
            return;
        }
        let mut th = self.state.trigger_hovered;
        let _ = th.try_write().map(|mut w| *w = true);
        if item_disabled || self.is_disabled() {
            return;
        }
        if self.track_cursor_axis() != TooltipTrackCursorAxis::None
            && let Some(coords) = cursor_coords
        {
            let mut cp = self.state.cursor_point;
            sync_signal(&mut cp, Some(coords));
        }

        let was_open = self.is_live_open();
        let prev_tid = self.effective_trigger_id();
        let switched_trigger = trigger_id.is_some_and(|tid| was_open && prev_tid != tid);

        if let Some(tid) = trigger_id {
            if let Some(h) = handle {
                h.activate_trigger(tid, false);
            } else {
                self.activate_inline_trigger(tid);
            }
        }

        let mut acd = self.state.active_close_delay_override;
        let _ = acd.try_write().map(|mut w| *w = close_delay);
        let mut lpt = self.state.last_pointer_type;
        if lpt.try_read().ok().and_then(|p| p.clone()).as_deref() != Some("touch") {
            let _ = lpt.try_write().map(|mut w| *w = None);
        }
        self.cancel_hover_transfer();
        self.state.close_delay.cancel();
        self.stop_grace_monitor();

        let ctx = ChangeContext::new(ChangeReason::Hover, ChangeSource::Mouse);
        if switched_trigger {
            let mut it = self.state.instant_type;
            sync_signal(&mut it, None);
            let change_event = ChangeEvent::new(true, ctx);
            let _ = propose_tooltip_open_force_notify(
                self.state.open_ctl,
                self.on_open_change,
                true,
                &change_event,
            );
            if self.track_cursor_axis() != TooltipTrackCursorAxis::None {
                if self.adapter.floating_update_mode() == FloatingUpdateMode::HostPush {
                    self.sync_host_push_floating();
                } else {
                    self.state.floating.refresh();
                }
            }
            return;
        }

        self.request_open_with_context_and_delay(false, delay, ctx);
    }

    pub fn handle_trigger_pointer_enter(
        &self,
        trigger_id: Option<&str>,
        handle: Option<&AnyTooltipHandle>,
        item_disabled: bool,
        delay: Option<u64>,
        close_delay: Option<u64>,
        event: &Event<PointerData>,
    ) {
        let coords = event.client_coordinates();
        self.handle_trigger_pointer_enter_raw(
            trigger_id,
            handle,
            item_disabled,
            delay,
            close_delay,
            &event.pointer_type(),
            Some((coords.x as f32, coords.y as f32)),
        );
    }

    pub fn handle_trigger_pointer_move(&self, event: &Event<PointerData>) {
        if event.pointer_type() == "touch" {
            return;
        }
        if self.track_cursor_axis() == TooltipTrackCursorAxis::None {
            return;
        }
        let coords = event.client_coordinates();
        let next = (coords.x as f32, coords.y as f32);
        let mut cp = self.state.cursor_point;
        if cp.try_peek().ok().and_then(|v| *v) != Some(next) {
            sync_signal(&mut cp, Some(next));
            if self.is_live_open() {
                if self.adapter.floating_update_mode() == FloatingUpdateMode::HostPush {
                    self.sync_host_push_floating();
                } else {
                    self.state.floating.refresh();
                }
            }
        }
    }

    pub fn handle_trigger_pointer_leave_raw(
        &self,
        item_disabled: bool,
        close_delay: Option<u64>,
        pointer_type: &str,
        exit_point: Option<Point2D>,
    ) {
        if item_disabled || pointer_type == "touch" {
            return;
        }
        let mut th = self.state.trigger_hovered;
        let _ = th.try_write().map(|mut w| *w = false);

        if self.state.opened_via_focus.try_read().is_ok_and(|f| *f) {
            return;
        }

        let effective_close_delay = close_delay
            .or_else(|| {
                self.state
                    .active_close_delay_override
                    .try_read()
                    .ok()
                    .and_then(|v| *v)
            })
            .unwrap_or_else(|| self.close_delay_ms());

        if self.disable_hoverable_content()
            || self.track_cursor_axis() == TooltipTrackCursorAxis::Both
        {
            self.schedule_close_with_context_and_delay(
                effective_close_delay,
                ChangeContext::new(ChangeReason::Hover, ChangeSource::Mouse),
            );
        } else if let Some(point) = exit_point {
            if !self.start_hover_grace_corridor(point, true, Some(effective_close_delay))
                && !self.has_active_grace_monitor()
            {
                if !self.is_live_open() {
                    self.request_close();
                } else {
                    self.schedule_hover_transfer_close_with_delay(effective_close_delay);
                }
            }
        } else if !self.is_live_open() {
            self.request_close();
        } else {
            self.schedule_hover_transfer_close_with_delay(effective_close_delay);
        }
    }

    pub fn handle_trigger_pointer_leave(
        &self,
        item_disabled: bool,
        close_delay: Option<u64>,
        event: &Event<PointerData>,
    ) {
        let coords = event.client_coordinates();
        self.handle_trigger_pointer_leave_raw(
            item_disabled,
            close_delay,
            &event.pointer_type(),
            Some(Point2D::new(coords.x, coords.y)),
        );
    }

    pub fn trigger_pointer_enter(&self) -> impl FnMut(Event<MouseData>) + 'static {
        let runtime = self.clone();
        move |_| {
            let mut th = runtime.state.trigger_hovered;
            let _ = th.try_write().map(|mut w| *w = true);
            if runtime.is_disabled() {
                return;
            }
            let mut lpt = runtime.state.last_pointer_type;
            if lpt.try_read().ok().and_then(|p| p.clone()).as_deref() != Some("touch") {
                let _ = lpt.try_write().map(|mut w| *w = None);
            }
            runtime.cancel_hover_transfer();
            runtime.state.close_delay.cancel();
            runtime.stop_grace_monitor();
            runtime.request_open_with_context(
                false,
                ChangeContext::new(ChangeReason::Hover, ChangeSource::Mouse),
            );
        }
    }

    pub fn trigger_pointer_leave(&self) -> impl FnMut(Event<MouseData>) + 'static {
        let runtime = self.clone();
        move |event| {
            let mut th = runtime.state.trigger_hovered;
            let _ = th.try_write().map(|mut w| *w = false);

            if runtime.state.opened_via_focus.try_read().is_ok_and(|f| *f) {
                return;
            }

            if runtime.disable_hoverable_content() {
                runtime.request_close_with_context(ChangeContext::new(
                    ChangeReason::Hover,
                    ChangeSource::Mouse,
                ));
            } else {
                let coords = event.client_coordinates();
                let exit_point = Point2D::new(coords.x, coords.y);
                if !runtime.start_hover_grace_corridor(exit_point, true, None)
                    && !runtime.has_active_grace_monitor()
                {
                    runtime.schedule_hover_transfer_close();
                }
            }
        }
    }

    pub fn handle_trigger_focus(
        &self,
        trigger_id: Option<&str>,
        handle: Option<&AnyTooltipHandle>,
        item_disabled: bool,
        delay: Option<u64>,
        close_delay: Option<u64>,
    ) {
        if item_disabled || self.is_disabled() {
            return;
        }
        if self
            .state
            .pointer_down_inside
            .try_read()
            .is_ok_and(|d| *d)
        {
            return;
        }

        let is_touch = self
            .state
            .last_pointer_type
            .try_read()
            .ok()
            .and_then(|p| p.clone())
            .as_deref()
            == Some("touch");
        if is_touch {
            return;
        }

        if self.ignore_non_keyboard_focus() {
            let focus_visible = if let Some(tid) = trigger_id {
                self.adapter.is_trigger_focus_visible(tid, None)
            } else {
                let tid = self.effective_trigger_id();
                let mounted = self
                    .state
                    .trigger_handle
                    .try_peek()
                    .ok()
                    .and_then(|h| h.clone());
                self.adapter.is_trigger_focus_visible(&tid, mounted)
            };
            if focus_visible == Some(false) {
                return;
            }
        }

        let was_open = self.is_live_open();
        let prev_tid = self.effective_trigger_id();
        let switched_trigger = trigger_id.is_some_and(|tid| was_open && prev_tid != tid);

        if let Some(tid) = trigger_id {
            if let Some(h) = handle {
                h.activate_trigger(tid, false);
            } else {
                self.activate_inline_trigger(tid);
            }
        }

        let mut acd = self.state.active_close_delay_override;
        let _ = acd.try_write().map(|mut w| *w = close_delay);
        let mut ovf = self.state.opened_via_focus;
        let _ = ovf.try_write().map(|mut w| *w = true);
        self.cancel_hover_transfer();
        self.state.close_delay.cancel();
        self.stop_grace_monitor();
        self.state.floating.arm_focus_scroll_guard();

        let ctx = ChangeContext::new(ChangeReason::Focus, ChangeSource::Keyboard);
        if switched_trigger {
            let change_event = ChangeEvent::new(true, ctx);
            let _ = propose_tooltip_open_force_notify(
                self.state.open_ctl,
                self.on_open_change,
                true,
                &change_event,
            );
            return;
        }

        self.request_open_with_context_and_delay(true, delay, ctx);
    }

    pub fn trigger_focus(&self) -> impl FnMut(Event<FocusData>) + 'static {
        let runtime = self.clone();
        move |_| {
            runtime.handle_trigger_focus(None, None, false, None, None);
        }
    }

    pub fn handle_trigger_blur(&self, close_delay: Option<u64>) {
        self.clear_pointer_down_inside();
        self.state.pointer_up_guard.clear();
        let mut lpt = self.state.last_pointer_type;
        let _ = lpt.try_write().map(|mut w| *w = None);
        let mut ovf = self.state.opened_via_focus;
        let _ = ovf.try_write().map(|mut w| *w = false);

        let trigger_hovered = self.state.trigger_hovered.try_read().is_ok_and(|h| *h);
        let content_hovered = self.state.content_hovered.try_read().is_ok_and(|h| *h);
        if !trigger_hovered && !content_hovered {
            let effective_close_delay = close_delay.unwrap_or(0);
            self.schedule_close_with_context_and_delay(
                effective_close_delay,
                ChangeContext::new(ChangeReason::FocusOut, ChangeSource::Keyboard),
            );
        }
    }

    pub fn trigger_blur(&self) -> impl FnMut(Event<FocusData>) + 'static {
        let runtime = self.clone();
        move |_| {
            runtime.handle_trigger_blur(None);
        }
    }

    pub fn handle_trigger_click(&self, close_on_click: Option<bool>) {
        self.clear_pointer_down_inside();
        if close_on_click.unwrap_or_else(|| self.close_on_trigger_click()) {
            self.request_close_with_context(ChangeContext::new(
                ChangeReason::Activation,
                ChangeSource::Mouse,
            ));
        }
    }

    pub fn trigger_click(&self) -> impl FnMut(Event<MouseData>) + 'static {
        let runtime = self.clone();
        move |_| {
            runtime.handle_trigger_click(None);
        }
    }

    pub fn handle_content_pointer_enter_raw(&self, pointer_type: &str) {
        if pointer_type == "touch" || self.is_disabled() || self.disable_hoverable_content() {
            return;
        }
        let mut ch = self.state.content_hovered;
        let _ = ch.try_write().map(|mut w| *w = true);
        self.cancel_hover_transfer();
        self.state.close_delay.cancel();
        self.stop_grace_monitor();
        self.request_open_with_context(
            true,
            ChangeContext::new(ChangeReason::Hover, ChangeSource::Mouse),
        );
    }

    pub fn handle_content_pointer_enter(&self, event: &Event<PointerData>) {
        self.handle_content_pointer_enter_raw(&event.pointer_type());
    }

    pub fn handle_content_pointer_leave_raw(
        &self,
        pointer_type: &str,
        exit_point: Option<Point2D>,
    ) {
        if pointer_type == "touch" {
            return;
        }
        let mut ch = self.state.content_hovered;
        let _ = ch.try_write().map(|mut w| *w = false);

        if self.state.opened_via_focus.try_read().is_ok_and(|f| *f) {
            return;
        }

        let effective_close_delay = self
            .state
            .active_close_delay_override
            .try_read()
            .ok()
            .and_then(|v| *v)
            .unwrap_or_else(|| self.close_delay_ms());

        if self.disable_hoverable_content() {
            self.schedule_close_with_context_and_delay(
                effective_close_delay,
                ChangeContext::new(ChangeReason::Hover, ChangeSource::Mouse),
            );
        } else if let Some(point) = exit_point {
            if !self.start_hover_grace_corridor(point, false, Some(effective_close_delay)) {
                let trigger_hovered = self.state.trigger_hovered.try_read().is_ok_and(|h| *h);
                if !self.has_active_grace_monitor() && !trigger_hovered {
                    self.schedule_hover_transfer_close_with_delay(effective_close_delay);
                }
            }
        } else {
            let trigger_hovered = self.state.trigger_hovered.try_read().is_ok_and(|h| *h);
            if !trigger_hovered {
                self.schedule_hover_transfer_close_with_delay(effective_close_delay);
            }
        }
    }

    pub fn handle_content_pointer_leave(&self, event: &Event<PointerData>) {
        let coords = event.client_coordinates();
        self.handle_content_pointer_leave_raw(
            &event.pointer_type(),
            Some(Point2D::new(coords.x, coords.y)),
        );
    }

    pub fn content_pointer_enter(&self) -> impl FnMut(Event<MouseData>) + 'static {
        let runtime = self.clone();
        move |_| {
            runtime.handle_content_pointer_enter_raw("mouse");
        }
    }

    pub fn content_pointer_leave(&self) -> impl FnMut(Event<MouseData>) + 'static {
        let runtime = self.clone();
        move |event| {
            let coords = event.client_coordinates();
            runtime.handle_content_pointer_leave_raw(
                "mouse",
                Some(Point2D::new(coords.x, coords.y)),
            );
        }
    }

    pub fn request_open(&self, immediate: bool) {
        self.request_open_with_context(
            immediate,
            ChangeContext::new(ChangeReason::Programmatic, ChangeSource::Programmatic),
        );
    }

    pub fn request_close(&self) {
        self.request_close_with_context(ChangeContext::new(
            ChangeReason::Hover,
            ChangeSource::Mouse,
        ));
    }

    pub fn request_open_with_context(&self, immediate: bool, ctx: ChangeContext) {
        self.request_open_with_context_and_delay(immediate, None, ctx);
    }

    pub fn request_open_with_context_and_delay(
        &self,
        immediate: bool,
        delay_override: Option<u64>,
        ctx: ChangeContext,
    ) {
        if !self.is_alive() || self.is_disabled() {
            return;
        }
        if let Some(provider_runtime) = &self.provider_runtime {
            let mut pctx = self.state.pending_change_ctx;
            let _ = pctx.try_write().map(|mut w| *w = Some(ctx));
            provider_runtime.request_open_with_delay(
                self.relationships().root_id().to_owned(),
                immediate,
                delay_override,
            );
            return;
        }

        let mut pending = self.state.pending_standalone_open;
        let _ = pending.try_write().map(|mut w| *w = true);

        let delay_ms = delay_override.unwrap_or_else(|| self.delay_duration_ms());
        let close_delay_ms = self.close_delay_ms();
        let runtime = self.clone();
        let via_focus_now = self.state.opened_via_focus.try_read().is_ok_and(|f| *f);
        let immediate_now = immediate || delay_ms == 0;
        self.state.hover.schedule_open(
            delay_ms,
            close_delay_ms,
            immediate_now,
            move || {
                if !runtime.is_alive() || runtime.is_disabled() {
                    return;
                }
                let mut pending = runtime.state.pending_standalone_open;
                let _ = pending.try_write().map(|mut w| *w = false);
                let tracking = runtime.track_cursor_axis() != TooltipTrackCursorAxis::None;
                let opened_via_focus = immediate_now && via_focus_now;
                let mut it = runtime.state.instant_type;
                sync_signal(
                    &mut it,
                    resolve_tooltip_instant_type(TooltipInstantTransitionInput {
                        next_open: true,
                        tracking_cursor: tracking,
                        is_instant_phase: false,
                        is_ending: false,
                        closed_for_sibling: false,
                        opened_via_focus,
                        dismissed_by_escape_or_press: false,
                    }),
                );
                let change_event = ChangeEvent::new(true, ctx);
                if propose_tooltip_open(
                    runtime.state.open_ctl,
                    runtime.on_open_change,
                    true,
                    &change_event,
                ) {
                    let mut desired = runtime.state.desired_open;
                    let _ = desired.try_write().map(|mut w| *w = true);
                    if !opened_via_focus {
                        runtime.state.hover.record_hover_open(0);
                    }
                }
            },
        );
    }

    fn schedule_close_with_context_and_delay(&self, delay_ms: u64, ctx: ChangeContext) {
        if !self.is_alive() {
            return;
        }
        self.state.hover.cancel_all();
        if delay_ms == 0 {
            self.state.close_delay.cancel();
            self.request_close_with_context(ctx);
            return;
        }
        let runtime = self.clone();
        self.state.close_delay.schedule(delay_ms, move || {
            if !runtime.is_alive() {
                return;
            }
            let trigger_hovered = runtime.state.trigger_hovered.try_read().is_ok_and(|h| *h);
            let content_hovered = runtime.state.content_hovered.try_read().is_ok_and(|h| *h);
            let opened_via_focus = runtime.state.opened_via_focus.try_read().is_ok_and(|o| *o);
            if !trigger_hovered && !content_hovered && !opened_via_focus {
                runtime.request_close_with_context(ctx);
            }
        });
    }

    pub fn request_close_with_context(&self, ctx: ChangeContext) {
        let change_event = ChangeEvent::new(false, ctx);
        let _ = self.request_close_with_event(&change_event);
    }

    pub fn request_close_with_event(&self, change_event: &ChangeEvent<bool>) -> bool {
        if !self.is_alive() {
            return false;
        }
        let tracking = self.track_cursor_axis() != TooltipTrackCursorAxis::None;
        let dismissed = matches!(
            change_event.reason(),
            ChangeReason::EscapeKey | ChangeReason::Activation
        );
        let mut it = self.state.instant_type;
        sync_signal(
            &mut it,
            resolve_tooltip_instant_type(TooltipInstantTransitionInput {
                next_open: false,
                tracking_cursor: tracking,
                is_instant_phase: false,
                is_ending: true,
                closed_for_sibling: false,
                opened_via_focus: false,
                dismissed_by_escape_or_press: dismissed,
            }),
        );
        let was_pending = self
            .state
            .pending_standalone_open
            .try_read()
            .is_ok_and(|p| *p);
        let accepted = propose_tooltip_open(
            self.state.open_ctl,
            self.on_open_change,
            false,
            change_event,
        );
        if change_event.is_canceled() {
            return false;
        }
        let mut desired = self.state.desired_open;
        let _ = desired.try_write().map(|mut w| *w = false);
        let mut ovf = self.state.opened_via_focus;
        let _ = ovf.try_write().map(|mut w| *w = false);
        self.cancel_hover_transfer();
        self.state.close_delay.cancel();
        self.state.hover.record_close();
        let mut pending = self.state.pending_standalone_open;
        let _ = pending.try_write().map(|mut w| *w = false);
        if let Some(provider_runtime) = &self.provider_runtime {
            provider_runtime.request_close(self.relationships().root_id());
        }
        accepted || was_pending
    }

    pub fn is_live_open(&self) -> bool {
        if self.is_disabled() {
            return false;
        }
        if self.adapter.uses_reactive_open()
            && let Some(ctl) = self.state.open_ctl
            && ctl.is_controlled()
        {
            return ctl.try_peek_cloned().unwrap_or(false);
        }
        if let Some(provider_runtime) = &self.provider_runtime
            && provider_runtime.active_tooltip_id_peek().as_deref()
                == Some(self.relationships().root_id())
        {
            return true;
        }
        if self.adapter.uses_reactive_open() {
            if let Some(ctl) = self.state.open_ctl {
                return ctl.try_peek_cloned().unwrap_or(false);
            }
            return self
                .state
                .desired_open
                .try_peek()
                .map(|v| *v)
                .unwrap_or_else(|_| self.tooltip.is_open());
        }
        self.state
            .live_tooltip
            .try_peek()
            .map(|t| t.is_open())
            .unwrap_or_else(|_| self.tooltip.is_open())
    }

    fn schedule_hover_transfer_close(&self) {
        self.schedule_hover_transfer_close_with_delay(self.close_delay_ms());
    }

    fn schedule_hover_transfer_close_with_delay(&self, close_delay_ms: u64) {
        let wait_ms = TOOLTIP_HOVER_TRANSFER_GRACE_MS.max(close_delay_ms);
        let runtime = self.clone();
        self.state
            .hover_transfer_delay
            .schedule(wait_ms, move || {
                if !runtime.is_alive() {
                    return;
                }
                let trigger_hovered = runtime.state.trigger_hovered.try_read().is_ok_and(|h| *h);
                let content_hovered = runtime.state.content_hovered.try_read().is_ok_and(|h| *h);
                let opened_via_focus = runtime.state.opened_via_focus.try_read().is_ok_and(|o| *o);
                if !trigger_hovered && !content_hovered && !opened_via_focus {
                    runtime.request_close();
                }
            });
    }

    fn cancel_hover_transfer(&self) {
        self.state.hover_transfer_delay.cancel();
    }

    fn clear_pointer_down_inside(&self) {
        if !self.is_alive() {
            return;
        }
        let mut pdi = self.state.pointer_down_inside;
        let _ = pdi.try_write().map(|mut w| *w = false);
    }

    fn arm_pointer_up_reset(&self) {
        let runtime = self.clone();
        let adapter = self.adapter;
        self.state.pointer_up_guard.arm_with(move |expected_gen| {
            let rt_cb = runtime.clone();
            adapter.arm_pointer_up_listener(Rc::new(move || {
                if !rt_cb.is_alive() || rt_cb.state.pointer_up_guard.generation() != expected_gen {
                    return;
                }
                rt_cb.clear_pointer_down_inside();
                rt_cb
                    .state
                    .pointer_up_guard
                    .clear_if_generation(expected_gen);
            }))
        });
    }

    fn delay_duration_ms(&self) -> u64 {
        self.provider_runtime
            .as_ref()
            .map(|p| p.provider().delay_duration_ms())
            .or_else(|| {
                self.state
                    .live_tooltip
                    .try_peek()
                    .ok()
                    .and_then(|t| t.provider().map(TooltipProvider::delay_duration_ms))
            })
            .unwrap_or(TooltipProvider::DEFAULT_DELAY_DURATION_MS)
    }

    fn close_delay_ms(&self) -> u64 {
        self.provider_runtime
            .as_ref()
            .map(|p| p.provider().close_delay_ms())
            .or_else(|| {
                self.state
                    .live_tooltip
                    .try_peek()
                    .ok()
                    .and_then(|t| t.provider().map(TooltipProvider::close_delay_ms))
            })
            .unwrap_or(0)
    }

    fn disable_hoverable_content(&self) -> bool {
        self.provider_runtime
            .as_ref()
            .map(|p| p.provider().disable_hoverable_content())
            .unwrap_or_else(|| {
                self.state.live_tooltip.with_peek(|t| {
                    t.provider()
                        .map(TooltipProvider::disable_hoverable_content)
                        .unwrap_or(false)
                })
            })
    }

    fn close_on_trigger_click(&self) -> bool {
        self.provider_runtime
            .as_ref()
            .map(|p| p.provider().close_on_trigger_click())
            .unwrap_or_else(|| {
                self.state.live_tooltip.with_peek(|t| {
                    t.provider()
                        .map(TooltipProvider::close_on_trigger_click)
                        .unwrap_or(true)
                })
            })
    }

    fn ignore_non_keyboard_focus(&self) -> bool {
        self.provider_runtime
            .as_ref()
            .map(|p| p.provider().ignore_non_keyboard_focus())
            .unwrap_or_else(|| {
                self.state.live_tooltip.with_peek(|t| {
                    t.provider()
                        .map(TooltipProvider::ignore_non_keyboard_focus)
                        .unwrap_or(true)
                })
            })
    }

    pub fn effective_content_id(&self) -> String {
        self.state
            .content_id
            .try_peek()
            .ok()
            .and_then(|id| id.clone())
            .unwrap_or_else(|| self.relationships().content_id().to_owned())
    }

    fn dismiss_stack(&self) -> Vec<String> {
        let active = self.adapter.active_overlay_layers_snapshot();
        if active.is_empty() {
            vec![self.effective_content_id()]
        } else {
            active
        }
    }
}

pub fn compute_effective_tooltip_floating_layer(
    tooltip: &Tooltip,
    overrides: &TooltipFloatingOverrides,
) -> FloatingLayer {
    let base = tooltip.lifecycle().floating().clone();
    let mut layer = if let Some(side) = overrides.side {
        FloatingLayer::new(side)
            .with_align(base.align())
            .with_direction(base.direction())
            .with_side_offset(base.side_offset())
            .with_align_offset(base.align_offset())
            .with_avoid_collisions(base.avoid_collisions())
            .with_collision_padding(base.collision_padding())
            .with_arrow_padding(base.arrow_padding())
            .with_sticky(base.sticky())
            .with_hide_when_detached(base.hide_when_detached())
            .with_namespace(TOOLTIP_GEOMETRY_NAMESPACE)
    } else {
        base
    };

    if let Some(align) = overrides.align {
        layer = layer.with_align(align);
    }
    if let Some(side_offset) = overrides.side_offset {
        layer = layer.with_side_offset(side_offset);
    }
    if let Some(align_offset) = overrides.align_offset {
        layer = layer.with_align_offset(align_offset);
    }
    if let Some(avoid_collisions) = overrides.avoid_collisions {
        layer = layer.with_avoid_collisions(avoid_collisions);
    }
    if let Some(collision_padding) = overrides.collision_padding {
        layer = layer.with_collision_padding(collision_padding);
    }
    if let Some(arrow_padding) = overrides.arrow_padding {
        layer = layer.with_arrow_padding(arrow_padding);
    }
    if let Some(sticky) = overrides.sticky {
        layer = layer.with_sticky(sticky);
    }
    if let Some(hide_when_detached) = overrides.hide_when_detached {
        layer = layer.with_hide_when_detached(hide_when_detached);
    }
    if let Some(dir) = overrides.dir {
        layer = layer.with_direction(dir);
    }
    layer
}

pub fn tooltip_content_css_variables(geometry: &GeometryVars) -> Vec<(String, String)> {
    let mut vars: Vec<(String, String)> = geometry
        .css_iter()
        .chain(geometry.compatibility_alias_iter(
            TOOLTIP_RADIX_COMPATIBILITY_PREFIX,
            TOOLTIP_RADIX_ANCHOR_LABEL,
        ))
        .collect();
    vars.push((
        "--monoxus-tooltip-content-transform-origin".to_string(),
        geometry.transform_origin_css_value(),
    ));
    vars
}

#[cfg(test)]
mod tests {
    use std::cell::{Cell, RefCell};
    use std::rc::Rc;

    use dioxus::prelude::*;
    use ui_sdk::foundation::shared::ScopeHandle;
    use ui_sdk::tooltip::{Tooltip, TooltipProvider, TooltipTrackCursorAxis};

    use super::{
        NOOP_TOOLTIP_HOST, TooltipProviderRuntime, TooltipRuntime,
        lookup_detached_handle_trigger_ids_for_root, lookup_detached_tooltip_runtime,
        register_detached_tooltip_runtime, unregister_detached_tooltip_runtime,
        use_tooltip_provider_runtime_with_host, use_tooltip_runtime_with_host,
    };
    use crate::foundation::overlay::TooltipHandle;
    use crate::host::{ClockHost, HostGuard, HostHandle, NOOP_HOST, next_host_lane_id};

    #[test]
    fn tooltip_provider_delay_group_instant_phase_and_sibling_displacement() {
        struct PendingTimer {
            armed: Rc<Cell<bool>>,
            on_fire: Rc<dyn Fn()>,
        }
        struct TimerGuard(Rc<Cell<bool>>);
        impl Drop for TimerGuard {
            fn drop(&mut self) {
                self.0.set(false);
            }
        }

        thread_local! {
            static TIMERS: RefCell<Vec<PendingTimer>> = const { RefCell::new(Vec::new()) };
        }

        struct MockClock;
        impl ClockHost for MockClock {
            fn now_ms(&self) -> Option<u64> {
                Some(1000)
            }
            fn local_today_ymd(&self) -> (i32, u8, u8) {
                (2026, 12, 21)
            }
            fn set_timeout(&self, _delay_ms: u64, on_fire: Rc<dyn Fn()>) -> Option<HostGuard> {
                let armed = Rc::new(Cell::new(true));
                TIMERS.with(|q| {
                    q.borrow_mut().push(PendingTimer {
                        armed: Rc::clone(&armed),
                        on_fire,
                    });
                });
                Some(HostGuard::new(TimerGuard(armed)))
            }
        }

        static CLOCK: MockClock = MockClock;
        let host = HostHandle::new(
            next_host_lane_id(),
            NOOP_HOST.focus(),
            &CLOCK,
            NOOP_HOST.announce(),
        );
        TIMERS.with(|q| q.borrow_mut().clear());

        let captured: Rc<RefCell<Option<TooltipProviderRuntime>>> = Rc::new(RefCell::new(None));
        let captured_c = Rc::clone(&captured);

        #[component]
        fn Harness(
            host: HostHandle,
            captured: Rc<RefCell<Option<TooltipProviderRuntime>>>,
        ) -> Element {
            let provider = TooltipProvider::new(ScopeHandle::root("test").child("prov"))
                .with_delay_duration_ms(100)
                .with_skip_delay_duration_ms(200);
            let rt = use_tooltip_provider_runtime_with_host(provider, host);
            *captured.borrow_mut() = Some(rt);
            rsx! {}
        }

        let mut dom = VirtualDom::new_with_props(
            move |()| rsx! { Harness { host, captured: captured_c.clone() } },
            (),
        );
        dom.rebuild_in_place();

        let provider = captured.borrow().clone().expect("provider runtime");
        assert!(!provider.is_instant_phase());
        assert!(!provider.opens_instantly());

        // First open waits for delay_duration_ms.
        provider.request_open("tip-a", false);
        assert_eq!(provider.active_tooltip_id(), None);
        assert_eq!(provider.pending_open_tooltip_id().as_deref(), Some("tip-a"));

        // Fire pending open timer -> tip-a becomes active.
        let timers: Vec<_> = TIMERS.with(|q| q.borrow_mut().drain(..).collect());
        assert_eq!(timers.len(), 1);
        assert!(timers[0].armed.get());
        (timers[0].on_fire)();
        assert_eq!(provider.active_tooltip_id().as_deref(), Some("tip-a"));
        assert!(provider.opens_instantly());

        // Opening sibling tip-b opens immediately, displaces tip-a, and enters instant phase.
        provider.request_open("tip-b", false);
        assert_eq!(provider.active_tooltip_id().as_deref(), Some("tip-b"));
        assert!(provider.is_instant_phase());
        assert!(provider.was_displaced_for_sibling("tip-a"));
        assert!(!provider.was_displaced_for_sibling("tip-b"));

        provider.clear_displaced_if_matches("tip-a");
        assert!(!provider.was_displaced_for_sibling("tip-a"));

        // Closing tip-b schedules skip-delay reset timeout; firing it ends instant phase.
        provider.request_close("tip-b");
        assert_eq!(provider.active_tooltip_id(), None);
        assert!(provider.opens_instantly());
        let reset_timers: Vec<_> = TIMERS.with(|q| q.borrow_mut().drain(..).collect());
        assert_eq!(reset_timers.len(), 1);
        (reset_timers[0].on_fire)();
        assert!(!provider.opens_instantly());
        assert!(!provider.is_instant_phase());
    }

    #[test]
    fn detached_tooltip_runtime_registry_isolates_dual_lanes() {
        let lane_a = next_host_lane_id();
        let lane_b = next_host_lane_id();
        let host_a = HostHandle::new(
            lane_a,
            NOOP_HOST.focus(),
            NOOP_HOST.clock(),
            NOOP_HOST.announce(),
        );
        let host_b = HostHandle::new(
            lane_b,
            NOOP_HOST.focus(),
            NOOP_HOST.clock(),
            NOOP_HOST.announce(),
        );

        let handle = TooltipHandle::<String>::new().into_any();
        handle.register_trigger("trig-shared".to_owned(), None, None);

        let rt_a_slot: Rc<RefCell<Option<TooltipRuntime>>> = Rc::new(RefCell::new(None));
        let rt_b_slot: Rc<RefCell<Option<TooltipRuntime>>> = Rc::new(RefCell::new(None));
        let rt_a_c = Rc::clone(&rt_a_slot);
        let rt_b_c = Rc::clone(&rt_b_slot);

        #[component]
        fn DualLaneHarness(
            host_a: HostHandle,
            host_b: HostHandle,
            rt_a: Rc<RefCell<Option<TooltipRuntime>>>,
            rt_b: Rc<RefCell<Option<TooltipRuntime>>>,
        ) -> Element {
            let tip_a = Tooltip::new(ScopeHandle::root("tooltip").child("lane-a"), false);
            let tip_b = Tooltip::new(ScopeHandle::root("tooltip").child("lane-b"), false);
            let a = use_tooltip_runtime_with_host(
                tip_a,
                None,
                None,
                Rc::new(|_| {}),
                None,
                false,
                None,
                None,
                Vec::new(),
                TooltipTrackCursorAxis::None,
                host_a,
                &NOOP_TOOLTIP_HOST,
            );
            let b = use_tooltip_runtime_with_host(
                tip_b,
                None,
                None,
                Rc::new(|_| {}),
                None,
                false,
                None,
                None,
                Vec::new(),
                TooltipTrackCursorAxis::None,
                host_b,
                &NOOP_TOOLTIP_HOST,
            );
            *rt_a.borrow_mut() = Some(a);
            *rt_b.borrow_mut() = Some(b);
            rsx! {}
        }

        let mut dom = VirtualDom::new_with_props(
            move |()| {
                rsx! {
                    DualLaneHarness {
                        host_a,
                        host_b,
                        rt_a: rt_a_c.clone(),
                        rt_b: rt_b_c.clone(),
                    }
                }
            },
            (),
        );
        dom.rebuild_in_place();

        let runtime_a = rt_a_slot.borrow().clone().expect("runtime A");
        let runtime_b = rt_b_slot.borrow().clone().expect("runtime B");

        register_detached_tooltip_runtime(lane_a, handle.clone(), "root-a".to_owned(), runtime_a);
        register_detached_tooltip_runtime(lane_b, handle.clone(), "root-b".to_owned(), runtime_b);

        let looked_a = lookup_detached_tooltip_runtime(lane_a, &handle).expect("lane A lookup");
        let looked_b = lookup_detached_tooltip_runtime(lane_b, &handle).expect("lane B lookup");
        assert_eq!(looked_a.host().lane_id(), lane_a);
        assert_eq!(looked_b.host().lane_id(), lane_b);
        assert_eq!(
            lookup_detached_handle_trigger_ids_for_root(lane_a, "root-a"),
            vec!["trig-shared".to_owned()]
        );
        assert!(lookup_detached_handle_trigger_ids_for_root(lane_a, "root-b").is_empty());

        unregister_detached_tooltip_runtime(lane_a, &handle, "root-a");
        assert!(lookup_detached_tooltip_runtime(lane_a, &handle).is_none());
        assert!(lookup_detached_tooltip_runtime(lane_b, &handle).is_some());

        unregister_detached_tooltip_runtime(lane_b, &handle, "root-b");
        assert!(lookup_detached_tooltip_runtime(lane_b, &handle).is_none());
    }
}
