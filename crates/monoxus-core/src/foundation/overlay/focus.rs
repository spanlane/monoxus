//! Host-neutral overlay focus scope, lane-partitioned focus history, and upstream return-target
//! orchestration.

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::{Rc, Weak};

use dioxus::prelude::*;
pub use ui_sdk::foundation::overlay::focus::*;

use crate::foundation::shared::{CloseAutoFocusEvent, OpenAutoFocusEvent, PreventableEvent};
use crate::host::{FocusRequest, HostFocusTarget, HostHandle, OverlayFocusRequest};

use super::grace::{GuardSlot, use_guard_slot};

struct RuntimeFocusHistory {
    history: FocusHistory<HostFocusTarget>,
    runtime: Option<Weak<dioxus::core::Runtime>>,
}

impl RuntimeFocusHistory {
    fn new() -> Self {
        Self {
            history: FocusHistory::new(),
            runtime: None,
        }
    }
}

thread_local! {
    static SHARED_FOCUS_HISTORY: RefCell<HashMap<u64, RuntimeFocusHistory>> =
        RefCell::new(HashMap::new());
}

fn is_history_runtime_stale(recorded: &Option<Weak<dioxus::core::Runtime>>) -> bool {
    match recorded {
        None => false,
        Some(weak) => match weak.upgrade() {
            None => true,
            Some(rec) => {
                dioxus::core::Runtime::try_current().is_some_and(|cur| !Rc::ptr_eq(&rec, &cur))
            }
        },
    }
}

/// Lane-partitioned shared focus history keyed by [`HostHandle::lane_id`], ensuring dual-lane
/// hosts (e.g. DOM and Canvas in the same thread) never leak focus restoration targets across
/// lanes while automatically clearing stale entries when a Dioxus `Runtime` is replaced.
pub struct SharedFocusHistory;

impl SharedFocusHistory {
    pub fn push(lane_id: u64, target: HostFocusTarget) {
        let cur_runtime = dioxus::core::Runtime::try_current().map(|rt| Rc::downgrade(&rt));
        SHARED_FOCUS_HISTORY.with(|cell| {
            let mut map = cell.borrow_mut();
            let state = map.entry(lane_id).or_insert_with(RuntimeFocusHistory::new);
            if is_history_runtime_stale(&state.runtime) {
                state.history.clear();
            }
            if cur_runtime.is_some() {
                state.runtime = cur_runtime;
            }
            state.history.push(target);
        });
    }

    pub fn pop(lane_id: u64) -> Option<HostFocusTarget> {
        SHARED_FOCUS_HISTORY.with(|cell| {
            let mut map = cell.borrow_mut();
            let state = map.get_mut(&lane_id)?;
            if is_history_runtime_stale(&state.runtime) {
                state.history.clear();
                state.runtime = dioxus::core::Runtime::try_current().map(|rt| Rc::downgrade(&rt));
                return None;
            }
            state.history.pop_focusable(|_| true)
        })
    }

    pub fn peek(lane_id: u64) -> Option<HostFocusTarget> {
        SHARED_FOCUS_HISTORY.with(|cell| {
            let mut map = cell.borrow_mut();
            let state = map.get_mut(&lane_id)?;
            if is_history_runtime_stale(&state.runtime) {
                state.history.clear();
                state.runtime = dioxus::core::Runtime::try_current().map(|rt| Rc::downgrade(&rt));
                return None;
            }
            state.history.latest().cloned()
        })
    }

    pub fn clear(lane_id: u64) {
        SHARED_FOCUS_HISTORY.with(|cell| {
            cell.borrow_mut().remove(&lane_id);
        });
    }

    pub fn resolve(
        lane_id: u64,
        candidates: &FocusReturnCandidates<HostFocusTarget>,
        location: CloseFocusLocation,
        mode: FocusReturnMode,
        is_eligible: impl Fn(&HostFocusTarget) -> bool,
    ) -> Option<HostFocusTarget> {
        SHARED_FOCUS_HISTORY.with(|cell| {
            let mut map = cell.borrow_mut();
            let state = map.entry(lane_id).or_insert_with(RuntimeFocusHistory::new);
            if is_history_runtime_stale(&state.runtime) {
                state.history.clear();
                state.runtime = dioxus::core::Runtime::try_current().map(|rt| Rc::downgrade(&rt));
            }
            candidates.resolve(location, mode, Some(&state.history), is_eligible)
        })
    }

    #[doc(hidden)]
    pub fn reset_for_test(lane_id: u64) {
        Self::clear(lane_id);
    }

    #[doc(hidden)]
    pub fn reset_all_for_test() {
        SHARED_FOCUS_HISTORY.with(|cell| {
            cell.borrow_mut().clear();
        });
    }
}

/// Lightweight context provided by active overlay containers (e.g. `DialogContent`,
/// `PopoverContent`) so nested overlays automatically resolve an `upstream` return-focus
/// candidate when their own trigger is unmounted or ineligible.
#[derive(Clone, Copy, PartialEq)]
pub struct FocusScopeUpstreamContext {
    target: CopyValue<Option<HostFocusTarget>>,
}

impl FocusScopeUpstreamContext {
    /// Returns the currently registered upstream focus target, if any.
    pub fn target(&self) -> Option<HostFocusTarget> {
        self.target.try_read().ok().and_then(|g| g.clone())
    }

    /// Updates the upstream focus target synchronously without triggering re-renders.
    pub fn set_target(&self, next: Option<HostFocusTarget>) {
        let mut slot = self.target;
        if slot.try_read().is_ok_and(|cur| *cur != next) {
            let _ = slot.try_write().map(|mut w| *w = next);
        }
    }

    /// Updates the upstream focus target DOM ID synchronously without triggering re-renders.
    pub fn set_dom_id(&self, id: Option<String>) {
        let next = id.filter(|s| !s.is_empty()).map(HostFocusTarget::Id);
        self.set_target(next);
    }
}

/// Provides a live [`FocusScopeUpstreamContext`] for descendant overlays, updating its DOM ID
/// synchronously during render without triggering re-renders.
pub fn use_focus_scope_upstream_provider(dom_id: Option<String>) -> FocusScopeUpstreamContext {
    let target = use_hook(|| {
        CopyValue::new(
            dom_id
                .as_ref()
                .filter(|s| !s.is_empty())
                .cloned()
                .map(HostFocusTarget::Id),
        )
    });
    let ctx = FocusScopeUpstreamContext { target };
    ctx.set_dom_id(dom_id);
    use_context_provider(|| ctx);
    ctx
}

