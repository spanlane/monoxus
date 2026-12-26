use dioxus::prelude::*;
use ui_sdk::checkbox::{
    CheckboxParentState, CheckedState, ParentLastChange, advance_parent_toggle,
    compute_parent_state,
};
use ui_sdk::kernel::{ChangeContext, ChangeReason, ChangeSource};

use crate::foundation::state::{ChangeOutcome, ControllableSignal};

/// Reactive context exposed by `CheckboxRoot` to descendant components
/// (e.g. `CheckboxIndicator` or custom icon components).
#[derive(Clone)]
pub struct CheckboxContext {
    pub root_id: String,
    pub indicator_id: String,
    pub checked: Signal<CheckedState>,
    pub disabled: Signal<bool>,
    pub required: Signal<bool>,
    pub read_only: Signal<bool>,
    pub invalid: Signal<bool>,
}

impl CheckboxContext {
    pub fn checked_state(&self) -> CheckedState {
        *self.checked.read()
    }

    pub fn is_checked(&self) -> bool {
        self.checked_state().is_checked()
    }

    pub fn is_unchecked(&self) -> bool {
        self.checked_state().is_unchecked()
    }

    pub fn is_indeterminate(&self) -> bool {
        self.checked_state().is_indeterminate()
    }

    pub fn is_disabled(&self) -> bool {
        *self.disabled.read()
    }

    pub fn is_required(&self) -> bool {
        *self.required.read()
    }

    pub fn is_read_only(&self) -> bool {
        *self.read_only.read()
    }

    pub fn is_invalid(&self) -> bool {
        *self.invalid.read()
    }

    pub fn root_id(&self) -> &str {
        &self.root_id
    }

    pub fn indicator_id(&self) -> &str {
        &self.indicator_id
    }
}

/// Retrieves the current [`CheckboxContext`] from the nearest ancestor `CheckboxRoot`.
pub fn use_checkbox_context() -> CheckboxContext {
    use_context::<CheckboxContext>()
}

/// Retrieves the current [`CheckboxContext`] if one is present in the current component tree.
pub fn try_use_checkbox_context() -> Option<CheckboxContext> {
    try_consume_context::<CheckboxContext>()
}

/// Reactive context exposed by `CheckboxGroup` to descendant controls.
#[derive(Clone)]
pub struct CheckboxGroupContext {
    pub group_id: String,
    pub name: Option<String>,
    pub form: Option<String>,
    pub name_sig: Signal<Option<String>>,
    pub form_sig: Signal<Option<String>>,
    pub disabled: Signal<bool>,
    pub required: Signal<bool>,
    pub read_only: Signal<bool>,
    pub invalid: Signal<bool>,
    pub values: Signal<Vec<String>>,
    pub values_ctl: ControllableSignal<Vec<String>>,
    pub all_values: Signal<Option<Vec<String>>>,
    pub child_ids: Signal<Vec<(String, String)>>,
    pub child_disabled: Signal<Vec<(String, bool)>>,
    pub parent_last_change: CopyValue<Option<ParentLastChange>>,
    pub label_id: Signal<Option<String>>,
    pub reset_epoch: Signal<u64>,
}

impl CheckboxGroupContext {
    pub fn group_id(&self) -> &str {
        &self.group_id
    }

    pub fn name(&self) -> Option<&str> {
        self.name.as_deref()
    }

    pub fn form(&self) -> Option<&str> {
        self.form.as_deref()
    }

    pub fn reactive_name(&self) -> Option<String> {
        self.name_sig.read().clone()
    }

    pub fn reactive_form(&self) -> Option<String> {
        self.form_sig.read().clone()
    }

    pub fn reset_epoch(&self) -> u64 {
        *self.reset_epoch.read()
    }

    pub fn is_disabled(&self) -> bool {
        *self.disabled.read()
    }

    pub fn is_required(&self) -> bool {
        *self.required.read()
    }

    pub fn is_read_only(&self) -> bool {
        *self.read_only.read()
    }

    pub fn is_invalid(&self) -> bool {
        *self.invalid.read()
    }

    pub fn values(&self) -> Vec<String> {
        self.values.read().clone()
    }

    pub fn is_item_checked(&self, value: &str) -> bool {
        self.values.read().iter().any(|v| v == value)
    }

    pub fn peek_item_checked(&self, value: &str) -> bool {
        self.values.peek().iter().any(|v| v == value)
    }

