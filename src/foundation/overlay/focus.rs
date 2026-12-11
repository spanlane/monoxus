use std::rc::Rc;

use dioxus::prelude::*;

pub use ui_sdk::foundation::overlay::focus::*;

use crate::foundation::{
    browser::{
        DEFAULT_FOCUSABLE_SELECTOR, FocusOptions, ModalShieldGuard, ModalShieldMode,
        acquire_scroll_lock_with_options, focus_element_sync_or_defer, focus_element_with_options,
        get_tabbable_candidates, is_element_focusable, is_element_focused_by_id,
        is_focus_within_element, release_scroll_lock, remove_from_tab_order,
        restore_focus_element_by_id_with_options, restore_tab_order, shield_external_dom,
        spawn_root_task,
    },
    keyboard::{NavKey, is_ime_composing_key, translate_nav_key},
    shared::{CloseAutoFocusEvent, OpenAutoFocusEvent, PreventableEvent},
};

use super::dismiss::{
    acquire_modal_pointer_lock, is_modal_pointer_lock_active, release_modal_pointer_lock,
};

/// External DOM shielding policy for [`use_modal_layer`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ModalShieldPolicy {
    #[default]
    None,
    /// Applies `aria-hidden="true"` only (e.g. `ContextMenu` so sibling right-clicks remain active).
    AriaHiddenOnly,
    /// Applies both `aria-hidden="true"` and `inert=""` (standard modal Dialog/Popover/Menu default).
    InertAndAriaHidden,
}

impl ModalShieldPolicy {
    #[inline]
    pub const fn to_shield_mode(self) -> Option<ModalShieldMode> {
        match self {
            Self::None => None,
            Self::AriaHiddenOnly => Some(ModalShieldMode::AriaHiddenOnly),
            Self::InertAndAriaHidden => Some(ModalShieldMode::Suppress),
        }
    }
}

/// Configuration for [`use_modal_layer`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ModalLayerConfig {
    pub lock_id: String,
    pub keep_ids: Vec<String>,
    pub shield_policy: ModalShieldPolicy,
    pub prevent_scroll: bool,
    pub prevent_body_pointer_events: bool,
    pub restore_delay: Option<u64>,
}

impl ModalLayerConfig {
    pub fn new(lock_id: impl Into<String>, keep_ids: Vec<String>) -> Self {
        Self {
            lock_id: lock_id.into(),
            keep_ids,
            shield_policy: ModalShieldPolicy::InertAndAriaHidden,
            prevent_scroll: true,
            prevent_body_pointer_events: true,
            restore_delay: None,
        }
    }
}

/// Zero-overhead `Copy` handle returned by [`use_modal_layer`].
#[derive(Clone, Copy, PartialEq)]
pub struct ModalLayerHandle {
    alive: CopyValue<bool>,
    active: CopyValue<bool>,
    config: CopyValue<ModalLayerConfig>,
    shield_guard: CopyValue<Option<ModalShieldGuard>>,
    scroll_lock_held: CopyValue<bool>,
    pointer_lock_held: CopyValue<bool>,
    lock_id: CopyValue<String>,
    pending_teleports: CopyValue<usize>,
}

impl ModalLayerHandle {
    pub fn should_force_pointer_events_auto(&self) -> bool {
        is_modal_pointer_lock_active()
    }

    pub(crate) fn increment_pending_teleports(&self) {
        if !self.alive.try_read().map(|g| *g).unwrap_or(false) {
            return;
        }
        let mut slot = self.pending_teleports;
        if let Ok(mut w) = slot.try_write() {
            *w = w.saturating_add(1);
        }
    }

    pub(crate) fn decrement_pending_teleports(&self) {
        let mut slot = self.pending_teleports;
        if let Ok(mut w) = slot.try_write() {
            *w = w.saturating_sub(1);
        }
    }

    pub(crate) fn has_pending_teleports(&self) -> bool {
        self.pending_teleports
            .try_read()
            .map(|g| *g > 0)
            .unwrap_or(false)
    }

    /// Releases only the external DOM shield guard, preserving scroll and pointer locks.
    pub(crate) fn release_shield_sync(&self) {
        let mut shield_slot = self.shield_guard;
        let old_shield = shield_slot.try_write().ok().and_then(|mut w| w.take());
        drop(old_shield);
    }