/// Result returned by [`OverlayFocusScopeHandle::apply_close_focus`] describing the close-time
/// focus location, whether `on_close_auto_focus` prevented default, and whether a candidate was
/// focused immediately.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CloseFocusOutcome {
    pub location: CloseFocusLocation,
    pub prevented: bool,
    pub restored: bool,
}

/// Unified host-neutral configuration for [`use_overlay_focus_scope_with_host`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OverlayFocusScopeConfig {
    pub container_id: String,
    pub restore_target_id: Option<String>,
    /// When `true`, `restore_target_id` is an explicit caller-specified return target
    /// rather than a default trigger ID, mapping to [`FocusReturnCandidates::explicit`].
    pub explicit_restore_target: bool,
    pub open_focus_target_id: Option<String>,
    pub focusable_selector: Option<String>,
    pub trap_focus: bool,
    pub loop_focus: bool,
    pub auto_focus_on_open: bool,
    pub restore_focus_on_close: bool,
    /// When `true` (e.g. `PreviewCard`), suppresses tabbable descendants while active and restores
    /// them on close/drop via [`crate::host::OverlayFocusHost::set_tab_order_suppressed`].
    pub suppress_tab_order: bool,
}

impl OverlayFocusScopeConfig {
    pub fn new(container_id: impl Into<String>) -> Self {
        Self {
            container_id: container_id.into(),
            restore_target_id: None,
            explicit_restore_target: false,
            open_focus_target_id: None,
            focusable_selector: None,
            trap_focus: false,
            loop_focus: true,
            auto_focus_on_open: true,
            restore_focus_on_close: true,
            suppress_tab_order: false,
        }
    }
}

/// Zero-overhead `Copy` overlay focus scope handle returned by
/// [`use_overlay_focus_scope_with_host`].
#[derive(Clone, Copy, PartialEq)]
pub struct OverlayFocusScopeHandle {
    host: HostHandle,
    alive: CopyValue<bool>,
    open_gen: CopyValue<u64>,
    close_gen: CopyValue<u64>,
    was_active: CopyValue<bool>,
    prev_active_render: CopyValue<bool>,
    /// Override set via [`Self::set_restore_target`]:
    /// - `None`: no override; fall back to `config.restore_target_id`.
    /// - `Some(Some(id))`: explicit trigger ID override.
    /// - `Some(None)`: explicitly opened without a trigger.
    restore_target_override: CopyValue<Option<Option<String>>>,
    explicit_return_target: CopyValue<Option<HostFocusTarget>>,
    captured_before: CopyValue<Option<HostFocusTarget>>,
    opened_without_trigger: CopyValue<bool>,
    pending_trigger_open: CopyValue<bool>,
    pending_trigger_open_gen: CopyValue<u64>,
    pending_trigger_open_guard: GuardSlot,
    open_retry_guard: GuardSlot,
    pending_close_guard: GuardSlot,
    tab_suppress_guard: GuardSlot,
    upstream_ctx: Option<FocusScopeUpstreamContext>,
    config: CopyValue<OverlayFocusScopeConfig>,
    on_open_auto_focus: CopyValue<Option<EventHandler<OpenAutoFocusEvent>>>,
    on_close_auto_focus: CopyValue<Option<EventHandler<CloseAutoFocusEvent>>>,
}

impl OverlayFocusScopeHandle {
    #[inline]
    pub fn is_alive(&self) -> bool {
        self.alive.try_read().map(|g| *g).unwrap_or(false)
    }

    #[inline]
    pub fn host(&self) -> HostHandle {
        self.host
    }

    /// Returns a cloned snapshot of the current [`OverlayFocusScopeConfig`].
    pub fn config(&self) -> Option<OverlayFocusScopeConfig> {
        self.config.try_read().ok().map(|g| g.clone())
    }

    /// Returns the pre-open focus target captured synchronously on `active: false -> true`.
    pub fn captured_before(&self) -> Option<HostFocusTarget> {
        self.captured_before.try_read().ok().and_then(|g| g.clone())
    }

    /// Returns whether the active overlay was classified as opened without a trigger.
    pub fn opened_without_trigger(&self) -> bool {
        self.opened_without_trigger
            .try_read()
            .map(|g| *g)
            .unwrap_or(false)
    }

    #[doc(hidden)]
    pub fn pending_trigger_open_for_test(&self) -> bool {
        self.pending_trigger_open
            .try_read()
            .map(|g| *g)
            .unwrap_or(false)
    }

    #[doc(hidden)]
    pub fn opened_without_trigger_for_test(&self) -> bool {
        self.opened_without_trigger()
    }

    #[doc(hidden)]
    pub fn close_gen_for_test(&self) -> u64 {
        self.close_gen.try_read().map(|g| *g).unwrap_or(0)
    }

    fn bump_close_gen(&self) -> u64 {
        self.pending_close_guard.clear();
        let mut gen_slot = self.close_gen;
        if let Ok(mut w) = gen_slot.try_write() {
            *w = w.wrapping_add(1);
            *w
        } else {
            self.close_gen.try_read().map(|g| *g).unwrap_or(0)
        }
    }

    /// Marks that the upcoming (or just-committed) open transition was initiated by user
    /// interaction on a trigger, expiring automatically after 1 animation frame if unconsumed.
    pub fn mark_trigger_open(&self) {
        if !self.is_alive() {
            return;
        }
        let mut flag = self.pending_trigger_open;
        if let Ok(mut w) = flag.try_write() {
            *w = true;
        }
        if self
            .prev_active_render
            .try_read()
            .map(|g| *g)
            .unwrap_or(false)
        {
            let mut owt = self.opened_without_trigger;
            if let Ok(mut w) = owt.try_write() {
                *w = false;
            }
        }
        let mut gen_slot = self.pending_trigger_open_gen;
        let expected_gen = gen_slot
            .try_write()
            .map(|mut g| {
                *g = g.wrapping_add(1);
                *g
            })
            .unwrap_or(0);

        let handle = *self;
        let runtime = dioxus::core::Runtime::try_current();
        self.pending_trigger_open_guard.arm_with(move |_| {
            handle.host.clock().schedule_next_frame(Rc::new(move || {
                let _rt_guard = runtime
                    .as_ref()
                    .map(|rt| dioxus::core::RuntimeGuard::new(rt.clone()));
                if !handle.is_alive() {
                    return;
                }
                let gen_matches = handle
                    .pending_trigger_open_gen
                    .try_read()
                    .is_ok_and(|g| *g == expected_gen);
                if gen_matches {
                    let mut flag = handle.pending_trigger_open;
                    if let Ok(mut w) = flag.try_write() {
                        *w = false;
                    }
                }
            }))
        });
    }

