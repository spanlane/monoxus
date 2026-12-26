use std::collections::{BTreeMap, BTreeSet};
use std::ops::{Deref, DerefMut};

use dioxus::prelude::keyboard_types::Key;
use dioxus::prelude::*;
use ui_sdk::command::{
    CommandNavKey, CommandNavModifiers, CommandRegistry, CommandRelationships,
    CommandStateSnapshot, resolve_command_navigation, select_by_group, select_by_index,
    select_by_item, should_render_group, should_render_item,
};
use ui_sdk::kernel::{ChangeContext, ChangeReason, ChangeSource};

use crate::foundation::{
    keyboard::{NavKey, is_enter_key, is_ime_composing_key, translate_nav_key},
    state::{ChangeOutcome, ControllableSignal, sync_signal},
};

pub type CommandFilterCallback = Callback<(String, String, Vec<String>), f64>;

/// Host-specific side-effect adapter for [`CommandCoreContext`].
pub trait CommandHostAdapter {
    fn scroll_selected_into_view(
        &self,
        list_id: &str,
        viewport_id: &str,
        item_id: &str,
        heading_id: Option<&str>,
    );

    fn activate_link_item(&self, item_id: &str) -> bool;

    fn is_ime_composing(&self) -> bool {
        false
    }
}

/// No-op [`CommandHostAdapter`] for headless tests and SSR.
#[derive(Clone, Copy, Debug, Default)]
pub struct NoopCommandHost;

impl CommandHostAdapter for NoopCommandHost {
    fn scroll_selected_into_view(
        &self,
        _list_id: &str,
        _viewport_id: &str,
        _item_id: &str,
        _heading_id: Option<&str>,
    ) {
    }

    fn activate_link_item(&self, _item_id: &str) -> bool {
        false
    }
}

pub static NOOP_COMMAND_HOST: NoopCommandHost = NoopCommandHost;

/// Host-neutral signal/context bag for `Command` state, registry, and filtering.
///
/// Lane-specific `CommandContext` wrappers embed [`CommandCoreContext`] (which
/// derefs to `CommandStateBag`) and retain lane-native scroll/click/activation
/// behavior (`GAP-01`, `FM-A5`).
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
        let search = self.search.read();
        if search.is_empty() {
            return true;
        }
        let _rev = *self.filtered_rev.read();
        let score = self.registry.peek().item_score(value);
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
        let _rev = *self.filtered_rev.read();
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

/// Host-neutral reactive runtime for `Command`, delegating substrate-bound
/// scroll, link activation, and IME queries to [`CommandHostAdapter`].
#[derive(Clone, Copy)]
pub struct CommandCoreContext {
    pub bag: CommandStateBag,
    host: &'static dyn CommandHostAdapter,
}

impl Deref for CommandCoreContext {
    type Target = CommandStateBag;

    fn deref(&self) -> &Self::Target {
        &self.bag
    }
}

impl DerefMut for CommandCoreContext {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.bag
    }
}

impl CommandCoreContext {
    pub const fn new(bag: CommandStateBag, host: &'static dyn CommandHostAdapter) -> Self {
        Self { bag, host }
    }

    pub const fn with_noop_host(bag: CommandStateBag) -> Self {
        Self {
            bag,
            host: &NOOP_COMMAND_HOST,
        }
    }

    pub fn schedule_recompute_filtered(&mut self) {
        let already_pending = self
            .bag
            .pending_recompute
            .try_read()
            .map(|p| *p)
            .unwrap_or(true);
        if already_pending {
            return;
        }
        if let Ok(mut pending) = self.bag.pending_recompute.try_write() {
            *pending = true;
        } else {
            return;
        }
        if let Ok(mut rev) = self.bag.recompute_request_rev.try_write() {
            *rev = rev.wrapping_add(1);
        }
    }

    pub fn flush_pending_recompute(&mut self) {
        let is_pending = self
            .bag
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
        self.bag.recompute_filtered_registry();

        let search = self.bag.search.peek().clone();
        let should_filter = *self.bag.should_filter.peek();
        if force_select_first {
            let first = {
                let reg = self.bag.registry.peek();
                reg.first_valid_item(&search, should_filter)
                    .map(|it| it.value.clone())
                    .unwrap_or_default()
            };
            if *self.bag.value.peek() != first {
                self.set_value(first, true);
            }
        } else {
            self.ensure_valid_selection(true);
        }
        self.emit_state_change();
    }

