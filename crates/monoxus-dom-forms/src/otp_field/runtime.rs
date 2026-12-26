use std::ops::{Deref, DerefMut};
use std::rc::Rc;

use dioxus::prelude::*;
use monoxus_core::{
    host::HostGuard,
    otp_field::{
        OtpFieldCoreRuntime, OtpFieldHostAdapter, use_otp_field_core_runtime_with_host,
    },
};
use ui_sdk::kernel::ChangeEvent;

use monoxus_dom_foundation::foundation::{
    browser::{
        get_element_client_rect, get_input_selection_range, set_input_selection_range,
        set_input_value_by_id,
    },
    host::dom_host,
};

pub use monoxus_core::otp_field::{
    OtpFieldCellContext, try_use_otp_field_cell_context, use_otp_field_cell_context,
};

use super::{
    attrs::{OtpFieldCellAttributes, OtpFieldInputAttributes, OtpFieldRootAttributes},
    state::{OtpFieldDefinition, char_index_to_utf16, utf16_to_char_index},
    types::{OtpFieldAutoComplete, OtpFieldMode, OtpFieldPattern, OtpFieldTextAlign},
};

struct DomOtpFieldHost;

impl OtpFieldHostAdapter for DomOtpFieldHost {
    fn read_selection_chars(&self, input_id: &str, reference_text: &str) -> Option<(usize, usize)> {
        let (u16_s, u16_e) = get_input_selection_range(input_id)?;
        let cs = utf16_to_char_index(reference_text, u16_s);
        let ce = utf16_to_char_index(reference_text, u16_e);
        Some((cs.min(ce), ce.max(cs)))
    }

    fn write_selection_chars(&self, input_id: &str, reference_text: &str, start: usize, end: usize) {
        let u16_s = char_index_to_utf16(reference_text, start);
        let u16_e = char_index_to_utf16(reference_text, end);
        let _ = set_input_selection_range(input_id, u16_s, u16_e);
    }

    fn set_input_value(&self, input_id: &str, value: &str) {
        let _ = set_input_value_by_id(input_id, value);
    }

    fn element_rect(&self, id: &str) -> Option<(f64, f64, f64, f64)> {
        let rect = get_element_client_rect(id)?;
        Some((rect.left(), rect.top(), rect.right(), rect.bottom()))
    }

    fn schedule_sync(&self, on_fire: Rc<dyn Fn()>) -> Option<HostGuard> {
        dom_host().clock().schedule_next_frame(on_fire)
    }

    fn request_submit(&self, input_id: &str) {
        request_dom_form_submit(input_id);
    }
}

#[cfg(target_arch = "wasm32")]
fn request_dom_form_submit(input_id: &str) {
    if input_id.is_empty() {
        return;
    }
    let js_id = encode_js_string(input_id);
    let script = format!(
        r#"(function() {{
  if (typeof document === "undefined") return;
  var el = document.getElementById({js_id});
  if (el && el.form && typeof el.form.requestSubmit === "function") {{
    el.form.requestSubmit();
  }}
}})();"#,
    );
    let _ = dioxus::document::eval(&script);
}

#[cfg(not(target_arch = "wasm32"))]
fn request_dom_form_submit(_input_id: &str) {}

