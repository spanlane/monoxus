//! Shared host-neutral `FieldContext` and `FieldControlContext` runtime contexts.

use std::sync::atomic::{AtomicU64, Ordering};

use dioxus::prelude::*;
use ui_sdk::field::{
    attrs::FieldControlAttrs,
    relationships::FieldRelationships,
    state::{
        FieldDefinition, FieldErrorRegistration, FieldValidityData, evaluate_value_missing,
        push_unique_id_tokens, resolve_aria_describedby,
    },
    types::{FieldErrorMatch, FieldOrientation, FieldValidationMode},
};

use crate::foundation::{shared::use_stable_id, state::sync_signal};

static NEXT_REGISTRATION_TOKEN: AtomicU64 = AtomicU64::new(1);

/// Monotonic per-mount instance guard preventing keyed-swap `use_drop` race erasure.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct RegistrationToken(u64);

impl RegistrationToken {
    /// Allocates a globally unique, monotonically increasing mount token.
    pub fn next() -> Self {
        Self(NEXT_REGISTRATION_TOKEN.fetch_add(1, Ordering::Relaxed))
    }

    pub const fn raw(&self) -> u64 {
        self.0
    }
}

/// Shared reactive context provided by `FieldRoot` and `FieldSet`.
///
/// `Copy + PartialEq` via Dioxus `Signal`/`CopyValue` handles. All registration/unregistration
/// helpers guard writes with non-subscribing `try_peek()` equality checks.
#[derive(Clone, Copy, PartialEq)]
pub struct FieldContext {
    relationships: CopyValue<FieldRelationships>,
    name: Signal<Option<String>>,
    invalid: Signal<bool>,
    disabled: Signal<bool>,
    required: Signal<bool>,
    read_only: Signal<bool>,
    orientation: Signal<FieldOrientation>,
    is_fieldset: Signal<bool>,
    touched: Signal<bool>,
    dirty: Signal<bool>,
    filled: Signal<bool>,
    focused: Signal<bool>,
    validity: Signal<FieldValidityData>,
    validation_mode: Signal<FieldValidationMode>,
    primary_control_id: Signal<Option<String>>,
    mounted_labels: Signal<Vec<(RegistrationToken, String)>>,
    mounted_legend: Signal<Vec<(RegistrationToken, String)>>,
    mounted_descriptions: Signal<Vec<(RegistrationToken, String)>>,
    mounted_errors: Signal<Vec<(RegistrationToken, FieldErrorRegistration)>>,
    mounted_error_messages: Signal<Vec<(RegistrationToken, Vec<String>)>>,
    next_control_index: CopyValue<usize>,
}

impl FieldContext {
    pub fn relationships(&self) -> FieldRelationships {
        self.relationships
            .try_read()
            .map(|r| r.clone())
            .unwrap_or_else(|_| FieldRelationships::new("fallback"))
    }

    pub fn name(&self) -> Option<String> {
        self.name.read().clone()
    }

    pub fn is_invalid(&self) -> bool {
        *self.invalid.read()
    }

