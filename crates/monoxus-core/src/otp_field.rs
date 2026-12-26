use std::{cell::RefCell, collections::BTreeMap, fmt, rc::Rc};

use dioxus::core::SuperFrom;
use dioxus::prelude::keyboard_types::Key;
use dioxus::prelude::*;
use ui_sdk::kernel::{ChangeContext, ChangeEvent, ChangeReason, ChangeSource};
use ui_sdk::otp_field::{
    OtpFieldAutoComplete, OtpFieldBuiltinPattern, OtpFieldCellAttributes, OtpFieldCellData,
    OtpFieldDefinition, OtpFieldInputAttributes, OtpFieldMode, OtpFieldNormalizeResult,
    OtpFieldRelationships, OtpFieldRootAttributes, OtpFieldSelection, OtpFieldSnapshot,
    OtpFieldTextAlign, OtpFieldValidationType, PinShiftNavKey, PinSpliceOutcome, apply_pin_splice,
    collapse_pin_selection_to_single_cell, compute_pin_cells, extract_inserted_segment,
    filter_pin_chars_with, initial_focus_selection, normalize_otp_value_with,
    normalize_pin_selection, project_pin_cell_char, replace_pin_value_from_paste_with,
    resolve_otp_field_defaults, resolve_pin_cell_hit, sanitize_pin_value_with,
    should_fire_on_complete, should_prevent_keydown_with, step_pin_single_cell,
    target_selection_for_cell_click, truncate_pin_chars,
};

use crate::foundation::{
    keyboard::{NavKey, translate_nav_key},
    shared::ScopeHandle,
    state::{
        ChangeOutcome, ControllableConfig, ControllableSignal, sync_signal,
        use_controllable_signal_config_with_host,
    },
};
use crate::host::{HostGuard, HostHandle};

/// Runtime-free, zero-leak closure wrapper backing [`OtpFieldPattern::CustomFn`].
#[doc(hidden)]
#[derive(Clone)]
pub struct OtpFieldPatternClosure(Rc<RefCell<dyn FnMut(String) -> bool>>);

impl PartialEq for OtpFieldPatternClosure {
    fn eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.0, &other.0)
    }
}

impl fmt::Debug for OtpFieldPatternClosure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("<closure>")
    }
}

/// Marker type for bare closure `SuperFrom` conversions into [`OtpFieldPattern`].
pub struct OtpPatternClosureMarker;

/// Character/value validation pattern for `OtpFieldRoot`.
///
/// Wraps [`OtpFieldBuiltinPattern`] presets alongside custom predicate callbacks or closures.
#[derive(Clone, Default, PartialEq)]
pub enum OtpFieldPattern {
    #[default]
    Any,
    Digits,
    Alpha,
    Alphanumeric,
    Custom(Callback<String, bool>),
    #[doc(hidden)]
    CustomFn(OtpFieldPatternClosure),
}

impl fmt::Debug for OtpFieldPattern {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Any => f.write_str("OtpFieldPattern::Any"),
            Self::Digits => f.write_str("OtpFieldPattern::Digits"),
            Self::Alpha => f.write_str("OtpFieldPattern::Alpha"),
            Self::Alphanumeric => f.write_str("OtpFieldPattern::Alphanumeric"),
            Self::Custom(_) => f.write_str("OtpFieldPattern::Custom(<callback>)"),
            Self::CustomFn(_) => f.write_str("OtpFieldPattern::CustomFn(<closure>)"),
        }
    }
}

impl From<OtpFieldBuiltinPattern> for OtpFieldPattern {
    fn from(value: OtpFieldBuiltinPattern) -> Self {
        match value {
            OtpFieldBuiltinPattern::Any => Self::Any,
            OtpFieldBuiltinPattern::Digits => Self::Digits,
            OtpFieldBuiltinPattern::Alpha => Self::Alpha,
            OtpFieldBuiltinPattern::Alphanumeric => Self::Alphanumeric,
        }
    }
}

impl<F> SuperFrom<F, OtpPatternClosureMarker> for OtpFieldPattern
where
    F: FnMut(String) -> bool + 'static,
{
    fn super_from(input: F) -> Self {
        Self::custom(input)
    }
}

/// Optional [`OtpFieldPattern`] prop wrapper distinguishing omitted `pattern` (which inherits
/// `validation_type`, defaulting to [`OtpFieldValidationType::Numeric`] -> [`OtpFieldPattern::Digits`])
/// from an explicitly supplied [`OtpFieldPattern::Any`] or custom predicate.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct OptionalOtpFieldPattern(pub Option<OtpFieldPattern>);

impl OptionalOtpFieldPattern {
    pub fn into_option(self) -> Option<OtpFieldPattern> {
        self.0
    }
}

impl From<OtpFieldPattern> for OptionalOtpFieldPattern {
    fn from(value: OtpFieldPattern) -> Self {
        Self(Some(value))
    }
}

impl From<Option<OtpFieldPattern>> for OptionalOtpFieldPattern {
    fn from(value: Option<OtpFieldPattern>) -> Self {
        Self(value)
    }
}

impl From<OtpFieldBuiltinPattern> for OptionalOtpFieldPattern {
    fn from(value: OtpFieldBuiltinPattern) -> Self {
        Self(Some(OtpFieldPattern::from(value)))
    }
}

impl From<Callback<String, bool>> for OptionalOtpFieldPattern {
    fn from(cb: Callback<String, bool>) -> Self {
        Self(Some(OtpFieldPattern::Custom(cb)))
    }
}

impl<F> SuperFrom<F, OtpPatternClosureMarker> for OptionalOtpFieldPattern
where
    F: FnMut(String) -> bool + 'static,
{
    fn super_from(input: F) -> Self {
        Self(Some(OtpFieldPattern::custom(input)))
    }
}

/// Resolves the effective [`OtpFieldPattern`], [`OtpFieldValidationType`], and [`OtpFieldMode`]
/// for an `OtpField`, delegating built-in defaults and precedence to
/// [`ui_sdk::otp_field::resolve_otp_field_defaults`].
pub fn resolve_otp_field_pattern_and_mode(
    pattern: Option<OtpFieldPattern>,
    validation_type: Option<OtpFieldValidationType>,
    input_mode: OtpFieldMode,
) -> (OtpFieldPattern, OtpFieldValidationType, OtpFieldMode) {
    match pattern {
        None => {
            let (builtin, vt, mode) =
                resolve_otp_field_defaults(None, validation_type, input_mode);
            (OtpFieldPattern::from(builtin), vt, mode)
        }
        Some(pat) => {
            if let Some(builtin) = pat.as_builtin() {
                let (resolved_builtin, vt, mode) =
                    resolve_otp_field_defaults(Some(builtin), validation_type, input_mode);
                (OtpFieldPattern::from(resolved_builtin), vt, mode)
            } else {
                let (_, vt, mode) = resolve_otp_field_defaults(None, validation_type, input_mode);
                (pat, vt, mode)
            }
        }
    }
}

impl OtpFieldPattern {
    /// Constructs a runtime-free custom predicate pattern without allocating a Dioxus `Callback`.
    pub fn custom<F>(predicate: F) -> Self
    where
        F: FnMut(String) -> bool + 'static,
    {
        Self::CustomFn(OtpFieldPatternClosure(Rc::new(RefCell::new(predicate))))
    }