#[cfg(target_arch = "wasm32")]
fn encode_js_string(input: &str) -> String {
    let mut out = String::with_capacity(input.len() + 2);
    out.push('"');
    for ch in input.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            '<' => out.push_str("\\u003c"),
            '>' => out.push_str("\\u003e"),
            '\u{2028}' => out.push_str("\\u2028"),
            '\u{2029}' => out.push_str("\\u2029"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// DOM runtime wrapper around [`OtpFieldCoreRuntime`] preserving branded attribute publishers
/// and direct field/method access via [`Deref`].
#[derive(Clone)]
pub struct OtpFieldRuntime {
    pub core: OtpFieldCoreRuntime,
}

impl Deref for OtpFieldRuntime {
    type Target = OtpFieldCoreRuntime;

    fn deref(&self) -> &Self::Target {
        &self.core
    }
}

impl DerefMut for OtpFieldRuntime {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.core
    }
}

impl AsRef<OtpFieldCoreRuntime> for OtpFieldRuntime {
    fn as_ref(&self) -> &OtpFieldCoreRuntime {
        &self.core
    }
}

impl OtpFieldRuntime {
    /// Builds an immutable branded [`OtpFieldDefinition`] reflecting current reactive configuration.
    pub fn definition(&self) -> OtpFieldDefinition {
        self.core.definition().into()
    }

    /// Derives branded [`OtpFieldRootAttributes`] for `OtpFieldRoot`.
    pub fn root_attributes(&self, custom_id: Option<String>) -> OtpFieldRootAttributes {
        self.core.root_attributes(custom_id).into()
    }

    /// Derives branded [`OtpFieldInputAttributes`] for the internal `<input>`.
    pub fn input_attributes(&self) -> OtpFieldInputAttributes {
        self.core.input_attributes().into()
    }

    /// Derives branded [`OtpFieldCellAttributes`] for `OtpFieldCell` / `OtpFieldInput` at `index`.
    pub fn cell_attributes(
        &self,
        index: usize,
        custom_id: Option<String>,
    ) -> OtpFieldCellAttributes {
        self.core.cell_attributes(index, custom_id).into()
    }
}

/// Initializes reactive signals and non-reactive callback slots for `OtpFieldRoot`.
#[allow(clippy::too_many_arguments)]
pub fn use_otp_field_runtime(
    value: Option<String>,
    default_value: String,
    max_length: usize,
    pattern: OtpFieldPattern,
    paste_transformer: Option<Callback<String, String>>,
    on_value_change: Option<EventHandler<String>>,
    on_complete: Option<EventHandler<String>>,
    text_align: OtpFieldTextAlign,
    input_mode: OtpFieldMode,
    autocomplete: OtpFieldAutoComplete,
    mask: bool,
    mask_char: char,
    disabled: bool,
    read_only: bool,
    required: bool,
    auto_focus: bool,
    placeholder: Option<String>,
    name: Option<String>,
    form: Option<String>,
    scope_id: String,
    root_dom_id: String,
    input_dom_id: String,
) -> OtpFieldRuntime {
    let default_opt = if default_value.is_empty() {
        None
    } else {
        Some(default_value)
    };
    use_otp_field_runtime_with_details(
        value,
        default_opt,
        max_length,
        pattern,
        paste_transformer,
        on_value_change,
        None,
        on_complete,
        text_align,
        input_mode,
        autocomplete,
        mask,
        mask_char,
        disabled,
        read_only,
        required,
        auto_focus,
        placeholder,
        name,
        form,
        scope_id,
        root_dom_id,
        input_dom_id,
    )
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn use_otp_field_runtime_with_details(
    value: Option<String>,
    default_value: Option<String>,
    max_length: usize,
    pattern: OtpFieldPattern,
    paste_transformer: Option<Callback<String, String>>,
    on_value_change: Option<EventHandler<String>>,
    on_value_change_details: Option<EventHandler<ChangeEvent<String>>>,
    on_complete: Option<EventHandler<String>>,
    text_align: OtpFieldTextAlign,
    input_mode: OtpFieldMode,
    autocomplete: OtpFieldAutoComplete,
    mask: bool,
    mask_char: char,
    disabled: bool,
    read_only: bool,
    required: bool,
    auto_focus: bool,
    placeholder: Option<String>,
    name: Option<String>,
    form: Option<String>,
    scope_id: String,
    root_dom_id: String,
    input_dom_id: String,
) -> OtpFieldRuntime {
    let core = use_otp_field_core_runtime_with_host(
        value,
        default_value,
        on_value_change,
        on_value_change_details,
        on_complete,
        max_length,
        pattern,
        paste_transformer,
        text_align,
        input_mode,
        autocomplete,
        mask,
        mask_char,
        disabled,
        read_only,
        required,
        auto_focus,
        placeholder,
        name,
        form,
        None,
        None,
        None,
        scope_id,
        root_dom_id,
        input_dom_id,
        dom_host(),
        Rc::new(DomOtpFieldHost),
    );
    OtpFieldRuntime { core }
}

/// Context providing [`OtpFieldRuntime`] to [`crate::otp_field::OtpFieldCell`] and consumers.
pub type OtpFieldContext = monoxus_core::otp_field::OtpFieldContext<OtpFieldRuntime>;

/// Accesses [`OtpFieldContext`] inside a [`crate::otp_field::OtpFieldRoot`] subtree.
pub fn use_otp_field_context() -> OtpFieldContext {
    use_context::<OtpFieldContext>()
}

/// Optional variant of [`use_otp_field_context`].
pub fn try_use_otp_field_context() -> Option<OtpFieldContext> {
    try_consume_context::<OtpFieldContext>()
}