    /// Non-subscribing, drop-safe read of the invalid flag.
    pub fn peek_invalid(&self) -> bool {
        self.invalid.try_peek().is_ok_and(|g| *g)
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

    pub fn orientation(&self) -> FieldOrientation {
        *self.orientation.read()
    }

    pub fn is_fieldset(&self) -> bool {
        *self.is_fieldset.read()
    }

    pub fn is_touched(&self) -> bool {
        *self.touched.read()
    }

    pub fn is_dirty(&self) -> bool {
        *self.dirty.read()
    }

    pub fn is_filled(&self) -> bool {
        *self.filled.read()
    }

    pub fn is_focused(&self) -> bool {
        *self.focused.read()
    }

    pub fn validity(&self) -> FieldValidityData {
        self.validity.read().clone()
    }

    pub fn validation_mode(&self) -> FieldValidationMode {
        *self.validation_mode.read()
    }

    pub fn set_focused(&self, focused: bool) {
        let mut sig = self.focused;
        sync_signal(&mut sig, focused);
    }

    pub fn set_touched(&self, touched: bool) {
        let mut sig = self.touched;
        sync_signal(&mut sig, touched);
    }

    pub fn set_dirty(&self, dirty: bool) {
        let mut sig = self.dirty;
        sync_signal(&mut sig, dirty);
    }

    pub fn set_filled(&self, filled: bool) {
        let mut sig = self.filled;
        sync_signal(&mut sig, filled);
    }

    pub fn set_validation_mode(&self, mode: FieldValidationMode) {
        let mut sig = self.validation_mode;
        sync_signal(&mut sig, mode);
    }

    /// Synchronizes a control value into field interaction state (`filled`, `dirty`, `validity`)
    /// and re-evaluates constraints when `validation_mode == OnChange` or previously invalid.
    pub fn set_value_and_sync(
        &self,
        value: String,
        initial_value: Option<String>,
        required: bool,
    ) {
        let filled = !value.is_empty();
        self.set_filled(filled);

        let mut next_data = self
            .validity
            .try_peek()
            .map(|g| g.clone())
            .unwrap_or_default();
        if let Some(init) = initial_value {
            next_data.initial_value = init;
        }
        let dirty = value != next_data.initial_value;
        self.set_dirty(dirty);

        let mode = self
            .validation_mode
            .try_peek()
            .map(|g| *g)
            .unwrap_or_default();
        let was_invalid = next_data.validity.valid == Some(false);
        if mode == FieldValidationMode::OnChange || was_invalid {
            let effective_required = required || self.required.try_peek().is_ok_and(|g| *g);
            next_data.validity = evaluate_value_missing(&value, effective_required);
        }
        next_data.value = value;

        let mut sig = self.validity;
        sync_signal(&mut sig, next_data);
    }

    /// Commits constraint validation for the current control value (e.g. on blur, Enter, or submit).
    pub fn commit_validation(&self, value: &str, required: bool) {
        let effective_required = required || self.required.try_peek().is_ok_and(|g| *g);
        let flags = evaluate_value_missing(value, effective_required);
        self.set_filled(!value.is_empty());

        let mut next_data = self
            .validity
            .try_peek()
            .map(|g| g.clone())
            .unwrap_or_default();
        next_data.value = value.to_owned();
        next_data.validity = flags;

        let mut sig = self.validity;
        sync_signal(&mut sig, next_data);
    }

    /// Tri-state validity for `data-valid` / `data-invalid` projection.
    ///
    /// App-controlled `invalid: true` yields `Some(false)` even while disabled; computed validity
    /// is suppressed (`None`) when `disabled` is `true`.
    pub fn is_valid_attr(&self) -> Option<bool> {
        if self.is_invalid() {
            return Some(false);
        }
        if self.is_disabled() {
            return None;
        }
        self.validity.read().validity.valid
    }

    /// Effective invalid state for visual/ARIA display, combining app-controlled `invalid` and
    /// non-disabled computed constraint failure.
    pub fn effective_invalid_for_display(&self) -> bool {
        self.is_invalid()
            || (!self.is_disabled() && self.validity.read().validity.valid == Some(false))
    }

    /// Determines whether a `FieldError` should render.
    ///
    /// When `disabled` is `true`, computed/`r#match` errors (except `FieldErrorMatch::Always`)
    /// are suppressed, while explicit non-empty `props.errors` and app-controlled `invalid: true`
    /// with children (when `r#match` is `None`) remain preserved.
    pub fn should_render_error(
        &self,
        r#match: Option<FieldErrorMatch>,
        has_explicit_errors: bool,
        has_children: bool,
    ) -> bool {
        if let Some(matcher) = r#match {
            return matcher.matches(&self.validity.read(), self.is_invalid(), self.is_disabled());
        }
        if has_explicit_errors {
            return true;
        }
        if has_children && self.is_invalid() {
            return true;
        }
        if has_children && !self.is_disabled() && self.validity.read().validity.valid == Some(false)
        {
            return true;
        }
        false
    }

    pub fn primary_control_id(&self) -> Option<String> {
        self.primary_control_id.read().clone()
    }

    /// Resolves the primary control ID (`primary_control_id` override if set, else
    /// deterministic `relationships.control_id()`).
    pub fn resolved_control_id(&self) -> String {
        self.primary_control_id
            .read()
            .clone()
            .filter(|id| !id.trim().is_empty())
            .unwrap_or_else(|| self.relationships().control_id().to_owned())
    }

