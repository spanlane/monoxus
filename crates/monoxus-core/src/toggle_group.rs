use dioxus::prelude::*;
use ui_sdk::kernel::{ChangeContext, ChangeEvent, ChangeReason, ChangeSource};
use ui_sdk::toggle_group::{
    ToggleGroup, ToggleGroupItemAttributes, ToggleGroupItemRegistration, ToggleGroupMode,
    ToggleGroupOrientation, ToggleGroupRootAttributes,
};

use crate::foundation::{
    roving_focus::{
        RovingFocusConfig, RovingFocusRuntime, RovingItemMeta, RovingModifiers,
        use_roving_focus_group_with_host,
    },
    shared::{CollectionRegistry, Direction, ScopeHandle},
    state::{
        ChangeOutcome, ControllableConfig, ControllableSignal, sync_signal,
        use_controllable_signal_config_with_host,
    },
};
use crate::host::{HostHandle, NOOP_HOST, use_monoxus_host_or};

#[derive(Clone)]
pub struct ToggleGroupRuntime {
    pub mode: Signal<ToggleGroupMode>,
    pub values: Signal<Vec<String>>,
    pub values_ctl: ControllableSignal<Vec<String>>,
    pub is_value_initialized: Signal<bool>,
    pub single_controlled: Signal<bool>,
    pub multiple_controlled: Signal<bool>,
    pub roving: RovingFocusRuntime,
    pub current_tab_stop: Signal<Option<String>>,
    pub registry: Signal<CollectionRegistry<String, RovingItemMeta>>,
    pub orientation: Signal<ToggleGroupOrientation>,
    pub dir: Signal<Direction>,
    pub roving_focus: Signal<bool>,
    pub loop_focus: Signal<bool>,
    pub disabled: Signal<bool>,
    pub invalid: Signal<bool>,
    pub root_id: Signal<String>,
    pub root_dom_id: Signal<String>,
}

/// Shared reactive context provided by `ToggleGroupRoot` to descendant `Toggle` and
/// `ToggleGroupItem` controls.
#[derive(Clone)]
pub struct ToggleGroupContext {
    pub runtime: ToggleGroupRuntime,
}

pub fn provide_toggle_group_context(ctx: ToggleGroupContext) {
    use_context_provider(|| ctx);
}

pub fn try_use_toggle_group_context() -> Option<ToggleGroupContext> {
    try_consume_context::<ToggleGroupContext>()
}