    pub fn emit_state_change(&self) {
        self.bag.emit_state_change();
    }

    pub fn set_search(&mut self, next: String) {
        if *self.bag.search.peek() == next {
            return;
        }
        self.bag.search.set(next);
        self.recompute_filtered(true);
    }

    pub fn set_composing(&mut self, composing: bool) {
        self.bag.set_composing(composing);
    }

    pub fn set_link_item(&mut self, value: &str, is_link: bool) {
        self.bag.set_link_item(value, is_link);
    }

    pub fn set_value(&mut self, next: String, prevent_scroll: bool) {
        let _ = self.set_value_with_context(
            next,
            prevent_scroll,
            ChangeContext::new(ChangeReason::Selection, ChangeSource::Mouse),
        );
    }

    pub fn set_value_with_context(
        &mut self,
        next: String,
        prevent_scroll: bool,
        ctx: ChangeContext,
    ) -> ChangeOutcome {
        let outcome = self.bag.value_ctl.set_with_context(next.clone(), ctx);
        if outcome.is_accepted() {
            self.emit_state_change();
            if !prevent_scroll && !next.is_empty() {
                self.scroll_selected_into_view(&next);
            }
        }
        outcome
    }

    pub fn scroll_selected_into_view(&self, value: &str) {
        let search = self.bag.search.peek().clone();
        let should_filter = *self.bag.should_filter.peek();
        let list_id = self.bag.list_id.peek().clone();
        let viewport_id = self.bag.viewport_id.peek().clone();
        let (item_id, heading_id) = {
            let reg = self.bag.registry.peek();
            let item_id = reg.item_dom_id(value).map(str::to_owned);
            let heading_id = reg
                .first_in_group_heading_id(value, &search, should_filter)
                .map(str::to_owned);
            (item_id, heading_id)
        };
        if let Some(dom_id) = item_id {
            self.host.scroll_selected_into_view(
                &list_id,
                &viewport_id,
                &dom_id,
                heading_id.as_deref(),
            );
        }
    }

