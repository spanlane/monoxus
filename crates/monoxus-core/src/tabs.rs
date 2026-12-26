use std::rc::Rc;

use dioxus::prelude::*;
use ui_sdk::kernel::{ChangeContext, ChangeReason, ChangeSource};
pub use ui_sdk::tabs::{
    Tabs, TabsActivationDirection, TabsActivationMode, TabsContentAttributes,
    TabsIndicatorAttributes, TabsIndicatorMetrics, TabsListAttributes, TabsRootAttributes,
    TabsTriggerAttributes, compute_tabs_activation_direction, resolve_tabs_activation_mode,
};

use crate::foundation::{
    roving_focus::{RovingFocusRuntime, RovingItemMeta, RovingModifiers},
    state::{ChangeOutcome, ControllableSignal, sync_signal},
};
use crate::host::{FocusRequest, HostHandle, NOOP_HOST, use_monoxus_host_or};

type TabsValueChangeHandler = Rc<dyn Fn(String)>;

#[derive(Clone, PartialEq)]
pub struct TabsRuntimeState {
    pub active_value: Signal<String>,
    pub roving: RovingFocusRuntime,
    pub content_ids: Signal<Vec<(String, String)>>,
    pub mounted_content_ids: Signal<Vec<String>>,
    pub activation_direction: Signal<TabsActivationDirection>,
    pub list_dom_id: Signal<String>,
    pub panel_order: Signal<Vec<String>>,
    pub activate_on_focus: Signal<Option<bool>>,
    pub root_activation_mode: Signal<Option<TabsActivationMode>>,
    pub indicator_revision: Signal<u64>,
}

#[derive(Clone, PartialEq)]
pub struct TabsRuntime {
    tabs: Signal<Tabs>,
    value_ctl: Option<ControllableSignal<String>>,
    on_value_change: CopyValue<Option<TabsValueChangeHandler>>,
    last_direction_transition: CopyValue<Option<(String, String)>>,
    state: TabsRuntimeState,
    host: HostHandle,
}

pub fn use_tabs_runtime_with_host<F>(
    tabs: Tabs,
    on_value_change: Option<F>,
    host: HostHandle,
) -> TabsRuntime
where
    F: Fn(String) + 'static,
{
    let synced_value_change: Option<TabsValueChangeHandler> =
        on_value_change.map(|f| Rc::new(f) as TabsValueChangeHandler);
    let mut on_value_change_slot: CopyValue<Option<TabsValueChangeHandler>> =
        use_hook(|| CopyValue::new(None));
    on_value_change_slot.set(synced_value_change);

    let incoming_active = tabs.active_value().to_owned();
    let incoming_tab_stop =
        (!tabs.current_tab_stop().is_empty()).then(|| tabs.current_tab_stop().to_owned());

    let roving_cfg = tabs.roving_config().with_enabled(!tabs.is_disabled());
    let roving = RovingFocusRuntime::new_with_host(
        roving_cfg,
        incoming_tab_stop.clone(),
        tabs.relationships().root_id(),
        host,
    );
    let mut synced_cfg = *roving.config.peek();
    synced_cfg.orientation = roving_cfg.orientation;
    synced_cfg.dir = roving_cfg.dir;
    synced_cfg.enabled = !tabs.is_disabled();
    roving.set_config(synced_cfg);
    roving.set_root_dom_id(tabs.relationships().root_id());

    let initial_list_id = tabs.relationships().list_id().to_owned();
    let initial_mode = Some(tabs.activation_mode());
    let state = TabsRuntimeState {
        active_value: use_signal(|| incoming_active.clone()),
        roving,
        content_ids: use_signal(Vec::new),
        mounted_content_ids: use_signal(Vec::new),
        activation_direction: use_signal(|| TabsActivationDirection::None),
        list_dom_id: use_signal(|| initial_list_id),
        panel_order: use_signal(Vec::new),
        activate_on_focus: use_signal(|| None),
        root_activation_mode: use_signal(|| initial_mode),
        indicator_revision: use_signal(|| 0_u64),
    };
    let last_direction_transition = use_hook(|| CopyValue::new(Option::<(String, String)>::None));

    let mut tabs_sig = use_signal(|| tabs.clone());
    sync_signal(&mut tabs_sig, tabs);

    let rt = TabsRuntime {
        tabs: tabs_sig,
        value_ctl: None,
        on_value_change: on_value_change_slot,
        last_direction_transition,
        state,
        host,
    };

    let mut prev_incoming_active = use_hook(|| CopyValue::new(incoming_active.clone()));
    if let Ok(prev) = prev_incoming_active.try_read().map(|p| p.clone())
        && prev != incoming_active
    {
        prev_incoming_active.set(incoming_active.clone());
        let already_computed = rt
            .last_direction_transition
            .try_read()
            .is_ok_and(|g| g.as_ref().is_some_and(|(a, b)| a == &prev && b == &incoming_active));
        if !already_computed {
            rt.update_activation_direction(&prev, &incoming_active);
        }
        let mut active = rt.state.active_value;
        sync_signal(&mut active, incoming_active);
        if incoming_tab_stop.is_some() {
            rt.state.roving.set_current_tab_stop(incoming_tab_stop);
        }
    }

    rt
}