    /// Re-applies external DOM shielding synchronously if this layer is still alive and active.
    pub(crate) fn reshield_sync(&self) {
        let is_alive = self.alive.try_read().map(|g| *g).unwrap_or(false);
        let is_active = self.active.try_read().map(|g| *g).unwrap_or(false);
        if !is_alive || !is_active || self.has_pending_teleports() {
            return;
        }
        let Ok(cur_cfg) = self.config.try_read().map(|g| g.clone()) else {
            return;
        };
        let mut shield_slot = self.shield_guard;
        let old = shield_slot.try_write().ok().and_then(|mut w| w.take());
        drop(old);
        if let Some(mode) = cur_cfg.shield_policy.to_shield_mode() {
            let keep_refs: Vec<&str> = cur_cfg
                .keep_ids
                .iter()
                .filter(|id| !id.is_empty())
                .map(String::as_str)
                .collect();
            let next_guard = shield_external_dom(&keep_refs, mode);
            if let Ok(mut w) = shield_slot.try_write() {
                *w = Some(next_guard);
            }
        }
    }

    /// Immediately releases external DOM shielding, scroll lock, and render-time pointer lock.
    pub fn release(&self) {
        self.release_shield_sync();

        let mut sl_slot = self.scroll_lock_held;
        let was_scroll_locked = sl_slot
            .try_write()
            .map(|mut w| {
                let prev = *w;
                *w = false;
                prev
            })
            .unwrap_or(false);
        if was_scroll_locked
            && let Ok(lock_id) = self.lock_id.try_read().map(|g| g.clone())
            && !lock_id.is_empty()
        {
            release_scroll_lock(&lock_id, None);
        }

        let mut pl_slot = self.pointer_lock_held;
        let was_pointer_locked = pl_slot
            .try_write()
            .map(|mut w| {
                let prev = *w;
                *w = false;
                prev
            })
            .unwrap_or(false);
        if was_pointer_locked {
            release_modal_pointer_lock();
        }
    }
}

/// Chained context of enclosing [`ModalLayerHandle`]s (outer-to-inner) consumed by
/// [`super::use_portal_teleport`] to bracket DOM portal reparenting with LIFO shield
/// release and outer-to-inner reshielding.
#[derive(Clone, PartialEq)]
pub(crate) struct PortalTeleportReshieldContext(pub(crate) Rc<Vec<ModalLayerHandle>>);

impl PortalTeleportReshieldContext {
    pub(crate) fn increment_pending_teleports(&self) {
        for handle in self.0.iter() {
            handle.increment_pending_teleports();
        }
    }

    pub(crate) fn decrement_pending_teleports(&self) {
        for handle in self.0.iter() {
            handle.decrement_pending_teleports();
        }
    }

    pub(crate) fn release_all_sync(&self) {
        for handle in self.0.iter().rev() {
            handle.release_shield_sync();
        }
    }

    pub(crate) fn reshield_all_sync(&self) {
        for handle in self.0.iter() {
            handle.reshield_sync();
        }
    }
}