#[allow(clippy::too_many_arguments)]
pub fn use_toggle_group_runtime_with_host(
    mode: ToggleGroupMode,
    value: Option<String>,
    default_value: Option<String>,
    on_value_change: Option<EventHandler<String>>,
    on_value_change_details: Option<EventHandler<ChangeEvent<String>>>,
    values: Option<Vec<String>>,
    default_values: Option<Vec<String>>,
    on_values_change: Option<EventHandler<Vec<String>>>,
    on_values_change_details: Option<EventHandler<ChangeEvent<Vec<String>>>>,
    orientation: ToggleGroupOrientation,
    dir: Direction,
    roving_focus: bool,
    loop_focus: bool,
    disabled: bool,
    root_id: String,
    root_dom_id: String,
    host: HostHandle,
) -> ToggleGroupRuntime {
    let single_is_controlled = value.is_some();
    let multiple_is_controlled = values.is_some();
    let is_value_initialized_now = value.is_some()
        || default_value.is_some()
        || values.is_some()
        || default_values.is_some();
    let has_explicit_default = default_values.is_some() || default_value.is_some();

    let controlled_vec: Option<Vec<String>> = if let Some(vs) = values {
        Some(vs)
    } else {
        value.map(|v| if v.is_empty() { Vec::new() } else { vec![v] })
    };
    let default_vec: Vec<String> = if let Some(dvs) = default_values {
        dvs
    } else if let Some(dv) = default_value {
        if dv.is_empty() { Vec::new() } else { vec![dv] }
    } else {
        Vec::new()
    };

    let mut on_val_slot = use_hook(|| CopyValue::new(on_value_change));
    on_val_slot.set(on_value_change);
    let mut on_val_details_slot = use_hook(|| CopyValue::new(on_value_change_details));
    on_val_details_slot.set(on_value_change_details);
    let mut on_vals_slot = use_hook(|| CopyValue::new(on_values_change));
    on_vals_slot.set(on_values_change);
    let mut on_vals_details_slot = use_hook(|| CopyValue::new(on_values_change_details));
    on_vals_details_slot.set(on_values_change_details);

    let has_any_change = on_value_change.is_some() || on_values_change.is_some();
    let has_any_details = on_value_change_details.is_some() || on_values_change_details.is_some();

    let unified_on_change = has_any_change.then(|| {
        EventHandler::new(move |next: Vec<String>| {
            if let Ok(Some(cb)) = on_vals_slot.try_read().map(|g| *g) {
                cb.call(next.clone());
            }
            if let Ok(Some(cb)) = on_val_slot.try_read().map(|g| *g) {
                cb.call(next.into_iter().next().unwrap_or_default());
            }
        })
    });

    let unified_on_details = has_any_details.then(|| {
        EventHandler::new(move |ev: ChangeEvent<Vec<String>>| {
            if let Ok(Some(cb)) = on_vals_details_slot.try_read().map(|g| *g) {
                cb.call(ev.clone());
            }
            if let Ok(Some(cb)) = on_val_details_slot.try_read().map(|g| *g) {
                let single_next = ev.value().first().cloned().unwrap_or_default();
                let single_ev = ChangeEvent::new(single_next, ev.to_context());
                cb.call(single_ev.clone());
                if single_ev.is_canceled() {
                    ev.cancel();
                }
            }
        })
    });

    let values_ctl = use_controllable_signal_config_with_host(
        ControllableConfig::new(controlled_vec, default_vec)
            .with_explicit_default(has_explicit_default)
            .with_on_change(unified_on_change)
            .with_on_change_details(unified_on_details)
            .with_component("ToggleGroupRoot")
            .with_prop("values"),
        host,
    );

    let roving_cfg = RovingFocusConfig::new()
        .with_orientation(orientation.into())
        .with_direction(dir)
        .with_loop_focus(loop_focus)
        .with_enabled(roving_focus);
    let roving = use_roving_focus_group_with_host(roving_cfg, None, root_dom_id, host);

    let mut rt = ToggleGroupRuntime {
        mode: use_signal(|| mode),
        values: values_ctl.signal(),
        values_ctl,
        is_value_initialized: use_signal(|| is_value_initialized_now),
        single_controlled: use_signal(|| single_is_controlled),
        multiple_controlled: use_signal(|| multiple_is_controlled),
        roving,
        current_tab_stop: roving.current_tab_stop,
        registry: roving.registry,
        orientation: use_signal(|| orientation),
        dir: use_signal(|| dir),
        roving_focus: use_signal(|| roving_focus),
        loop_focus: use_signal(|| loop_focus),
        disabled: use_signal(|| disabled),
        invalid: use_signal(|| false),
        root_id: use_signal(|| root_id.clone()),
        root_dom_id: roving.root_dom_id,
    };

    sync_signal(&mut rt.root_id, root_id);
    sync_signal(&mut rt.mode, mode);
    sync_signal(&mut rt.is_value_initialized, is_value_initialized_now);
    sync_signal(&mut rt.single_controlled, single_is_controlled);
    sync_signal(&mut rt.multiple_controlled, multiple_is_controlled);
    sync_signal(&mut rt.orientation, orientation);
    sync_signal(&mut rt.dir, dir);
    sync_signal(&mut rt.roving_focus, roving_focus);
    sync_signal(&mut rt.loop_focus, loop_focus);
    sync_signal(&mut rt.disabled, disabled);

    rt
}

