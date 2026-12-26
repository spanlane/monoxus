use std::rc::Rc;

use dioxus::prelude::*;
use ui_sdk::accordion::{
    Accordion, AccordionContentAttributes, AccordionHeaderAttributes, AccordionItemAttributes,
    AccordionOrientation, AccordionRootAttributes, AccordionTriggerAttributes,
};
use ui_sdk::kernel::{ChangeContext, ChangeReason, ChangeSource};

use crate::foundation::{
    roving_focus::{
        RovingFocusRuntime, RovingItemMeta, RovingModifiers, use_roving_focus_group_with_host,
    },
    state::{ChangeOutcome, ControllableSignal, sync_signal},
};
use crate::host::{FocusRequest, HostHandle, NOOP_HOST, use_monoxus_host_or};

type AccordionValueChangeHandler = Rc<dyn Fn(Vec<String>)>;

#[derive(Clone, PartialEq)]
pub struct AccordionRuntimeState {
    pub active_values: Signal<Vec<String>>,
    pub roving: RovingFocusRuntime,
    pub content_ids: Signal<Vec<(String, String)>>,
    pub mounted_content_ids: Signal<Vec<String>>,
}

#[derive(Clone, PartialEq)]
pub struct AccordionRuntime {
    accordion: Signal<Accordion>,
    active_ctl: Option<ControllableSignal<Vec<String>>>,
    on_value_change: CopyValue<Option<AccordionValueChangeHandler>>,
    #[allow(dead_code)]
    on_single_change: CopyValue<Option<EventHandler<String>>>,
    #[allow(dead_code)]
    on_multiple_change: CopyValue<Option<EventHandler<Vec<String>>>>,
    state: AccordionRuntimeState,
    host: HostHandle,
}

pub fn use_accordion_runtime<F>(
    accordion: Accordion,
    on_value_change: Option<F>,
) -> AccordionRuntime
where
    F: Fn(Vec<String>) + 'static,
{
    let host = use_monoxus_host_or(NOOP_HOST);
    use_accordion_runtime_with_control_and_host(accordion, true, on_value_change, host)
}

pub fn use_accordion_runtime_with_control_and_host<F>(
    accordion: Accordion,
    controlled: bool,
    on_value_change: Option<F>,
    host: HostHandle,
) -> AccordionRuntime
where
    F: Fn(Vec<String>) + 'static,
{
    let synced_value_change: Option<AccordionValueChangeHandler> =
        on_value_change.map(|f| Rc::new(f) as AccordionValueChangeHandler);
    let mut on_value_change_slot: CopyValue<Option<AccordionValueChangeHandler>> =
        use_hook(|| CopyValue::new(None));
    on_value_change_slot.set(synced_value_change);
    let on_single_change_slot: CopyValue<Option<EventHandler<String>>> =
        use_hook(|| CopyValue::new(None));
    let on_multiple_change_slot: CopyValue<Option<EventHandler<Vec<String>>>> =
        use_hook(|| CopyValue::new(None));

    let initial_active = accordion.active_values().to_vec();
    let initial_tab_stop =
        (!accordion.current_tab_stop().is_empty()).then(|| accordion.current_tab_stop().to_owned());

    let roving = use_roving_focus_group_with_host(
        accordion.roving_config(),
        initial_tab_stop,
        accordion.relationships().root_id(),
        host,
    );

    let state = AccordionRuntimeState {
        active_values: use_signal(|| initial_active.clone()),
        roving,
        content_ids: use_signal(Vec::new),
        mounted_content_ids: use_signal(Vec::new),
    };

    let mut accordion_sig = use_signal(|| accordion.clone());
    sync_signal(&mut accordion_sig, accordion.clone());

    let mut prev_incoming_values = use_hook(|| CopyValue::new(initial_active));
    if controlled {
        let incoming_values = accordion.active_values().to_vec();
        if prev_incoming_values
            .try_read()
            .is_ok_and(|prev| *prev != incoming_values)
        {
            prev_incoming_values.set(incoming_values.clone());
            let mut active = state.active_values;
            sync_signal(&mut active, incoming_values);
            let desired_stop = (!accordion.current_tab_stop().is_empty())
                .then(|| accordion.current_tab_stop().to_owned());
            if desired_stop.is_some() {
                state.roving.set_current_tab_stop(desired_stop);
            }
        }
    }

    AccordionRuntime {
        accordion: accordion_sig,
        active_ctl: None,
        on_value_change: on_value_change_slot,
        on_single_change: on_single_change_slot,
        on_multiple_change: on_multiple_change_slot,
        state,
        host,
    }
}