/// Shared modal layer hook coordinating external DOM shielding via `browser::shield_external_dom`,
/// body scroll lock, and render-time `MODAL_POINTER_LOCK_COUNT` (`radix#4105`).
pub fn use_modal_layer(active: bool, config: ModalLayerConfig) -> ModalLayerHandle {
    let mut alive = use_hook(|| CopyValue::new(true));
    let mut active_slot = use_hook(|| CopyValue::new(active));
    let mut config_slot = use_hook(|| CopyValue::new(config.clone()));
    let mut shield_guard = use_hook(|| CopyValue::new(Option::<ModalShieldGuard>::None));
    let scroll_lock_held = use_hook(|| CopyValue::new(false));
    let mut pointer_lock_held = use_hook(|| CopyValue::new(false));
    let mut lock_id_slot = use_hook(|| CopyValue::new(config.lock_id.clone()));
    let pending_teleports = use_hook(|| CopyValue::new(0usize));

    if active_slot.try_read().is_ok_and(|cur| *cur != active) {
        active_slot.set(active);
    }
    if config_slot.try_read().is_ok_and(|cur| *cur != config) {
        config_slot.set(config.clone());
    }
    if lock_id_slot
        .try_read()
        .is_ok_and(|cur| cur.as_str() != config.lock_id.as_str())
    {
        lock_id_slot.set(config.lock_id.clone());
    }

    // Release external DOM shield synchronously when deactivating so close-focus
    // eligibility checks in downstream effects never see stale `inert` / `aria-hidden`.
    if !active {
        let old = shield_guard.try_write().ok().and_then(|mut w| w.take());
        drop(old);
    }

    let wants_pointer_lock = active && config.prevent_scroll && config.prevent_body_pointer_events;
    let is_pointer_locked = pointer_lock_held.try_read().map(|g| *g).unwrap_or(false);
    if wants_pointer_lock && !is_pointer_locked {
        acquire_modal_pointer_lock();
        pointer_lock_held.set(true);
    } else if !wants_pointer_lock && is_pointer_locked {
        release_modal_pointer_lock();
        pointer_lock_held.set(false);
    }

    let handle = ModalLayerHandle {
        alive,
        active: active_slot,
        config: config_slot,
        shield_guard,
        scroll_lock_held,
        pointer_lock_held,
        lock_id: lock_id_slot,
        pending_teleports,
    };

    let parent = use_hook(|| try_consume_context::<PortalTeleportReshieldContext>());
    let _reshield_ctx = use_context_provider(|| {
        let mut chain = parent
            .as_ref()
            .map(|ctx| (*ctx.0).clone())
            .unwrap_or_default();
        chain.push(handle);
        PortalTeleportReshieldContext(Rc::new(chain))
    });

    use_effect(use_reactive(
        (&active, &config),
        move |(is_active, cur_cfg)| {
            let mut shield_slot = handle.shield_guard;
            let mut sl_slot = handle.scroll_lock_held;

            if !is_active {
                let old = shield_slot.try_write().ok().and_then(|mut w| w.take());
                drop(old);
                let was_held = sl_slot
                    .try_write()
                    .map(|mut w| {
                        let prev = *w;
                        *w = false;
                        prev
                    })
                    .unwrap_or(false);
                if was_held && !cur_cfg.lock_id.is_empty() {
                    release_scroll_lock(&cur_cfg.lock_id, cur_cfg.restore_delay);
                }
                return;
            }

            // Acquire or release scroll lock BEFORE mutating external DOM shield attributes
            // so Web `getComputedStyle` + `documentElement.clientWidth` scrollbar measurement
            // runs on a clean layout tree without triggering a forced synchronous layout.
            if cur_cfg.prevent_scroll && !cur_cfg.lock_id.is_empty() {
                acquire_scroll_lock_with_options(
                    &cur_cfg.lock_id,
                    cur_cfg.prevent_body_pointer_events,
                );
                if let Ok(mut w) = sl_slot.try_write() {
                    *w = true;
                }
            } else {
                let was_held = sl_slot
                    .try_write()
                    .map(|mut w| {
                        let prev = *w;
                        *w = false;
                        prev
                    })
                    .unwrap_or(false);
                if was_held && !cur_cfg.lock_id.is_empty() {
                    release_scroll_lock(&cur_cfg.lock_id, None);
                }
            }

            if let Some(mode) = cur_cfg.shield_policy.to_shield_mode() {
                // Defer initial shielding while an enclosing portal is scheduled to teleport
                // during this same effect flush so `shield_external_dom` runs once at top level
                // (`body` / `#main`) instead of walking the pre-teleport tree and reshielding.
                if !handle.has_pending_teleports() {
                    let keep_refs: Vec<&str> = cur_cfg
                        .keep_ids
                        .iter()
                        .filter(|id| !id.is_empty())
                        .map(String::as_str)
                        .collect();
                    let old = shield_slot.try_write().ok().and_then(|mut w| w.take());
                    drop(old);
                    let next_guard = shield_external_dom(&keep_refs, mode);
                    if let Ok(mut w) = shield_slot.try_write() {
                        *w = Some(next_guard);
                    }
                }
            } else {
                let old = shield_slot.try_write().ok().and_then(|mut w| w.take());
                drop(old);
            }
        },
    ));

    use_drop(move || {
        if let Ok(mut flag) = alive.try_write() {
            *flag = false;
        }
        handle.release();
    });

    handle
}

/// Concrete DOM focus target passed into `ui_sdk`'s [`FocusReturnCandidates`] policy.
#[derive(Clone, Debug)]
pub enum FocusTarget {
    Element(oxidase::dom::Element),
    Id(String),
}