    pub fn toggle_item(&self, value: impl Into<String>) {
        let _ = self.toggle_item_with_context(
            value,
            ChangeContext::new(ChangeReason::Toggle, ChangeSource::Programmatic),
        );
    }

    pub fn toggle_item_with_context(
        &self,
        value: impl Into<String>,
        ctx: ChangeContext,
    ) -> ChangeOutcome {
        if self.is_disabled() || self.is_read_only() {
            return ChangeOutcome::Unchanged;
        }
        let val = value.into();
        let mut list = self.values_ctl.peek();
        if let Some(pos) = list.iter().position(|v| v == &val) {
            list.remove(pos);
        } else {
            list.push(val);
        }
        let outcome = self.values_ctl.set_with_context(list, ctx);
        if outcome.is_accepted() {
            self.reset_parent_cycle();
        }
        outcome
    }

    pub fn all_values(&self) -> Option<Vec<String>> {
        self.all_values.read().clone()
    }

    pub fn register_child_id(&self, value: impl Into<String>, id: impl Into<String>) {
        let value = value.into();
        let id = id.into();
        if value.is_empty() || id.trim().is_empty() {
            return;
        }
        let unchanged = self
            .child_ids
            .try_peek()
            .is_ok_and(|entries| entries.iter().any(|(v, existing)| v == &value && existing == &id));
        if unchanged {
            return;
        }
        let mut sig = self.child_ids;
        if let Ok(mut entries) = sig.try_write() {
            entries.push((value, id));
        }
    }

    pub fn unregister_child_id(&self, value: &str, id: &str) {
        let present = self
            .child_ids
            .try_peek()
            .is_ok_and(|entries| entries.iter().any(|(v, existing)| v == value && existing == id));
        if !present {
            return;
        }
        let mut sig = self.child_ids;
        if let Ok(mut entries) = sig.try_write() {
            entries.retain(|(v, existing)| !(v == value && existing == id));
        }
    }

    pub fn parent_aria_controls(&self) -> Option<String> {
        let all = self.all_values.read().clone()?;
        let entries = self.child_ids.read();
        let mut ids: Vec<String> = Vec::new();
        for val in &all {
            for (entry_val, entry_id) in entries.iter() {
                if entry_val == val && !ids.iter().any(|existing| existing == entry_id) {
                    ids.push(entry_id.clone());
                }
            }
        }
        (!ids.is_empty()).then(|| ids.join(" "))
    }

    pub fn register_child_disabled(&self, value: impl Into<String>, disabled: bool) {
        let value = value.into();
        if value.is_empty() {
            return;
        }
        let unchanged = self
            .child_disabled
            .try_peek()
            .is_ok_and(|entries| entries.iter().any(|(v, d)| v == &value && *d == disabled));
        if unchanged {
            return;
        }
        let mut sig = self.child_disabled;
        if let Ok(mut entries) = sig.try_write() {
            if let Some((_, existing)) = entries.iter_mut().find(|(v, _)| v == &value) {
                *existing = disabled;
            } else {
                entries.push((value, disabled));
            }
        }
    }

    pub fn unregister_child_disabled(&self, value: &str) {
        let present = self
            .child_disabled
            .try_peek()
            .is_ok_and(|entries| entries.iter().any(|(v, _)| v == value));
        if !present {
            return;
        }
        let mut sig = self.child_disabled;
        if let Ok(mut entries) = sig.try_write() {
            entries.retain(|(v, _)| v != value);
        }
    }

    pub fn reset_parent_cycle(&self) {
        let mut slot = self.parent_last_change;
        if slot.try_read().is_ok_and(|cur| cur.is_some()) {
            slot.set(None);
        }
    }

    pub fn parent_state(&self, external_indeterminate: bool) -> CheckboxParentState {
        let values = self.values.read().clone();
        let all = self.all_values.read().clone().unwrap_or_default();
        compute_parent_state(&values, &all, external_indeterminate)
    }

    pub fn toggle_parent_with_context(
        &self,
        external_indeterminate: bool,
        ctx: ChangeContext,
    ) -> ChangeOutcome {
        if self.is_disabled() || self.is_read_only() {
            return ChangeOutcome::Unchanged;
        }
        let Some(all) = self.all_values.peek().clone() else {
            return ChangeOutcome::Unchanged;
        };
        let disabled_values: Vec<String> = self
            .child_disabled
            .try_peek()
            .map(|entries| {
                entries
                    .iter()
                    .filter(|(_, d)| *d)
                    .map(|(v, _)| v.clone())
                    .collect()
            })
            .unwrap_or_default();
        let current_values = self.values_ctl.peek();
        let last_change = self
            .parent_last_change
            .try_read()
            .ok()
            .and_then(|g| g.clone());

        let result = advance_parent_toggle(
            &current_values,
            &all,
            &disabled_values,
            last_change.as_ref(),
            external_indeterminate,
        );
        let outcome = self.values_ctl.set_with_context(result.next_values, ctx);
        if outcome.is_accepted() {
            let mut next_lc = result.next_last_change;
            next_lc.stored = Some(self.values_ctl.peek());
            let mut slot = self.parent_last_change;
            slot.set(Some(next_lc));
        }
        outcome
    }