pub fn use_tabs_runtime<F>(tabs: Tabs, on_value_change: Option<F>) -> TabsRuntime
where
    F: Fn(String) + 'static,
{
    let host = use_monoxus_host_or(NOOP_HOST);
    use_tabs_runtime_with_host(tabs, on_value_change, host)
}

pub fn use_tabs_runtime_controllable_with_host(
    tabs: Tabs,
    root_dom_id: String,
    value_ctl: ControllableSignal<String>,
    host: HostHandle,
) -> TabsRuntime {
    let on_value_change_slot: CopyValue<Option<TabsValueChangeHandler>> =
        use_hook(|| CopyValue::new(None));

    let incoming_active = tabs.active_value().to_owned();
    let incoming_tab_stop =
        (!tabs.current_tab_stop().is_empty()).then(|| tabs.current_tab_stop().to_owned());

    let roving_cfg = tabs.roving_config().with_enabled(!tabs.is_disabled());
    let roving = RovingFocusRuntime::new_with_host(
        roving_cfg,
        incoming_tab_stop.clone(),
        root_dom_id.clone(),
        host,
    );
    let mut synced_cfg = *roving.config.peek();
    synced_cfg.orientation = roving_cfg.orientation;
    synced_cfg.dir = roving_cfg.dir;
    synced_cfg.enabled = !tabs.is_disabled();
    roving.set_config(synced_cfg);
    roving.set_root_dom_id(root_dom_id);

    let initial_list_id = tabs.relationships().list_id().to_owned();
    let initial_mode = Some(tabs.activation_mode());
    let state = TabsRuntimeState {
        active_value: value_ctl.signal(),
        roving,
        content_ids: use_signal(Vec::new),
        mounted_content_ids: use_signal(Vec::new),
        activation_direction: use_signal(|| TabsActivationDirection::None),
        list_dom_id: use_signal(|| initial_list_id),
        panel_order: use_signal(Vec::new),
        activate_on_focus: use_signal(|| None),
        root_activation_mode: use_signal(|| initial_mode),
        indicator_revision: use_signal(|| 0_u64),
    };
    let last_direction_transition = use_hook(|| CopyValue::new(Option::<(String, String)>::None));

    let mut tabs_sig = use_signal(|| tabs.clone());
    sync_signal(&mut tabs_sig, tabs);

    let rt = TabsRuntime {
        tabs: tabs_sig,
        value_ctl: Some(value_ctl),
        on_value_change: on_value_change_slot,
        last_direction_transition,
        state,
        host,
    };

    let mut prev_incoming_active = use_hook(|| CopyValue::new(incoming_active.clone()));
    if let Ok(prev) = prev_incoming_active.try_read().map(|p| p.clone())
        && prev != incoming_active
    {
        prev_incoming_active.set(incoming_active.clone());
        let already_computed = rt
            .last_direction_transition
            .try_read()
            .is_ok_and(|g| g.as_ref().is_some_and(|(a, b)| a == &prev && b == &incoming_active));
        if !already_computed {
            rt.update_activation_direction(&prev, &incoming_active);
        }
        if incoming_tab_stop.is_some() {
            rt.state.roving.set_current_tab_stop(incoming_tab_stop);
        }
    }

    rt
}