impl FocusTarget {
    /// Returns `true` when this target is currently connected and eligible to receive programmatic focus.
    pub fn is_eligible(&self) -> bool {
        match self {
            Self::Element(el) => is_element_focusable(el),
            Self::Id(id) => {
                !id.is_empty()
                    && oxidase::dom::Document::current()
                        .and_then(|doc| doc.element_by_id(id))
                        .is_some_and(|el| is_element_focusable(&el))
            }
        }
    }

    /// Returns `true` when `self` refers to the same DOM element as `other`.
    pub fn matches_element(&self, other: &oxidase::dom::Element) -> bool {
        match self {
            Self::Element(el) => {
                if let (Some(a), Some(b)) = (el.id(), other.id())
                    && !a.is_empty()
                    && !b.is_empty()
                {
                    return a == b;
                }
                el.contains(other) && other.contains(el)
            }
            Self::Id(id) => {
                if id.is_empty() {
                    return false;
                }
                if other.id().as_deref() == Some(id.as_str()) {
                    return true;
                }
                oxidase::dom::Document::current()
                    .and_then(|doc| doc.element_by_id(id))
                    .is_some_and(|el| el.contains(other) && other.contains(&el))
            }
        }
    }

    /// Focuses this target with `options`, focusing `Element` directly without mutating DOM `id`s.
    pub fn focus_with_options(&self, options: FocusOptions) {
        match self {
            Self::Element(el) => focus_element_with_options(el, options),
            Self::Id(id) => {
                if !id.is_empty() {
                    restore_focus_element_by_id_with_options(id, options);
                }
            }
        }
    }
}

/// Configuration for [`use_focus_scope`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FocusScopeConfig {
    pub container_id: String,
    pub restore_target_id: Option<String>,
    /// When `true`, `restore_target_id` is an explicit caller-specified return target
    /// (e.g. `DialogCloseFocusPolicy::Target(id)` / `PopoverCloseFocusPolicy::Target(id)`)
    /// rather than a default trigger ID, mapping to [`FocusReturnCandidates::explicit`].
    pub explicit_restore_target: bool,
    pub open_focus_target_id: Option<String>,
    pub focusable_selector: Option<String>,
    pub trap_focus: bool,
    pub loop_focus: bool,
    pub auto_focus_on_open: bool,
    pub restore_focus_on_close: bool,
    /// When `true` (e.g. `HoverCard`), suppresses tabbable descendants via `remove_from_tab_order`
    /// while active and restores them via `restore_tab_order` on close/drop.
    pub suppress_tab_order: bool,
}

impl FocusScopeConfig {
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

/// Zero-overhead `Copy` handle returned by [`use_focus_scope`].
#[derive(Clone, Copy, PartialEq)]
pub struct FocusScopeHandle {
    alive: CopyValue<bool>,
    open_gen: CopyValue<u64>,
    was_active: CopyValue<bool>,
    prev_active_render: CopyValue<bool>,
    restore_target: CopyValue<Option<String>>,
    explicit_return_target: CopyValue<Option<FocusTarget>>,
    captured_before: CopyValue<Option<FocusTarget>>,
    opened_without_trigger: CopyValue<bool>,
    config: CopyValue<FocusScopeConfig>,
    on_open_auto_focus: CopyValue<Option<EventHandler<OpenAutoFocusEvent>>>,
    on_close_auto_focus: CopyValue<Option<EventHandler<CloseAutoFocusEvent>>>,
}

impl FocusScopeHandle {
    pub fn is_alive(&self) -> bool {
        self.alive.try_read().map(|g| *g).unwrap_or(false)
    }

    /// Captures or overrides the trigger element ID that should receive restored focus on close.
    pub fn set_restore_target(&self, target_id: Option<String>) {
        let has_target = target_id.as_deref().is_some_and(|id| !id.is_empty());
        let mut slot = self.restore_target;
        if let Ok(mut w) = slot.try_write() {
            *w = target_id;
        }
        let mut owt = self.opened_without_trigger;
        if let Ok(mut w) = owt.try_write() {
            *w = !has_target;
        }
    }