    /// Returns the matching [`OtpFieldBuiltinPattern`] for built-in presets, or `None` for custom predicates.
    pub const fn as_builtin(&self) -> Option<OtpFieldBuiltinPattern> {
        match self {
            Self::Any => Some(OtpFieldBuiltinPattern::Any),
            Self::Digits => Some(OtpFieldBuiltinPattern::Digits),
            Self::Alpha => Some(OtpFieldBuiltinPattern::Alpha),
            Self::Alphanumeric => Some(OtpFieldBuiltinPattern::Alphanumeric),
            Self::Custom(_) | Self::CustomFn(_) => None,
        }
    }

    /// Returns the HTML `pattern` attribute hint when backed by a built-in preset.
    pub const fn html_pattern(&self) -> Option<&'static str> {
        match self.as_builtin() {
            Some(builtin) => builtin.html_pattern(),
            None => None,
        }
    }

    /// Evaluates whether `value` satisfies this pattern.
    pub fn matches_str(&self, value: &str) -> bool {
        match self {
            Self::Any => OtpFieldBuiltinPattern::Any.matches_str(value),
            Self::Digits => OtpFieldBuiltinPattern::Digits.matches_str(value),
            Self::Alpha => OtpFieldBuiltinPattern::Alpha.matches_str(value),
            Self::Alphanumeric => OtpFieldBuiltinPattern::Alphanumeric.matches_str(value),
            Self::Custom(cb) => cb.call(value.to_string()),
            Self::CustomFn(closure) => (closure.0.borrow_mut())(value.to_string()),
        }
    }
}

/// Sanitizes `raw` against a [`OtpFieldPattern`] and `max_length`.
pub fn sanitize_pin_value(raw: &str, max_length: usize, pattern: &OtpFieldPattern) -> String {
    sanitize_pin_value_with(raw, max_length, |s| pattern.matches_str(s))
}

/// Filters `raw` character-by-character against a [`OtpFieldPattern`] and truncates to `max_length`.
pub fn filter_pin_chars(raw: &str, max_length: usize, pattern: &OtpFieldPattern) -> String {
    filter_pin_chars_with(raw, max_length, |s| pattern.matches_str(s))
}

/// Applies a paste/autofill splice using optional Dioxus [`Callback`] transformer and [`OtpFieldPattern`].
pub fn apply_pin_splice_with_callbacks(
    current: &str,
    selection_start: Option<usize>,
    selection_end: Option<usize>,
    inserted: &str,
    max_length: usize,
    paste_transformer: Option<&Callback<String, String>>,
    pattern: &OtpFieldPattern,
) -> PinSpliceOutcome {
    apply_pin_splice(
        current,
        selection_start,
        selection_end,
        inserted,
        max_length,
        |raw| match paste_transformer {
            Some(cb) => cb.call(raw.to_string()),
            None => raw.to_string(),
        },
        |s| pattern.matches_str(s),
    )
}

/// Replaces the `OtpField` value from index `0` using optional Dioxus [`Callback`] transformer
/// and [`OtpFieldPattern`].
pub fn replace_pin_value_from_paste_with_callbacks(
    raw_paste: &str,
    max_length: usize,
    paste_transformer: Option<&Callback<String, String>>,
    pattern: &OtpFieldPattern,
) -> Option<(String, usize)> {
    let transform = paste_transformer.map(|cb| move |raw: &str| cb.call(raw.to_string()));
    replace_pin_value_from_paste_with(raw_paste, max_length, transform, |s| pattern.matches_str(s))
}

/// Minimal host-substrate adapter for `OtpField` `<input>` mirroring, cell rect hit-testing,
/// deferred next-frame/timer sync, and native form `auto_submit`.
pub trait OtpFieldHostAdapter: 'static {
    /// Reads the host `<input>` selection as `(start_char, end_char)` indices in `reference_text`.
    fn read_selection_chars(&self, input_id: &str, reference_text: &str) -> Option<(usize, usize)>;

    /// Writes the host `<input>` selection as `(start_char, end_char)` indices in `reference_text`.
    fn write_selection_chars(&self, input_id: &str, reference_text: &str, start: usize, end: usize);

    /// Writes the host `<input>` text value.
    fn set_input_value(&self, input_id: &str, value: &str);

    /// Returns `(left, top, right, bottom)` client/global rect for the cell element `id`.
    fn element_rect(&self, id: &str) -> Option<(f64, f64, f64, f64)>;

    /// Schedules a deferred next-frame / 0ms sync callback, returning an optional RAII guard.
    fn schedule_sync(&self, on_fire: Rc<dyn Fn()>) -> Option<HostGuard>;

    /// Requests native `<form>` submission for the `<input>` identified by `input_id` when
    /// `auto_submit` is enabled and completion triggers.
    fn request_submit(&self, _input_id: &str) {}
}

/// No-op [`OtpFieldHostAdapter`] for headless/unit-test environments.
#[derive(Clone, Copy, Debug, Default)]
pub struct NoopOtpFieldHost;

impl OtpFieldHostAdapter for NoopOtpFieldHost {
    fn read_selection_chars(
        &self,
        _input_id: &str,
        _reference_text: &str,
    ) -> Option<(usize, usize)> {
        None
    }

    fn write_selection_chars(
        &self,
        _input_id: &str,
        _reference_text: &str,
        _start: usize,
        _end: usize,
    ) {
    }

    fn set_input_value(&self, _input_id: &str, _value: &str) {}

    fn element_rect(&self, _id: &str) -> Option<(f64, f64, f64, f64)> {
        None
    }

    fn schedule_sync(&self, _on_fire: Rc<dyn Fn()>) -> Option<HostGuard> {
        None
    }
}

/// Host-neutral reactive runtime for `OtpField` managing value sanitization, selection mirroring,
/// cell hit-testing, keyboard/pointer/paste orchestration, `on_complete` edge detection, and
/// `auto_submit` dispatch across DOM and GPU host lanes.
#[derive(Clone)]
pub struct OtpFieldStateBag {
    pub value: Signal<String>,
    pub value_ctl: ControllableSignal<String>,
    pub is_controlled: Signal<bool>,
    pub max_length: Signal<usize>,
    pub pattern: Rc<RefCell<OtpFieldPattern>>,
    pub paste_transformer: CopyValue<Option<Callback<String, String>>>,
    pub normalize_value: CopyValue<Option<Callback<String, String>>>,
    pub on_value_change: CopyValue<Option<EventHandler<String>>>,
    pub on_complete: CopyValue<Option<EventHandler<String>>>,
    pub on_value_complete: CopyValue<Option<EventHandler<String>>>,
    pub on_value_invalid: CopyValue<Option<EventHandler<String>>>,
    pub validation_type: Signal<Option<OtpFieldValidationType>>,
    pub auto_submit: Signal<bool>,
    pub last_complete_value: Rc<RefCell<String>>,
    pub selection: Signal<OtpFieldSelection>,
    pub prev_selection: Rc<RefCell<OtpFieldSelection>>,
    pub is_focused: Signal<bool>,
    pub is_hovering: Signal<bool>,
    pub text_align: Signal<OtpFieldTextAlign>,
    pub input_mode: Signal<OtpFieldMode>,
    pub autocomplete: Signal<OtpFieldAutoComplete>,
    pub mask: Signal<bool>,
    pub mask_char: Signal<char>,
    pub disabled: Signal<bool>,
    pub read_only: Signal<bool>,
    pub required: Signal<bool>,
    pub invalid: Signal<bool>,
    pub aria_describedby: Signal<Option<String>>,
    pub aria_labelledby: Signal<Option<String>>,
    pub aria_label: Signal<Option<String>>,
    pub auto_focus: Signal<bool>,
    pub placeholder: Signal<Option<String>>,
    pub name: Signal<Option<String>>,
    pub form: Signal<Option<String>>,
    pub scope_id: Signal<String>,
    pub root_dom_id: Signal<String>,
    pub input_dom_id: Signal<String>,
    pub cell_ids: Rc<RefCell<BTreeMap<usize, String>>>,
    pub pointer_target_selection: Rc<RefCell<Option<OtpFieldSelection>>>,
    pub pointer_down_active: Rc<RefCell<bool>>,
    nav_sync_guard: Rc<RefCell<Option<HostGuard>>>,
    controlled_sync_guard: Rc<RefCell<Option<HostGuard>>>,
    adapter: Rc<dyn OtpFieldHostAdapter>,
}