    /// Allocates the next deterministic 0-based control index for 1:N `FieldControl` slots.
    pub fn allocate_control_index(&self) -> usize {
        let mut slot = self.next_control_index;
        if let Ok(mut idx) = slot.try_write() {
            let current = *idx;
            *idx = current.saturating_add(1);
            current
        } else {
            0
        }
    }

    /// Sets or clears the primary control ID using a non-subscribing `try_peek()` guard.
    pub fn set_primary_control_id(&self, next: Option<String>) {
        let normalized = next.filter(|id| !id.trim().is_empty());
        let mut sig = self.primary_control_id;
        sync_signal(&mut sig, normalized);
    }

    /// Registers a mounted `FieldLabel` ID under `token` (no-op if unchanged).
    pub fn register_label(&self, token: RegistrationToken, id: String) {
        register_id_entry(self.mounted_labels, token, id);
    }

    /// Unregisters the `FieldLabel` owned by `token` (no-op if absent or already replaced).
    pub fn unregister_label(&self, token: RegistrationToken) {
        unregister_id_entry(self.mounted_labels, token);
    }

    /// Registers a mounted `FieldLegend` ID under `token` (no-op if unchanged).
    pub fn register_legend(&self, token: RegistrationToken, id: String) {
        register_id_entry(self.mounted_legend, token, id);
    }

    /// Unregisters the `FieldLegend` owned by `token`.
    pub fn unregister_legend(&self, token: RegistrationToken) {
        unregister_id_entry(self.mounted_legend, token);
    }

    /// Registers a mounted `FieldDescription` ID under `token` (no-op if unchanged).
    pub fn register_description(&self, token: RegistrationToken, id: String) {
        register_id_entry(self.mounted_descriptions, token, id);
    }

    /// Unregisters the `FieldDescription` owned by `token`.
    pub fn unregister_description(&self, token: RegistrationToken) {
        unregister_id_entry(self.mounted_descriptions, token);
    }

    /// Registers or updates a mounted `FieldError` entry under `token` (no-op if unchanged).
    pub fn register_error(&self, token: RegistrationToken, id: String, active: bool) {
        let next = FieldErrorRegistration::new(id, active);
        let unchanged = self.mounted_errors.try_peek().is_ok_and(|entries| {
            entries
                .iter()
                .any(|(tok, reg)| *tok == token && *reg == next)
        });
        if unchanged {
            return;
        }
        let mut sig = self.mounted_errors;
        if let Ok(mut entries) = sig.try_write() {
            if let Some((_, existing)) = entries.iter_mut().find(|(tok, _)| *tok == token) {
                *existing = next;
            } else {
                entries.push((token, next));
            }
        }
    }

    /// Unregisters the `FieldError` owned by `token`.
    pub fn unregister_error(&self, token: RegistrationToken) {
        let present = self
            .mounted_errors
            .try_peek()
            .is_ok_and(|entries| entries.iter().any(|(tok, _)| *tok == token));
        if !present {
            return;
        }
        let mut sig = self.mounted_errors;
        if let Ok(mut entries) = sig.try_write() {
            entries.retain(|(tok, _)| *tok != token);
        }
    }

    /// Registers or updates active error messages for a mounted `FieldError` under `token`.
    pub fn register_error_messages(&self, token: RegistrationToken, messages: Vec<String>) {
        if messages.is_empty() {
            self.unregister_error_messages(token);
            return;
        }
        let unchanged = self.mounted_error_messages.try_peek().is_ok_and(|entries| {
            entries
                .iter()
                .any(|(tok, cur)| *tok == token && *cur == messages)
        });
        if unchanged {
            return;
        }
        let mut sig = self.mounted_error_messages;
        if let Ok(mut entries) = sig.try_write() {
            if let Some((_, existing)) = entries.iter_mut().find(|(tok, _)| *tok == token) {
                *existing = messages;
            } else {
                entries.push((token, messages));
            }
        }
    }

