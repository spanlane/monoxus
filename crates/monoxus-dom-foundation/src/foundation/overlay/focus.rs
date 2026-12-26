use std::rc::Rc;

use dioxus::prelude::*;

pub use monoxus_core::foundation::overlay::focus::*;

use crate::foundation::{
    browser::{
        FocusOptions, ModalShieldGuard, ModalShieldMode, acquire_scroll_lock_with_options,
        focus_element_sync_or_defer, get_tabbable_candidates, is_element_focused_by_id,
        release_scroll_lock, shield_external_dom,
    },
    host::dom_host,
    keyboard::{NavKey, is_ime_composing_key, translate_nav_key},
    shared::{CloseAutoFocusEvent, OpenAutoFocusEvent},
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
    use_modal_layer_with_scroll_lock(active, active, config)
}

/// Shared modal layer hook with independent scroll-lock lifetime control.
///
/// - `active` gates external DOM shielding, render-time `MODAL_POINTER_LOCK_COUNT`, and
///   `prevent_body_pointer_events`.
/// - `scroll_lock_active` gates body scroll lock (`overflow: hidden` + scrollbar compensation).
///   When `active == false && scroll_lock_active == true`, `body { pointer-events: none }` is
///   cleared synchronously via `acquire_scroll_lock_with_options(lock_id, false)` while scroll
///   lock remains held until `scroll_lock_active` becomes `false` or the component drops.
pub fn use_modal_layer_with_scroll_lock(
    active: bool,
    scroll_lock_active: bool,
    config: ModalLayerConfig,
) -> ModalLayerHandle {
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

    let parent = use_hook(try_consume_context::<PortalTeleportReshieldContext>);
    let _reshield_ctx = use_context_provider(|| {
        let mut chain = parent
            .as_ref()
            .map(|ctx| (*ctx.0).clone())
            .unwrap_or_default();
        chain.push(handle);
        PortalTeleportReshieldContext(Rc::new(chain))
    });

    use_effect(use_reactive(
        (&active, &scroll_lock_active, &config),
        move |(is_active, is_scroll_lock_active, cur_cfg)| {
            let mut shield_slot = handle.shield_guard;
            let mut sl_slot = handle.scroll_lock_held;

            if !is_active {
                let old = shield_slot.try_write().ok().and_then(|mut w| w.take());
                drop(old);
            }

            // Acquire or release scroll lock BEFORE mutating external DOM shield attributes
            // so Web `getComputedStyle` + `documentElement.clientWidth` scrollbar measurement
            // runs on a clean layout tree without triggering a forced synchronous layout.
            if is_scroll_lock_active && cur_cfg.prevent_scroll && !cur_cfg.lock_id.is_empty() {
                acquire_scroll_lock_with_options(
                    &cur_cfg.lock_id,
                    is_active && cur_cfg.prevent_body_pointer_events,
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
                    let restore_delay = if is_active {
                        None
                    } else {
                        cur_cfg.restore_delay
                    };
                    release_scroll_lock(&cur_cfg.lock_id, restore_delay);
                }
            }

            if !is_active {
                return;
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

/// Configuration for [`use_focus_scope`], aliased directly to `monoxus-core`'s
/// [`OverlayFocusScopeConfig`].
pub type FocusScopeConfig = OverlayFocusScopeConfig;

/// Thin `Copy` DOM adapter over `monoxus-core`'s [`OverlayFocusScopeHandle`], adding DOM-specific
/// `Tab` / `Shift+Tab` keyboard trapping (`handle_tab_keydown`).
#[derive(Clone, Copy, PartialEq)]
pub struct FocusScopeHandle(OverlayFocusScopeHandle);

impl FocusScopeHandle {
    #[inline]
    pub fn is_alive(&self) -> bool {
        self.0.is_alive()
    }

    #[cfg(test)]
    pub(crate) fn opened_without_trigger_for_test(&self) -> bool {
        self.0.opened_without_trigger_for_test()
    }

    #[cfg(test)]
    pub(crate) fn pending_trigger_open_for_test(&self) -> bool {
        self.0.pending_trigger_open_for_test()
    }

    #[cfg(test)]
    pub(crate) fn close_gen_for_test(&self) -> u64 {
        self.0.close_gen_for_test()
    }

    #[inline]
    pub fn mark_trigger_open(&self) {
        self.0.mark_trigger_open();
    }

    #[inline]
    pub fn clear_trigger_open(&self) {
        self.0.clear_trigger_open();
    }

    #[inline]
    pub fn set_restore_target(&self, target_id: Option<String>) {
        self.0.set_restore_target(target_id);
    }

    #[inline]
    pub fn set_explicit_restore_target(&self, target_id: Option<String>) {
        self.0.set_explicit_restore_target(target_id);
    }

    #[inline]
    pub fn rename_container_id(&self, new_id: &str) {
        self.0.rename_container_id(new_id);
    }

    #[inline]
    pub fn set_open_focus_target_id(&self, target_id: Option<String>) {
        self.0.set_open_focus_target_id(target_id);
    }

    #[inline]
    pub fn apply_open_focus(&self) {
        self.0.apply_open_focus();
    }

    #[inline]
    pub fn apply_close_focus(&self, was_pointer_dismiss: bool) {
        let _ = self.0.apply_close_focus(was_pointer_dismiss);
    }

    #[inline]
    pub fn apply_close_focus_with_mode(&self, was_pointer_dismiss: bool, mode: FocusReturnMode) {
        let _ = self.0.apply_close_focus_with_mode(was_pointer_dismiss, mode);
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
        let Some(cfg) = self.0.config() else {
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

/// Shared zero-overhead DOM focus scope hook delegating to `monoxus-core`'s
/// [`use_overlay_focus_scope_with_host`] with [`dom_host()`].
pub fn use_focus_scope(
    active: bool,
    config: FocusScopeConfig,
    on_open_auto_focus: Option<EventHandler<OpenAutoFocusEvent>>,
    on_close_auto_focus: Option<EventHandler<CloseAutoFocusEvent>>,
) -> FocusScopeHandle {
    FocusScopeHandle(use_overlay_focus_scope_with_host(
        dom_host(),
        active,
        config,
        on_open_auto_focus,
        on_close_auto_focus,
    ))
}