impl AsRef<OtpFieldStateBag> for OtpFieldStateBag {
    fn as_ref(&self) -> &OtpFieldStateBag {
        self
    }
}

impl OtpFieldStateBag {
    /// Drops any pending deferred host sync guards.
    pub fn clear_timers(&self) {
        drop(self.nav_sync_guard.borrow_mut().take());
        drop(self.controlled_sync_guard.borrow_mut().take());
    }

    /// Returns the deterministic [`OtpFieldRelationships`] for the current scope.
    pub fn relationships(&self) -> OtpFieldRelationships {
        let scope = ScopeHandle::root("otp-field").child((self.scope_id)());
        OtpFieldRelationships::new(scope)
    }

    /// Builds an immutable [`OtpFieldDefinition`] reflecting current reactive configuration.
    pub fn definition(&self) -> OtpFieldDefinition {
        let scope = ScopeHandle::root("otp-field").child((self.scope_id)());
        let builtin = self
            .pattern
            .borrow()
            .as_builtin()
            .unwrap_or(OtpFieldBuiltinPattern::Any);
        OtpFieldDefinition::new(scope)
            .with_max_length((self.max_length)())
            .with_builtin_pattern(builtin)
            .with_validation_type((self.validation_type)())
            .with_text_align((self.text_align)())
            .with_input_mode((self.input_mode)())
            .with_autocomplete((self.autocomplete)())
            .with_mask((self.mask)())
            .with_mask_char((self.mask_char)())
            .with_disabled((self.disabled)())
            .with_read_only((self.read_only)())
            .with_required((self.required)())
            .with_invalid((self.invalid)())
            .with_auto_focus((self.auto_focus)())
            .with_placeholder((self.placeholder)())
            .with_name((self.name)())
            .with_form((self.form)())
    }

    /// Returns the current value string.
    pub fn current_value(&self) -> String {
        (self.value)()
    }

    pub fn is_complete(&self) -> bool {
        let max_len = (self.max_length)();
        max_len > 0 && (self.value)().chars().count() >= max_len
    }

    pub fn is_filled(&self) -> bool {
        !(self.value)().is_empty()
    }

    /// Returns a full reactive [`OtpFieldSnapshot`] for consumers and `render_children`.
    pub fn snapshot(&self) -> OtpFieldSnapshot {
        self.definition().snapshot(
            &(self.value)(),
            (self.selection)(),
            (self.is_focused)(),
            (self.is_hovering)(),
        )
    }

    /// Returns projected cell state for `index`.
    pub fn cell_data(&self, index: usize) -> OtpFieldCellData {
        let value = (self.value)();
        let max_len = (self.max_length)();
        let cells = compute_pin_cells(
            &value,
            max_len,
            (self.selection)(),
            (self.is_focused)(),
            (self.disabled)(),
        );
        cells.into_iter().nth(index).unwrap_or(OtpFieldCellData {
            index,
            char: None,
            is_active: false,
            has_fake_caret: false,
        })
    }

    /// Projects the rendered display character for `cell`, applying `mask` and `mask_char`.
    pub fn display_char_for_cell(&self, data: &OtpFieldCellData) -> Option<char> {
        project_pin_cell_char(data.char, (self.mask)(), (self.mask_char)())
    }

    /// Derives [`OtpFieldRootAttributes`] for `OtpFieldRoot`.
    pub fn root_attributes(&self, custom_id: Option<String>) -> OtpFieldRootAttributes {
        let def = self.definition();
        let resolved_id = custom_id.unwrap_or_else(|| (self.root_dom_id)());
        def.root_attributes(Some(resolved_id))
            .with_complete(self.is_complete())
            .with_focused((self.is_focused)() && !def.is_disabled())
            .with_filled(self.is_filled())
            .with_readonly(def.is_read_only())
            .with_required(def.is_required())
    }

    /// Alias for [`Self::root_attributes`].
    pub fn root_attrs(&self, custom_id: Option<String>) -> OtpFieldRootAttributes {
        self.root_attributes(custom_id)
    }

    /// Derives [`OtpFieldInputAttributes`] for the internal `<input>`.
    pub fn input_attributes(&self) -> OtpFieldInputAttributes {
        let html_pattern = self.pattern.borrow().html_pattern();
        self.definition()
            .input_attributes(
                Some((self.input_dom_id)()),
                &(self.value)(),
                (self.selection)(),
                html_pattern,
            )
            .with_aria_describedby((self.aria_describedby)())
            .with_aria_labelledby((self.aria_labelledby)())
            .with_aria_label((self.aria_label)())
    }

    /// Derives [`OtpFieldCellAttributes`] for `OtpFieldCell` / `OtpFieldInput` at `index`.
    pub fn cell_attributes(
        &self,
        index: usize,
        custom_id: Option<String>,
    ) -> OtpFieldCellAttributes {
        let def = self.definition();
        let data = self.cell_data(index);
        def.cell_attributes(index, custom_id, data.is_active)
            .with_complete(self.is_complete())
            .with_focused((self.is_focused)() && !def.is_disabled())
            .with_filled(data.char.is_some())
            .with_readonly(def.is_read_only())
            .with_required(def.is_required())
    }

    /// Alias for [`Self::cell_attributes`].
    pub fn cell_attrs(&self, index: usize, custom_id: Option<String>) -> OtpFieldCellAttributes {
        self.cell_attributes(index, custom_id)
    }

    /// Normalizes `raw` against the active pattern, optional `normalize_value` callback,
    /// and `max_length`, firing `on_value_invalid` if any non-whitespace character was rejected.
    pub fn normalize_input(&self, raw: &str) -> OtpFieldNormalizeResult {
        let max_len = *self.max_length.peek();
        let pat = self.pattern.borrow().clone();
        let norm_cb = self.normalize_value.try_read().ok().and_then(|s| *s);
        let res = normalize_otp_value_with(
            raw,
            max_len,
            |s| pat.matches_str(s),
            norm_cb.map(|cb| move |s: &str| cb.call(s.to_string())),
        );
        if res.rejected
            && let Some(cb) = self.on_value_invalid.try_read().ok().and_then(|s| *s)
        {
            cb.call(raw.to_string());
        }
        res
    }

    /// Registers an `OtpFieldCell` element ID for pointer-to-cell hit resolution.
    pub fn register_cell(&self, index: usize, id: String) {
        let mut cells = self.cell_ids.borrow_mut();
        if cells.get(&index) != Some(&id) {
            cells.insert(index, id);
        }
    }