pub fn use_accordion_runtime_controllable_with_host(
    accordion: Accordion,
    root_dom_id: String,
    active_ctl: ControllableSignal<Vec<String>>,
    on_value_change: Option<EventHandler<String>>,
    on_values_change: Option<EventHandler<Vec<String>>>,
    host: HostHandle,
) -> AccordionRuntime {
    let on_value_change_slot: CopyValue<Option<AccordionValueChangeHandler>> =
        use_hook(|| CopyValue::new(None));
    let mut on_single_change_slot: CopyValue<Option<EventHandler<String>>> =
        use_hook(|| CopyValue::new(None));
    on_single_change_slot.set(on_value_change);
    let mut on_multiple_change_slot: CopyValue<Option<EventHandler<Vec<String>>>> =
        use_hook(|| CopyValue::new(None));
    on_multiple_change_slot.set(on_values_change);

    let initial_tab_stop =
        (!accordion.current_tab_stop().is_empty()).then(|| accordion.current_tab_stop().to_owned());

    let roving = use_roving_focus_group_with_host(
        accordion.roving_config(),
        initial_tab_stop,
        root_dom_id,
        host,
    );

    let state = AccordionRuntimeState {
        active_values: active_ctl.signal(),
        roving,
        content_ids: use_signal(Vec::new),
        mounted_content_ids: use_signal(Vec::new),
    };

    let mut accordion_sig = use_signal(|| accordion.clone());
    sync_signal(&mut accordion_sig, accordion);

    AccordionRuntime {
        accordion: accordion_sig,
        active_ctl: Some(active_ctl),
        on_value_change: on_value_change_slot,
        on_single_change: on_single_change_slot,
        on_multiple_change: on_multiple_change_slot,
        state,
        host,
    }
}

impl AccordionRuntime {
    pub fn state(&self) -> &AccordionRuntimeState {
        &self.state
    }

    pub fn roving(&self) -> RovingFocusRuntime {
        self.state.roving
    }

    pub fn accordion(&self) -> Accordion {
        self.accordion
            .read()
            .clone()
            .with_values(self.state.active_values.read().clone())
            .with_tab_stop(self.current_tab_stop())
    }

    pub fn orientation(&self) -> AccordionOrientation {
        self.accordion.read().orientation()
    }

    pub fn orientation_peek(&self) -> AccordionOrientation {
        self.accordion.peek().orientation()
    }

    pub fn is_disabled(&self) -> bool {
        self.accordion.read().is_disabled()
    }

    pub fn is_disabled_peek(&self) -> bool {
        self.accordion.peek().is_disabled()
    }

    pub fn active_values(&self) -> Vec<String> {
        self.state.active_values.read().clone()
    }

    pub fn active_values_peek(&self) -> Vec<String> {
        self.state
            .active_values
            .try_peek()
            .map(|v| v.clone())
            .unwrap_or_default()
    }

    pub fn is_open(&self, value: &str) -> bool {
        self.state.active_values.read().iter().any(|v| v == value)
    }

    pub fn item_index(&self, value: &str) -> Option<usize> {
        self.state
            .roving
            .registry
            .read()
            .iter()
            .position(|entry| entry.key() == value)
    }