    /// Sets or clears an explicit caller-specified return target (takes precedence over
    /// ambient focus location and `before`/`return_trigger` candidates).
    pub fn set_explicit_restore_target(&self, target_id: Option<String>) {
        let target = target_id.filter(|id| !id.is_empty()).map(FocusTarget::Id);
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

    /// Fires `on_open_auto_focus` (checking `defaultPrevented`, `bits#2219`) and, unless prevented,
    /// focuses the target with a bounded 5-frame `next_frame()` retry loop.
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
        if !super::is_topmost_overlay_layer(&cfg.container_id) {
            return;
        }

        let evt: OpenAutoFocusEvent = PreventableEvent::empty();
        if let Some(handler) = self.on_open_auto_focus.try_read().ok().and_then(|s| *s) {
            handler.call(evt.clone());
        }
        if evt.is_default_prevented() {
            return;
        }

        let mut gen_slot = self.open_gen;
        let expected_gen = gen_slot
            .try_write()
            .map(|mut g| {
                *g = g.wrapping_add(1);
                *g
            })
            .unwrap_or(0);

        let container_id = cfg.container_id;
        let preferred_id = cfg.open_focus_target_id.filter(|id| !id.is_empty());
        let selector = cfg
            .focusable_selector
            .unwrap_or_else(|| DEFAULT_FOCUSABLE_SELECTOR.to_owned());

        if try_focus_scope_target_sync(&container_id, preferred_id.as_deref(), &selector) {
            return;
        }

        let handle = *self;
        spawn_root_task(async move {
            for _ in 0..5 {
                let _ = oxidase::frame::next_frame().await;
                if !handle.is_alive()
                    || handle.open_gen.try_read().map(|g| *g).unwrap_or(0) != expected_gen
                {
                    return;
                }
                let live_cid = handle
                    .config
                    .try_read()
                    .map(|g| g.container_id.clone())
                    .unwrap_or_else(|_| container_id.clone());
                let live_preferred = handle
                    .config
                    .try_read()
                    .ok()
                    .and_then(|g| g.open_focus_target_id.clone())
                    .filter(|id| !id.is_empty())
                    .or_else(|| preferred_id.clone());
                if !super::is_topmost_overlay_layer(&live_cid) {
                    return;
                }
                if try_focus_scope_target_sync(&live_cid, live_preferred.as_deref(), &selector) {
                    return;
                }
            }
        });
    }

    /// Fires `on_close_auto_focus` and, unless prevented, resolves and restores focus via
    /// `ui_sdk`'s [`FocusReturnCandidates`] using [`CloseFocusLocation`] and
    /// `FocusOptions::with_focus_visible(true, Some(!was_pointer_dismiss))`.
    pub fn apply_close_focus(&self, was_pointer_dismiss: bool) {
        let mut gen_slot = self.open_gen;
        let _ = gen_slot.try_write().map(|mut g| *g = g.wrapping_add(1));

        let Ok(cfg) = self.config.try_read().map(|g| g.clone()) else {
            return;
        };
        if !cfg.restore_focus_on_close {
            return;
        }

        let evt: CloseAutoFocusEvent = PreventableEvent::empty();
        if let Some(handler) = self.on_close_auto_focus.try_read().ok().and_then(|s| *s) {
            handler.call(evt.clone());
        }
        if evt.is_default_prevented() {
            return;
        }

        let location = classify_close_focus_location(&cfg.container_id);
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
                    .map(FocusTarget::Id)
            });
        let before = self.captured_before.try_read().ok().and_then(|g| g.clone());
        let return_trigger = if cfg.explicit_restore_target {
            None
        } else {
            self.restore_target
                .try_read()
                .ok()
                .and_then(|g| g.clone())
                .or(cfg.restore_target_id)
                .filter(|id| !id.is_empty())
                .map(FocusTarget::Id)
        };
        let opened_without_trigger = self
            .opened_without_trigger
            .try_read()
            .map(|g| *g)
            .unwrap_or(false);

        let candidates = FocusReturnCandidates::new()
            .with_explicit(explicit)
            .with_before(before)
            .with_return_trigger(return_trigger)
            .with_opened_without_trigger(opened_without_trigger);