    /// Unregisters error messages owned by `token`.
    pub fn unregister_error_messages(&self, token: RegistrationToken) {
        let present = self
            .mounted_error_messages
            .try_peek()
            .is_ok_and(|entries| entries.iter().any(|(tok, _)| *tok == token));
        if !present {
            return;
        }
        let mut sig = self.mounted_error_messages;
        if let Ok(mut entries) = sig.try_write() {
            entries.retain(|(tok, _)| *tok != token);
        }
    }

    /// Returns deduplicated active error messages from mounted `FieldError` parts (subscribing).
    pub fn active_error_messages(&self) -> Vec<String> {
        let mut out = Vec::new();
        for (_, msgs) in self.mounted_error_messages.read().iter() {
            for msg in msgs {
                if !out.contains(msg) {
                    out.push(msg.clone());
                }
            }
        }
        out
    }

    /// Returns deduplicated active error messages without subscribing (drop-safe for snapshot readers).
    pub fn peek_active_error_messages(&self) -> Vec<String> {
        let mut out = Vec::new();
        if let Ok(entries) = self.mounted_error_messages.try_peek() {
            for (_, msgs) in entries.iter() {
                for msg in msgs {
                    if !out.contains(msg) {
                        out.push(msg.clone());
                    }
                }
            }
        }
        out
    }

    /// Returns mounted `aria-labelledby` tokens (labels, or legend if present), or `None` if none mounted.
    pub fn aria_labelledby(&self) -> Option<String> {
        let mut tokens: Vec<String> = Vec::new();
        for (_, id) in self.mounted_labels.read().iter() {
            push_unique_id_tokens(&mut tokens, id);
        }
        if tokens.is_empty() {
            for (_, id) in self.mounted_legend.read().iter() {
                push_unique_id_tokens(&mut tokens, id);
            }
        }
        (!tokens.is_empty()).then(|| tokens.join(" "))
    }

    /// Computes mounted-only deduplicated `aria-describedby` tokens from mounted descriptions,
    /// active/invalid mounted errors, and optional `extra` tokens.
    pub fn aria_describedby(&self, extra: Option<&str>) -> Option<String> {
        let desc_ids: Vec<String> = self
            .mounted_descriptions
            .read()
            .iter()
            .map(|(_, id)| id.clone())
            .collect();
        let errs: Vec<FieldErrorRegistration> = self
            .mounted_errors
            .read()
            .iter()
            .map(|(_, reg)| reg.clone())
            .collect();
        resolve_aria_describedby(
            &desc_ids,
            &errs,
            self.effective_invalid_for_display(),
            extra,
        )
    }

    /// Snapshots the current reactive field state as a pure [`FieldDefinition`].
    pub fn definition(&self) -> FieldDefinition {
        FieldDefinition::new(self.relationships())
            .with_optional_name(self.name())
            .with_invalid(self.effective_invalid_for_display())
            .with_disabled(self.is_disabled())
            .with_required(self.is_required())
            .with_read_only(self.is_read_only())
            .with_orientation(self.orientation())
            .with_fieldset(self.is_fieldset())
            .with_touched(self.is_touched())
            .with_dirty(self.is_dirty())
            .with_filled(self.is_filled())
            .with_focused(self.is_focused())
            .with_valid(self.is_valid_attr())
    }
}

/// Computes effective `disabled` for a nested `FieldRoot` inside an optional ancestor `FieldSet`.
pub fn inherit_fieldset_disabled(parent: Option<FieldContext>, own_disabled: bool) -> bool {
    own_disabled || parent.is_some_and(|p| p.is_fieldset() && p.is_disabled())
}