    /// Alias for [`Self::register_cell`].
    pub fn register_cell_id(&self, index: usize, id: String) {
        self.register_cell(index, id);
    }

    /// Unregisters an `OtpFieldCell` element ID when the cell unmounts.
    pub fn unregister_cell(&self, index: usize, id: &str) {
        let mut cells = self.cell_ids.borrow_mut();
        if cells.get(&index).map(String::as_str) == Some(id) {
            cells.remove(&index);
        }
    }

    /// Alias for [`Self::unregister_cell`].
    pub fn unregister_cell_id(&self, index: usize, id: &str) {
        self.unregister_cell(index, id);
    }

    pub fn apply_selection_state(&mut self, next: OtpFieldSelection) {
        *self.prev_selection.borrow_mut() = next;
        sync_signal(&mut self.selection, next);
    }

    pub fn set_hovering(&mut self, hovering: bool) {
        sync_signal(&mut self.is_hovering, hovering);
    }

    fn selection_target(norm: OtpFieldSelection) -> Option<(usize, usize)> {
        Some((norm.start?, norm.end?))
    }

    fn read_host_selection_chars(&self, reference_text: &str) -> Option<(usize, usize)> {
        let input_id = self.input_dom_id.peek().clone();
        self.adapter.read_selection_chars(&input_id, reference_text)
    }

    fn write_host_selection_chars(&self, reference_text: &str, start: usize, end: usize) {
        let input_id = self.input_dom_id.peek().clone();
        self.adapter
            .write_selection_chars(&input_id, reference_text, start, end);
    }

    fn write_host_selection_for_norm(&self, reference_text: &str, norm: OtpFieldSelection) {
        if let Some((ds, de)) = Self::selection_target(norm) {
            self.write_host_selection_chars(reference_text, ds, de);
        }
    }

    fn set_host_input_value(&self, value: &str) {
        let input_id = self.input_dom_id.peek().clone();
        self.adapter.set_input_value(&input_id, value);
    }

    fn cell_rects(&self) -> Vec<(usize, (f64, f64, f64, f64))> {
        let max_len = *self.max_length.peek();
        let cell_entries: Vec<(usize, String)> = {
            let cells = self.cell_ids.borrow();
            cells
                .iter()
                .filter(|(idx, _)| **idx < max_len)
                .map(|(idx, id)| (*idx, id.clone()))
                .collect()
        };
        cell_entries
            .into_iter()
            .filter_map(|(idx, id)| self.adapter.element_rect(&id).map(|rect| (idx, rect)))
            .collect()
    }

    /// Synchronizes selection state from the host `<input>` element.
    pub fn sync_selection_from_dom(&mut self) {
        if !*self.is_focused.peek() || *self.disabled.peek() {
            self.apply_selection_state(OtpFieldSelection::empty());
            return;
        }
        let val = self.value.peek().clone();
        let max_len = *self.max_length.peek();
        let prev = *self.prev_selection.borrow();

        if let Some((cs, ce)) = self.read_host_selection_chars(&val) {
            let norm = collapse_pin_selection_to_single_cell(
                &val,
                normalize_pin_selection(&val, Some(cs), Some(ce), prev, max_len),
                max_len,
            );
            if let Some((target_s, target_e)) = Self::selection_target(norm)
                && (target_s, target_e) != (cs, ce)
            {
                self.write_host_selection_chars(&val, target_s, target_e);
            }
            self.apply_selection_state(norm);
        } else if self.selection.peek().start.is_none() {
            let fallback = collapse_pin_selection_to_single_cell(
                &val,
                initial_focus_selection(&val, max_len),
                max_len,
            );
            self.apply_selection_state(fallback);
        }
    }

    /// Resolves pointer coordinates to a target cell selection on `pointerdown`.
    pub fn handle_pointer_down(&mut self, client_x: f64, client_y: f64) -> bool {
        if *self.disabled.peek() {
            *self.pointer_target_selection.borrow_mut() = None;
            *self.pointer_down_active.borrow_mut() = false;
            return false;
        }
        let max_len = *self.max_length.peek();
        let cell_rects = self.cell_rects();
        let val = self.value.peek().clone();
        if let Some(idx) = resolve_pin_cell_hit(&cell_rects, client_x, client_y) {
            *self.pointer_down_active.borrow_mut() = true;
            let target = target_selection_for_cell_click(idx, val.chars().count(), max_len);
            *self.pointer_target_selection.borrow_mut() = Some(target);
            self.write_host_selection_for_norm(&val, target);
            self.apply_selection_state(target);
            true
        } else {
            *self.pointer_down_active.borrow_mut() = false;
            *self.pointer_target_selection.borrow_mut() = None;
            false
        }
    }

    /// Suppresses host drag-selection while a pointer press started inside a cell.
    pub fn handle_pointer_move(
        &mut self,
        _client_x: f64,
        _client_y: f64,
        buttons_held: bool,
    ) -> bool {
        if *self.disabled.peek() || !buttons_held {
            *self.pointer_down_active.borrow_mut() = false;
            return false;
        }
        *self.pointer_down_active.borrow()
    }

    /// Finalizes pointer-driven cell selection on `pointerup`.
    pub fn handle_pointer_up(&mut self, _client_x: f64, _client_y: f64) {
        *self.pointer_down_active.borrow_mut() = false;
        if *self.disabled.peek() {
            *self.pointer_target_selection.borrow_mut() = None;
            self.sync_selection_from_dom();
            return;
        }
        if !*self.is_focused.peek() {
            return;
        }
        let Some(target) = self.pointer_target_selection.borrow_mut().take() else {
            self.sync_selection_from_dom();
            return;
        };
        let val = self.value.peek().clone();
        let max_len = *self.max_length.peek();
        let single = collapse_pin_selection_to_single_cell(&val, target, max_len);
        self.write_host_selection_for_norm(&val, single);
        self.apply_selection_state(single);
    }

    /// Handles `<input>` focus gain.
    pub fn handle_focus(&mut self) {
        if *self.disabled.peek() {
            *self.pointer_target_selection.borrow_mut() = None;
            return;
        }
        self.is_focused.set(true);
        let val = self.value.peek().clone();
        let max_len = *self.max_length.peek();
        let init_sel = collapse_pin_selection_to_single_cell(
            &val,
            self.pointer_target_selection
                .borrow_mut()
                .take()
                .unwrap_or_else(|| initial_focus_selection(&val, max_len)),
            max_len,
        );
        self.write_host_selection_for_norm(&val, init_sel);
        self.apply_selection_state(init_sel);
    }

    /// Handles `<input>` blur.
    pub fn handle_blur(&mut self) {
        *self.pointer_target_selection.borrow_mut() = None;
        *self.pointer_down_active.borrow_mut() = false;
        self.is_focused.set(false);
        self.apply_selection_state(OtpFieldSelection::empty());
    }

