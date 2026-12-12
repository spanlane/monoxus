use dioxus::prelude::*;
use ui_sdk::checkbox::CheckedState;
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
        self.values_ctl.set_with_context(list, ctx)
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
