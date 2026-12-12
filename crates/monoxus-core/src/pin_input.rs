use std::{cell::RefCell, collections::BTreeMap, fmt, rc::Rc};

use dioxus::prelude::*;
use ui_sdk::kernel::ChangeEvent;
use ui_sdk::pin_input::{
    PinInputAutoComplete, PinInputBuiltinPattern, PinInputDefinition, PinInputMode,
    PinInputRelationships, PinInputSelection, PinInputSnapshot, PinInputTextAlign, PinSpliceOutcome,
    apply_pin_splice, filter_pin_chars_with, replace_pin_value_from_paste_with,
    sanitize_pin_value_with,
};

use crate::foundation::{
    shared::ScopeHandle,
    state::{
        ControllableConfig, ControllableSignal, sync_signal,
        use_controllable_signal_config_with_host,
    },
};
use crate::host::HostHandle;

/// Character/value validation pattern for `PinInputRoot`.
///
/// Wraps [`PinInputBuiltinPattern`] presets alongside a Dioxus [`Callback`] custom predicate.
#[derive(Clone, Default, PartialEq)]
pub enum PinInputPattern {
    #[default]
    Any,
    Digits,
    Alpha,
    Alphanumeric,
    Custom(Callback<String, bool>),
}

impl fmt::Debug for PinInputPattern {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Any => f.write_str("PinInputPattern::Any"),
            Self::Digits => f.write_str("PinInputPattern::Digits"),
            Self::Alpha => f.write_str("PinInputPattern::Alpha"),
            Self::Alphanumeric => f.write_str("PinInputPattern::Alphanumeric"),
            Self::Custom(_) => f.write_str("PinInputPattern::Custom(<callback>)"),
        }
    }
}

impl From<PinInputBuiltinPattern> for PinInputPattern {
    fn from(value: PinInputBuiltinPattern) -> Self {
        match value {
            PinInputBuiltinPattern::Any => Self::Any,
            PinInputBuiltinPattern::Digits => Self::Digits,
            PinInputBuiltinPattern::Alpha => Self::Alpha,
            PinInputBuiltinPattern::Alphanumeric => Self::Alphanumeric,
        }
    }
}

impl PinInputPattern {
    /// Returns the matching [`PinInputBuiltinPattern`] for built-in presets, or `None` for `Custom`.
    pub const fn as_builtin(&self) -> Option<PinInputBuiltinPattern> {
        match self {
            Self::Any => Some(PinInputBuiltinPattern::Any),
            Self::Digits => Some(PinInputBuiltinPattern::Digits),
            Self::Alpha => Some(PinInputBuiltinPattern::Alpha),
            Self::Alphanumeric => Some(PinInputBuiltinPattern::Alphanumeric),
            Self::Custom(_) => None,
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
            Self::Any => PinInputBuiltinPattern::Any.matches_str(value),
            Self::Digits => PinInputBuiltinPattern::Digits.matches_str(value),
            Self::Alpha => PinInputBuiltinPattern::Alpha.matches_str(value),
            Self::Alphanumeric => PinInputBuiltinPattern::Alphanumeric.matches_str(value),
            Self::Custom(cb) => cb.call(value.to_string()),
        }
    }
}

/// Sanitizes `raw` against a [`PinInputPattern`] and `max_length`.
pub fn sanitize_pin_value(raw: &str, max_length: usize, pattern: &PinInputPattern) -> String {
    sanitize_pin_value_with(raw, max_length, |s| pattern.matches_str(s))
}

/// Filters `raw` character-by-character against a [`PinInputPattern`] and truncates to `max_length`.
pub fn filter_pin_chars(raw: &str, max_length: usize, pattern: &PinInputPattern) -> String {
    filter_pin_chars_with(raw, max_length, |s| pattern.matches_str(s))
}