    /// Clears any pending trigger-initiated open marker and invalidates its pending expiry frame.
    pub fn clear_trigger_open(&self) {
        let mut flag = self.pending_trigger_open;
        if let Ok(mut w) = flag.try_write() {
            *w = false;
        }
        let mut gen_slot = self.pending_trigger_open_gen;
        let _ = gen_slot.try_write().map(|mut g| *g = g.wrapping_add(1));
        self.pending_trigger_open_guard.clear();
    }

    /// Captures or overrides the trigger element ID that should receive restored focus on close.
    pub fn set_restore_target(&self, target_id: Option<String>) {
        let has_target = target_id.as_deref().is_some_and(|id| !id.is_empty());
        if !has_target {
            self.clear_trigger_open();
        }
        let mut slot = self.restore_target_override;
        if let Ok(mut w) = slot.try_write() {
            *w = Some(target_id);
        }
        if !has_target {
            let mut owt = self.opened_without_trigger;
            if let Ok(mut w) = owt.try_write() {
                *w = true;
            }
        }
    }

    /// Sets or clears an explicit caller-specified return target (takes precedence over ambient
    /// focus location and `before`/`return_trigger` candidates).
    pub fn set_explicit_restore_target(&self, target_id: Option<String>) {
        let target = target_id
            .filter(|id| !id.is_empty())
            .map(HostFocusTarget::Id);
        let mut slot = self.explicit_return_target;
        if let Ok(mut w) = slot.try_write() {
            *w = target;
        }
    }

    /// Synchronously updates the target container ID when a child `*Content` mounts with a custom `id`.
    pub fn rename_container_id(&self, new_id: &str) {
        if new_id.is_empty() {
            return;
        }
        let mut cfg_slot = self.config;
        if let Ok(mut cfg) = cfg_slot.try_write()
            && cfg.container_id != new_id
        {
            cfg.container_id = new_id.to_owned();
        }
    }

    /// Synchronously updates the preferred open-focus target ID (e.g. `AlertDialogCancel`).
    pub fn set_open_focus_target_id(&self, target_id: Option<String>) {
        let mut cfg_slot = self.config;
        if let Ok(mut cfg) = cfg_slot.try_write()
            && cfg.open_focus_target_id != target_id
        {
            cfg.open_focus_target_id = target_id;
        }
    }

    /// Fires `on_open_auto_focus` (checking `defaultPrevented`) and, unless prevented, focuses
    /// the container target with a bounded 5-frame `schedule_next_frame()` retry chain.
    pub fn apply_open_focus(&self) {
        if !self.is_alive() {
            return;
        }
        let Ok(cfg) = self.config.try_read().map(|g| g.clone()) else {
            return;
        };
        if !cfg.auto_focus_on_open || cfg.container_id.is_empty() {
            return;
        }
        if !self.host.overlay_dismiss().is_topmost(&cfg.container_id) {
            return;
        }

        let evt: OpenAutoFocusEvent = PreventableEvent::empty();
        if let Some(handler) = self.on_open_auto_focus.try_read().ok().and_then(|s| *s) {
            handler.call(evt.clone());
        }
        if evt.is_default_prevented() {
            return;
        }

        self.open_retry_guard.clear();
        let mut gen_slot = self.open_gen;
        let expected_gen = gen_slot
            .try_write()
            .map(|mut g| {
                *g = g.wrapping_add(1);
                *g
            })
            .unwrap_or(0);
        let _ = self.bump_close_gen();

        let container_id = cfg.container_id;
        let preferred_id = cfg.open_focus_target_id.filter(|id| !id.is_empty());
        let selector = cfg.focusable_selector;

        if self.host.overlay_focus().try_focus_container(
            &container_id,
            preferred_id.as_deref(),
            selector.as_deref(),
        ) {
            return;
        }

        schedule_open_focus_retry(*self, expected_gen, 5, container_id, preferred_id, selector);
    }

    /// Fires `on_close_auto_focus` and, unless prevented, resolves and restores focus using the
    /// host's preferred pointer-dismiss mode (`prefers_deferred_pointer_return`).
    pub fn apply_close_focus(&self, was_pointer_dismiss: bool) -> CloseFocusOutcome {
        let mode = if was_pointer_dismiss
            && self.host.overlay_focus().prefers_deferred_pointer_return()
        {
            FocusReturnMode::Later
        } else {
            FocusReturnMode::Immediate
        };
        self.apply_close_focus_with_mode(was_pointer_dismiss, mode)
    }

    /// Fires `on_close_auto_focus` synchronously and restores focus according to `mode`.
    pub fn apply_close_focus_with_mode(
        &self,
        was_pointer_dismiss: bool,
        mode: FocusReturnMode,
    ) -> CloseFocusOutcome {
        self.apply_close_focus_with_options(was_pointer_dismiss, mode, None, None)
    }