/// Initializes, synchronizes, and provides a [`FieldContext`] to descendant components.
#[allow(clippy::too_many_arguments)]
pub fn use_field_provider(
    explicit_id: Option<String>,
    name: Option<String>,
    invalid: bool,
    disabled: bool,
    required: bool,
    read_only: bool,
    orientation: FieldOrientation,
    is_fieldset: bool,
) -> FieldContext {
    let stable_id = use_stable_id(None);
    let build_rels = |id_override: Option<String>| {
        let base = FieldRelationships::new(stable_id.clone());
        match (is_fieldset, id_override) {
            (false, Some(id)) => base.with_root_id(id),
            (true, Some(id)) => base.with_fieldset_id(id),
            (_, None) => base,
        }
    };

    let rels_now = build_rels(explicit_id);
    let mut relationships = use_hook(|| CopyValue::new(rels_now.clone()));
    if relationships.try_read().is_ok_and(|cur| *cur != rels_now) {
        relationships.set(rels_now);
    }

    let mut name_sig = use_signal(|| name.clone());
    sync_signal(&mut name_sig, name);
    let mut invalid_sig = use_signal(|| invalid);
    sync_signal(&mut invalid_sig, invalid);
    let mut disabled_sig = use_signal(|| disabled);
    sync_signal(&mut disabled_sig, disabled);
    let mut required_sig = use_signal(|| required);
    sync_signal(&mut required_sig, required);
    let mut read_only_sig = use_signal(|| read_only);
    sync_signal(&mut read_only_sig, read_only);
    let mut orientation_sig = use_signal(|| orientation);
    sync_signal(&mut orientation_sig, orientation);
    let mut is_fieldset_sig = use_signal(|| is_fieldset);
    sync_signal(&mut is_fieldset_sig, is_fieldset);

    let touched = use_signal(|| false);
    let dirty = use_signal(|| false);
    let filled = use_signal(|| false);
    let focused = use_signal(|| false);
    let validity = use_signal(FieldValidityData::default);
    let validation_mode = use_signal(FieldValidationMode::default);

    let primary_control_id = use_signal(|| None::<String>);
    let mounted_labels = use_signal(Vec::<(RegistrationToken, String)>::new);
    let mounted_legend = use_signal(Vec::<(RegistrationToken, String)>::new);
    let mounted_descriptions = use_signal(Vec::<(RegistrationToken, String)>::new);
    let mounted_errors = use_signal(Vec::<(RegistrationToken, FieldErrorRegistration)>::new);
    let mounted_error_messages = use_signal(Vec::<(RegistrationToken, Vec<String>)>::new);
    let next_control_index = use_hook(|| CopyValue::new(0_usize));

    let ctx = FieldContext {
        relationships,
        name: name_sig,
        invalid: invalid_sig,
        disabled: disabled_sig,
        required: required_sig,
        read_only: read_only_sig,
        orientation: orientation_sig,
        is_fieldset: is_fieldset_sig,
        touched,
        dirty,
        filled,
        focused,
        validity,
        validation_mode,
        primary_control_id,
        mounted_labels,
        mounted_legend,
        mounted_descriptions,
        mounted_errors,
        mounted_error_messages,
        next_control_index,
    };

    use_context_provider(|| ctx);
    ctx
}

/// Scoped context provided by `FieldItem` for item-level `disabled` inheritance inside a `Field`.
#[derive(Clone, Copy, PartialEq)]
pub struct FieldItemContext {
    disabled: Signal<bool>,
}

impl FieldItemContext {
    pub fn is_disabled(&self) -> bool {
        *self.disabled.read()
    }

    pub fn peek_disabled(&self) -> bool {
        self.disabled.try_peek().is_ok_and(|d| *d)
    }
}

/// Initializes, synchronizes, and provides a [`FieldItemContext`] to descendant controls.
pub fn use_field_item_provider(disabled: bool) -> FieldItemContext {
    let mut disabled_sig = use_signal(|| disabled);
    sync_signal(&mut disabled_sig, disabled);
    let ctx = FieldItemContext {
        disabled: disabled_sig,
    };
    use_context_provider(|| ctx);
    ctx
}

/// Fallibly consumes the enclosing [`FieldItemContext`].
pub fn try_use_field_item_context() -> Option<FieldItemContext> {
    try_consume_context::<FieldItemContext>()
}

/// Resolved handle returned by [`use_field_control`] and [`use_field_control_with_id`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FieldControlHandle {
    attrs: FieldControlAttrs,
}

impl FieldControlHandle {
    pub fn new(attrs: FieldControlAttrs) -> Self {
        Self { attrs }
    }

    /// Returns the pure computed [`FieldControlAttrs`].
    pub fn attrs(&self) -> &FieldControlAttrs {
        &self.attrs
    }

    /// Consumes the handle and returns [`FieldControlAttrs`].
    pub fn into_attrs(self) -> FieldControlAttrs {
        self.attrs
    }

    pub fn id(&self) -> &str {
        &self.attrs.id
    }