    /// Handles `<input>` `keydown`; returns `true` when `prevent_default()` should be called.
    pub fn handle_keydown(
        &mut self,
        key: &Key,
        ctrl_or_meta: bool,
        shift: bool,
        is_composing: bool,
    ) -> bool {
        *self.pointer_target_selection.borrow_mut() = None;
        if *self.disabled.peek() || *self.read_only.peek() {
            return false;
        }
        let nav = translate_nav_key(key);
        if ctrl_or_meta && !is_composing {
            if matches!(key, Key::Character(s) if s.eq_ignore_ascii_case("a")) {
                return true;
            }
            if matches!(nav, Some(NavKey::Backspace | NavKey::Delete)) {
                self.set_host_input_value("");
                let collapsed = OtpFieldSelection::collapsed(0);
                self.write_host_selection_chars("", 0, 0);
                self.apply_selection_state(collapsed);
                self.commit_value(String::new());
                return true;
            }
        }
        if shift && !ctrl_or_meta && !is_composing {
            let nav_key = match nav {
                Some(NavKey::ArrowLeft) => Some(PinShiftNavKey::ArrowLeft),
                Some(NavKey::ArrowRight) => Some(PinShiftNavKey::ArrowRight),
                Some(NavKey::Home) => Some(PinShiftNavKey::Home),
                Some(NavKey::End) => Some(PinShiftNavKey::End),
                _ => None,
            };
            if let Some(nav_key) = nav_key {
                let val = self.value.peek().clone();
                let max_len = *self.max_length.peek();
                let current = *self.selection.peek();
                let next = step_pin_single_cell(&val, max_len, current, nav_key);
                self.write_host_selection_for_norm(&val, next);
                self.apply_selection_state(next);
                return true;
            }
        }
        if let Key::Character(s) = key {
            let pat = self.pattern.borrow().clone();
            let norm_cb = self.normalize_value.try_read().ok().and_then(|cb| *cb);
            let prevented = if let Some(cb) = norm_cb {
                let normalized = cb.call(s.to_string());
                should_prevent_keydown_with(&normalized, ctrl_or_meta, is_composing, |k| {
                    pat.matches_str(k)
                })
            } else {
                should_prevent_keydown_with(s, ctrl_or_meta, is_composing, |k| pat.matches_str(k))
            };
            if prevented {
                if let Some(cb) = self.on_value_invalid.try_read().ok().and_then(|h| *h) {
                    cb.call(s.to_string());
                }
                return true;
            }
        }
        if matches!(
            nav,
            Some(
                NavKey::ArrowLeft
                    | NavKey::ArrowRight
                    | NavKey::ArrowUp
                    | NavKey::ArrowDown
                    | NavKey::Home
                    | NavKey::End
            )
        ) {
            let runtime = self.clone();
            drop(self.nav_sync_guard.borrow_mut().take());
            let guard = self.adapter.schedule_sync(Rc::new(move || {
                let mut runtime = runtime.clone();
                runtime.sync_selection_from_dom();
            }));
            *self.nav_sync_guard.borrow_mut() = guard;
        }
        false
    }

    fn apply_paste(&mut self, raw_paste: &str) -> bool {
        *self.pointer_target_selection.borrow_mut() = None;
        *self.pointer_down_active.borrow_mut() = false;
        let max_len = *self.max_length.peek();
        let transformer = self.paste_transformer.try_read().ok().and_then(|s| *s);
        let transformed = match transformer {
            Some(cb) => cb.call(raw_paste.to_string()),
            None => raw_paste.to_string(),
        };
        let norm_res = self.normalize_input(&transformed);
        if norm_res.value.is_empty() {
            return false;
        }
        let next_val = norm_res.value;
        let next_caret = next_val.chars().count().min(max_len);

        let norm = collapse_pin_selection_to_single_cell(
            &next_val,
            normalize_pin_selection(
                &next_val,
                Some(next_caret),
                Some(next_caret),
                OtpFieldSelection::empty(),
                max_len,
            ),
            max_len,
        );
        self.set_host_input_value(&next_val);
        self.write_host_selection_for_norm(&next_val, norm);
        self.apply_selection_state(norm);
        self.commit_value(next_val);
        true
    }

    /// Handles `<input>` `oninput`, covering single-char edits, deletions, and multi-char paste/autofill.
    pub fn handle_input(&mut self, raw: String) {
        let prev_val = self.value.peek().clone();
        let prev_sel = *self.prev_selection.borrow();
        *self.pointer_target_selection.borrow_mut() = None;
        *self.pointer_down_active.borrow_mut() = false;
        let max_len = *self.max_length.peek();

        if *self.disabled.peek() || *self.read_only.peek() {
            self.set_host_input_value(&prev_val);
            return;
        }

        let inserted = extract_inserted_segment(&prev_val, &raw, prev_sel.start, prev_sel.end);
        if inserted.chars().count() > 1 {
            if !self.apply_paste(&inserted) {
                self.set_host_input_value(&prev_val);
                let restored = collapse_pin_selection_to_single_cell(&prev_val, prev_sel, max_len);
                self.write_host_selection_for_norm(&prev_val, restored);
                self.apply_selection_state(restored);
            }
            return;
        }

        let dom_sel = self.read_host_selection_chars(&raw);
        let next_val = self.normalize_input(&raw).value;
        let target_sel = if next_val != raw {
            self.set_host_input_value(&next_val);
            let next_chars = next_val.chars().count();
            let norm = if next_val == prev_val {
                let raw_s = prev_sel.start.unwrap_or(next_chars).min(next_chars);
                let raw_e = prev_sel.end.unwrap_or(next_chars).min(next_chars);
                normalize_pin_selection(&next_val, Some(raw_s), Some(raw_e), prev_sel, max_len)
            } else {
                let (ds, de) = dom_sel.unwrap_or((next_chars, next_chars));
                normalize_pin_selection(
                    &next_val,
                    Some(ds.min(next_chars)),
                    Some(de.min(next_chars)),
                    OtpFieldSelection::empty(),
                    max_len,
                )
            };
            let single = collapse_pin_selection_to_single_cell(&next_val, norm, max_len);
            self.write_host_selection_for_norm(&next_val, single);
            single
        } else {
            let (ds, de) = dom_sel.unwrap_or_else(|| {
                let l = next_val.chars().count();
                (l, l)
            });
            let norm = collapse_pin_selection_to_single_cell(
                &next_val,
                normalize_pin_selection(
                    &next_val,
                    Some(ds),
                    Some(de),
                    OtpFieldSelection::empty(),
                    max_len,
                ),
                max_len,
            );
            if let Some((target_s, target_e)) = Self::selection_target(norm)
                && (target_s, target_e) != (ds, de)
            {
                self.write_host_selection_chars(&next_val, target_s, target_e);
            }
            norm
        };

        self.apply_selection_state(target_sel);
        self.commit_value(next_val);
    }

    /// Handles `<input>` `onpaste` with `paste_transformer` and flush-from-0 replacement.
    pub fn handle_paste(&mut self, pasted: &str) {
        if *self.disabled.peek() || *self.read_only.peek() {
            return;
        }
        let _ = self.apply_paste(pasted);
    }

    /// Commits a sanitized value, notifying `on_value_change` and `on_complete` (uncontrolled).
    pub fn commit_value(&mut self, next: String) {
        let _ = self.commit_value_with_context(
            next,
            ChangeContext::new(ChangeReason::Input, ChangeSource::Keyboard),
        );
    }