    pub fn ensure_valid_selection(&mut self, prevent_scroll: bool) {
        let current = self.bag.value.peek().clone();
        let search = self.bag.search.peek().clone();
        let should_filter = *self.bag.should_filter.peek();

        let is_current_valid = {
            let reg = self.bag.registry.peek();
            !current.is_empty()
                && reg
                    .valid_item_dom_id(&current, &search, should_filter)
                    .is_some()
        };

        if !is_current_valid {
            let first = {
                let reg = self.bag.registry.peek();
                reg.first_valid_item(&search, should_filter)
                    .map(|it| it.value.clone())
                    .unwrap_or_default()
            };
            if *self.bag.value.peek() != first {
                self.set_value(first, prevent_scroll);
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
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
            self.bag
                .select_handlers
                .write()
                .insert(normalized.to_string(), handler);
        } else if self.bag.select_handlers.peek().contains_key(normalized) {
            self.bag.select_handlers.write().remove(normalized);
        }

        let existing_matches = self
            .bag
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
            self.bag.registry.write().register_item(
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
        if let Ok(mut handlers) = self.bag.select_handlers.try_write() {
            handlers.remove(normalized);
        }
        if let Ok(mut links) = self.bag.link_items.try_write() {
            links.remove(normalized);
        }
        let removed = if let Ok(mut reg) = self.bag.registry.try_write() {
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
            .bag
            .registry
            .peek()
            .group_by_value(normalized)
            .is_some_and(|g| {
                g.dom_id == dom_id
                    && (heading_id.is_none() || g.heading_id == heading_id)
                    && g.force_mount == force_mount
            });
        if !existing_matches {
            self.bag.registry.write().register_group(
                normalized.to_string(),
                dom_id,
                heading_id,
                force_mount,
            );
            self.schedule_recompute_filtered();
        }
    }

    pub fn unregister_group(&mut self, value: &str) {
        let removed = if let Ok(mut reg) = self.bag.registry.try_write() {
            reg.unregister_group(value)
        } else {
            false
        };
        if removed {
            self.schedule_recompute_filtered();
        }
    }

    pub fn set_group_heading(&mut self, group_value: &str, heading_id: Option<String>) {
        let already_matches = self.bag.registry.try_peek().ok().is_some_and(|reg| {
            reg.group_by_value(group_value)
                .is_some_and(|g| g.heading_id == heading_id)
        });
        if !already_matches && let Ok(mut reg) = self.bag.registry.try_write() {
            reg.set_group_heading(group_value, heading_id);
        }
    }

    pub fn selected_item_dom_id(&self) -> Option<String> {
        let val = self.bag.value.read().clone();
        if val.is_empty() {
            return None;
        }
        let search = self.bag.search.read().clone();
        let should_filter = *self.bag.should_filter.read();
        let _ = *self.bag.filtered_rev.read();
        self.bag
            .registry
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
        self.bag
            .should_render_item_value(value, item_force_mount, group_force_mount)
    }

    pub fn should_render_group_value(&self, group_value: &str, group_force_mount: bool) -> bool {
        self.bag
            .should_render_group_value(group_value, group_force_mount)
    }

    pub fn item_visual_order(&self, value: &str) -> Option<usize> {
        let should_filter = *self.bag.should_filter.read();
        if !should_filter {
            return None;
        }
        let search = self.bag.search.read();
        if search.is_empty() {
            return None;
        }
        let _ = *self.bag.filtered_rev.read();
        self.bag
            .registry
            .peek()
            .item_visual_order(value, &search, should_filter)
    }

    pub fn group_visual_order(&self, group_value: &str) -> Option<usize> {
        let should_filter = *self.bag.should_filter.read();
        if !should_filter {
            return None;
        }
        let search = self.bag.search.read();
        if search.is_empty() {
            return None;
        }
        let _ = *self.bag.filtered_rev.read();
        self.bag
            .registry
            .peek()
            .group_visual_order(group_value, &search, should_filter)
    }

    pub fn valid_items(&self) -> Vec<String> {
        let search = self.bag.search.peek().clone();
        let should_filter = *self.bag.should_filter.peek();
        self.bag
            .registry
            .peek()
            .valid_items(&search, should_filter)
            .into_iter()
            .map(|it| it.value.clone())
            .collect()
    }

    pub fn select_index(&mut self, index: usize) {
        let search = self.bag.search.peek().clone();
        let should_filter = *self.bag.should_filter.peek();
        let target = {
            let reg = self.bag.registry.peek();
            select_by_index(&reg, &search, should_filter, index)
        };
        if let Some(next) = target {
            self.set_value(next, false);
        }
    }

    pub fn select_by_item(&mut self, delta: isize) {
        let search = self.bag.search.peek().clone();
        let should_filter = *self.bag.should_filter.peek();
        let current = self.bag.value.peek().clone();
        let loop_focus = *self.bag.loop_focus.peek();
        let target = {
            let reg = self.bag.registry.peek();
            select_by_item(&reg, &search, should_filter, &current, delta, loop_focus)
        };
        if let Some(next) = target {
            self.set_value(next, false);
        }
    }

    pub fn select_by_group(&mut self, delta: isize) {
        let search = self.bag.search.peek().clone();
        let should_filter = *self.bag.should_filter.peek();
        let current = self.bag.value.peek().clone();
        let loop_focus = *self.bag.loop_focus.peek();
        let target = {
            let reg = self.bag.registry.peek();
            select_by_group(&reg, &search, should_filter, &current, delta, loop_focus)
        };
        if let Some(next) = target {
            self.set_value(next, false);
        }
    }

    pub fn activate_selected(&self) -> bool {
        let current = self.bag.value.peek().clone();
        if current.is_empty() {
            return false;
        }
        let search = self.bag.search.peek().clone();
        let should_filter = *self.bag.should_filter.peek();
        let dom_id = {
            let reg = self.bag.registry.peek();
            reg.valid_item_dom_id(&current, &search, should_filter)
                .map(str::to_string)
        };
        let Some(dom_id) = dom_id else {
            return false;
        };
        if self.bag.link_items.peek().contains(&current) && self.host.activate_link_item(&dom_id) {
            return true;
        }
        if let Some(handler) = self.bag.select_handlers.peek().get(&current).copied() {
            handler.call(());
            return true;
        }
        true
    }

    pub fn handle_keydown(&mut self, evt: &KeyboardEvent) {
        // Unified IME composition guard across all navigation and activation keys.
        let ime_composing = is_ime_composing_key(evt)
            || *self.bag.is_composing.peek()
            || self.host.is_ime_composing();
        if ime_composing {
            return;
        }

        let nav_mods = command_nav_modifiers(evt.modifiers());
        let vim_bindings = *self.bag.vim_bindings.peek();
        let columns = *self.bag.columns.peek();
        let is_grid = columns.is_some_and(|c| c > 0);
        let event_key = evt.key();

        if is_enter_key(&event_key) {
            evt.prevent_default();
            self.activate_selected();
            return;
        }

        let Some(key) = translate_command_nav_key(&event_key, vim_bindings, nav_mods, is_grid)
        else {
            return;
        };

        evt.prevent_default();

        let search = self.bag.search.peek().clone();
        let should_filter = *self.bag.should_filter.peek();
        let current = self.bag.value.peek().clone();
        let loop_focus = *self.bag.loop_focus.peek();

        let target = {
            let reg = self.bag.registry.peek();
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

#[cfg(test)]
mod tests {
    use std::cell::RefCell;
    use std::collections::{BTreeMap, BTreeSet};
    use std::rc::Rc;

    use dioxus::prelude::keyboard_types::{Key, Modifiers, NamedKey};
    use dioxus::prelude::*;
    use ui_sdk::command::{CommandNavKey, CommandRegistry, CommandRelationships};
    use ui_sdk::foundation::shared::ScopeHandle;

    use crate::foundation::state::{ControllableConfig, use_controllable_signal_config_with_host};
    use crate::host::NOOP_HOST;

    use super::{
        CommandCoreContext, CommandHostAdapter, CommandStateBag, command_nav_modifiers,
        translate_command_nav_key,
    };

    type ScrollRecord = (String, String, String, Option<String>);

    thread_local! {
        static SCROLLED: RefCell<Vec<ScrollRecord>> = const { RefCell::new(Vec::new()) };
        static ACTIVATED_LINKS: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
    }

    struct RecordingCommandHost;

    impl CommandHostAdapter for RecordingCommandHost {
        fn scroll_selected_into_view(
            &self,
            list_id: &str,
            viewport_id: &str,
            item_id: &str,
            heading_id: Option<&str>,
        ) {
            SCROLLED.with(|s| {
                s.borrow_mut().push((
                    list_id.to_owned(),
                    viewport_id.to_owned(),
                    item_id.to_owned(),
                    heading_id.map(str::to_owned),
                ));
            });
        }

        fn activate_link_item(&self, item_id: &str) -> bool {
            ACTIVATED_LINKS.with(|l| l.borrow_mut().push(item_id.to_owned()));
            true
        }
    }

    static RECORDING_HOST: RecordingCommandHost = RecordingCommandHost;

    fn make_test_bag() -> CommandStateBag {
        let rels = CommandRelationships::new(ScopeHandle::root("cmd-test"));
        let value_ctl = use_controllable_signal_config_with_host(
            ControllableConfig::new(None, String::new())
                .with_component("Command")
                .with_prop("value"),
            NOOP_HOST,
        );
        CommandStateBag {
            relationships: use_signal(|| rels.clone()),
            registry: use_signal(CommandRegistry::new),
            filtered_rev: use_signal(|| 0u64),
            pending_recompute: use_hook(|| CopyValue::new(false)),
            recompute_request_rev: use_signal(|| 0u64),
            search: use_signal(String::new),
            value: value_ctl.signal(),
            value_ctl,
            on_state_change: use_hook(|| CopyValue::new(None)),
            should_filter: use_signal(|| true),
            filter: use_hook(|| CopyValue::new(None)),
            loop_focus: use_signal(|| true),
            vim_bindings: use_signal(|| true),
            disable_pointer_selection: use_signal(|| false),
            disable_initial_scroll: use_signal(|| false),
            columns: use_signal(|| None),
            label: use_signal(|| "Command".to_owned()),
            input_id: use_signal(|| "cmd-input".to_owned()),
            label_id: use_signal(|| "cmd-label".to_owned()),
            list_id: use_signal(|| "cmd-list".to_owned()),
            viewport_id: use_signal(|| "cmd-viewport".to_owned()),
            list_height: use_signal(|| None),
            settled: use_signal(|| true),
            is_composing: use_signal(|| false),
            has_scrolled_initially: use_signal(|| false),
            select_handlers: use_signal(BTreeMap::new),
            link_items: use_signal(BTreeSet::new),
        }
    }

    #[test]
    fn translate_command_nav_key_supports_arrows_grid_and_vim() {
        let ctrl = command_nav_modifiers(Modifiers::CONTROL);
        let none = command_nav_modifiers(Modifiers::empty());

        assert_eq!(
            translate_command_nav_key(&Key::Named(NamedKey::ArrowDown), true, none, false),
            Some(CommandNavKey::ArrowDown)
        );
        assert_eq!(
            translate_command_nav_key(&Key::Named(NamedKey::ArrowRight), true, none, false),
            None
        );
        assert_eq!(
            translate_command_nav_key(&Key::Named(NamedKey::ArrowRight), true, none, true),
            Some(CommandNavKey::ArrowRight)
        );
        assert_eq!(
            translate_command_nav_key(&Key::Character("j".into()), true, ctrl, false),
            Some(CommandNavKey::VimNext)
        );
        assert_eq!(
            translate_command_nav_key(&Key::Character("j".into()), false, ctrl, false),
            None
        );
        assert_eq!(
            translate_command_nav_key(&Key::Character("l".into()), true, ctrl, true),
            Some(CommandNavKey::VimRight)
        );
    }

    #[test]
    fn command_core_context_batches_recompute_selects_scrolls_and_activates() {
        SCROLLED.with(|s| s.borrow_mut().clear());
        ACTIVATED_LINKS.with(|l| l.borrow_mut().clear());
        let selected_count = Rc::new(RefCell::new(0usize));

        #[component]
        fn Harness(selected_count: Rc<RefCell<usize>>) -> Element {
            let bag = make_test_bag();
            let mut ctx = CommandCoreContext::new(bag, &RECORDING_HOST);
            let sc = Rc::clone(&selected_count);
            let on_select = EventHandler::new(move |()| {
                *sc.borrow_mut() += 1;
            });

            // Direct Deref field access works
            assert_eq!(ctx.input_id.peek().as_str(), "cmd-input");

            ctx.register_group(
                "Suggestions".into(),
                "g-sug".into(),
                Some("h-sug".into()),
                false,
            );
            ctx.register_item(
                "Calendar".into(),
                "item-cal".into(),
                Some("Suggestions".into()),
                false,
                false,
                vec![],
                Some(on_select),
            );
            ctx.register_item(
                "Docs".into(),
                "item-docs".into(),
                Some("Suggestions".into()),
                false,
                false,
                vec![],
                None,
            );
            ctx.set_link_item("Docs", true);

            // Batched recompute pending until flush
            assert!(*ctx.pending_recompute.read());
            assert_eq!(*ctx.recompute_request_rev.peek(), 1);
            ctx.flush_pending_recompute();
            assert!(!*ctx.pending_recompute.read());

            // Auto-selected first valid item
            assert_eq!(ctx.value.peek().as_str(), "Calendar");
            assert!(ctx.activate_selected());
            assert_eq!(*selected_count.borrow(), 1);

            // Navigate to next item -> triggers host scroll + link activation
            ctx.select_by_item(1);
            assert_eq!(ctx.value.peek().as_str(), "Docs");
            assert!(ctx.activate_selected());

            // Filter narrows visible items and re-selects
            ctx.set_search("cal".into());
            assert_eq!(ctx.valid_items(), vec!["Calendar".to_owned()]);
            assert_eq!(ctx.value.peek().as_str(), "Calendar");
            assert!(ctx.should_render_item_value("Calendar", false, false));
            assert!(!ctx.should_render_item_value("Docs", false, false));

            // Unregister removes item and schedules recompute
            ctx.unregister_item("Calendar");
            ctx.flush_pending_recompute();
            assert!(ctx.valid_items().is_empty());

            rsx! { div {} }
        }

        let mut dom = VirtualDom::new_with_props(
            Harness,
            HarnessProps {
                selected_count: Rc::clone(&selected_count),
            },
        );
        dom.rebuild_in_place();

        SCROLLED.with(|s| {
            let calls = s.borrow();
            assert_eq!(calls.len(), 1);
            assert_eq!(calls[0].0, "cmd-list");
            assert_eq!(calls[0].1, "cmd-viewport");
            assert_eq!(calls[0].2, "item-docs");
        });
        ACTIVATED_LINKS.with(|l| {
            assert_eq!(l.borrow().as_slice(), &["item-docs"]);
        });
    }
}
