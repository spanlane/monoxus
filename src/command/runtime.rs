use std::collections::{BTreeMap, BTreeSet};

use dioxus::prelude::keyboard_types::Key;
use dioxus::prelude::*;
use ui_sdk::kernel::{ChangeContext, ChangeReason, ChangeSource};

use crate::foundation::{
    browser::{click_element_by_id, scroll_element_into_view_nearest},
    keyboard::{NavKey, is_enter_key, is_ime_composing_key, translate_nav_key},
    state::{ChangeOutcome, ControllableSignal, sync_signal},
};

use super::{
    relationships::CommandRelationships,
    state::{
        CommandRegistry, resolve_command_navigation, select_by_group, select_by_index,
        select_by_item, should_render_group, should_render_item,
    },
    types::{CommandNavKey, CommandNavModifiers, CommandStateSnapshot},
};

pub type CommandFilterCallback = Callback<(String, String, Vec<String>), f64>;

#[derive(Clone, Copy)]
pub struct CommandContext {
    pub relationships: Signal<CommandRelationships>,
    pub registry: Signal<CommandRegistry>,
    pub filtered_rev: Signal<u64>,
    pub(crate) pending_recompute: CopyValue<bool>,
    pub(crate) recompute_request_rev: Signal<u64>,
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

impl CommandContext {
    pub(crate) fn schedule_recompute_filtered(&mut self) {
        let already_pending = self
            .pending_recompute
            .try_read()
            .map(|p| *p)
            .unwrap_or(true);
        if already_pending {
            return;
        }
        if let Ok(mut pending) = self.pending_recompute.try_write() {
            *pending = true;
        } else {
            return;
        }
        if let Ok(mut rev) = self.recompute_request_rev.try_write() {
            *rev = rev.wrapping_add(1);
        }
    }

    pub(crate) fn flush_pending_recompute(&mut self) {
        let is_pending = self
            .pending_recompute
            .try_read()
            .map(|p| *p)
            .unwrap_or(false);
        if !is_pending {
            return;
        }
        self.recompute_filtered(false);
    }

    pub fn recompute_filtered(&mut self, force_select_first: bool) {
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

        if force_select_first {
            let first = {
                let reg = self.registry.peek();
                reg.first_valid_item(&search, should_filter)
                    .map(|it| it.value.clone())
                    .unwrap_or_default()
            };
            if *self.value.peek() != first {
                self.set_value(first, true);
            }
        } else {
            self.ensure_valid_selection(true);
        }
        self.emit_state_change();
    }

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