/// Applies a paste/autofill splice using optional Dioxus [`Callback`] transformer and [`PinInputPattern`].
pub fn apply_pin_splice_with_callbacks(
    current: &str,
    selection_start: Option<usize>,
    selection_end: Option<usize>,
    inserted: &str,
    max_length: usize,
    paste_transformer: Option<&Callback<String, String>>,
    pattern: &PinInputPattern,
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

/// Replaces the `PinInput` value from index `0` using optional Dioxus [`Callback`] transformer
/// and [`PinInputPattern`].
pub fn replace_pin_value_from_paste_with_callbacks(
    raw_paste: &str,
    max_length: usize,
    paste_transformer: Option<&Callback<String, String>>,
    pattern: &PinInputPattern,
) -> Option<(String, usize)> {
    let transform = paste_transformer.map(|cb| move |raw: &str| cb.call(raw.to_string()));
    replace_pin_value_from_paste_with(raw_paste, max_length, transform, |s| pattern.matches_str(s))
}

/// Host-neutral reactive signal bag for `PinInput`.
///
/// Lane-specific `PinInputRuntime` wrappers embed this bag and retain lane-native
/// `<input>` selection/value mirroring (`GAP-01`, `FM-A5`).
#[derive(Clone)]
pub struct PinInputStateBag {
    pub value: Signal<String>,
    pub value_ctl: ControllableSignal<String>,
    pub is_controlled: Signal<bool>,
    pub max_length: Signal<usize>,
    pub pattern: Rc<RefCell<PinInputPattern>>,
    pub paste_transformer: CopyValue<Option<Callback<String, String>>>,
    pub on_value_change: CopyValue<Option<EventHandler<String>>>,
    pub on_complete: CopyValue<Option<EventHandler<String>>>,
    pub last_complete_value: Rc<RefCell<String>>,
    pub selection: Signal<PinInputSelection>,
    pub prev_selection: Rc<RefCell<PinInputSelection>>,
    pub is_focused: Signal<bool>,
    pub is_hovering: Signal<bool>,
    pub text_align: Signal<PinInputTextAlign>,
    pub input_mode: Signal<PinInputMode>,
    pub autocomplete: Signal<PinInputAutoComplete>,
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
    pub pointer_target_selection: Rc<RefCell<Option<PinInputSelection>>>,
    pub pointer_down_active: Rc<RefCell<bool>>,
}

impl PinInputStateBag {
    pub fn relationships(&self) -> PinInputRelationships {
        let scope = ScopeHandle::root("pin-input").child((self.scope_id)());
        PinInputRelationships::new(scope)
    }

    pub fn definition(&self) -> PinInputDefinition {
        let scope = ScopeHandle::root("pin-input").child((self.scope_id)());
        let builtin = self
            .pattern
            .borrow()
            .as_builtin()
            .unwrap_or(PinInputBuiltinPattern::Any);
        PinInputDefinition::new(scope)
            .with_max_length((self.max_length)())
            .with_builtin_pattern(builtin)
            .with_text_align((self.text_align)())
            .with_input_mode((self.input_mode)())
            .with_autocomplete((self.autocomplete)())
            .with_mask((self.mask)())
            .with_mask_char((self.mask_char)())
            .with_disabled((self.disabled)())
            .with_read_only((self.read_only)())
            .with_required((self.required)())
            .with_auto_focus((self.auto_focus)())
    }

    pub fn snapshot(&self) -> PinInputSnapshot {
        self.definition().snapshot(
            &(self.value)(),
            (self.selection)(),
            (self.is_focused)(),
            (self.is_hovering)(),
        )
    }

    pub fn register_cell_id(&self, index: usize, id: String) {
        self.cell_ids.borrow_mut().insert(index, id);
    }

    pub fn unregister_cell_id(&self, index: usize, id: &str) {
        let mut map = self.cell_ids.borrow_mut();
        if map.get(&index).is_some_and(|existing| existing == id) {
            map.remove(&index);
        }
    }

    pub fn apply_selection_state(&mut self, next: PinInputSelection) {
        *self.prev_selection.borrow_mut() = next;
        sync_signal(&mut self.selection, next);
    }

    pub fn set_hovering(&mut self, hovering: bool) {
        sync_signal(&mut self.is_hovering, hovering);
    }

    pub fn maybe_emit_complete(&self, value: &str) {
        let max_len = *self.max_length.peek();
        let is_complete = max_len > 0 && value.chars().count() == max_len;
        let mut last = self.last_complete_value.borrow_mut();
        if is_complete {
            if *last != value {
                *last = value.to_string();
                drop(last);
                if let Some(cb) = self.on_complete.try_read().ok().and_then(|s| *s) {
                    cb.call(value.to_string());
                }
            }
        } else if !last.is_empty() {
            last.clear();
        }
    }
}

#[allow(clippy::too_many_arguments)]
pub fn use_pin_input_state_bag_with_host(
    value: Option<String>,
    default_value: Option<String>,
    on_value_change: Option<EventHandler<String>>,
    on_value_change_details: Option<EventHandler<ChangeEvent<String>>>,
    on_complete: Option<EventHandler<String>>,
    max_length: usize,
    pattern: PinInputPattern,
    paste_transformer: Option<Callback<String, String>>,
    text_align: PinInputTextAlign,
    input_mode: PinInputMode,
    autocomplete: PinInputAutoComplete,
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
) -> PinInputStateBag {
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
            .with_component("PinInputRoot")
            .with_prop("value"),
        host,
    );

    let pattern_slot = use_hook(|| Rc::new(RefCell::new(pattern.clone())));
    *pattern_slot.borrow_mut() = pattern;

    let mut paste_slot = use_hook(|| CopyValue::new(paste_transformer));
    paste_slot.set(paste_transformer);
    let mut on_value_change_slot = use_hook(|| CopyValue::new(on_value_change));
    on_value_change_slot.set(on_value_change);
    let mut on_complete_slot = use_hook(|| CopyValue::new(on_complete));
    on_complete_slot.set(on_complete);

    let last_complete_value = use_hook(|| Rc::new(RefCell::new(String::new())));
    let prev_selection = use_hook(|| Rc::new(RefCell::new(PinInputSelection::empty())));
    let cell_ids = use_hook(|| Rc::new(RefCell::new(BTreeMap::new())));
    let pointer_target_selection = use_hook(|| Rc::new(RefCell::new(None)));
    let pointer_down_active = use_hook(|| Rc::new(RefCell::new(false)));

    let is_controlled = value_ctl.is_controlled();
    let mut bag = PinInputStateBag {
        value: value_ctl.signal(),
        value_ctl,
        is_controlled: use_signal(|| is_controlled),
        max_length: use_signal(|| effective_max),
        pattern: pattern_slot,
        paste_transformer: paste_slot,
        on_value_change: on_value_change_slot,
        on_complete: on_complete_slot,
        last_complete_value,
        selection: use_signal(PinInputSelection::empty),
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
        *bag.prev_selection.borrow_mut() = PinInputSelection::empty();
        bag.selection.set(PinInputSelection::empty());
    }

    bag
}