    /// Extended close-focus restoration allowing explicit [`FocusReturnMode`], optional
    /// `focus_visible_override`, and optional lowest-priority `fallback_trigger` candidate.
    pub fn apply_close_focus_with_options(
        &self,
        was_pointer_dismiss: bool,
        mode: FocusReturnMode,
        focus_visible_override: Option<bool>,
        fallback_trigger: Option<HostFocusTarget>,
    ) -> CloseFocusOutcome {
        self.open_retry_guard.clear();
        let mut gen_slot = self.open_gen;
        let _ = gen_slot.try_write().map(|mut g| *g = g.wrapping_add(1));

        let expected_close_gen = self.bump_close_gen();

        let Ok(cfg) = self.config.try_read().map(|g| g.clone()) else {
            return CloseFocusOutcome {
                location: CloseFocusLocation::LostToBody,
                prevented: false,
                restored: false,
            };
        };
        let location = self
            .host
            .overlay_focus()
            .classify_close_location(&cfg.container_id);

        if matches!(mode, FocusReturnMode::Never) || !cfg.restore_focus_on_close {
            return CloseFocusOutcome {
                location,
                prevented: false,
                restored: false,
            };
        }

        let evt: CloseAutoFocusEvent = PreventableEvent::empty();
        if let Some(handler) = self.on_close_auto_focus.try_read().ok().and_then(|s| *s) {
            handler.call(evt.clone());
        }
        if evt.is_default_prevented() {
            return CloseFocusOutcome {
                location,
                prevented: true,
                restored: false,
            };
        }

        let explicit = self
            .explicit_return_target
            .try_read()
            .ok()
            .and_then(|g| g.clone())
            .or_else(|| {
                cfg.explicit_restore_target
                    .then(|| cfg.restore_target_id.clone())
                    .flatten()
                    .filter(|id| !id.is_empty())
                    .map(HostFocusTarget::Id)
            });
        let before = self.captured_before.try_read().ok().and_then(|g| g.clone());
        let upstream = self.upstream_ctx.and_then(|ctx| ctx.target());
        let return_trigger = if cfg.explicit_restore_target {
            None
        } else {
            let override_val = self
                .restore_target_override
                .try_read()
                .ok()
                .and_then(|g| g.clone());
            let raw_id = match override_val {
                Some(explicit_opt) => explicit_opt,
                None => cfg.restore_target_id,
            };
            raw_id
                .filter(|id| !id.is_empty())
                .map(HostFocusTarget::Id)
        };
        let opened_without_trigger = self.opened_without_trigger();

        let candidates = FocusReturnCandidates::new()
            .with_explicit(explicit)
            .with_before(before)
            .with_upstream(upstream)
            .with_return_trigger(return_trigger)
            .with_trigger(fallback_trigger)
            .with_opened_without_trigger(opened_without_trigger);

        let via_keyboard = focus_visible_override.unwrap_or_else(|| {
            !was_pointer_dismiss && self.host.overlay_focus().had_keyboard_modality()
        });
        let base_req = if via_keyboard {
            FocusRequest::keyboard()
        } else {
            FocusRequest::programmatic()
        }
        .with_prevent_scroll(true);
        let request = OverlayFocusRequest::new(base_req)
            .with_focus_visible(focus_visible_override.or_else(|| (!via_keyboard).then_some(false)));

        if matches!(mode, FocusReturnMode::Later) {
            let handle = *self;
            let container_id = cfg.container_id.clone();
            let candidates_deferred = candidates.clone();
            let runtime = dioxus::core::Runtime::try_current();
            let scheduled_guard = handle
                .host
                .overlay_focus()
                .schedule_deferred_return(Rc::new(move || {
                    let _rt_guard = runtime
                        .as_ref()
                        .map(|rt| dioxus::core::RuntimeGuard::new(rt.clone()));
                    if !handle.is_alive() {
                        return;
                    }
                    if handle.close_gen.try_read().map(|g| *g).unwrap_or(0) != expected_close_gen {
                        return;
                    }
                    if handle
                        .prev_active_render
                        .try_read()
                        .map(|g| *g)
                        .unwrap_or(false)
                    {
                        return;
                    }
                    handle.pending_close_guard.clear();
                    if !container_id.is_empty()
                        && handle
                            .host
                            .overlay_focus()
                            .is_active_focus_in_another_overlay(&container_id)
                    {
                        return;
                    }
                    let settled_location = handle
                        .host
                        .overlay_focus()
                        .classify_close_location(&container_id);
                    if let Some(target) = SharedFocusHistory::resolve(
                        handle.host.lane_id(),
                        &candidates_deferred,
                        settled_location,
                        FocusReturnMode::Later,
                        |t| handle.host.overlay_focus().is_target_eligible(t),
                    ) {
                        if handle
                            .host
                            .overlay_focus()
                            .is_target_in_another_overlay(&target)
                        {
                            return;
                        }
                        let _ = handle
                            .host
                            .overlay_focus()
                            .restore_focus_target(&target, request);
                    }
                }));
            if let Some(guard) = scheduled_guard {
                self.pending_close_guard.replace(guard);
                return CloseFocusOutcome {
                    location,
                    prevented: false,
                    restored: false,
                };
            }
        }

        let restored = if let Some(target) = SharedFocusHistory::resolve(
            self.host.lane_id(),
            &candidates,
            location,
            mode,
            |t| self.host.overlay_focus().is_target_eligible(t),
        ) {
            self.host
                .overlay_focus()
                .restore_focus_target(&target, request)
        } else {
            false
        };

        CloseFocusOutcome {
            location,
            prevented: false,
            restored,
        }
    }
}

fn schedule_open_focus_retry(
    handle: OverlayFocusScopeHandle,
    expected_gen: u64,
    remaining_frames: u8,
    fallback_cid: String,
    fallback_preferred: Option<String>,
    selector: Option<String>,
) {
    if remaining_frames == 0 {
        return;
    }
    let runtime = dioxus::core::Runtime::try_current();
    handle.open_retry_guard.arm_with(move |_| {
        handle.host.clock().schedule_next_frame(Rc::new(move || {
            let _rt_guard = runtime
                .as_ref()
                .map(|rt| dioxus::core::RuntimeGuard::new(rt.clone()));
            if !handle.is_alive()
                || handle.open_gen.try_read().map(|g| *g).unwrap_or(0) != expected_gen
            {
                return;
            }
            let live_cid = handle
                .config
                .try_read()
                .map(|g| g.container_id.clone())
                .unwrap_or_else(|_| fallback_cid.clone());
            let live_preferred = handle
                .config
                .try_read()
                .ok()
                .and_then(|g| g.open_focus_target_id.clone())
                .filter(|id| !id.is_empty())
                .or_else(|| fallback_preferred.clone());
            if !handle.host.overlay_dismiss().is_topmost(&live_cid) {
                return;
            }
            if handle.host.overlay_focus().try_focus_container(
                &live_cid,
                live_preferred.as_deref(),
                selector.as_deref(),
            ) {
                return;
            }
            if remaining_frames > 1 {
                schedule_open_focus_retry(
                    handle,
                    expected_gen,
                    remaining_frames - 1,
                    live_cid,
                    live_preferred,
                    selector.clone(),
                );
            }
        }))
    });
}

