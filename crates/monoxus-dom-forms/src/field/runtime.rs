use dioxus::prelude::*;

use crate::compat::field::FieldControlAttrs;

pub use monoxus_core::field::{
    FieldContext, FieldControlContext, RegistrationToken, try_use_field_context,
    try_use_field_control_context, use_field_context, use_field_provider,
};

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
        out.push(Attribute::new(
            "data-monoxus-field-control",
            self.attrs.data_monoxus_field_control,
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
    let attrs = FieldControlAttrs::new(
        resolved_id,
        field_ctx.name(),
        aria_labelledby,
        aria_describedby,
        field_ctx.is_invalid(),
        field_ctx.is_disabled(),
        field_ctx.is_required(),
        field_ctx.is_read_only(),
    );

    Some(FieldControlHandle::new(attrs))
}