    pub fn resolve_tab_stop(&self) -> Option<String> {
        if self.accordion.read().is_disabled() {
            return None;
        }
        let active = self.state.active_values.read();
        self.state
            .roving
            .resolve_tab_stop_with(|key, _meta| active.iter().any(|v| v == key))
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

    pub fn set_tab_stop(&self, value: &str) {
        if self.accordion.peek().is_disabled() {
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

    pub fn root(&self) -> AccordionRootAttributes {
        self.accordion().root()
    }

    pub fn item(&self, value: &str, disabled: bool) -> AccordionItemAttributes {
        self.accordion()
            .item(value, disabled)
            .with_index(self.item_index(value))
    }

    pub fn header(&self, value: &str, disabled: bool) -> AccordionHeaderAttributes {
        self.accordion()
            .header(value, disabled)
            .with_index(self.item_index(value))
    }

    pub fn header_with_level(
        &self,
        value: &str,
        disabled: bool,
        level: u8,
    ) -> AccordionHeaderAttributes {
        self.accordion()
            .header_with_level(value, disabled, level)
            .with_index(self.item_index(value))
    }

    pub fn trigger(&self, value: &str, disabled: bool) -> AccordionTriggerAttributes {
        let accordion = self.accordion();
        let mut attrs = accordion
            .trigger(value, disabled)
            .with_index(self.item_index(value));
        if !self.state.roving.registry.read().is_empty() {
            let active = self.state.active_values.read();
            attrs.tabindex = self.state.roving.tab_index_for_with(
                value,
                !attrs.is_disabled(),
                |key, _meta| active.iter().any(|v| v == key),
            );
        }
        let content_el_id = self.content_element_id(value);
        attrs.content_id = content_el_id.clone();

        let is_open = self.is_open(value);
        let is_mounted = self
            .state
            .mounted_content_ids
            .read()
            .iter()
            .any(|v| v == value);
        attrs.aria_controls = (is_open || is_mounted).then_some(content_el_id);
        attrs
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

    pub fn register_content_id(&self, value: &str, id: &str) {
        if self
            .state
            .content_ids
            .try_peek()
            .is_ok_and(|ids| ids.iter().any(|(v, existing)| v == value && existing == id))
        {
            return;
        }
        let mut list = self.state.content_ids;
        if let Ok(mut ids) = list.try_write() {
            if let Some(existing) = ids.iter_mut().find(|(v, _)| v == value) {
                existing.1 = id.to_string();
            } else {
                ids.push((value.to_string(), id.to_string()));
            }
        }
    }

    pub fn unregister_content_id(&self, value: &str) {
        if !self
            .state
            .content_ids
            .try_peek()
            .is_ok_and(|ids| ids.iter().any(|(v, _)| v == value))
        {
            return;
        }
        let mut list = self.state.content_ids;
        if let Ok(mut ids) = list.try_write() {
            ids.retain(|(v, _)| v != value);
        }
    }

    pub fn content_element_id(&self, value: &str) -> String {
        let map = self.state.content_ids.read();
        map.iter()
            .find(|(val, _)| val == value)
            .map(|(_, id)| id.clone())
            .unwrap_or_else(|| self.accordion.read().relationships().content_id(value))
    }

    pub fn content(&self, value: &str) -> AccordionContentAttributes {
        self.content_with_disabled(value, false)
    }

    pub fn content_with_disabled(&self, value: &str, disabled: bool) -> AccordionContentAttributes {
        let mut attrs = self
            .accordion()
            .content_with_disabled(value, disabled)
            .with_index(self.item_index(value));
        attrs.id = self.content_element_id(value);
        attrs.aria_labelledby = self.trigger_element_id(value);
        attrs
    }

    pub fn open_item_with_context(&self, value: &str, ctx: ChangeContext) -> ChangeOutcome {
        if self.accordion.peek().is_disabled() {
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
        if self
            .state
            .active_values
            .peek()
            .iter()
            .any(|v| v == value)
        {
            return ChangeOutcome::Unchanged;
        }
        self.toggle_item_with_context(value, ctx)
    }

    pub fn toggle_item(&self, value: &str) {
        let _ = self.toggle_item_with_context(
            value,
            ChangeContext::new(ChangeReason::Toggle, ChangeSource::Programmatic),
        );
    }

    pub fn toggle_item_with_context(&self, value: &str, ctx: ChangeContext) -> ChangeOutcome {
        if self.accordion.peek().is_disabled() {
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
        let mut updated = self
            .accordion
            .peek()
            .clone()
            .with_values(self.state.active_values.peek().clone())
            .with_tab_stop(self.current_tab_stop());
        if updated.toggle_item(value) {
            let new_values = updated.active_values().to_vec();
            if let Some(ctl) = self.active_ctl {
                let outcome = ctl.set_with_context(new_values, ctx);
                if outcome.is_accepted() {
                    self.state
                        .roving
                        .set_current_tab_stop(Some(value.to_string()));
                }
                return outcome;
            }
            self.state
                .roving
                .set_current_tab_stop(Some(value.to_string()));
            let mut active = self.state.active_values;
            active.set(new_values.clone());
            let callback = self
                .on_value_change
                .try_read()
                .ok()
                .and_then(|slot| slot.as_ref().cloned());
            if let Some(callback) = callback {
                callback(new_values);
            }
            return ChangeOutcome::Committed(ctx);
        }
        ChangeOutcome::Unchanged
    }

    pub fn set_values_with_context(
        &self,
        next_values: Vec<String>,
        ctx: ChangeContext,
    ) -> ChangeOutcome {
        if self.accordion.peek().is_disabled() {
            return ChangeOutcome::Unchanged;
        }
        if let Some(ctl) = self.active_ctl {
            let outcome = ctl.set_with_context(next_values.clone(), ctx);
            if outcome.is_accepted()
                && let Some(first) = next_values.first()
            {
                self.state.roving.set_current_tab_stop(Some(first.clone()));
            }
            return outcome;
        }
        let mut active = self.state.active_values;
        active.set(next_values.clone());
        let callback = self
            .on_value_change
            .try_read()
            .ok()
            .and_then(|slot| slot.as_ref().cloned());
        if let Some(callback) = callback {
            callback(next_values);
        }
        ChangeOutcome::Committed(ctx)
    }

    pub fn trigger_element_id(&self, value: &str) -> String {
        self.state
            .roving
            .item_dom_id(value)
            .unwrap_or_else(|| self.accordion.read().relationships().trigger_id(value))
    }

    pub fn default_trigger_id(&self, value: &str) -> String {
        self.accordion.peek().relationships().trigger_id(value)
    }

    pub fn register_trigger(&self, value: &str, id: &str, disabled: bool) {
        let acc = self.accordion.peek();
        let dom_id = if id.is_empty() {
            acc.relationships().trigger_id(value)
        } else {
            id.to_string()
        };
        let focusable = !(acc.is_disabled() || disabled);
        drop(acc);
        let active = self.state.active_values.peek().iter().any(|v| v == value);
        self.state
            .roving
            .register_item(value, RovingItemMeta::new(dom_id, focusable, active));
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
            .unwrap_or(!self.accordion.peek().is_disabled());
        let active = self.state.active_values.peek().iter().any(|v| v == value);
        self.state
            .roving
            .register_item(value, RovingItemMeta::new(id, focusable, active));
    }

    pub fn move_tab_stop(&self, value: &str) {
        if !self.state.roving.focus_item(value) {
            let target_id = self.trigger_element_id(value);
            self.host
                .focus()
                .focus_by_id(&target_id, FocusRequest::keyboard());
        }
    }

    pub fn register_item(&self, value: &str, disabled: bool) {
        let acc = self.accordion.peek();
        let dom_id = self
            .state
            .roving
            .registry
            .peek()
            .get(&value.to_string())
            .map(|m| m.dom_id.clone())
            .filter(|id| !id.is_empty())
            .unwrap_or_else(|| acc.relationships().trigger_id(value));
        let focusable = !(acc.is_disabled() || disabled);
        drop(acc);
        let active = self.state.active_values.peek().iter().any(|v| v == value);
        self.state
            .roving
            .register_item(value, RovingItemMeta::new(dom_id, focusable, active));
    }

    pub fn unregister_item(&self, value: &str) {
        self.state.roving.unregister_item(value);
        self.unregister_content_id(value);
        self.unregister_content_mounted(value);
    }

    pub fn reconcile_order(&self) {
        self.state.roving.sync_dom_order();
    }

    pub fn navigate_key(&self, key: &str) -> Option<String> {
        if self.accordion.peek().is_disabled() {
            return None;
        }
        let current = self.current_tab_stop();
        let current_opt = (!current.is_empty()).then_some(current.as_str());
        let next_item = self
            .state
            .roving
            .navigate_key(current_opt, key, RovingModifiers::none());
        if let Some(ref target) = next_item {
            self.move_tab_stop(target);
        }
        next_item
    }

    pub fn navigate_arrow(&self, key: &str) -> Option<String> {
        self.navigate_key(key)
    }

    pub fn navigate_boundary(&self, first: bool) -> Option<String> {
        self.navigate_key(if first { "Home" } else { "End" })
    }
}
