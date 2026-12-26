// [KEEP-MONOXUS-BRAND]
use ui_sdk::foundation::shared::data_invalid_attr;

/// Attribute publisher for `OtpFieldRoot`.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize)]
pub struct OtpFieldRootAttributes {
    pub id: String,
    pub style: String,
    pub aria_disabled: Option<&'static str>,
    pub data_disabled: Option<&'static str>,
    pub data_invalid: Option<&'static str>,
    pub data_complete: Option<&'static str>,
    pub data_focused: Option<&'static str>,
    pub data_filled: Option<&'static str>,
    pub data_readonly: Option<&'static str>,
    pub data_required: Option<&'static str>,
    pub data_monoxus_otp_field_root: &'static str,
}

impl From<ui_sdk::otp_field::attrs::OtpFieldRootAttributes> for OtpFieldRootAttributes {
    fn from(base: ui_sdk::otp_field::attrs::OtpFieldRootAttributes) -> Self {
        Self {
            id: base.id,
            style: base.style,
            aria_disabled: base.aria_disabled,
            data_disabled: base.data_disabled,
            data_invalid: base.data_invalid,
            data_complete: base.data_complete,
            data_focused: base.data_focused,
            data_filled: base.data_filled,
            data_readonly: base.data_readonly,
            data_required: base.data_required,
            data_monoxus_otp_field_root: base.data_otp_field_root,
        }
    }
}

impl OtpFieldRootAttributes {
    pub fn new(id: String, disabled: bool) -> Self {
        ui_sdk::otp_field::attrs::OtpFieldRootAttributes::new(id, disabled).into()
    }

    pub fn with_invalid(mut self, invalid: bool) -> Self {
        self.data_invalid = data_invalid_attr(invalid);
        self
    }

    pub fn with_complete(mut self, complete: bool) -> Self {
        self.data_complete = complete.then_some("");
        self
    }

    pub fn with_focused(mut self, focused: bool) -> Self {
        self.data_focused = focused.then_some("");
        self
    }

    pub fn with_filled(mut self, filled: bool) -> Self {
        self.data_filled = filled.then_some("");
        self
    }

    pub fn with_readonly(mut self, read_only: bool) -> Self {
        self.data_readonly = read_only.then_some("");
        self
    }

    pub fn with_required(mut self, required: bool) -> Self {
        self.data_required = required.then_some("");
        self
    }

    pub fn id(&self) -> &str {
        &self.id
    }

    pub fn style(&self) -> &str {
        &self.style
    }

    pub fn aria_disabled(&self) -> Option<&'static str> {
        self.aria_disabled
    }

    pub fn data_disabled(&self) -> Option<&'static str> {
        self.data_disabled
    }

    pub fn data_invalid(&self) -> Option<&'static str> {
        self.data_invalid
    }

    pub fn is_invalid(&self) -> bool {
        self.data_invalid.is_some()
    }

    pub fn data_monoxus_otp_field_root(&self) -> &'static str {
        self.data_monoxus_otp_field_root
    }
}

/// Attribute publisher for the overlaid `<input>` owned by `OtpFieldRoot`.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize)]
pub struct OtpFieldInputAttributes {
    pub id: String,
    pub r#type: &'static str,
    pub autocomplete: &'static str,
    pub inputmode: &'static str,
    pub pattern: Option<&'static str>,
    pub maxlength: usize,
    pub value: String,
    pub placeholder: Option<String>,
    pub disabled: bool,
    pub readonly: bool,
    pub required: bool,
    pub autofocus: bool,
    pub name: Option<String>,
    pub form: Option<String>,
    pub aria_invalid: Option<&'static str>,
    pub aria_describedby: Option<String>,
    pub aria_labelledby: Option<String>,
    pub aria_label: Option<String>,
    pub data_invalid: Option<&'static str>,
    pub style: String,
    pub data_monoxus_otp_field_input: &'static str,
    pub data_otp_field_input_mss: Option<String>,
    pub data_otp_field_input_mse: Option<String>,
}

/// Alias matching compound naming conventions when referenced as hidden input attributes.
pub type OtpFieldHiddenAttributes = OtpFieldInputAttributes;

impl From<ui_sdk::otp_field::attrs::OtpFieldInputAttributes> for OtpFieldInputAttributes {
    fn from(base: ui_sdk::otp_field::attrs::OtpFieldInputAttributes) -> Self {
        Self {
            id: base.id,
            r#type: base.r#type,
            autocomplete: base.autocomplete,
            inputmode: base.inputmode,
            pattern: base.pattern,
            maxlength: base.maxlength,
            value: base.value,
            placeholder: base.placeholder,
            disabled: base.disabled,
            readonly: base.readonly,
            required: base.required,
            autofocus: base.autofocus,
            name: base.name,
            form: base.form,
            aria_invalid: base.aria_invalid,
            aria_describedby: base.aria_describedby,
            aria_labelledby: base.aria_labelledby,
            aria_label: base.aria_label,
            data_invalid: base.data_invalid,
            style: base.style,
            data_monoxus_otp_field_input: base.data_otp_field_input,
            data_otp_field_input_mss: base.data_otp_field_input_mss,
            data_otp_field_input_mse: base.data_otp_field_input_mse,
        }
    }
}