    pub fn label_id(&self) -> Option<String> {
        self.label_id.read().clone()
    }

    pub fn set_label_id(&self, id: Option<String>) {
        let mut sig = self.label_id;
        if let Ok(mut guard) = sig.try_write() {
            *guard = id;
        }
    }
}

/// Retrieves the current [`CheckboxGroupContext`] from the nearest ancestor `CheckboxGroup`.
pub fn use_checkbox_group_context() -> CheckboxGroupContext {
    use_context::<CheckboxGroupContext>()
}

/// Retrieves the current [`CheckboxGroupContext`] if one is present in the current component tree.
pub fn try_use_checkbox_group_context() -> Option<CheckboxGroupContext> {
    try_consume_context::<CheckboxGroupContext>()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::foundation::state::{ControllableConfig, use_controllable_signal_config_with_host};
    use crate::host::NOOP_HOST;

    #[test]
    fn checkbox_group_context_parent_cycle_and_child_registries() {
        let mut dom = VirtualDom::new(|| {
            let values_ctl = use_controllable_signal_config_with_host(
                ControllableConfig::new(None, vec!["gala".to_string()]),
                NOOP_HOST,
            );
            let ctx = CheckboxGroupContext {
                group_id: "grp-1".to_string(),
                name: None,
                form: None,
                name_sig: use_signal(|| None),
                form_sig: use_signal(|| None),
                disabled: use_signal(|| false),
                required: use_signal(|| false),
                read_only: use_signal(|| false),
                invalid: use_signal(|| false),
                values: values_ctl.signal(),
                values_ctl,
                all_values: use_signal(|| {
                    Some(vec![
                        "fuji".to_string(),
                        "gala".to_string(),
                        "granny".to_string(),
                    ])
                }),
                child_ids: use_signal(Vec::new),
                child_disabled: use_signal(Vec::new),
                parent_last_change: use_hook(|| CopyValue::new(None)),
                label_id: use_signal(|| None),
                reset_epoch: use_signal(|| 0_u64),
            };

            // Child IDs join in all_values order
            ctx.register_child_id("granny", "cb-granny");
            ctx.register_child_id("fuji", "cb-fuji");
            assert_eq!(
                ctx.parent_aria_controls().as_deref(),
                Some("cb-fuji cb-granny")
            );
            ctx.unregister_child_id("fuji", "cb-fuji");
            assert_eq!(ctx.parent_aria_controls().as_deref(), Some("cb-granny"));

            // Initial mixed state -> indeterminate
            assert_eq!(
                ctx.parent_state(false).checked_state(),
                CheckedState::Indeterminate
            );

            // Parent cycle: mixed [gala] -> all -> none -> mixed [gala]
            let toggle_ctx = ChangeContext::new(ChangeReason::Toggle, ChangeSource::Mouse);
            assert!(ctx.toggle_parent_with_context(false, toggle_ctx).is_accepted());
            assert_eq!(
                ctx.values(),
                vec![
                    "fuji".to_string(),
                    "gala".to_string(),
                    "granny".to_string()
                ]
            );
            assert_eq!(ctx.parent_state(false).checked_state(), CheckedState::Checked);

            assert!(ctx.toggle_parent_with_context(false, toggle_ctx).is_accepted());
            assert!(ctx.values().is_empty());
            assert_eq!(
                ctx.parent_state(false).checked_state(),
                CheckedState::Unchecked
            );

            assert!(ctx.toggle_parent_with_context(false, toggle_ctx).is_accepted());
            assert_eq!(ctx.values(), vec!["gala".to_string()]);

            // Toggling a child resets the remembered parent cycle
            assert!(ctx.toggle_item_with_context("fuji", toggle_ctx).is_accepted());
            assert!(ctx.parent_last_change.read().is_none());

            rsx! { div {} }
        });
        dom.rebuild_in_place();
    }
}