/// Shared host-neutral overlay focus scope hook orchestrating pre-open focus capture,
/// lane-partitioned [`SharedFocusHistory`] recording, `FocusScopeUpstreamContext` inheritance,
/// bounded 5-frame open auto-focus retries, tab-order suppression, and immediate/deferred close
/// focus restoration.
pub fn use_overlay_focus_scope_with_host(
    host: HostHandle,
    active: bool,
    config: OverlayFocusScopeConfig,
    on_open_auto_focus: Option<EventHandler<OpenAutoFocusEvent>>,
    on_close_auto_focus: Option<EventHandler<CloseAutoFocusEvent>>,
) -> OverlayFocusScopeHandle {
    let upstream_ctx = use_hook(try_consume_context::<FocusScopeUpstreamContext>);
    let mut alive = use_hook(|| CopyValue::new(true));
    let open_gen = use_hook(|| CopyValue::new(0_u64));
    let mut close_gen = use_hook(|| CopyValue::new(0_u64));
    let was_active = use_hook(|| CopyValue::new(false));
    let mut prev_active_render = use_hook(|| CopyValue::new(false));
    let mut restore_target_override = use_hook(|| CopyValue::new(Option::<Option<String>>::None));
    let mut explicit_return_target = use_hook(|| {
        CopyValue::new(if config.explicit_restore_target {
            config
                .restore_target_id
                .clone()
                .filter(|id| !id.is_empty())
                .map(HostFocusTarget::Id)
        } else {
            None
        })
    });
    let mut captured_before = use_hook(|| CopyValue::new(Option::<HostFocusTarget>::None));
    let mut opened_without_trigger = use_hook(|| CopyValue::new(false));
    let mut pending_trigger_open = use_hook(|| CopyValue::new(false));
    let mut pending_trigger_open_gen = use_hook(|| CopyValue::new(0_u64));
    let pending_trigger_open_guard = use_guard_slot();
    let open_retry_guard = use_guard_slot();
    let pending_close_guard = use_guard_slot();
    let tab_suppress_guard = use_guard_slot();
    let mut config_slot = use_hook(|| CopyValue::new(config.clone()));
    let mut on_open_slot = use_hook(|| CopyValue::new(on_open_auto_focus));
    let mut on_close_slot = use_hook(|| CopyValue::new(on_close_auto_focus));

    config_slot.set(config.clone());
    on_open_slot.set(on_open_auto_focus);
    on_close_slot.set(on_close_auto_focus);

    let was_marked_trigger_open = pending_trigger_open
        .try_write()
        .map(|mut w| std::mem::replace(&mut *w, false))
        .unwrap_or(false);
    if was_marked_trigger_open {
        let _ = pending_trigger_open_gen
            .try_write()
            .map(|mut g| *g = g.wrapping_add(1));
        pending_trigger_open_guard.clear();
    }

    // Synchronously capture pre-open active target and trigger ownership in the render body
    // BEFORE `use_effect` and child `*Content` mount/autofocus can relocate focus.
    let prev_render = prev_active_render.try_read().map(|g| *g).unwrap_or(false);
    if active && !prev_render {
        let _ = prev_active_render.try_write().map(|mut w| *w = true);
        pending_close_guard.clear();
        let _ = close_gen.try_write().map(|mut w| *w = w.wrapping_add(1));
        let _ = restore_target_override.try_write().map(|mut w| *w = None);

        let before = host
            .overlay_focus()
            .capture_active_target(&config.container_id);
        let _ = captured_before.try_write().map(|mut w| *w = before.clone());

        let trigger_id = config
            .restore_target_id
            .as_deref()
            .filter(|id| !id.is_empty());
        let trigger_mounted =
            trigger_id.is_some_and(|tid| host.overlay_focus().is_element_mounted(tid));

        let is_without_trigger =
            if config.explicit_restore_target || (was_marked_trigger_open && trigger_id.is_some()) {
                false
            } else if let Some(tid) = trigger_id
                && trigger_mounted
            {
                before
                    .as_ref()
                    .is_some_and(|b| !host.overlay_focus().is_target_within(tid, b))
            } else {
                true
            };
        let _ = opened_without_trigger
            .try_write()
            .map(|mut w| *w = is_without_trigger);

        if let Some(ref target) = before {
            SharedFocusHistory::push(host.lane_id(), target.clone());
        }
        if !is_without_trigger
            && let Some(tid) = trigger_id
            && trigger_mounted
            && before
                .as_ref()
                .is_none_or(|b| !host.overlay_focus().is_target_within(tid, b))
        {
            SharedFocusHistory::push(host.lane_id(), HostFocusTarget::Id(tid.to_owned()));
        }

        if config.explicit_restore_target {
            let _ = explicit_return_target.try_write().map(|mut w| {
                *w = config
                    .restore_target_id
                    .clone()
                    .filter(|id| !id.is_empty())
                    .map(HostFocusTarget::Id);
            });
        } else {
            let _ = explicit_return_target.try_write().map(|mut w| *w = None);
        }
    } else if !active && prev_render {
        let _ = prev_active_render.try_write().map(|mut w| *w = false);
    } else if active {
        if was_marked_trigger_open
            && let Ok(mut w) = opened_without_trigger.try_write()
        {
            *w = false;
        }
        if config.explicit_restore_target {
            let next_explicit = config
                .restore_target_id
                .clone()
                .filter(|id| !id.is_empty())
                .map(HostFocusTarget::Id);
            let _ = explicit_return_target
                .try_write()
                .map(|mut w| *w = next_explicit);
        } else if let Ok(mut w) = explicit_return_target.try_write()
            && w.is_some()
        {
            *w = None;
        }
    }

    let handle = OverlayFocusScopeHandle {
        host,
        alive,
        open_gen,
        close_gen,
        was_active,
        prev_active_render,
        restore_target_override,
        explicit_return_target,
        captured_before,
        opened_without_trigger,
        pending_trigger_open,
        pending_trigger_open_gen,
        pending_trigger_open_guard,
        open_retry_guard,
        pending_close_guard,
        tab_suppress_guard,
        upstream_ctx,
        config: config_slot,
        on_open_auto_focus: on_open_slot,
        on_close_auto_focus: on_close_slot,
    };

    use_effect(use_reactive(
        (&active, &config),
        move |(is_active, cur_cfg)| {
            let prev_active = handle.was_active.try_read().map(|g| *g).unwrap_or(false);
            if is_active && !prev_active {
                let mut wa = handle.was_active;
                if let Ok(mut w) = wa.try_write() {
                    *w = true;
                }
                let _ = handle.bump_close_gen();
                if cur_cfg.suppress_tab_order && !cur_cfg.container_id.is_empty() {
                    handle
                        .host
                        .overlay_focus()
                        .set_tab_order_suppressed(&cur_cfg.container_id, true);
                    let cid = cur_cfg.container_id.clone();
                    let h = handle;
                    let runtime = dioxus::core::Runtime::try_current();
                    h.tab_suppress_guard.arm_with(move |_| {
                        h.host.clock().schedule_next_frame(Rc::new(move || {
                            let _rt_guard = runtime
                                .as_ref()
                                .map(|rt| dioxus::core::RuntimeGuard::new(rt.clone()));
                            if h.is_alive() && h.was_active.try_read().is_ok_and(|a| *a) {
                                h.host
                                    .overlay_focus()
                                    .set_tab_order_suppressed(&cid, true);
                            }
                        }))
                    });
                } else {
                    handle.apply_open_focus();
                }
            } else if !is_active && prev_active {
                let mut wa = handle.was_active;
                if let Ok(mut w) = wa.try_write() {
                    *w = false;
                }
                handle.open_retry_guard.clear();
                handle.tab_suppress_guard.clear();
                let mut gen_slot = handle.open_gen;
                let _ = gen_slot.try_write().map(|mut g| *g = g.wrapping_add(1));
                if cur_cfg.suppress_tab_order && !cur_cfg.container_id.is_empty() {
                    handle
                        .host
                        .overlay_focus()
                        .set_tab_order_suppressed(&cur_cfg.container_id, false);
                }
            }
        },
    ));

    use_drop(move || {
        if let Ok(mut flag) = alive.try_write() {
            *flag = false;
        }
        handle.clear_trigger_open();
        handle.open_retry_guard.clear();
        handle.tab_suppress_guard.clear();
        let mut gen_slot = handle.open_gen;
        let _ = gen_slot.try_write().map(|mut g| *g = g.wrapping_add(1));
        let _ = handle.bump_close_gen();
        if let Ok(cfg) = handle.config.try_read().map(|g| g.clone())
            && cfg.suppress_tab_order
            && !cfg.container_id.is_empty()
        {
            handle
                .host
                .overlay_focus()
                .set_tab_order_suppressed(&cfg.container_id, false);
        }
    });

    handle
}