    pub fn set_search(&mut self, next: String) {
        if *self.search.peek() == next {
            return;
        }
        self.search.set(next);
        self.recompute_filtered(true);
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

    pub fn set_value(&mut self, next: String, prevent_scroll: bool) {
        let _ = self.set_value_with_context(
            next,
            prevent_scroll,
            ChangeContext::new(ChangeReason::Selection, ChangeSource::Mouse),
        );
    }

    pub(crate) fn set_value_with_context(
        &mut self,
        next: String,
        prevent_scroll: bool,
        ctx: ChangeContext,
    ) -> ChangeOutcome {
        let outcome = self.value_ctl.set_with_context(next.clone(), ctx);
        if outcome.is_accepted() {
            self.emit_state_change();
            if !prevent_scroll && !next.is_empty() {
                self.scroll_selected_into_view(&next);
            }
        }
        outcome
    }

    pub(crate) fn scroll_selected_into_view(&self, value: &str) {
        let search = self.search.peek().clone();
        let should_filter = *self.should_filter.peek();
        let reg = self.registry.peek();
        if let Some(heading_id) = reg.first_in_group_heading_id(value, &search, should_filter) {
            scroll_element_into_view_nearest(heading_id);
        }
        if let Some(dom_id) = reg.item_dom_id(value) {
            scroll_element_into_view_nearest(dom_id);
        }
    }

    pub fn ensure_valid_selection(&mut self, prevent_scroll: bool) {
        let current = self.value.peek().clone();
        let search = self.search.peek().clone();
        let should_filter = *self.should_filter.peek();

        let is_current_valid = {
            let reg = self.registry.peek();
            !current.is_empty()
                && reg
                    .valid_item_dom_id(&current, &search, should_filter)
                    .is_some()
        };

        if !is_current_valid {
            let first = {
                let reg = self.registry.peek();
                reg.first_valid_item(&search, should_filter)
                    .map(|it| it.value.clone())
                    .unwrap_or_default()
            };
            if *self.value.peek() != first {
                self.set_value(first, prevent_scroll);
            }
        }
    }

    pub fn register_item(
        &mut self,
        value: String,
        dom_id: String,
        group_value: Option<String>,
        disabled: bool,
        force_mount: bool,
        keywords: Vec<String>,
        on_select: Option<EventHandler<()>>,
    ) {
        let normalized = value.trim();
        if normalized.is_empty() {
            return;
        }
        if let Some(handler) = on_select {
            self.select_handlers
                .write()
                .insert(normalized.to_string(), handler);
        } else if self.select_handlers.peek().contains_key(normalized) {
            self.select_handlers.write().remove(normalized);
        }

        let existing_matches = self
            .registry
            .peek()
            .item_by_value(normalized)
            .is_some_and(|it| {
                it.dom_id == dom_id
                    && it.group_value == group_value
                    && it.disabled == disabled
                    && it.force_mount == force_mount
                    && it
                        .keywords
                        .iter()
                        .map(String::as_str)
                        .eq(keywords.iter().map(|k| k.trim()).filter(|k| !k.is_empty()))
            });

        if !existing_matches {
            self.registry.write().register_item(
                normalized.to_string(),
                dom_id,
                group_value,
                disabled,
                force_mount,
                keywords,
            );
            self.schedule_recompute_filtered();
        }
    }

    pub fn unregister_item(&mut self, value: &str) {
        let normalized = value.trim();
        if normalized.is_empty() {
            return;
        }
        if let Ok(mut handlers) = self.select_handlers.try_write() {
            handlers.remove(normalized);
        }
        if let Ok(mut links) = self.link_items.try_write() {
            links.remove(normalized);
        }
        let removed = if let Ok(mut reg) = self.registry.try_write() {
            reg.unregister_item(normalized)
        } else {
            false
        };
        if removed {
            self.schedule_recompute_filtered();
        }
    }

    pub fn register_group(
        &mut self,
        value: String,
        dom_id: String,
        heading_id: Option<String>,
        force_mount: bool,
    ) {
        let normalized = value.trim();
        if normalized.is_empty() {
            return;
        }
        let existing_matches = self
            .registry
            .peek()
            .group_by_value(normalized)
            .is_some_and(|g| {
                g.dom_id == dom_id
                    && (heading_id.is_none() || g.heading_id == heading_id)
                    && g.force_mount == force_mount
            });
        if !existing_matches {
            self.registry.write().register_group(
                normalized.to_string(),
                dom_id,
                heading_id,
                force_mount,
            );
            self.schedule_recompute_filtered();
        }
    }

    pub fn unregister_group(&mut self, value: &str) {
        let removed = if let Ok(mut reg) = self.registry.try_write() {
            reg.unregister_group(value)
        } else {
            false
        };
        if removed {
            self.schedule_recompute_filtered();
        }
    }

    pub fn set_group_heading(&mut self, group_value: &str, heading_id: Option<String>) {
        let already_matches = self.registry.try_peek().ok().is_some_and(|reg| {
            reg.group_by_value(group_value)
                .is_some_and(|g| g.heading_id == heading_id)
        });
        if !already_matches && let Ok(mut reg) = self.registry.try_write() {
            reg.set_group_heading(group_value, heading_id);
        }
    }

    pub fn selected_item_dom_id(&self) -> Option<String> {
        let val = self.value.read().clone();
        if val.is_empty() {
            return None;
        }
        let search = self.search.read().clone();
        let should_filter = *self.should_filter.read();
        let _ = *self.filtered_rev.read();
        self.registry
            .peek()
            .visible_item_dom_id(&val, &search, should_filter)
            .map(str::to_string)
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
        let search = self.search.read();
        if search.is_empty() {
            return true;
        }
        let _ = *self.filtered_rev.read();
        let reg = self.registry.peek();
        let score = reg.item_score(value);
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
        let search = self.search.read();
        if search.is_empty() {
            return true;
        }
        let _ = *self.filtered_rev.read();
        let reg = self.registry.peek();
        let visible = reg.is_group_visible(group_value);
        should_render_group(group_force_mount, should_filter, &search, visible)
    }

    pub fn item_visual_order(&self, value: &str) -> Option<usize> {
        let should_filter = *self.should_filter.read();
        if !should_filter {
            return None;
        }
        let search = self.search.read();
        if search.is_empty() {
            return None;
        }
        let _ = *self.filtered_rev.read();
        self.registry
            .peek()
            .item_visual_order(value, &search, should_filter)
    }

    pub fn group_visual_order(&self, group_value: &str) -> Option<usize> {
        let should_filter = *self.should_filter.read();
        if !should_filter {
            return None;
        }
        let search = self.search.read();
        if search.is_empty() {
            return None;
        }
        let _ = *self.filtered_rev.read();
        self.registry
            .peek()
            .group_visual_order(group_value, &search, should_filter)
    }

    pub fn valid_items(&self) -> Vec<String> {
        let search = self.search.peek().clone();
        let should_filter = *self.should_filter.peek();
        self.registry
            .peek()
            .valid_items(&search, should_filter)
            .into_iter()
            .map(|it| it.value.clone())
            .collect()
    }

    pub fn select_index(&mut self, index: usize) {
        let search = self.search.peek().clone();
        let should_filter = *self.should_filter.peek();
        let target = {
            let reg = self.registry.peek();
            select_by_index(&reg, &search, should_filter, index)
        };
        if let Some(next) = target {
            self.set_value(next, false);
        }
    }

    pub fn select_by_item(&mut self, delta: isize) {
        let search = self.search.peek().clone();
        let should_filter = *self.should_filter.peek();
        let current = self.value.peek().clone();
        let loop_focus = *self.loop_focus.peek();
        let target = {
            let reg = self.registry.peek();
            select_by_item(&reg, &search, should_filter, &current, delta, loop_focus)
        };
        if let Some(next) = target {
            self.set_value(next, false);
        }
    }

    pub fn select_by_group(&mut self, delta: isize) {
        let search = self.search.peek().clone();
        let should_filter = *self.should_filter.peek();
        let current = self.value.peek().clone();
        let loop_focus = *self.loop_focus.peek();
        let target = {
            let reg = self.registry.peek();
            select_by_group(&reg, &search, should_filter, &current, delta, loop_focus)
        };
        if let Some(next) = target {
            self.set_value(next, false);
        }
    }

    pub fn activate_selected(&self) -> bool {
        let current = self.value.peek().clone();
        if current.is_empty() {
            return false;
        }
        let search = self.search.peek().clone();
        let should_filter = *self.should_filter.peek();
        let dom_id = {
            let reg = self.registry.peek();
            reg.valid_item_dom_id(&current, &search, should_filter)
                .map(str::to_string)
        };
        let Some(dom_id) = dom_id else {
            return false;
        };
        if self.link_items.peek().contains(&current) && click_element_by_id(&dom_id) {
            return true;
        }
        if let Some(handler) = self.select_handlers.peek().get(&current).copied() {
            handler.call(());
            return true;
        }
        true
    }

    pub fn handle_keydown(&mut self, evt: &KeyboardEvent) {
        let mods = evt.modifiers();
        let nav_mods = CommandNavModifiers::new(mods.meta(), mods.alt(), mods.ctrl());
        let vim_bindings = *self.vim_bindings.peek();
        let columns = *self.columns.peek();
        let is_grid = columns.is_some_and(|c| c > 0);
        let event_key = evt.key();

        if is_enter_key(&event_key) {
            if !is_ime_composing_key(evt) && !*self.is_composing.peek() {
                evt.prevent_default();
                self.activate_selected();
            }
            return;
        }

        let nav_key = match translate_nav_key(&event_key) {
            Some(NavKey::ArrowDown) => Some(CommandNavKey::ArrowDown),
            Some(NavKey::ArrowUp) => Some(CommandNavKey::ArrowUp),
            Some(NavKey::ArrowRight) if is_grid => Some(CommandNavKey::ArrowRight),
            Some(NavKey::ArrowLeft) if is_grid => Some(CommandNavKey::ArrowLeft),
            Some(NavKey::Home) => Some(CommandNavKey::Home),
            Some(NavKey::End) => Some(CommandNavKey::End),
            _ => match event_key {
                Key::Character(ref ch) if vim_bindings && nav_mods.ctrl => match ch.as_str() {
                    "n" | "N" | "j" | "J" => Some(CommandNavKey::VimNext),
                    "p" | "P" | "k" | "K" => Some(CommandNavKey::VimPrev),
                    "l" | "L" if is_grid => Some(CommandNavKey::VimRight),
                    "h" | "H" if is_grid => Some(CommandNavKey::VimLeft),
                    _ => None,
                },
                _ => None,
            },
        };

        let Some(key) = nav_key else {
            return;
        };

        evt.prevent_default();

        let search = self.search.peek().clone();
        let should_filter = *self.should_filter.peek();
        let current = self.value.peek().clone();
        let loop_focus = *self.loop_focus.peek();

        let target = {
            let reg = self.registry.peek();
            resolve_command_navigation(
                &reg,
                &search,
                should_filter,
                &current,
                key,
                nav_mods,
                columns,
                loop_focus,
                vim_bindings,
            )
        };

        if let Some(next) = target {
            self.set_value(next, false);
        }
    }
}
