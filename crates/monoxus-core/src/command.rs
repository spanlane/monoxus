use std::collections::{BTreeMap, BTreeSet};

use dioxus::prelude::keyboard_types::Key;
use dioxus::prelude::*;
use ui_sdk::command::{
    CommandNavKey, CommandNavModifiers, CommandRegistry, CommandRelationships,
    CommandStateSnapshot, should_render_group, should_render_item,
};

use crate::foundation::{
    keyboard::{NavKey, translate_nav_key},
    state::{ControllableSignal, sync_signal},
};

pub type CommandFilterCallback = Callback<(String, String, Vec<String>), f64>;

/// Host-neutral signal/context bag for `Command` state, registry, and filtering.
///
/// Lane-specific `CommandContext` wrappers embed this bag and retain lane-native
/// scroll/click/activation behavior (`GAP-01`, `FM-A5`).
#[derive(Clone, Copy)]
pub struct CommandStateBag {
    pub relationships: Signal<CommandRelationships>,
    pub registry: Signal<CommandRegistry>,
    pub filtered_rev: Signal<u64>,
    pub pending_recompute: CopyValue<bool>,
    pub recompute_request_rev: Signal<u64>,
    pub search: Signal<String>,
    pub value: Signal<String>,
    pub value_ctl: ControllableSignal<String>,
    pub on_state_change: CopyValue<Option<EventHandler<CommandStateSnapshot>>>,
    pub should_filter: Signal<bool>,
    pub filter: CopyValue<Option<CommandFilterCallback>>,
    pub loop_focus: Signal<bool>,
    pub vim_bindings: Signal<bool>,
    pub disable_pointer_selection: Signal<bool>,
    pub disable_initial_scroll: Signal<bool>,
    pub columns: Signal<Option<usize>>,
    pub label: Signal<String>,
    pub input_id: Signal<String>,
    pub label_id: Signal<String>,
    pub list_id: Signal<String>,
    pub viewport_id: Signal<String>,
    pub list_height: Signal<Option<f64>>,
    pub settled: Signal<bool>,
    pub is_composing: Signal<bool>,
    pub has_scrolled_initially: Signal<bool>,
    pub select_handlers: Signal<BTreeMap<String, EventHandler<()>>>,
    pub link_items: Signal<BTreeSet<String>>,
}

#[derive(Clone, Copy)]
pub struct CommandGroupContext {
    pub value: Signal<String>,
    pub group_id: Signal<String>,
    pub heading_id: Signal<Option<String>>,
    pub force_mount: Signal<bool>,
}

/// Translates Dioxus `keyboard_types::Key` into host-neutral [`CommandNavKey`].
pub fn translate_command_nav_key(
    key: &Key,
    vim_bindings: bool,
    nav_mods: CommandNavModifiers,
    is_grid: bool,
) -> Option<CommandNavKey> {
    match translate_nav_key(key) {
        Some(NavKey::ArrowDown) => Some(CommandNavKey::ArrowDown),
        Some(NavKey::ArrowUp) => Some(CommandNavKey::ArrowUp),
        Some(NavKey::ArrowRight) if is_grid => Some(CommandNavKey::ArrowRight),
        Some(NavKey::ArrowLeft) if is_grid => Some(CommandNavKey::ArrowLeft),
        Some(NavKey::Home) => Some(CommandNavKey::Home),
        Some(NavKey::End) => Some(CommandNavKey::End),
        _ => match key {
            Key::Character(ch) if vim_bindings && nav_mods.ctrl => match ch.as_str() {
                "n" | "N" | "j" | "J" => Some(CommandNavKey::VimNext),
                "p" | "P" | "k" | "K" => Some(CommandNavKey::VimPrev),
                "l" | "L" if is_grid => Some(CommandNavKey::VimRight),
                "h" | "H" if is_grid => Some(CommandNavKey::VimLeft),
                _ => None,
            },
            _ => None,
        },
    }
}

/// Converts Dioxus `Modifiers` into host-neutral [`CommandNavModifiers`].
pub fn command_nav_modifiers(
    mods: dioxus::prelude::keyboard_types::Modifiers,
) -> CommandNavModifiers {
    CommandNavModifiers::new(mods.meta(), mods.alt(), mods.ctrl())
}

impl CommandStateBag {
    pub fn emit_state_change(&self) {
        if let Some(handler) = self.on_state_change.try_read().ok().and_then(|s| *s) {
            let snapshot = CommandStateSnapshot {
                search: self.search.peek().clone(),
                value: self.value.peek().clone(),
                filtered: self.registry.peek().filtered().clone(),
            };
            handler.call(snapshot);
        }
    }

    pub fn set_composing(&mut self, composing: bool) {
        sync_signal(&mut self.is_composing, composing);
    }

    pub fn set_link_item(&mut self, value: &str, is_link: bool) {
        let normalized = value.trim();
        if normalized.is_empty() {
            return;
        }
        let already_set = self.link_items.peek().contains(normalized);
        if is_link && !already_set {
            self.link_items.write().insert(normalized.to_string());
        } else if !is_link && already_set {
            self.link_items.write().remove(normalized);
        }
    }

    pub fn recompute_filtered_registry(&mut self) {
        let _ = self.pending_recompute.try_write().map(|mut p| *p = false);
        let search = self.search.peek().clone();
        let should_filter = *self.should_filter.peek();
        let custom_filter = self.filter.try_read().ok().and_then(|f| *f);

        if let Ok(mut reg) = self.registry.try_write() {
            if let Some(cb) = custom_filter {
                reg.recompute_filtered(&search, should_filter, |val, q, kws| {
                    cb.call((val.to_string(), q.to_string(), kws.to_vec()))
                });
            } else {
                reg.recompute_filtered_default(&search, should_filter);
            }
        }
        if let Ok(mut rev) = self.filtered_rev.try_write() {
            *rev = rev.wrapping_add(1);
        }
    }

    pub fn should_render_item_value(
        &self,
        value: &str,
        item_force_mount: bool,
        group_force_mount: bool,
    ) -> bool {
        if item_force_mount || group_force_mount {
            return true;
        }
        let should_filter = *self.should_filter.read();
        if !should_filter {
            return true;
        }
        let _rev = (self.filtered_rev)();
        let search = self.search.read();
        let score = self.registry.read().item_score(value);
        should_render_item(
            item_force_mount,
            group_force_mount,
            should_filter,
            &search,
            score,
        )
    }

    pub fn should_render_group_value(&self, group_value: &str, group_force_mount: bool) -> bool {
        if group_force_mount {
            return true;
        }
        let should_filter = *self.should_filter.read();
        if !should_filter {
            return true;
        }
        let _rev = (self.filtered_rev)();
        let search = self.search.read();
        let visible = self.registry.peek().is_group_visible(group_value);
        should_render_group(group_force_mount, should_filter, &search, visible)
    }

    pub fn active_item_dom_id(&self) -> Option<String> {
        let current = self.value.read().clone();
        if current.is_empty() {
            return None;
        }
        let reg = self.registry.read();
        reg.item_dom_id(&current).map(str::to_owned)
    }
}