#[allow(clippy::too_many_arguments)]
pub fn use_toggle_group_runtime(
    mode: ToggleGroupMode,
    value: Option<String>,
    default_value: Option<String>,
    on_value_change: Option<EventHandler<String>>,
    values: Option<Vec<String>>,
    default_values: Option<Vec<String>>,
    on_values_change: Option<EventHandler<Vec<String>>>,
    orientation: ToggleGroupOrientation,
    dir: Direction,
    roving_focus: bool,
    loop_focus: bool,
    disabled: bool,
    root_id: String,
    root_dom_id: String,
) -> ToggleGroupRuntime {
    let host = use_monoxus_host_or(NOOP_HOST);
    use_toggle_group_runtime_with_host(
        mode,
        value,
        default_value,
        on_value_change,
        None,
        values,
        default_values,
        on_values_change,
        None,
        orientation,
        dir,
        roving_focus,
        loop_focus,
        disabled,
        root_id,
        root_dom_id,
        host,
    )
}

impl ToggleGroupRuntime {
    pub fn roving(&self) -> RovingFocusRuntime {
        self.roving
    }

    pub fn values(&self) -> Vec<String> {
        self.values.read().clone()
    }

    pub fn single_value(&self) -> String {
        self.values.read().first().cloned().unwrap_or_default()
    }

    pub fn multiple_values(&self) -> Vec<String> {
        self.values.read().clone()
    }

    pub fn is_value_initialized(&self) -> bool {
        *self.is_value_initialized.read()
    }

    pub fn state(&self) -> ToggleGroup {
        let scope = ScopeHandle::root("toggle-group").child((self.root_id)());
        let values = self.values();
        let single = values.first().cloned().unwrap_or_default();
        ToggleGroup::new(scope, (self.mode)())
            .with_orientation((self.orientation)())
            .with_direction((self.dir)())
            .with_roving_focus((self.roving_focus)())
            .with_loop_focus((self.loop_focus)())
            .with_disabled((self.disabled)())
            .with_single_value(single)
            .with_multiple_values(values)
            .with_current_tab_stop((self.roving.current_tab_stop)())
    }

    pub fn is_item_pressed(&self, value: &str) -> bool {
        self.values.read().iter().any(|v| v == value)
    }

    pub fn is_effective_disabled(&self, item_disabled: bool) -> bool {
        (self.disabled)() || item_disabled
    }

    pub fn is_invalid(&self) -> bool {
        (self.invalid)()
    }

    pub fn register_item(&self, item: ToggleGroupItemRegistration) {
        let focusable = !self.is_effective_disabled(item.disabled);
        let active = self.is_item_pressed(&item.value);
        self.roving
            .register_item(item.value, RovingItemMeta::new(item.id, focusable, active));
    }

    pub fn unregister_item(&self, value: &str) {
        self.roving.unregister_item(value);
    }

    pub fn reorder_items(&self, ordered_keys: &[String]) {
        self.roving.reorder_items(ordered_keys);
    }

    pub fn sync_dom_order(&self, root_element_id: &str) {
        self.roving.sync_dom_order_for(root_element_id);
    }

    pub fn resolve_tab_stop(&self) -> Option<String> {
        if (self.disabled)() {
            return None;
        }
        self.roving
            .resolve_tab_stop_with(|key, _meta| self.is_item_pressed(key))
    }

    pub fn set_current_tab_stop(&self, tab_stop: Option<String>) {
        self.roving.set_current_tab_stop(tab_stop);
    }

    pub fn toggle_item(&self, value: &str) {
        let _ = self.toggle_item_with_context(
            value,
            ChangeContext::new(ChangeReason::Toggle, ChangeSource::Programmatic),
        );
    }

    pub fn toggle_item_with_context(&self, value: &str, ctx: ChangeContext) -> ChangeOutcome {
        let currently_pressed = self.values_ctl.peek().iter().any(|v| v == value);
        self.set_item_pressed_with_context(value, !currently_pressed, ctx)
    }

    pub fn set_item_pressed_with_context(
        &self,
        value: &str,
        next_pressed: bool,
        ctx: ChangeContext,
    ) -> ChangeOutcome {
        if *self.disabled.peek() {
            return ChangeOutcome::Unchanged;
        }
        let current = self.values_ctl.peek();
        let currently_pressed = current.iter().any(|v| v == value);
        if currently_pressed == next_pressed {
            return ChangeOutcome::Unchanged;
        }
        let next = match *self.mode.peek() {
            ToggleGroupMode::Single => {
                if next_pressed {
                    vec![value.to_string()]
                } else {
                    Vec::new()
                }
            }
            ToggleGroupMode::Multiple => {
                let mut list = current;
                if next_pressed {
                    list.push(value.to_string());
                } else {
                    list.retain(|v| v != value);
                }
                list
            }
        };
        let outcome = self.values_ctl.set_with_context(next, ctx);
        if outcome.is_accepted() {
            self.roving.set_current_tab_stop(Some(value.to_string()));
        }
        outcome
    }