    /// Commits a sanitized value with explicit [`ChangeContext`].
    pub fn commit_value_with_context(&mut self, next: String, ctx: ChangeContext) -> ChangeOutcome {
        let max_len = *self.max_length.peek();
        let controlled = self.value_ctl.is_controlled();
        let outcome = self.value_ctl.set_with_context(next.clone(), ctx);
        if !outcome.is_accepted() {
            return outcome;
        }
        if !controlled {
            self.check_and_fire_on_complete(&next, max_len);
        } else {
            let runtime = self.clone();
            drop(self.controlled_sync_guard.borrow_mut().take());
            let guard = self.adapter.schedule_sync(Rc::new(move || {
                let expected = runtime.value.peek().clone();
                runtime.set_host_input_value(&expected);
                if *runtime.is_focused.peek() {
                    let sel = *runtime.selection.peek();
                    if let (Some(s), Some(e)) = (sel.start, sel.end) {
                        let len = expected.chars().count();
                        runtime.write_host_selection_chars(&expected, s.min(len), e.min(len));
                    }
                }
            }));
            *self.controlled_sync_guard.borrow_mut() = guard;
        }
        outcome
    }

    /// Evaluates edge-transition completion against `last_complete_value`, invokes
    /// `on_complete` / `on_value_complete`, and triggers host `request_submit` when `auto_submit`
    /// is enabled.
    ///
    /// Returns `true` when completion newly triggered on this call.
    pub fn check_and_fire_on_complete(&self, current: &str, max_len: usize) -> bool {
        let should_fire = {
            let mut last = self.last_complete_value.borrow_mut();
            let fire = should_fire_on_complete(&last, current, max_len);
            *last = current.to_string();
            fire
        };
        if should_fire {
            if let Some(handler) = self.on_complete.try_read().ok().and_then(|s| *s) {
                handler.call(current.to_string());
            }
            if let Some(handler) = self.on_value_complete.try_read().ok().and_then(|s| *s) {
                handler.call(current.to_string());
            }
            if *self.auto_submit.peek() {
                let input_id = self.input_dom_id.peek().clone();
                self.adapter.request_submit(&input_id);
            }
        }
        should_fire
    }

    /// Alias for [`Self::check_and_fire_on_complete`] using the current `max_length`.
    pub fn maybe_emit_complete(&self, value: &str) -> bool {
        let max_len = *self.max_length.peek();
        self.check_and_fire_on_complete(value, max_len)
    }

    /// Restores value and host `<input>` state to `initial`.
    pub fn reset_to(&mut self, initial: &str) {
        *self.pointer_target_selection.borrow_mut() = None;
        *self.pointer_down_active.borrow_mut() = false;
        let max_len = *self.max_length.peek();
        let pat = self.pattern.borrow().clone();
        let sanitized = truncate_pin_chars(&sanitize_pin_value(initial, max_len, &pat), max_len);
        self.set_host_input_value(&sanitized);

        if *self.is_focused.peek() {
            let sel = initial_focus_selection(&sanitized, max_len);
            self.write_host_selection_for_norm(&sanitized, sel);
            self.apply_selection_state(sel);
        } else {
            self.apply_selection_state(OtpFieldSelection::empty());
        }

        *self.last_complete_value.borrow_mut() = sanitized.clone();
        self.value_ctl.set_with_context(
            sanitized,
            ChangeContext::new(ChangeReason::Reset, ChangeSource::Programmatic),
        );
    }
}

pub type OtpFieldCoreRuntime = OtpFieldStateBag;

/// Initializes reactive signals, callback slots, and host adapter for `OtpFieldRoot`.
#[allow(clippy::too_many_arguments)]
pub fn use_otp_field_core_runtime_with_host(
    value: Option<String>,
    default_value: Option<String>,
    on_value_change: Option<EventHandler<String>>,
    on_value_change_details: Option<EventHandler<ChangeEvent<String>>>,
    on_complete: Option<EventHandler<String>>,
    max_length: usize,
    pattern: OtpFieldPattern,
    paste_transformer: Option<Callback<String, String>>,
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
    aria_label: Option<String>,
    aria_labelledby: Option<String>,
    aria_describedby: Option<String>,
    scope_id: String,
    root_dom_id: String,
    input_dom_id: String,
    host: HostHandle,
    adapter: Rc<dyn OtpFieldHostAdapter>,
) -> OtpFieldCoreRuntime {
    let effective_max = max_length.max(1);
    let has_explicit_default = default_value.is_some();
    let pattern_for_sanitize = pattern.clone();
    let value_ctl = use_controllable_signal_config_with_host(
        ControllableConfig::new(value, default_value.unwrap_or_default())
            .with_explicit_default(has_explicit_default)
            .with_on_change(on_value_change)
            .with_on_change_details(on_value_change_details)
            .with_sanitize(move |raw: String| {
                sanitize_pin_value(&raw, effective_max, &pattern_for_sanitize)
            })
            .with_component("OtpFieldRoot")
            .with_prop("value"),
        host,
    );

    if !value_ctl.is_controlled() {
        let mut sig = value_ctl.signal();
        let current = sig.peek().clone();
        let clamped = sanitize_pin_value(&current, effective_max, &pattern);
        sync_signal(&mut sig, clamped);
    }

    let pattern_slot = use_hook(|| Rc::new(RefCell::new(pattern.clone())));
    *pattern_slot.borrow_mut() = pattern;

    let mut paste_slot = use_hook(|| CopyValue::new(paste_transformer));
    paste_slot.set(paste_transformer);
    let normalize_slot = use_hook(|| CopyValue::new(None));
    let mut on_value_change_slot = use_hook(|| CopyValue::new(on_value_change));
    on_value_change_slot.set(on_value_change);
    let mut on_complete_slot = use_hook(|| CopyValue::new(on_complete));
    on_complete_slot.set(on_complete);
    let on_value_complete_slot = use_hook(|| CopyValue::new(None));
    let on_value_invalid_slot = use_hook(|| CopyValue::new(None));

    let last_complete_value = use_hook(|| Rc::new(RefCell::new(value_ctl.peek())));
    let prev_selection = use_hook(|| Rc::new(RefCell::new(OtpFieldSelection::empty())));
    let cell_ids = use_hook(|| Rc::new(RefCell::new(BTreeMap::new())));
    let pointer_target_selection = use_hook(|| Rc::new(RefCell::new(None)));
    let pointer_down_active = use_hook(|| Rc::new(RefCell::new(false)));
    let nav_sync_guard = use_hook(|| Rc::new(RefCell::new(None)));
    let controlled_sync_guard = use_hook(|| Rc::new(RefCell::new(None)));
    let adapter_slot = use_hook(|| adapter);

    let is_controlled = value_ctl.is_controlled();
    let mut bag = OtpFieldStateBag {
        value: value_ctl.signal(),
        value_ctl,
        is_controlled: use_signal(|| is_controlled),
        max_length: use_signal(|| effective_max),
        pattern: pattern_slot,
        paste_transformer: paste_slot,
        normalize_value: normalize_slot,
        on_value_change: on_value_change_slot,
        on_complete: on_complete_slot,
        on_value_complete: on_value_complete_slot,
        on_value_invalid: on_value_invalid_slot,
        validation_type: use_signal(|| Some(OtpFieldValidationType::Numeric)),
        auto_submit: use_signal(|| false),
        last_complete_value,
        selection: use_signal(OtpFieldSelection::empty),
        prev_selection,
        is_focused: use_signal(|| false),
        is_hovering: use_signal(|| false),
        text_align: use_signal(|| text_align),
        input_mode: use_signal(|| input_mode),
        autocomplete: use_signal(|| autocomplete),
        mask: use_signal(|| mask),
        mask_char: use_signal(|| mask_char),
        disabled: use_signal(|| disabled),
        read_only: use_signal(|| read_only),
        required: use_signal(|| required),
        invalid: use_signal(|| false),
        aria_describedby: use_signal(|| aria_describedby.clone()),
        aria_labelledby: use_signal(|| aria_labelledby.clone()),
        aria_label: use_signal(|| aria_label.clone()),
        auto_focus: use_signal(|| auto_focus),
        placeholder: use_signal(|| placeholder.clone()),
        name: use_signal(|| name.clone()),
        form: use_signal(|| form.clone()),
        scope_id: use_signal(|| scope_id.clone()),
        root_dom_id: use_signal(|| root_dom_id.clone()),
        input_dom_id: use_signal(|| input_dom_id.clone()),
        cell_ids,
        pointer_target_selection,
        pointer_down_active,
        nav_sync_guard,
        controlled_sync_guard,
        adapter: adapter_slot,
    };

    sync_signal(&mut bag.is_controlled, is_controlled);
    sync_signal(&mut bag.max_length, effective_max);
    sync_signal(&mut bag.text_align, text_align);
    sync_signal(&mut bag.input_mode, input_mode);
    sync_signal(&mut bag.autocomplete, autocomplete);
    sync_signal(&mut bag.mask, mask);
    sync_signal(&mut bag.mask_char, mask_char);
    sync_signal(&mut bag.disabled, disabled);
    sync_signal(&mut bag.read_only, read_only);
    sync_signal(&mut bag.required, required);
    sync_signal(&mut bag.auto_focus, auto_focus);
    sync_signal(&mut bag.placeholder, placeholder);
    sync_signal(&mut bag.name, name);
    sync_signal(&mut bag.form, form);
    sync_signal(&mut bag.aria_label, aria_label);
    sync_signal(&mut bag.aria_labelledby, aria_labelledby);
    sync_signal(&mut bag.aria_describedby, aria_describedby);
    sync_signal(&mut bag.scope_id, scope_id);
    sync_signal(&mut bag.root_dom_id, root_dom_id);
    sync_signal(&mut bag.input_dom_id, input_dom_id);

    if disabled && *bag.is_focused.peek() {
        bag.is_focused.set(false);
        *bag.prev_selection.borrow_mut() = OtpFieldSelection::empty();
        bag.selection.set(OtpFieldSelection::empty());
    }

    let drop_bag = bag.clone();
    use_drop(move || {
        drop_bag.clear_timers();
    });

    bag
}