impl TabsRuntime {
    pub fn roving(&self) -> RovingFocusRuntime {
        self.state.roving
    }

    pub fn tabs(&self) -> Tabs {
        let mut updated = self.tabs.read().clone();
        updated.select_tab(self.state.active_value.read().clone());
        updated.set_tab_stop(self.current_tab_stop());
        let loop_focus = self.state.roving.config.read().loop_focus;
        updated
            .with_loop_focus(loop_focus)
            .with_activation_mode(self.effective_activation_mode())
            .with_activation_direction(self.activation_direction())
    }

    pub fn set_loop_focus(&self, loop_focus: bool) {
        if self.state.roving.config.peek().loop_focus != loop_focus {
            self.state.roving.set_loop_focus(loop_focus);
        }
    }

    pub fn set_root_activation_mode(&self, mode: Option<TabsActivationMode>) {
        if self
            .state
            .root_activation_mode
            .try_peek()
            .is_ok_and(|cur| *cur != mode)
        {
            let mut sig = self.state.root_activation_mode;
            let _ = sig.try_write().map(|mut w| *w = mode);
        }
    }

    pub fn set_activate_on_focus(&self, activate_on_focus: Option<bool>) {
        if self
            .state
            .activate_on_focus
            .try_peek()
            .is_ok_and(|cur| *cur != activate_on_focus)
        {
            let mut sig = self.state.activate_on_focus;
            let _ = sig.try_write().map(|mut w| *w = activate_on_focus);
        }
    }

    pub fn effective_activation_mode(&self) -> TabsActivationMode {
        resolve_tabs_activation_mode(
            *self.state.activate_on_focus.read(),
            *self.state.root_activation_mode.read(),
        )
    }

    pub fn effective_activation_mode_peek(&self) -> TabsActivationMode {
        resolve_tabs_activation_mode(
            self.state
                .activate_on_focus
                .try_peek()
                .map(|v| *v)
                .unwrap_or(None),
            self.state
                .root_activation_mode
                .try_peek()
                .map(|v| *v)
                .unwrap_or(None),
        )
    }

    pub fn activation_direction(&self) -> TabsActivationDirection {
        *self.state.activation_direction.read()
    }

    pub fn set_list_dom_id(&self, id: &str) {
        if self
            .state
            .list_dom_id
            .try_peek()
            .is_ok_and(|cur| cur.as_str() != id)
        {
            let mut sig = self.state.list_dom_id;
            let _ = sig.try_write().map(|mut w| *w = id.to_string());
        }
    }

    pub fn list_dom_id(&self) -> String {
        self.state.list_dom_id.read().clone()
    }

    pub fn list_dom_id_peek(&self) -> String {
        self.state
            .list_dom_id
            .try_peek()
            .map(|v| v.clone())
            .unwrap_or_default()
    }

    pub fn indicator_revision(&self) -> u64 {
        *self.state.indicator_revision.read()
    }

    pub fn bump_indicator_revision(&self) {
        let mut sig = self.state.indicator_revision;
        let _ = sig.try_write().map(|mut w| *w = w.wrapping_add(1));
    }

    pub fn register_panel_order(&self, value: &str) -> usize {
        if let Ok(list) = self.state.panel_order.try_peek()
            && let Some(pos) = list.iter().position(|v| v == value)
        {
            return pos;
        }
        let mut sig = self.state.panel_order;
        if let Ok(mut list) = sig.try_write() {
            if let Some(pos) = list.iter().position(|v| v == value) {
                return pos;
            }
            list.push(value.to_string());
            return list.len() - 1;
        }
        0
    }