        if let Some(target) =
            candidates.resolve(location, FocusReturnMode::Immediate, None, |t| {
                t.is_eligible()
            })
        {
            let options = FocusOptions::with_focus_visible(true, Some(!was_pointer_dismiss));
            target.focus_with_options(options);
        }
    }

    /// Traps `Tab` / `Shift+Tab` inside `container_id` when `trap_focus && loop_focus` is enabled,
    /// filtering IME composition (`radix#4153`). Returns `true` if the Tab key was intercepted.
    pub fn handle_tab_keydown(&self, evt: &KeyboardEvent) -> bool {
        if !self.is_alive() || is_ime_composing_key(evt) {
            return false;
        }
        if translate_nav_key(&evt.key()) != Some(NavKey::Tab) {
            return false;
        }
        let Ok(cfg) = self.config.try_read().map(|g| g.clone()) else {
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
        let active_idx = candidates
            .iter()
            .position(|id| is_element_focused_by_id(id));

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

fn try_focus_scope_target_sync(
    container_id: &str,
    preferred_id: Option<&str>,
    selector: &str,
) -> bool {
    let Some(doc) = oxidase::dom::Document::current() else {
        return false;
    };
    let options = FocusOptions::new(true);

    if let Some(pid) = preferred_id
        && let Some(el) = doc.element_by_id(pid)
    {
        let _ = el.focus_sync_with_options(options);
        if el.has_focus() || is_focus_within_element(pid) {
            return true;
        }
    }

    let Some(root) = doc.element_by_id(container_id) else {
        return false;
    };
    let target = if root.matches(selector) {
        root.clone()
    } else {
        root.query_selector(selector)
            .unwrap_or_else(|| root.clone())
    };
    if target.id() == root.id() && !root.has_attribute("tabindex") {
        root.set_attribute("tabindex", "-1");
    }
    let _ = target.focus_sync_with_options(options);
    target.has_focus() || is_focus_within_element(container_id)
}

fn is_document_root_tag(el: &oxidase::dom::Element) -> bool {
    matches!(el.tag_name().as_deref(), Some("body" | "html"))
}

fn capture_pre_open_active_element(container_id: &str) -> Option<oxidase::dom::Element> {
    let doc = oxidase::dom::Document::current()?;
    let active = doc.active_element()?;
    if !active.is_connected() || is_document_root_tag(&active) {
        return None;
    }
    if !container_id.is_empty()
        && let Some(container) = doc.element_by_id(container_id)
        && container.contains(&active)
    {
        return None;
    }
    Some(active)
}

fn classify_close_focus_location(container_id: &str) -> CloseFocusLocation {
    let Some(doc) = oxidase::dom::Document::current() else {
        return CloseFocusLocation::LostToBody;
    };
    let Some(active) = doc.active_element() else {
        return CloseFocusLocation::LostToBody;
    };
    if !active.is_connected() || is_document_root_tag(&active) {
        return CloseFocusLocation::LostToBody;
    }
    if !container_id.is_empty()
        && (is_focus_within_element(container_id)
            || doc
                .element_by_id(container_id)
                .is_some_and(|container| container.contains(&active)))
    {
        return CloseFocusLocation::Inside;
    }
    CloseFocusLocation::Outside
}

/// Shared zero-overhead focus scope hook with bounded 5-frame `next_frame()` open-focus retry,
/// `on_open_auto_focus` `defaultPrevented` gating (`bits#2219`), close-focus restoration with
/// `FocusOptions::with_focus_visible`, and optional tab-order suppression (for `HoverCard`).
pub fn use_focus_scope(
    active: bool,
    config: FocusScopeConfig,
    on_open_auto_focus: Option<EventHandler<OpenAutoFocusEvent>>,
    on_close_auto_focus: Option<EventHandler<CloseAutoFocusEvent>>,
) -> FocusScopeHandle {
    let mut alive = use_hook(|| CopyValue::new(true));
    let open_gen = use_hook(|| CopyValue::new(0_u64));
    let was_active = use_hook(|| CopyValue::new(false));
    let mut prev_active_render = use_hook(|| CopyValue::new(false));
    let mut restore_target = use_hook(|| {
        CopyValue::new(if config.explicit_restore_target {
            None
        } else {
            config.restore_target_id.clone()
        })
    });
    let mut explicit_return_target = use_hook(|| {
        CopyValue::new(if config.explicit_restore_target {
            config
                .restore_target_id
                .clone()
                .filter(|id| !id.is_empty())
                .map(FocusTarget::Id)
        } else {
            None
        })
    });
    let mut captured_before = use_hook(|| CopyValue::new(Option::<FocusTarget>::None));
    let mut opened_without_trigger = use_hook(|| CopyValue::new(false));
    let mut config_slot = use_hook(|| CopyValue::new(config.clone()));
    let mut on_open_slot = use_hook(|| CopyValue::new(on_open_auto_focus));
    let mut on_close_slot = use_hook(|| CopyValue::new(on_close_auto_focus));

    config_slot.set(config.clone());
    on_open_slot.set(on_open_auto_focus);
    on_close_slot.set(on_close_auto_focus);

    // Synchronously capture pre-open active element and trigger ownership in the render body
    // BEFORE `use_effect` and child `*Content` mount/autofocus can relocate DOM focus.
    let prev_render = prev_active_render.try_read().map(|g| *g).unwrap_or(false);
    if active && !prev_render {
        if let Ok(mut w) = prev_active_render.try_write() {
            *w = true;
        }

        let before_el = capture_pre_open_active_element(&config.container_id);
        if let Ok(mut w) = captured_before.try_write() {
            *w = before_el.clone().map(FocusTarget::Element);
        }

        let trigger_id = config
            .restore_target_id
            .as_deref()
            .filter(|id| !id.is_empty());
        let trigger_el = trigger_id
            .and_then(|tid| oxidase::dom::Document::current().and_then(|d| d.element_by_id(tid)));
        let is_without_trigger = if config.explicit_restore_target {
            false
        } else {
            match (&trigger_el, &before_el) {
                (None, _) => true,
                (Some(trig), Some(before)) => !trig.contains(before),
                (Some(_), None) => false,
            }
        };
        if let Ok(mut w) = opened_without_trigger.try_write() {
            *w = is_without_trigger;
        }

        if config.explicit_restore_target {
            if let Ok(mut w) = explicit_return_target.try_write() {
                *w = config
                    .restore_target_id
                    .clone()
                    .filter(|id| !id.is_empty())
                    .map(FocusTarget::Id);
            }
        } else {
            if let Ok(mut w) = explicit_return_target.try_write() {
                *w = None;
            }
            if let Ok(mut w) = restore_target.try_write() {
                *w = config.restore_target_id.clone();
            }
        }
    } else if !active && prev_render {
        if let Ok(mut w) = prev_active_render.try_write() {
            *w = false;
        }
    } else if active {
        if config.explicit_restore_target {
            let next_explicit = config
                .restore_target_id
                .clone()
                .filter(|id| !id.is_empty())
                .map(FocusTarget::Id);
            if let Ok(mut w) = explicit_return_target.try_write() {
                *w = next_explicit;
            }
        } else if let Ok(mut w) = explicit_return_target.try_write()
            && w.is_some()
        {
            *w = None;
        }
    }

    let handle = FocusScopeHandle {
        alive,
        open_gen,
        was_active,
        prev_active_render,
        restore_target,
        explicit_return_target,
        captured_before,
        opened_without_trigger,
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
                if cur_cfg.suppress_tab_order && !cur_cfg.container_id.is_empty() {
                    remove_from_tab_order(&cur_cfg.container_id);
                    let cid = cur_cfg.container_id.clone();
                    let h = handle;
                    spawn_root_task(async move {
                        let _ = oxidase::frame::next_frame().await;
                        if h.is_alive() && h.was_active.try_read().is_ok_and(|a| *a) {
                            remove_from_tab_order(&cid);
                        }
                    });
                } else {
                    handle.apply_open_focus();
                }
            } else if !is_active && prev_active {
                let mut wa = handle.was_active;
                if let Ok(mut w) = wa.try_write() {
                    *w = false;
                }
                let mut gen_slot = handle.open_gen;
                let _ = gen_slot.try_write().map(|mut g| *g = g.wrapping_add(1));
                if cur_cfg.suppress_tab_order && !cur_cfg.container_id.is_empty() {
                    restore_tab_order(&cur_cfg.container_id);
                }
            }
        },
    ));

    use_drop(move || {
        if let Ok(mut flag) = alive.try_write() {
            *flag = false;
        }
        let mut gen_slot = handle.open_gen;
        let _ = gen_slot.try_write().map(|mut g| *g = g.wrapping_add(1));
        if let Ok(cfg) = handle.config.try_read().map(|g| g.clone())
            && cfg.suppress_tab_order
            && !cfg.container_id.is_empty()
        {
            restore_tab_order(&cfg.container_id);
        }
    });

    handle
}