/// Backward-compatible wrapper around [`use_otp_field_core_runtime_with_host`] using [`NoopOtpFieldHost`].
#[allow(clippy::too_many_arguments)]
pub fn use_otp_field_state_bag_with_host(
    value: Option<String>,
    default_value: Option<String>,
    on_value_change: Option<EventHandler<String>>,
    on_value_change_details: Option<EventHandler<ChangeEvent<String>>>,
    on_complete: Option<EventHandler<String>>,
    max_length: usize,
    pattern: OtpFieldPattern,
    paste_transformer: Option<Callback<String, String>>,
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
    aria_label: Option<String>,
    aria_labelledby: Option<String>,
    aria_describedby: Option<String>,
    scope_id: String,
    root_dom_id: String,
    input_dom_id: String,
    host: HostHandle,
) -> OtpFieldStateBag {
    use_otp_field_core_runtime_with_host(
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
        aria_label,
        aria_labelledby,
        aria_describedby,
        scope_id,
        root_dom_id,
        input_dom_id,
        host,
        Rc::new(NoopOtpFieldHost),
    )
}

/// Context providing an `OtpField` runtime to cells and consumers.
#[derive(Clone)]
pub struct OtpFieldContext<R = OtpFieldCoreRuntime> {
    pub runtime: R,
}

impl<R: AsRef<OtpFieldCoreRuntime>> OtpFieldContext<R> {
    pub fn snapshot(&self) -> OtpFieldSnapshot {
        self.runtime.as_ref().snapshot()
    }

    pub fn cell(&self, index: usize) -> OtpFieldCellData {
        self.runtime.as_ref().cell_data(index)
    }

    pub fn value(&self) -> String {
        self.runtime.as_ref().current_value()
    }
}

/// Context exposing reactive [`OtpFieldCellData`] and resolved display character for a cell.
#[derive(Clone, Copy, PartialEq)]
pub struct OtpFieldCellContext {
    pub cell: Signal<OtpFieldCellData>,
    pub display_char: Signal<Option<char>>,
    pub disabled: Signal<bool>,
}

impl OtpFieldCellContext {
    /// Returns the live [`OtpFieldCellData`] for this cell.
    pub fn cell(&self) -> OtpFieldCellData {
        (self.cell)()
    }

    /// Returns the live projected display character for this cell.
    pub fn display_char(&self) -> Option<char> {
        (self.display_char)()
    }

    /// Returns whether this cell is currently disabled.
    pub fn is_disabled(&self) -> bool {
        (self.disabled)()
    }
}

/// Accesses [`OtpFieldCellContext`] inside an `OtpFieldCell` / `OtpFieldInput` subtree.
pub fn use_otp_field_cell_context() -> OtpFieldCellContext {
    use_context::<OtpFieldCellContext>()
}