    pub fn unregister_panel_order(&self, value: &str) {
        if !self
            .state
            .panel_order
            .try_peek()
            .is_ok_and(|list| list.iter().any(|v| v == value))
        {
            return;
        }
        let mut sig = self.state.panel_order;
        if let Ok(mut list) = sig.try_write() {
            list.retain(|v| v != value);
        }
    }

    pub fn panel_index(&self, value: &str) -> Option<usize> {
        self.state
            .panel_order
            .read()
            .iter()
            .position(|v| v == value)
    }

    pub fn update_activation_direction(&self, prev: &str, next: &str) {
        self.update_activation_direction_with_edges(prev, next, None, None);
    }

    pub fn update_activation_direction_with_edges(
        &self,
        prev: &str,
        next: &str,
        prev_edge: Option<f64>,
        next_edge: Option<f64>,
    ) {
        let dir_val = if prev.is_empty() || next.is_empty() || prev == next {
            TabsActivationDirection::None
        } else {
            let tabs = self.tabs.peek();
            let orientation = tabs.orientation();
            let dir = tabs.dir();
            drop(tabs);
            let (prev_idx, next_idx) = self
                .state
                .roving
                .registry
                .try_peek()
                .map(|reg| {
                    let mut p = None;
                    let mut n = None;
                    for (idx, entry) in reg.iter().enumerate() {
                        if entry.key() == prev {
                            p = Some(idx);
                        }
                        if entry.key() == next {
                            n = Some(idx);
                        }
                    }
                    (p, n)
                })
                .unwrap_or((None, None));
            compute_tabs_activation_direction(
                orientation,
                dir,
                prev_edge,
                next_edge,
                prev_idx,
                next_idx,
            )
        };
        let mut trans_slot = self.last_direction_transition;
        let _ = trans_slot
            .try_write()
            .map(|mut w| *w = Some((prev.to_string(), next.to_string())));
        if self
            .state
            .activation_direction
            .try_peek()
            .is_ok_and(|cur| *cur != dir_val)
        {
            let mut sig = self.state.activation_direction;
            let _ = sig.try_write().map(|mut w| *w = dir_val);
        }
    }

    pub fn set_tab_stop(&self, value: &str) {
        if self.tabs.peek().is_disabled() {
            return;
        }
        if self
            .state
            .roving
            .registry
            .peek()
            .get(&value.to_string())
            .is_some_and(|meta| !meta.focusable)
        {
            return;
        }
        self.state
            .roving
            .set_current_tab_stop(Some(value.to_string()));
    }

    pub fn active_value(&self) -> String {
        self.state.active_value.read().clone()
    }

    pub fn active_value_peek(&self) -> String {
        self.state
            .active_value
            .try_peek()
            .map(|v| v.clone())
            .unwrap_or_default()
    }

    pub fn resolve_tab_stop(&self) -> Option<String> {
        if self.tabs.read().is_disabled() {
            return None;
        }
        let active = self.state.active_value.read().clone();
        self.state
            .roving
            .resolve_tab_stop_with(|key, _meta| key == active)
    }

    pub fn current_tab_stop(&self) -> String {
        if self.state.roving.registry.read().is_empty() {
            self.state
                .roving
                .current_tab_stop
                .read()
                .clone()
                .unwrap_or_default()
        } else {
            self.resolve_tab_stop().unwrap_or_default()
        }
    }

    pub fn root(&self) -> TabsRootAttributes {
        let mut attrs = self.tabs().root();
        let root_id = self.state.roving.root_dom_id.read().clone();
        if !root_id.is_empty() {
            attrs.id = root_id;
        }
        attrs
    }

    pub fn list(&self) -> TabsListAttributes {
        self.tabs().list()
    }

    pub fn trigger(&self, value: &str, disabled: bool) -> TabsTriggerAttributes {
        self.trigger_with_native_button(value, disabled, true)
    }