#[cfg(test)]
mod tests {
    use std::cell::{Cell, RefCell};
    use std::rc::Rc;

    use dioxus::prelude::*;

    use super::{
        CloseFocusLocation, FocusReturnMode, OverlayFocusScopeConfig, OverlayFocusScopeHandle,
        SharedFocusHistory, use_overlay_focus_scope_with_host,
    };
    use crate::host::{
        HostFocusTarget, HostGuard, HostHandle, NOOP_HOST, OverlayFocusHost, OverlayFocusRequest,
        next_host_lane_id,
    };

    #[test]
    fn shared_focus_history_isolates_lanes_strictly() {
        let lane_a = next_host_lane_id();
        let lane_b = next_host_lane_id();
        SharedFocusHistory::reset_for_test(lane_a);
        SharedFocusHistory::reset_for_test(lane_b);

        SharedFocusHistory::push(lane_a, HostFocusTarget::Id("dom-trigger".to_owned()));
        SharedFocusHistory::push(lane_b, HostFocusTarget::Id("canvas-trigger".to_owned()));

        assert_eq!(
            SharedFocusHistory::peek(lane_a),
            Some(HostFocusTarget::Id("dom-trigger".to_owned()))
        );
        assert_eq!(
            SharedFocusHistory::peek(lane_b),
            Some(HostFocusTarget::Id("canvas-trigger".to_owned()))
        );

        SharedFocusHistory::clear(lane_a);
        assert_eq!(SharedFocusHistory::peek(lane_a), None);
        assert_eq!(
            SharedFocusHistory::pop(lane_b),
            Some(HostFocusTarget::Id("canvas-trigger".to_owned()))
        );
        assert_eq!(SharedFocusHistory::peek(lane_b), None);
    }