/// Optional variant of [`use_otp_field_cell_context`].
pub fn try_use_otp_field_cell_context() -> Option<OtpFieldCellContext> {
    try_consume_context::<OtpFieldCellContext>()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::host::NOOP_HOST;

    #[derive(Clone, Default)]
    struct MockOtpHost {
        submit_calls: Rc<RefCell<Vec<String>>>,
        written_values: Rc<RefCell<Vec<(String, String)>>>,
    }

    impl OtpFieldHostAdapter for MockOtpHost {
        fn read_selection_chars(
            &self,
            _input_id: &str,
            _reference_text: &str,
        ) -> Option<(usize, usize)> {
            None
        }

        fn write_selection_chars(
            &self,
            _input_id: &str,
            _reference_text: &str,
            _start: usize,
            _end: usize,
        ) {
        }

        fn set_input_value(&self, input_id: &str, value: &str) {
            self.written_values
                .borrow_mut()
                .push((input_id.to_string(), value.to_string()));
        }

        fn element_rect(&self, _id: &str) -> Option<(f64, f64, f64, f64)> {
            None
        }

        fn schedule_sync(&self, _on_fire: Rc<dyn Fn()>) -> Option<HostGuard> {
            None
        }

        fn request_submit(&self, input_id: &str) {
            self.submit_calls.borrow_mut().push(input_id.to_string());
        }
    }

    #[derive(Clone)]
    struct TestHarness {
        host: MockOtpHost,
        runtime: Rc<RefCell<Option<OtpFieldCoreRuntime>>>,
        completed: Rc<RefCell<Vec<String>>>,
    }

    impl PartialEq for TestHarness {
        fn eq(&self, other: &Self) -> bool {
            Rc::ptr_eq(&self.runtime, &other.runtime)
        }
    }

    #[component]
    fn HarnessComponent(harness: TestHarness, auto_submit: bool) -> Element {
        let completed = Rc::clone(&harness.completed);
        let mut rt = use_otp_field_core_runtime_with_host(
            None,
            None,
            None,
            None,
            Some(EventHandler::new(move |val: String| {
                completed.borrow_mut().push(val);
            })),
            4,
            OtpFieldPattern::Digits,
            None,
            OtpFieldTextAlign::Left,
            OtpFieldMode::Numeric,
            OtpFieldAutoComplete::OneTimeCode,
            false,
            '•',
            false,
            false,
            false,
            false,
            None,
            None,
            None,
            None,
            None,
            None,
            "test-scope".to_string(),
            "otp-root".to_string(),
            "otp-input-42".to_string(),
            NOOP_HOST,
            Rc::new(harness.host.clone()),
        );
        sync_signal(&mut rt.auto_submit, auto_submit);
        *harness.runtime.borrow_mut() = Some(rt);
        rsx! {}
    }

    fn mount_harness(auto_submit: bool) -> (VirtualDom, TestHarness) {
        let harness = TestHarness {
            host: MockOtpHost::default(),
            runtime: Rc::new(RefCell::new(None)),
            completed: Rc::new(RefCell::new(Vec::new())),
        };
        let mut dom = VirtualDom::new_with_props(
            HarnessComponent,
            HarnessComponentProps {
                harness: harness.clone(),
                auto_submit,
            },
        );
        dom.rebuild_in_place();
        dom.render_immediate(&mut dioxus::core::NoOpMutations);
        (dom, harness)
    }

    #[test]
    fn auto_submit_true_triggers_host_submit_only_on_completion_edge() {
        let (dom, harness) = mount_harness(true);
        let mut rt = harness.runtime.borrow().clone().expect("runtime mounted");

        dom.in_scope(ScopeId::APP, || {
            // Partial value: neither on_complete nor request_submit fires.
            rt.handle_input("123".to_string());
            assert!(harness.completed.borrow().is_empty());
            assert!(harness.host.submit_calls.borrow().is_empty());

            // Reaching max_length (4): both on_complete and request_submit fire once.
            rt.handle_input("1234".to_string());
            assert_eq!(*harness.completed.borrow(), vec!["1234".to_string()]);
            assert_eq!(
                *harness.host.submit_calls.borrow(),
                vec!["otp-input-42".to_string()]
            );

            // Re-checking identical complete value does not double-fire.
            assert!(!rt.check_and_fire_on_complete("1234", 4));
            assert_eq!(harness.host.submit_calls.borrow().len(), 1);

            // Dropping below max_length and completing again re-arms the edge trigger.
            rt.handle_input("123".to_string());
            rt.handle_input("1239".to_string());
            assert_eq!(
                *harness.completed.borrow(),
                vec!["1234".to_string(), "1239".to_string()]
            );
            assert_eq!(
                *harness.host.submit_calls.borrow(),
                vec!["otp-input-42".to_string(), "otp-input-42".to_string()]
            );
        });
    }

    #[test]
    fn auto_submit_false_never_triggers_host_submit() {
        let (dom, harness) = mount_harness(false);
        let mut rt = harness.runtime.borrow().clone().expect("runtime mounted");

        dom.in_scope(ScopeId::APP, || {
            rt.handle_input("5678".to_string());
            assert_eq!(*harness.completed.borrow(), vec!["5678".to_string()]);
            assert!(
                harness.host.submit_calls.borrow().is_empty(),
                "request_submit must not fire when auto_submit is false"
            );
        });
    }

    #[test]
    fn otp_field_pattern_custom_and_super_into_are_runtime_free() {
        use dioxus::core::SuperInto;

        fn into_pattern<M>(val: impl SuperInto<OtpFieldPattern, M>) -> OtpFieldPattern {
            val.super_into()
        }

        let hex = OtpFieldPattern::custom(|s: String| s.chars().all(|c| c.is_ascii_hexdigit()));
        assert_eq!(hex.as_builtin(), None);
        assert_eq!(hex.html_pattern(), None);
        assert!(hex.matches_str("aF09"));
        assert!(!hex.matches_str("xyz"));
        assert_eq!(hex, hex.clone());
        assert_eq!(format!("{hex:?}"), "OtpFieldPattern::CustomFn(<closure>)");

        let from_closure = into_pattern(|s: String| s.chars().all(|c| c.is_ascii_uppercase()));
        assert!(from_closure.matches_str("ABCD"));
        assert!(!from_closure.matches_str("ab12"));
        assert_ne!(hex, from_closure);

        let from_builtin = into_pattern(OtpFieldBuiltinPattern::Digits);
        assert_eq!(from_builtin, OtpFieldPattern::Digits);
    }

    #[test]
    fn optional_otp_field_pattern_conversions_and_default_resolution() {
        use dioxus::core::SuperInto;

        fn into_optional<M>(
            val: impl SuperInto<OptionalOtpFieldPattern, M>,
        ) -> OptionalOtpFieldPattern {
            val.super_into()
        }

        assert_eq!(OptionalOtpFieldPattern::default().into_option(), None);
        assert_eq!(
            into_optional(OtpFieldPattern::Any).into_option(),
            Some(OtpFieldPattern::Any)
        );
        assert_eq!(
            into_optional(Some(OtpFieldPattern::Alpha)).into_option(),
            Some(OtpFieldPattern::Alpha)
        );
        assert_eq!(
            into_optional(None::<OtpFieldPattern>).into_option(),
            None
        );
        assert_eq!(
            into_optional(OtpFieldBuiltinPattern::Alphanumeric).into_option(),
            Some(OtpFieldPattern::Alphanumeric)
        );

        let from_closure = into_optional(|s: String| s.chars().all(|c| c.is_ascii_hexdigit()))
            .into_option()
            .expect("closure must wrap as Some(CustomFn)");
        assert!(from_closure.matches_str("deadBEEF09"));
        assert!(!from_closure.matches_str("xyz"));

        // Default resolution matrix:
        // 1. Omitted pattern & validation_type -> Numeric / Digits / Numeric
        assert_eq!(
            resolve_otp_field_pattern_and_mode(None, None, OtpFieldMode::Numeric),
            (
                OtpFieldPattern::Digits,
                OtpFieldValidationType::Numeric,
                OtpFieldMode::Numeric
            )
        );
        // 2. Explicit Pattern::Any must never be overridden by default Numeric validation_type
        assert_eq!(
            resolve_otp_field_pattern_and_mode(
                Some(OtpFieldPattern::Any),
                None,
                OtpFieldMode::Numeric
            ),
            (
                OtpFieldPattern::Any,
                OtpFieldValidationType::Numeric,
                OtpFieldMode::Numeric
            )
        );
        // 3. Omitted pattern + explicit Alphanumeric validation_type -> Alphanumeric / Text
        assert_eq!(
            resolve_otp_field_pattern_and_mode(
                None,
                Some(OtpFieldValidationType::Alphanumeric),
                OtpFieldMode::Numeric
            ),
            (
                OtpFieldPattern::Alphanumeric,
                OtpFieldValidationType::Alphanumeric,
                OtpFieldMode::Text
            )
        );
        // 4. Custom predicate preserves predicate while resolving validation_type & input_mode
        let (resolved_custom, resolved_vt, resolved_mode) = resolve_otp_field_pattern_and_mode(
            Some(from_closure.clone()),
            Some(OtpFieldValidationType::Alpha),
            OtpFieldMode::Numeric,
        );
        assert_eq!(resolved_custom, from_closure);
        assert_eq!(resolved_vt, OtpFieldValidationType::Alpha);
        assert_eq!(resolved_mode, OtpFieldMode::Text);
    }
}