    pub fn trigger_with_native_button(
        &self,
        value: &str,
        disabled: bool,
        native_button: bool,
    ) -> TabsTriggerAttributes {
        let mut attrs = self
            .tabs()
            .trigger_with_native_button(value, disabled, native_button);
        attrs.id = self.trigger_element_id(value);
        if !self.state.roving.registry.read().is_empty() {
            let active = self.state.active_value.read().clone();
            attrs.tabindex =
                self.state
                    .roving
                    .tab_index_for_with(value, !attrs.disabled, |key, _meta| key == active);
        }
        let is_mounted = self
            .state
            .mounted_content_ids
            .read()
            .contains(&value.to_string());
        let resolved_content_id = self.content_element_id(value);
        attrs.content_id = resolved_content_id.clone();
        if is_mounted {
            attrs.aria_controls = Some(resolved_content_id);
        } else {
            attrs.aria_controls = None;
        }
        attrs
    }

    pub fn indicator(&self, metrics: Option<TabsIndicatorMetrics>) -> TabsIndicatorAttributes {
        self.tabs().indicator(metrics)
    }

    pub fn register_content_mounted(&self, value: &str) {
        if self
            .state
            .mounted_content_ids
            .try_peek()
            .is_ok_and(|list| list.iter().any(|v| v == value))
        {
            return;
        }
        let mut mounted_sig = self.state.mounted_content_ids;
        if let Ok(mut list) = mounted_sig.try_write()
            && !list.iter().any(|v| v == value)
        {
            list.push(value.to_string());
        }
    }

    pub fn unregister_content_mounted(&self, value: &str) {
        if !self
            .state
            .mounted_content_ids
            .try_peek()
            .is_ok_and(|list| list.iter().any(|v| v == value))
        {
            return;
        }
        let mut mounted_sig = self.state.mounted_content_ids;
        if let Ok(mut list) = mounted_sig.try_write() {
            list.retain(|v| v != value);
        }
    }

    pub fn unregister_content_id(&self, value: &str) {
        if !self
            .state
            .content_ids
            .try_peek()
            .is_ok_and(|list| list.iter().any(|(v, _)| v == value))
        {
            return;
        }
        let mut cids_sig = self.state.content_ids;
        if let Ok(mut list) = cids_sig.try_write() {
            list.retain(|(v, _)| v != value);
        }
    }

    pub fn content(&self, value: &str) -> TabsContentAttributes {
        let mut attrs = self.tabs().content(value);
        attrs.id = self.content_element_id(value);
        attrs.aria_labelledby = self.trigger_element_id(value);
        attrs.data_index = self.panel_index(value);
        attrs
    }

    pub fn select_tab(&self, value: &str) {
        let _ = self.select_tab_with_context(
            value,
            ChangeContext::new(ChangeReason::TabChange, ChangeSource::Programmatic),
        );
    }

    pub fn select_tab_with_context(&self, value: &str, ctx: ChangeContext) -> ChangeOutcome {
        self.select_tab_with_context_and_edges(value, ctx, None, None)
    }

    pub fn select_tab_with_context_and_edges(
        &self,
        value: &str,
        ctx: ChangeContext,
        prev_edge: Option<f64>,
        next_edge: Option<f64>,
    ) -> ChangeOutcome {
        if self.tabs.peek().is_disabled() {
            return ChangeOutcome::Unchanged;
        }
        if self
            .state
            .roving
            .registry
            .peek()
            .get(&value.to_string())
            .is_some_and(|meta| !meta.focusable)
        {
            return ChangeOutcome::Unchanged;
        }
        let previous = self.active_value_peek();
        if let Some(ctl) = self.value_ctl {
            if previous != value {
                self.update_activation_direction_with_edges(&previous, value, prev_edge, next_edge);
            }
            let outcome = ctl.set_with_context(value.to_string(), ctx);
            if outcome.is_accepted() {
                self.state
                    .roving
                    .set_current_tab_stop(Some(value.to_string()));
            }
            return outcome;
        }
        let changed = previous != value;
        if changed {
            self.update_activation_direction_with_edges(&previous, value, prev_edge, next_edge);
            let mut active = self.state.active_value;
            active.set(value.to_string());
            let callback = self
                .on_value_change
                .try_read()
                .ok()
                .and_then(|slot| slot.as_ref().cloned());
            if let Some(callback) = callback {
                callback(value.to_string());
            }
            self.state
                .roving
                .set_current_tab_stop(Some(value.to_string()));
            ChangeOutcome::Committed(ctx)
        } else {
            self.state
                .roving
                .set_current_tab_stop(Some(value.to_string()));
            ChangeOutcome::Unchanged
        }
    }