    #[test]
    fn focus_scope_deferred_return_respects_close_gen_and_split_overlay_vetos() {
        thread_local! {
            static DEFERRED_CB: RefCell<Option<Rc<dyn Fn()>>> = const { RefCell::new(None) };
            static ACTIVE_IN_OTHER: Cell<bool> = const { Cell::new(false) };
            static TARGET_IN_OTHER: Cell<bool> = const { Cell::new(false) };
            static FOCUSED: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
        }

        struct MockFocusHost;
        impl OverlayFocusHost for MockFocusHost {
            fn capture_active_target(&self, _container_id: &str) -> Option<HostFocusTarget> {
                Some(HostFocusTarget::Id("trigger-btn".to_owned()))
            }
            fn classify_close_location(&self, _container_id: &str) -> CloseFocusLocation {
                CloseFocusLocation::Inside
            }
            fn is_target_eligible(&self, target: &HostFocusTarget) -> bool {
                target.id().is_some()
            }
            fn is_target_within(&self, container_id: &str, target: &HostFocusTarget) -> bool {
                target.id() == Some(container_id)
            }
            fn is_element_mounted(&self, id: &str) -> bool {
                !id.is_empty()
            }
            fn is_active_focus_in_another_overlay(&self, _container_id: &str) -> bool {
                ACTIVE_IN_OTHER.with(Cell::get)
            }
            fn is_target_in_another_overlay(&self, _target: &HostFocusTarget) -> bool {
                TARGET_IN_OTHER.with(Cell::get)
            }
            fn focus_target(&self, target: &HostFocusTarget, _request: OverlayFocusRequest) -> bool {
                if let Some(id) = target.id() {
                    FOCUSED.with(|f| f.borrow_mut().push(id.to_owned()));
                    return true;
                }
                false
            }
            fn schedule_deferred_return(&self, on_fire: Rc<dyn Fn()>) -> Option<HostGuard> {
                DEFERRED_CB.with(|slot| *slot.borrow_mut() = Some(on_fire));
                Some(HostGuard::new(()))
            }
        }

        static FOCUS_HOST: MockFocusHost = MockFocusHost;
        let lane = next_host_lane_id();
        SharedFocusHistory::reset_for_test(lane);
        let host = HostHandle::new(
            lane,
            NOOP_HOST.focus(),
            NOOP_HOST.clock(),
            NOOP_HOST.announce(),
        )
        .with_overlay_focus(&FOCUS_HOST);

        let handle_slot: Rc<RefCell<Option<OverlayFocusScopeHandle>>> = Rc::new(RefCell::new(None));
        let active_sig: Rc<RefCell<Option<Signal<bool>>>> = Rc::new(RefCell::new(None));

        let handle_slot_c = Rc::clone(&handle_slot);
        let active_sig_c = Rc::clone(&active_sig);
        let mut dom = VirtualDom::new_with_props(
            move |()| {
                let open = use_signal(|| true);
                *active_sig_c.borrow_mut() = Some(open);
                let mut cfg = OverlayFocusScopeConfig::new("dialog-1");
                cfg.restore_target_id = Some("trigger-btn".to_owned());
                cfg.auto_focus_on_open = false;
                let h = use_overlay_focus_scope_with_host(host, open(), cfg, None, None);
                *handle_slot_c.borrow_mut() = Some(h);
                rsx! {}
            },
            (),
        );
        dom.rebuild_in_place();

        // Transition active -> false so prev_active_render is false.
        active_sig.borrow().expect("sig").set(false);
        dom.render_immediate(&mut dioxus::core::NoOpMutations);

        let handle = handle_slot.borrow().expect("focus scope handle");
        FOCUSED.with(|f| f.borrow_mut().clear());

        // 1. Active-focus-in-another-overlay veto suppresses deferred focus return.
        ACTIVE_IN_OTHER.with(|v| v.set(true));
        TARGET_IN_OTHER.with(|v| v.set(false));
        let outcome = handle.apply_close_focus_with_mode(true, FocusReturnMode::Later);
        assert!(!outcome.restored);
        let cb1 = DEFERRED_CB.with(|s| s.borrow_mut().take()).expect("cb1");
        cb1();
        assert!(FOCUSED.with(|f| f.borrow().is_empty()));

        // 2. Target-in-another-overlay veto suppresses deferred focus return.
        ACTIVE_IN_OTHER.with(|v| v.set(false));
        TARGET_IN_OTHER.with(|v| v.set(true));
        let _ = handle.apply_close_focus_with_mode(true, FocusReturnMode::Later);
        let cb2 = DEFERRED_CB.with(|s| s.borrow_mut().take()).expect("cb2");
        cb2();
        assert!(FOCUSED.with(|f| f.borrow().is_empty()));

        // 3. Stale close_gen invalidates earlier deferred callback; latest callback restores focus.
        TARGET_IN_OTHER.with(|v| v.set(false));
        let _ = handle.apply_close_focus_with_mode(true, FocusReturnMode::Later);
        let gen_before = handle.close_gen_for_test();
        let stale_cb = DEFERRED_CB.with(|s| s.borrow_mut().take()).expect("stale");
        let _ = handle.apply_close_focus_with_mode(true, FocusReturnMode::Later);
        assert!(handle.close_gen_for_test() > gen_before);
        let fresh_cb = DEFERRED_CB.with(|s| s.borrow_mut().take()).expect("fresh");

        stale_cb();
        assert!(FOCUSED.with(|f| f.borrow().is_empty()));
        fresh_cb();
        assert_eq!(FOCUSED.with(|f| f.borrow().clone()), vec!["trigger-btn".to_owned()]);
    }