    pub fn set_values_with_context(
        &self,
        next: Vec<String>,
        ctx: ChangeContext,
    ) -> ChangeOutcome {
        if *self.disabled.peek() {
            return ChangeOutcome::Unchanged;
        }
        self.values_ctl.set_with_context(next, ctx)
    }

    pub fn set_single_value_with_context(
        &self,
        next: String,
        ctx: ChangeContext,
    ) -> ChangeOutcome {
        let vec_next = if next.is_empty() {
            Vec::new()
        } else {
            vec![next]
        };
        self.set_values_with_context(vec_next, ctx)
    }

    pub fn focus_item(&self, value: &str) {
        let _ = self.roving.focus_item(value);
    }

    pub fn navigate_key(
        &self,
        current_value: &str,
        key: &str,
        alt_key: bool,
        ctrl_key: bool,
        meta_key: bool,
        shift_key: bool,
    ) -> Option<String> {
        self.roving.navigate_key(
            Some(current_value),
            key,
            RovingModifiers::new(alt_key, ctrl_key, meta_key, shift_key),
        )
    }

    pub fn root_attributes(&self, custom_role: Option<&'static str>) -> ToggleGroupRootAttributes {
        self.state().root_attributes(custom_role)
    }

    pub fn item_attributes(
        &self,
        value: &str,
        item_id: Option<String>,
        item_disabled: bool,
    ) -> ToggleGroupItemAttributes {
        let resolved = self.resolve_tab_stop();
        self.state()
            .item_attributes(value, item_id, item_disabled, resolved.as_deref())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unified_toggle_group_runtime_preserves_state_across_dynamic_mode_switch() {
        let mut dom = VirtualDom::new(|| {
            let mut rt = use_toggle_group_runtime_with_host(
                ToggleGroupMode::Single,
                None,
                Some("left".to_string()),
                None,
                None,
                None,
                None,
                None,
                None,
                ToggleGroupOrientation::Horizontal,
                Direction::Ltr,
                true,
                true,
                false,
                "tg-1".to_string(),
                "tg-1".to_string(),
                NOOP_HOST,
            );

            assert!(rt.is_value_initialized());
            assert!(rt.is_item_pressed("left"));
            assert_eq!(rt.single_value(), "left");
            assert_eq!(rt.multiple_values(), vec!["left".to_string()]);

            let ctx = ChangeContext::new(ChangeReason::Toggle, ChangeSource::Mouse);
            // Switch dynamically to Multiple: "left" stays pressed, pressing "center" adds it
            rt.mode.set(ToggleGroupMode::Multiple);
            assert!(rt.is_item_pressed("left"));
            assert!(
                rt.set_item_pressed_with_context("center", true, ctx)
                    .is_accepted()
            );
            assert_eq!(rt.values(), vec!["left".to_string(), "center".to_string()]);

            // Switch back to Single: existing selection preserved until next single press
            rt.mode.set(ToggleGroupMode::Single);
            assert!(rt.is_item_pressed("left"));
            assert!(
                rt.set_item_pressed_with_context("right", true, ctx)
                    .is_accepted()
            );
            assert_eq!(rt.values(), vec!["right".to_string()]);
            assert_eq!(rt.single_value(), "right");

            // Unpressing in single mode clears selection
            assert!(
                rt.set_item_pressed_with_context("right", false, ctx)
                    .is_accepted()
            );
            assert!(rt.values().is_empty());

            // Context provider/consumer
            provide_toggle_group_context(ToggleGroupContext { runtime: rt });
            assert!(try_use_toggle_group_context().is_some());

            rsx! { div {} }
        });
        dom.rebuild_in_place();
    }
}