    pub fn trigger_element_id(&self, value: &str) -> String {
        self.state
            .roving
            .item_dom_id(value)
            .unwrap_or_else(|| self.tabs.read().relationships().trigger_id(value))
    }

    pub fn content_element_id(&self, value: &str) -> String {
        let map = self.state.content_ids.read();
        map.iter()
            .find(|(val, _)| val == value)
            .map(|(_, id)| id.clone())
            .unwrap_or_else(|| self.tabs.read().relationships().content_id(value))
    }

    pub fn register_trigger_id(&self, value: &str, id: &str) {
        let existing = self
            .state
            .roving
            .registry
            .peek()
            .get(&value.to_string())
            .cloned();
        let focusable = existing
            .as_ref()
            .map(|m| m.focusable)
            .unwrap_or(!self.tabs.peek().is_disabled());
        let active = *self.state.active_value.peek() == value;
        self.state
            .roving
            .register_item(value, RovingItemMeta::new(id, focusable, active));
    }

    pub fn register_content_id(&self, value: &str, id: &str) {
        if self.state.content_ids.try_peek().is_ok_and(|ids| {
            ids.iter()
                .any(|(v, existing_id)| v == value && existing_id == id)
        }) {
            return;
        }
        let mut list = self.state.content_ids;
        list.with_mut(|ids| {
            if let Some(existing) = ids.iter_mut().find(|(v, _)| v == value) {
                existing.1 = id.to_string();
            } else {
                ids.push((value.to_string(), id.to_string()));
            }
        });
    }

    pub fn move_tab_stop(&self, value: &str) {
        if self.tabs.peek().is_disabled() {
            return;
        }
        if !self.state.roving.focus_item(value) {
            let target_id = self.trigger_element_id(value);
            self.host
                .focus()
                .focus_by_id(&target_id, FocusRequest::keyboard());
        }

        if self.effective_activation_mode_peek().is_automatic() {
            self.select_tab(value);
        }
    }

    pub fn register_trigger(&self, value: &str, disabled: bool) {
        let tabs = self.tabs.peek();
        let dom_id = self
            .state
            .roving
            .registry
            .peek()
            .get(&value.to_string())
            .map(|m| m.dom_id.clone())
            .filter(|id| !id.is_empty())
            .unwrap_or_else(|| tabs.relationships().trigger_id(value));
        let focusable = !(tabs.is_disabled() || disabled);
        drop(tabs);
        let active = *self.state.active_value.peek() == value;
        self.state
            .roving
            .register_item(value, RovingItemMeta::new(dom_id, focusable, active));
    }

    pub fn unregister_trigger(&self, value: &str) {
        self.state.roving.unregister_item(value);
    }

    pub fn reconcile_order(&self) {
        self.state.roving.sync_dom_order();
    }

    pub fn navigate_key(&self, key: &str) -> Option<String> {
        if self.tabs.peek().is_disabled() {
            return None;
        }
        let current = self.current_tab_stop();
        let current_opt = (!current.is_empty()).then_some(current.as_str());
        let next_tab = self
            .state
            .roving
            .navigate_key(current_opt, key, RovingModifiers::none());

        if let Some(ref target) = next_tab {
            self.move_tab_stop(target);
        }

        next_tab
    }

    pub fn navigate_arrow(&self, key: &str) -> Option<String> {
        self.navigate_key(key)
    }

    pub fn navigate_boundary(&self, first: bool) -> Option<String> {
        self.navigate_key(if first { "Home" } else { "End" })
    }
}