    #[test]
    fn shared_focus_history_pushes_trigger_for_menu_to_dialog_but_not_when_opened_without_trigger() {
        thread_local! {
            static ACTIVE_TARGET: RefCell<Option<String>> = const { RefCell::new(None) };
            static MOUNTED: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
            static FOCUSED: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
        }

        struct Gap7MockHost;
        impl OverlayFocusHost for Gap7MockHost {
            fn capture_active_target(&self, _container_id: &str) -> Option<HostFocusTarget> {
                ACTIVE_TARGET.with(|a| a.borrow().clone().map(HostFocusTarget::Id))
            }
            fn classify_close_location(&self, _container_id: &str) -> CloseFocusLocation {
                CloseFocusLocation::Inside
            }
            fn is_target_eligible(&self, target: &HostFocusTarget) -> bool {
                target
                    .id()
                    .is_some_and(|id| MOUNTED.with(|m| m.borrow().iter().any(|x| x == id)))
            }
            fn is_target_within(&self, container_id: &str, target: &HostFocusTarget) -> bool {
                target.id() == Some(container_id)
            }
            fn is_element_mounted(&self, id: &str) -> bool {
                MOUNTED.with(|m| m.borrow().iter().any(|x| x == id))
            }
            fn is_active_focus_in_another_overlay(&self, _container_id: &str) -> bool {
                false
            }
            fn is_target_in_another_overlay(&self, _target: &HostFocusTarget) -> bool {
                false
            }
            fn focus_target(&self, target: &HostFocusTarget, _request: OverlayFocusRequest) -> bool {
                if let Some(id) = target.id() {
                    FOCUSED.with(|f| f.borrow_mut().push(id.to_owned()));
                    return true;
                }
                false
            }
        }

        static HOST_IMPL: Gap7MockHost = Gap7MockHost;

        // Case 1: Menu -> Dialog.
        // Menu opens via trigger (`mark_trigger_open`) while pre-open focus was another button;
        // `before` is pushed first and `menu-trigger` second (top of LIFO stack).
        // Then Menu::Item opens Dialog and unmounts; closing Dialog restores `menu-trigger`.
        let lane1 = next_host_lane_id();
        SharedFocusHistory::reset_for_test(lane1);
        let host1 = HostHandle::new(
            lane1,
            NOOP_HOST.focus(),
            NOOP_HOST.clock(),
            NOOP_HOST.announce(),
        )
        .with_overlay_focus(&HOST_IMPL);

        MOUNTED.with(|m| {
            *m.borrow_mut() = vec![
                "other-btn".to_owned(),
                "menu-trigger".to_owned(),
                "menu-item".to_owned(),
            ]
        });
        ACTIVE_TARGET.with(|a| *a.borrow_mut() = Some("other-btn".to_owned()));
        FOCUSED.with(|f| f.borrow_mut().clear());

        let menu_handle_slot: Rc<RefCell<Option<OverlayFocusScopeHandle>>> =
            Rc::new(RefCell::new(None));
        let dlg_handle_slot: Rc<RefCell<Option<OverlayFocusScopeHandle>>> =
            Rc::new(RefCell::new(None));
        let menu_open_sig: Rc<RefCell<Option<Signal<bool>>>> = Rc::new(RefCell::new(None));
        let dlg_open_sig: Rc<RefCell<Option<Signal<bool>>>> = Rc::new(RefCell::new(None));

        let mh_c = Rc::clone(&menu_handle_slot);
        let dh_c = Rc::clone(&dlg_handle_slot);
        let mo_c = Rc::clone(&menu_open_sig);
        let do_c = Rc::clone(&dlg_open_sig);
        let mut dom1 = VirtualDom::new_with_props(
            move |()| {
                let menu_open = use_signal(|| false);
                let dlg_open = use_signal(|| false);
                *mo_c.borrow_mut() = Some(menu_open);
                *do_c.borrow_mut() = Some(dlg_open);

                let mut menu_cfg = OverlayFocusScopeConfig::new("menu-popup");
                menu_cfg.restore_target_id = Some("menu-trigger".to_owned());
                menu_cfg.auto_focus_on_open = false;
                let mh = use_overlay_focus_scope_with_host(host1, menu_open(), menu_cfg, None, None);
                *mh_c.borrow_mut() = Some(mh);

                let mut dlg_cfg = OverlayFocusScopeConfig::new("dialog-popup");
                dlg_cfg.auto_focus_on_open = false;
                let dh = use_overlay_focus_scope_with_host(host1, dlg_open(), dlg_cfg, None, None);
                *dh_c.borrow_mut() = Some(dh);
                rsx! {}
            },
            (),
        );
        dom1.rebuild_in_place();

        // Open Menu via its trigger -> pushes `other-btn`, then `menu-trigger` on top.
        menu_handle_slot.borrow().expect("menu handle").mark_trigger_open();
        menu_open_sig.borrow().expect("menu open").set(true);
        dom1.render_immediate(&mut dioxus::core::NoOpMutations);
        assert_eq!(
            SharedFocusHistory::peek(lane1),
            Some(HostFocusTarget::Id("menu-trigger".to_owned()))
        );

        // Focus moves into `menu-item`, which opens Dialog and closes/unmounts Menu.
        ACTIVE_TARGET.with(|a| *a.borrow_mut() = Some("menu-item".to_owned()));
        dlg_open_sig.borrow().expect("dlg open").set(true);
        dom1.render_immediate(&mut dioxus::core::NoOpMutations);

        // Unmount `menu-item`, close Dialog -> resolves `menu-trigger` from SharedFocusHistory.
        MOUNTED.with(|m| m.borrow_mut().retain(|id| id != "menu-item"));
        dlg_open_sig.borrow().expect("dlg open").set(false);
        dom1.render_immediate(&mut dioxus::core::NoOpMutations);
        let outcome = dlg_handle_slot
            .borrow()
            .expect("dlg handle")
            .apply_close_focus_with_mode(false, FocusReturnMode::Immediate);
        assert!(outcome.restored);
        assert_eq!(
            FOCUSED.with(|f| f.borrow().clone()),
            vec!["menu-trigger".to_owned()]
        );

        // Case 2: Open programmatically (`is_without_trigger == true`).
        // Dialog has a mounted trigger (`dialog-trigger`), but focus was on `open-prog-btn` and
        // `mark_trigger_open` was NOT called -> must NOT push `dialog-trigger` over `open-prog-btn`.
        let lane2 = next_host_lane_id();
        SharedFocusHistory::reset_for_test(lane2);
        let host2 = HostHandle::new(
            lane2,
            NOOP_HOST.focus(),
            NOOP_HOST.clock(),
            NOOP_HOST.announce(),
        )
        .with_overlay_focus(&HOST_IMPL);

        MOUNTED.with(|m| {
            *m.borrow_mut() = vec!["open-prog-btn".to_owned(), "dialog-trigger".to_owned()]
        });
        ACTIVE_TARGET.with(|a| *a.borrow_mut() = Some("open-prog-btn".to_owned()));
        FOCUSED.with(|f| f.borrow_mut().clear());

        let prog_handle_slot: Rc<RefCell<Option<OverlayFocusScopeHandle>>> =
            Rc::new(RefCell::new(None));
        let prog_open_sig: Rc<RefCell<Option<Signal<bool>>>> = Rc::new(RefCell::new(None));
        let ph_c = Rc::clone(&prog_handle_slot);
        let po_c = Rc::clone(&prog_open_sig);
        let mut dom2 = VirtualDom::new_with_props(
            move |()| {
                let open = use_signal(|| false);
                *po_c.borrow_mut() = Some(open);
                let mut cfg = OverlayFocusScopeConfig::new("prog-dialog");
                cfg.restore_target_id = Some("dialog-trigger".to_owned());
                cfg.auto_focus_on_open = false;
                let h = use_overlay_focus_scope_with_host(host2, open(), cfg, None, None);
                *ph_c.borrow_mut() = Some(h);
                rsx! {}
            },
            (),
        );
        dom2.rebuild_in_place();

        prog_open_sig.borrow().expect("prog open").set(true);
        dom2.render_immediate(&mut dioxus::core::NoOpMutations);
        assert_eq!(
            SharedFocusHistory::peek(lane2),
            Some(HostFocusTarget::Id("open-prog-btn".to_owned()))
        );

        prog_open_sig.borrow().expect("prog open").set(false);
        dom2.render_immediate(&mut dioxus::core::NoOpMutations);
        let prog_outcome = prog_handle_slot
            .borrow()
            .expect("prog handle")
            .apply_close_focus_with_mode(false, FocusReturnMode::Immediate);
        assert!(prog_outcome.restored);
        assert_eq!(
            FOCUSED.with(|f| f.borrow().clone()),
            vec!["open-prog-btn".to_owned()]
        );
    }
}