    pub fn name(&self) -> Option<&str> {
        self.attrs.name.as_deref()
    }

    pub const fn is_invalid(&self) -> bool {
        self.attrs.aria_invalid.is_some()
    }

    pub const fn is_disabled(&self) -> bool {
        self.attrs.disabled
    }

    pub const fn is_required(&self) -> bool {
        self.attrs.required
    }

    pub const fn is_read_only(&self) -> bool {
        self.attrs.read_only
    }

    pub fn aria_labelledby(&self) -> Option<&str> {
        self.attrs.aria_labelledby.as_deref()
    }

    pub fn aria_describedby(&self) -> Option<&str> {
        self.attrs.aria_describedby.as_deref()
    }

    /// Converts all active control ARIA, state, and `data-*` attributes into Dioxus
    /// `GlobalAttributes` suitable for direct `..control.to_global_attributes()` spreading.
    pub fn to_global_attributes(&self) -> Vec<Attribute> {
        let mut out = Vec::with_capacity(14);
        out.push(Attribute::new("id", self.attrs.id.clone(), None, false));
        if let Some(ref name) = self.attrs.name {
            out.push(Attribute::new("name", name.clone(), None, false));
        }
        if let Some(ref labelledby) = self.attrs.aria_labelledby {
            out.push(Attribute::new(
                "aria-labelledby",
                labelledby.clone(),
                None,
                false,
            ));
        }
        if let Some(ref describedby) = self.attrs.aria_describedby {
            out.push(Attribute::new(
                "aria-describedby",
                describedby.clone(),
                None,
                false,
            ));
        }
        if let Some(invalid) = self.attrs.aria_invalid {
            out.push(Attribute::new("aria-invalid", invalid, None, false));
        }
        if let Some(required) = self.attrs.aria_required {
            out.push(Attribute::new("aria-required", required, None, false));
        }
        if let Some(disabled) = self.attrs.aria_disabled {
            out.push(Attribute::new("aria-disabled", disabled, None, false));
        }
        if let Some(readonly) = self.attrs.aria_readonly {
            out.push(Attribute::new("aria-readonly", readonly, None, false));
        }
        if self.attrs.disabled {
            out.push(Attribute::new("disabled", true, None, false));
        }
        if self.attrs.required {
            out.push(Attribute::new("required", true, None, false));
        }
        if self.attrs.read_only {
            out.push(Attribute::new("readonly", true, None, false));
        }
        if let Some(data_valid) = self.attrs.data_valid {
            out.push(Attribute::new("data-valid", data_valid, None, false));
        }
        if let Some(data_invalid) = self.attrs.data_invalid {
            out.push(Attribute::new("data-invalid", data_invalid, None, false));
        }
        if let Some(data_disabled) = self.attrs.data_disabled {
            out.push(Attribute::new("data-disabled", data_disabled, None, false));
        }
        if let Some(data_required) = self.attrs.data_required {
            out.push(Attribute::new("data-required", data_required, None, false));
        }
        if let Some(data_readonly) = self.attrs.data_readonly {
            out.push(Attribute::new("data-readonly", data_readonly, None, false));
        }
        if let Some(data_touched) = self.attrs.data_touched {
            out.push(Attribute::new("data-touched", data_touched, None, false));
        }
        if let Some(data_dirty) = self.attrs.data_dirty {
            out.push(Attribute::new("data-dirty", data_dirty, None, false));
        }
        if let Some(data_filled) = self.attrs.data_filled {
            out.push(Attribute::new("data-filled", data_filled, None, false));
        }
        if let Some(data_focused) = self.attrs.data_focused {
            out.push(Attribute::new("data-focused", data_focused, None, false));
        }
        out.push(Attribute::new(
            "data-monoxus-field-control",
            self.attrs.data_field_control,
            None,
            false,
        ));
        out
    }
}

/// Resolves a reactive [`FieldControlHandle`] from the nearest `FieldControl` / `FieldRoot` / `FieldSet`.
/// Returns `None` when called outside any field context.
pub fn use_field_control() -> Option<FieldControlHandle> {
    use_field_control_with_id(None)
}