impl OtpFieldInputAttributes {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        id: String,
        mask: bool,
        autocomplete: &'static str,
        inputmode: &'static str,
        pattern: Option<&'static str>,
        maxlength: usize,
        value: String,
        placeholder: Option<String>,
        disabled: bool,
        readonly: bool,
        required: bool,
        autofocus: bool,
        name: Option<String>,
        form: Option<String>,
        text_align: &'static str,
        selection_start: Option<usize>,
        selection_end: Option<usize>,
    ) -> Self {
        ui_sdk::otp_field::attrs::OtpFieldInputAttributes::new(
            id,
            mask,
            autocomplete,
            inputmode,
            pattern,
            maxlength,
            value,
            placeholder,
            disabled,
            readonly,
            required,
            autofocus,
            name,
            form,
            text_align,
            selection_start,
            selection_end,
        )
        .into()
    }

    pub fn with_invalid(mut self, invalid: bool) -> Self {
        self.aria_invalid = invalid.then_some("true");
        self.data_invalid = data_invalid_attr(invalid);
        self
    }

    pub fn with_aria_describedby(mut self, aria_describedby: Option<String>) -> Self {
        self.aria_describedby = aria_describedby;
        self
    }

    pub fn with_aria_labelledby(mut self, aria_labelledby: Option<String>) -> Self {
        self.aria_labelledby = aria_labelledby;
        self
    }

    pub fn with_aria_label(mut self, aria_label: Option<String>) -> Self {
        self.aria_label = aria_label;
        self
    }

    pub fn id(&self) -> &str {
        &self.id
    }

    pub fn input_type(&self) -> &'static str {
        self.r#type
    }

    pub fn autocomplete(&self) -> &'static str {
        self.autocomplete
    }

    pub fn inputmode(&self) -> &'static str {
        self.inputmode
    }

    pub fn pattern(&self) -> Option<&'static str> {
        self.pattern
    }

    pub fn maxlength(&self) -> usize {
        self.maxlength
    }

    pub fn value(&self) -> &str {
        &self.value
    }

    pub fn aria_invalid(&self) -> Option<&'static str> {
        self.aria_invalid
    }

    pub fn aria_describedby(&self) -> Option<&str> {
        self.aria_describedby.as_deref()
    }

    pub fn aria_labelledby(&self) -> Option<&str> {
        self.aria_labelledby.as_deref()
    }

    pub fn aria_label(&self) -> Option<&str> {
        self.aria_label.as_deref()
    }

    pub fn data_invalid(&self) -> Option<&'static str> {
        self.data_invalid
    }

    pub fn style(&self) -> &str {
        &self.style
    }

    pub fn data_monoxus_otp_field_input(&self) -> &'static str {
        self.data_monoxus_otp_field_input
    }
}

/// Attribute publisher for `OtpFieldCell`.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize)]
pub struct OtpFieldCellAttributes {
    pub id: String,
    pub index: usize,
    pub data_active: Option<&'static str>,
    pub data_inactive: Option<&'static str>,
    pub data_disabled: Option<&'static str>,
    pub data_invalid: Option<&'static str>,
    pub data_complete: Option<&'static str>,
    pub data_focused: Option<&'static str>,
    pub data_filled: Option<&'static str>,
    pub data_readonly: Option<&'static str>,
    pub data_required: Option<&'static str>,
    pub data_monoxus_otp_field_cell: &'static str,
}

impl From<ui_sdk::otp_field::attrs::OtpFieldCellAttributes> for OtpFieldCellAttributes {
    fn from(base: ui_sdk::otp_field::attrs::OtpFieldCellAttributes) -> Self {
        Self {
            id: base.id,
            index: base.index,
            data_active: base.data_active,
            data_inactive: base.data_inactive,
            data_disabled: base.data_disabled,
            data_invalid: base.data_invalid,
            data_complete: base.data_complete,
            data_focused: base.data_focused,
            data_filled: base.data_filled,
            data_readonly: base.data_readonly,
            data_required: base.data_required,
            data_monoxus_otp_field_cell: base.data_otp_field_cell,
        }
    }
}

impl OtpFieldCellAttributes {
    pub fn new(id: String, index: usize, is_active: bool, disabled: bool) -> Self {
        ui_sdk::otp_field::attrs::OtpFieldCellAttributes::new(id, index, is_active, disabled).into()
    }

    pub fn with_invalid(mut self, invalid: bool) -> Self {
        self.data_invalid = data_invalid_attr(invalid);
        self
    }

    pub fn with_complete(mut self, complete: bool) -> Self {
        self.data_complete = complete.then_some("");
        self
    }

    pub fn with_focused(mut self, focused: bool) -> Self {
        self.data_focused = focused.then_some("");
        self
    }

    pub fn with_filled(mut self, filled: bool) -> Self {
        self.data_filled = filled.then_some("");
        self
    }

    pub fn with_readonly(mut self, read_only: bool) -> Self {
        self.data_readonly = read_only.then_some("");
        self
    }

    pub fn with_required(mut self, required: bool) -> Self {
        self.data_required = required.then_some("");
        self
    }

    pub fn id(&self) -> &str {
        &self.id
    }

    pub fn index(&self) -> usize {
        self.index
    }

    pub fn is_active(&self) -> bool {
        self.data_active.is_some()
    }

    pub fn is_inactive(&self) -> bool {
        self.data_inactive.is_some()
    }

    pub fn is_disabled(&self) -> bool {
        self.data_disabled.is_some()
    }

    pub fn is_invalid(&self) -> bool {
        self.data_invalid.is_some()
    }

    pub fn data_active(&self) -> Option<&'static str> {
        self.data_active
    }

    pub fn data_inactive(&self) -> Option<&'static str> {
        self.data_inactive
    }

    pub fn data_disabled(&self) -> Option<&'static str> {
        self.data_disabled
    }

    pub fn data_invalid(&self) -> Option<&'static str> {
        self.data_invalid
    }

    pub fn data_monoxus_otp_field_cell(&self) -> &'static str {
        self.data_monoxus_otp_field_cell
    }
}