/// Like [`use_field_control`], allowing a control with an explicit `id` prop to coordinate its ID
/// with sibling `FieldLabel` parts.
pub fn use_field_control_with_id(explicit_id: Option<String>) -> Option<FieldControlHandle> {
    let field_ctx = try_use_field_context()?;
    let control_ctx = try_use_field_control_context();
    let item_ctx = try_use_field_item_context();

    let explicit_clean = explicit_id.filter(|id| !id.trim().is_empty());

    let resolved_id = if let Some(ref explicit) = explicit_clean {
        if let Some(ctrl_ctx) = control_ctx {
            if !ctrl_ctx.is_explicit_id_locked() {
                ctrl_ctx.sync_control_id(explicit.clone());
            }
        } else if !field_ctx.is_fieldset() {
            field_ctx.set_primary_control_id(Some(explicit.clone()));
        }
        explicit.clone()
    } else if let Some(ctrl_ctx) = control_ctx {
        ctrl_ctx.control_id()
    } else {
        field_ctx.resolved_control_id()
    };

    let aria_labelledby = if let Some(ctrl_ctx) = control_ctx {
        ctrl_ctx.mounted_label_id().or_else(|| {
            (!field_ctx.is_fieldset())
                .then(|| field_ctx.aria_labelledby())
                .flatten()
        })
    } else {
        field_ctx.aria_labelledby()
    };

    let aria_describedby = field_ctx.aria_describedby(None);
    let effective_disabled =
        field_ctx.is_disabled() || item_ctx.is_some_and(|fi| fi.is_disabled());
    let attrs = FieldControlAttrs::new(
        resolved_id,
        field_ctx.name(),
        aria_labelledby,
        aria_describedby,
        field_ctx.effective_invalid_for_display(),
        effective_disabled,
        field_ctx.is_required(),
        field_ctx.is_read_only(),
    )
    .with_interaction_state(
        field_ctx.is_valid_attr(),
        field_ctx.is_touched(),
        field_ctx.is_dirty(),
        field_ctx.is_filled(),
        field_ctx.is_focused(),
    );

    Some(FieldControlHandle::new(attrs))
}

/// Scoped context provided by `FieldControl` for 1:N control/label pairing.
#[derive(Clone, Copy, PartialEq)]
pub struct FieldControlContext {
    control_id: Signal<String>,
    default_label_id: CopyValue<String>,
    mounted_labels: Signal<Vec<(RegistrationToken, String)>>,
    explicit_id_locked: CopyValue<bool>,
}

impl FieldControlContext {
    pub fn from_parts(
        control_id: Signal<String>,
        default_label_id: CopyValue<String>,
        mounted_labels: Signal<Vec<(RegistrationToken, String)>>,
        explicit_id_locked: CopyValue<bool>,
    ) -> Self {
        Self {
            control_id,
            default_label_id,
            mounted_labels,
            explicit_id_locked,
        }
    }

    pub fn control_id(&self) -> String {
        self.control_id.read().clone()
    }

    pub fn default_label_id(&self) -> String {
        self.default_label_id
            .try_read()
            .map(|s| s.clone())
            .unwrap_or_default()
    }

    pub fn mounted_label_id(&self) -> Option<String> {
        let mut tokens: Vec<String> = Vec::new();
        for (_, id) in self.mounted_labels.read().iter() {
            push_unique_id_tokens(&mut tokens, id);
        }
        (!tokens.is_empty()).then(|| tokens.join(" "))
    }

    pub fn sync_control_id(&self, next: String) {
        if next.trim().is_empty() {
            return;
        }
        let mut sig = self.control_id;
        sync_signal(&mut sig, next);
    }

    pub fn is_explicit_id_locked(&self) -> bool {
        self.explicit_id_locked
            .try_read()
            .map(|locked| *locked)
            .unwrap_or(false)
    }

    pub fn register_label(&self, token: RegistrationToken, id: String) {
        register_id_entry(self.mounted_labels, token, id);
    }

    pub fn unregister_label(&self, token: RegistrationToken) {
        unregister_id_entry(self.mounted_labels, token);
    }
}

fn register_id_entry(
    mut sig: Signal<Vec<(RegistrationToken, String)>>,
    token: RegistrationToken,
    id: String,
) {
    if id.trim().is_empty() {
        return;
    }
    let unchanged = sig
        .try_peek()
        .is_ok_and(|entries| entries.iter().any(|(tok, cur)| *tok == token && *cur == id));
    if unchanged {
        return;
    }
    if let Ok(mut entries) = sig.try_write() {
        if let Some((_, existing)) = entries.iter_mut().find(|(tok, _)| *tok == token) {
            *existing = id;
        } else {
            entries.push((token, id));
        }
    }
}

fn unregister_id_entry(
    mut sig: Signal<Vec<(RegistrationToken, String)>>,
    token: RegistrationToken,
) {
    let present = sig
        .try_peek()
        .is_ok_and(|entries| entries.iter().any(|(tok, _)| *tok == token));
    if !present {
        return;
    }
    if let Ok(mut entries) = sig.try_write() {
        entries.retain(|(tok, _)| *tok != token);
    }
}

/// Consumes the enclosing [`FieldContext`], panicking if called outside `FieldRoot`/`FieldSet`.
pub fn use_field_context() -> FieldContext {
    try_use_field_context().expect("Field parts must be used inside a FieldRoot or FieldSet")
}

/// Fallibly consumes the enclosing [`FieldContext`].
pub fn try_use_field_context() -> Option<FieldContext> {
    try_consume_context::<FieldContext>()
}

/// Fallibly consumes the enclosing [`FieldControlContext`].
pub fn try_use_field_control_context() -> Option<FieldControlContext> {
    try_consume_context::<FieldControlContext>()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn field_context_interaction_and_validation_transitions() {
        let mut dom = VirtualDom::new(|| {
            let ctx = use_field_provider(
                Some("f-1".to_string()),
                Some("username".to_string()),
                false,
                false,
                true,
                false,
                FieldOrientation::Vertical,
                false,
            );

            assert!(!ctx.is_touched());
            assert!(!ctx.is_dirty());
            assert!(!ctx.is_filled());
            assert!(!ctx.is_focused());
            assert_eq!(ctx.is_valid_attr(), None);
            assert!(!ctx.effective_invalid_for_display());
            assert!(!ctx.should_render_error(Some(FieldErrorMatch::ValueMissing), false, true));

            // Focus and blur empty required field -> invalid
            ctx.set_focused(true);
            assert!(ctx.is_focused());
            ctx.set_focused(false);
            ctx.set_touched(true);
            ctx.commit_validation("", true);
            assert!(ctx.is_touched());
            assert_eq!(ctx.is_valid_attr(), Some(false));
            assert!(ctx.effective_invalid_for_display());
            assert!(ctx.should_render_error(Some(FieldErrorMatch::ValueMissing), false, true));
            assert!(ctx.should_render_error(None, false, true));

            // Typing a value while invalid clears valueMissing immediately
            ctx.set_value_and_sync("Ada".to_string(), Some(String::new()), true);
            assert!(ctx.is_filled());
            assert!(ctx.is_dirty());
            assert_eq!(ctx.is_valid_attr(), Some(true));
            assert!(!ctx.effective_invalid_for_display());
            assert!(!ctx.should_render_error(Some(FieldErrorMatch::ValueMissing), false, true));
            assert!(ctx.should_render_error(Some(FieldErrorMatch::Valid), false, true));

            // Disabled suppresses computed/match errors except Always, while keeping explicit errors
            let disabled_ctx = use_field_provider(
                Some("f-dis".to_string()),
                None,
                true,
                true,
                true,
                false,
                FieldOrientation::Vertical,
                false,
            );
            disabled_ctx.commit_validation("", true);
            assert_eq!(disabled_ctx.is_valid_attr(), Some(false));
            assert!(!disabled_ctx.should_render_error(
                Some(FieldErrorMatch::ValueMissing),
                false,
                true
            ));
            assert!(disabled_ctx.should_render_error(Some(FieldErrorMatch::Always), false, true));
            assert!(disabled_ctx.should_render_error(None, true, false));
            assert!(disabled_ctx.should_render_error(None, false, true));

            // FieldItemContext provider/consumer
            let item = use_field_item_provider(true);
            assert!(item.is_disabled());
            assert!(try_use_field_item_context().is_some_and(|c| c.is_disabled()));

            rsx! { div {} }
        });
        dom.rebuild_in_place();
    }
}
