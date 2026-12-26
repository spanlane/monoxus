use std::{borrow::Cow, cell::RefCell, collections::BTreeMap, rc::Rc};

use dioxus::prelude::keyboard_types::{Key, NamedKey};
use dioxus::prelude::*;
use ui_sdk::foundation::date_time::field_policy::{
    DateFieldPolicy, FieldRangeRole, FieldRelationships, FieldSegmentItem, SegmentFieldDefinition,
    SegmentFieldPolicy, SegmentFieldSnapshot, SegmentFieldState, TimeFieldPolicy,
    first_interactive_field_segment, last_interactive_field_segment,
    resolve_adjacent_interactive_field_index,
};
use ui_sdk::kernel::{ChangeContext, ChangeEvent, ChangeReason, ChangeSource};

use crate::{
    field::{
        FieldContext, FieldControlContext, RegistrationToken, try_use_field_context,
        try_use_field_control_context,
    },
    foundation::{
        agent_dispatch::{cancel_current_agent_action, current_change_context},
        keyboard::is_ime_composing_key,
        shared::{Direction, ScopeHandle, use_direction_context, use_stable_id},
        state::{
            ControllableConfig, ControllableSignal, sync_signal,
            use_controllable_signal_config_with_host,
        },
    },
    host::{FocusRequest, HostHandle},
};
use ui_sdk::{
    date_field::attrs::{SegmentFieldInputAttrs, SegmentFieldLabelAttrs, SegmentFieldSegmentAttrs},
    foundation::date_time::{
        CalendarDate, CalendarLocale, DateValue, EditableSegmentKind, FieldInvalidEvent,
        FieldInvalidReason, FieldSegmentIntent, HourCycle, SegmentFocusMove, SegmentKind,
        TimeValue, parse_day_period_key, parse_pasted_date_value, parse_pasted_time_value,
    },
};

/// Zero-overhead UI policy extension specializing [`SegmentFieldRuntime`] and
/// [`crate::date_range_field::RangeFieldRuntime`] for `DateField`/`DateRangeField` vs
/// `TimeField`/`TimeRangeField`.
pub trait SegmentFieldUiPolicy: SegmentFieldPolicy {
    const SCOPE_PREFIX: &'static str;
    const RANGE_SCOPE_PREFIX: &'static str;
    const COMPONENT_NAME: &'static str;
    const RANGE_COMPONENT_NAME: &'static str;
    const AGENT_KIND: &'static str;
    const AGENT_DEFAULT_LABEL: &'static str;
    const RANGE_AGENT_KIND: &'static str;
    const RANGE_AGENT_DEFAULT_LABEL: &'static str;
    const AGENT_VALUE_LABEL: &'static str;

    fn extract_calendar_date(value: Self::Value) -> Option<CalendarDate>;

    fn can_parse_paste(text: &str, granularity: Self::ResolvedGranularity) -> bool;

    fn format_iso(value: Self::Value) -> String;

    fn parse_iso(raw: &str) -> Option<Self::Value>;
}

impl SegmentFieldUiPolicy for DateFieldPolicy {
    const SCOPE_PREFIX: &'static str = "date-field";
    const RANGE_SCOPE_PREFIX: &'static str = "date-range-field";
    const COMPONENT_NAME: &'static str = "DateFieldRoot";
    const RANGE_COMPONENT_NAME: &'static str = "DateRangeFieldRoot";
    const AGENT_KIND: &'static str = "date-field";
    const AGENT_DEFAULT_LABEL: &'static str = "Date field";
    const RANGE_AGENT_KIND: &'static str = "date-range-field";
    const RANGE_AGENT_DEFAULT_LABEL: &'static str = "Date range field";
    const AGENT_VALUE_LABEL: &'static str = "date";

    #[inline]
    fn extract_calendar_date(value: DateValue) -> Option<CalendarDate> {
        Some(value.date())
    }

    #[inline]
    fn can_parse_paste(text: &str, granularity: Self::ResolvedGranularity) -> bool {
        parse_pasted_date_value(text, granularity).is_some()
    }

    #[inline]
    fn format_iso(value: DateValue) -> String {
        value.to_iso_string()
    }

    #[inline]
    fn parse_iso(raw: &str) -> Option<DateValue> {
        DateValue::from_iso_str(raw)
    }
}

impl SegmentFieldUiPolicy for TimeFieldPolicy {
    const SCOPE_PREFIX: &'static str = "time-field";
    const RANGE_SCOPE_PREFIX: &'static str = "time-range-field";
    const COMPONENT_NAME: &'static str = "TimeFieldRoot";
    const RANGE_COMPONENT_NAME: &'static str = "TimeRangeFieldRoot";
    const AGENT_KIND: &'static str = "time-field";
    const AGENT_DEFAULT_LABEL: &'static str = "Time field";
    const RANGE_AGENT_KIND: &'static str = "time-range-field";
    const RANGE_AGENT_DEFAULT_LABEL: &'static str = "Time range field";
    const AGENT_VALUE_LABEL: &'static str = "time";

    #[inline]
    fn extract_calendar_date(_value: Self::Value) -> Option<CalendarDate> {
        None
    }

    #[inline]
    fn can_parse_paste(text: &str, _granularity: Self::ResolvedGranularity) -> bool {
        parse_pasted_time_value(text).is_some()
    }

    #[inline]
    fn format_iso(value: TimeValue) -> String {
        value.to_iso_string()
    }

    #[inline]
    fn parse_iso(raw: &str) -> Option<TimeValue> {
        TimeValue::from_iso_str(raw)
    }
}

/// Translates a Dioxus `keyboard_types::Key` into a host-neutral [`FieldSegmentIntent`].
///
/// Returns `(Option<FieldSegmentIntent>, should_prevent_default)`.
/// Never prevents `Tab`/`Shift+Tab` or modifier shortcuts (`Ctrl`/`Meta`/`Alt`).
pub fn translate_segment_keydown(
    key: &Key,
    dir: Direction,
    segment_kind: SegmentKind,
    has_modifier: bool,
) -> (Option<FieldSegmentIntent>, bool) {
    if has_modifier {
        return (None, false);
    }

    match key {
        Key::Named(NamedKey::Tab) => (None, false),
        Key::Named(NamedKey::ArrowUp) => (Some(FieldSegmentIntent::Increment), true),
        Key::Named(NamedKey::ArrowDown) => (Some(FieldSegmentIntent::Decrement), true),
        Key::Named(NamedKey::PageUp) => (Some(FieldSegmentIntent::PageUp), true),
        Key::Named(NamedKey::PageDown) => (Some(FieldSegmentIntent::PageDown), true),
        Key::Named(NamedKey::Home) => (Some(FieldSegmentIntent::Min), true),
        Key::Named(NamedKey::End) => (Some(FieldSegmentIntent::Max), true),
        Key::Named(NamedKey::Backspace) => (Some(FieldSegmentIntent::Backspace), true),
        Key::Named(NamedKey::Delete) => (Some(FieldSegmentIntent::Delete), true),
        Key::Named(NamedKey::ArrowRight) => {
            let intent = if dir == Direction::Rtl {
                FieldSegmentIntent::PrevSegment
            } else {
                FieldSegmentIntent::NextSegment
            };
            (Some(intent), true)
        }
        Key::Named(NamedKey::ArrowLeft) => {
            let intent = if dir == Direction::Rtl {
                FieldSegmentIntent::NextSegment
            } else {
                FieldSegmentIntent::PrevSegment
            };
            (Some(intent), true)
        }
        Key::Named(NamedKey::Enter) => (None, false),
        Key::Character(s) => {
            if s == " " {
                return (None, true);
            }
            if segment_kind == SegmentKind::DayPeriod
                && let Some(period) = parse_day_period_key(s)
            {
                return (Some(FieldSegmentIntent::DayPeriodKey(period)), true);
            }
            if s.len() == 1
                && let Some(b) = s.bytes().next()
                && b.is_ascii_digit()
            {
                return (Some(FieldSegmentIntent::Digit(b - b'0')), true);
            }
            (None, false)
        }
        _ => (None, false),
    }
}

/// Zero-overhead policy-parameterized reactive runtime shared by `DateField` and `TimeField`.
pub struct SegmentFieldRuntime<P: SegmentFieldUiPolicy> {
    pub state: Signal<SegmentFieldState<P>>,
    pub rels: FieldRelationships,
    pub range_role: CopyValue<FieldRangeRole>,
    pub input_dom_id: Signal<String>,
    pub label_id_override: Signal<Option<String>>,
    pub custom_label_id: Signal<Option<String>>,
    pub field_label_id: Signal<Option<String>>,
    pub mounted_internal_labels: Signal<Vec<RegistrationToken>>,
    pub trailing_trigger_id: Signal<Option<String>>,
    pub segment_dom_ids: Rc<RefCell<BTreeMap<usize, String>>>,
    pub announcement: Signal<String>,
    pub last_invalid_reason: Signal<Option<FieldInvalidReason>>,
    pub last_validated_value: Signal<Option<Option<P::Value>>>,
    pub value_ctl: ControllableSignal<Option<P::Value>>,
    pub placeholder_ctl: ControllableSignal<P::Value>,
    pub default_value: CopyValue<Option<P::Value>>,
    pub is_date_unavailable: CopyValue<Option<Callback<CalendarDate, bool>>>,
    #[allow(clippy::type_complexity)]
    pub validate: CopyValue<Option<Callback<P::Value, Option<Vec<String>>>>>,
    pub on_invalid: CopyValue<Option<EventHandler<FieldInvalidEvent>>>,
    pub on_prev_boundary: CopyValue<Option<EventHandler<()>>>,
    pub on_next_boundary: CopyValue<Option<EventHandler<()>>>,
    pub on_root_focus_out: CopyValue<Option<EventHandler<FocusEvent>>>,
    pub parent_focus_in: CopyValue<Option<EventHandler<FocusEvent>>>,
    pub parent_focus_out: CopyValue<Option<EventHandler<FocusEvent>>>,
    pub host: HostHandle,
}

impl<P: SegmentFieldUiPolicy> Clone for SegmentFieldRuntime<P> {
    fn clone(&self) -> Self {
        Self {
            state: self.state,
            rels: self.rels.clone(),
            range_role: self.range_role,
            input_dom_id: self.input_dom_id,
            label_id_override: self.label_id_override,
            custom_label_id: self.custom_label_id,
            field_label_id: self.field_label_id,
            mounted_internal_labels: self.mounted_internal_labels,
            trailing_trigger_id: self.trailing_trigger_id,
            segment_dom_ids: Rc::clone(&self.segment_dom_ids),
            announcement: self.announcement,
            last_invalid_reason: self.last_invalid_reason,
            last_validated_value: self.last_validated_value,
            value_ctl: self.value_ctl,
            placeholder_ctl: self.placeholder_ctl,
            default_value: self.default_value,
            is_date_unavailable: self.is_date_unavailable,
            validate: self.validate,
            on_invalid: self.on_invalid,
            on_prev_boundary: self.on_prev_boundary,
            on_next_boundary: self.on_next_boundary,
            on_root_focus_out: self.on_root_focus_out,
            parent_focus_in: self.parent_focus_in,
            parent_focus_out: self.parent_focus_out,
            host: self.host,
        }
    }
}

impl<P: SegmentFieldUiPolicy> PartialEq for SegmentFieldRuntime<P> {
    fn eq(&self, other: &Self) -> bool {
        self.rels == other.rels && self.state == other.state
    }
}

impl<P: SegmentFieldUiPolicy> SegmentFieldRuntime<P> {
    pub fn snapshot(&self) -> SegmentFieldSnapshot<P> {
        self.state.read().snapshot(&self.rels)
    }

    pub fn segments(&self) -> Vec<FieldSegmentItem> {
        self.state.read().rendered_segments(&self.rels)
    }

    pub fn current_input_dom_id(&self) -> String {
        self.input_dom_id
            .try_read()
            .map(|g| g.clone())
            .unwrap_or_else(|_| self.rels.input_id().to_string())
    }

    pub fn set_input_dom_id(&self, id: String) {
        let mut sig = self.input_dom_id;
        sync_signal(&mut sig, id);
    }

    pub fn set_parent_focus_handlers(
        &self,
        focus_in: Option<EventHandler<FocusEvent>>,
        focus_out: Option<EventHandler<FocusEvent>>,
    ) {
        let mut fi = self.parent_focus_in;
        fi.set(focus_in);
        let mut fo = self.parent_focus_out;
        fo.set(focus_out);
    }

    pub fn notify_parent_focus_in(&self, evt: FocusEvent) {
        if let Some(cb) = self.parent_focus_in.try_read().ok().and_then(|s| *s) {
            cb.call(evt);
        }
    }

    pub fn notify_parent_focus_out(&self, evt: FocusEvent) {
        if let Some(cb) = self.parent_focus_out.try_read().ok().and_then(|s| *s) {
            cb.call(evt);
        }
    }

    pub fn effective_label_id(&self) -> String {
        self.custom_label_id
            .read()
            .clone()
            .filter(|s| !s.is_empty())
            .or_else(|| {
                self.label_id_override
                    .read()
                    .clone()
                    .filter(|s| !s.is_empty())
            })
            .unwrap_or_else(|| self.rels.label_id().to_string())
    }

    /// Registers a custom `id` from `*FieldLabel` so `aria-labelledby` stays synced (`DEF-5C-07`).
    pub fn effective_aria_labelledby(&self) -> String {
        if let Some(custom) = self.custom_label_id.read().clone().filter(|s| !s.is_empty()) {
            return custom;
        }
        if let Some(override_id) = self
            .label_id_override
            .read()
            .clone()
            .filter(|s| !s.is_empty())
        {
            return override_id;
        }
        if !self.mounted_internal_labels.read().is_empty() {
            return self.rels.label_id().to_string();
        }
        if let Some(field_label) = self.field_label_id.read().clone().filter(|s| !s.is_empty()) {
            return field_label;
        }
        self.rels.label_id().to_string()
    }

    pub fn register_internal_label(&mut self, token: RegistrationToken) {
        let already = self
            .mounted_internal_labels
            .try_peek()
            .is_ok_and(|tokens| tokens.contains(&token));
        if !already && let Ok(mut guard) = self.mounted_internal_labels.try_write() {
            guard.push(token);
        }
    }

    pub fn unregister_internal_label(&mut self, token: RegistrationToken) {
        let present = self
            .mounted_internal_labels
            .try_peek()
            .is_ok_and(|tokens| tokens.contains(&token));
        if present && let Ok(mut guard) = self.mounted_internal_labels.try_write() {
            guard.retain(|&t| t != token);
        }
    }

    pub fn register_custom_label_id(&mut self, id: Option<String>) {
        let normalized = id.filter(|s| !s.is_empty());
        if self
            .custom_label_id
            .try_peek()
            .is_ok_and(|cur| *cur != normalized)
            && let Ok(mut guard) = self.custom_label_id.try_write()
        {
            *guard = normalized;
        }
    }

    /// Clears `custom_label_id` only if it still matches `expected`, preventing keyed label
    /// swaps from clobbering the replacement label's ID.
    pub fn unregister_custom_label_id(&mut self, expected: &str) {
        if self
            .custom_label_id
            .try_peek()
            .ok()
            .and_then(|cur| cur.as_deref().map(|s| s == expected))
            .unwrap_or(false)
            && let Ok(mut guard) = self.custom_label_id.try_write()
        {
            *guard = None;
        }
    }

    /// Registers an optional trailing picker trigger button ID (`data-segment="trigger"`)
    /// so navigating past the last editable segment focuses the trigger.
    pub fn register_trigger_id(&mut self, id: Option<String>) {
        if self
            .trailing_trigger_id
            .try_peek()
            .is_ok_and(|cur| *cur != id)
            && let Ok(mut guard) = self.trailing_trigger_id.try_write()
        {
            *guard = id;
        }
    }

    /// Clears `trailing_trigger_id` only when it still matches `expected`, preventing keyed
    /// trigger swaps from clobbering the replacement trigger's ID.
    pub fn unregister_trigger_id(&mut self, expected: &str) {
        if self
            .trailing_trigger_id
            .try_peek()
            .ok()
            .and_then(|cur| cur.as_deref().map(|s| s == expected))
            .unwrap_or(false)
            && let Ok(mut guard) = self.trailing_trigger_id.try_write()
        {
            *guard = None;
        }
    }

    pub fn register_segment_dom_id(&self, index: usize, dom_id: String) {
        self.segment_dom_ids.borrow_mut().insert(index, dom_id);
    }

    pub fn resolve_segment_dom_id(&self, index: usize, fallback: &str) -> String {
        self.segment_dom_ids
            .borrow()
            .get(&index)
            .cloned()
            .unwrap_or_else(|| fallback.to_string())
    }

    pub fn first_interactive_segment_id(&self) -> Option<String> {
        let state = self.state.try_peek().ok()?;
        let segs = state.rendered_segments(&self.rels);
        first_interactive_field_segment(&segs).map(|s| self.resolve_segment_dom_id(s.index, &s.id))
    }

    pub fn last_interactive_segment_id(&self) -> Option<String> {
        let state = self.state.try_peek().ok()?;
        let segs = state.rendered_segments(&self.rels);
        last_interactive_field_segment(&segs).map(|s| self.resolve_segment_dom_id(s.index, &s.id))
    }

    pub fn focus_first_segment(&self) {
        self.focus_first_segment_with_origin(true);
    }

    pub fn focus_first_segment_with_origin(&self, via_keyboard: bool) {
        if let Some(id) = self.first_interactive_segment_id() {
            let request = if via_keyboard {
                FocusRequest::keyboard()
            } else {
                FocusRequest::programmatic()
            }
            .with_prevent_scroll(true);
            self.host.focus().focus_by_id(&id, request);
        }
    }

    pub fn focus_last_segment(&self) {
        if let Some(id) = self.last_interactive_segment_id() {
            self.host
                .focus()
                .focus_by_id(&id, FocusRequest::keyboard().with_prevent_scroll(true));
        }
    }

    pub fn input_attrs(&self, id_override: Option<String>) -> SegmentFieldInputAttrs {
        let st = self.state.read();
        let id = id_override
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| self.rels.input_id().to_string());
        let desc = if st.description_text().is_empty() {
            None
        } else {
            Some(self.rels.description_id().to_string())
        };
        let role = self.range_role.try_read().map(|r| *r).unwrap_or_default();
        SegmentFieldInputAttrs::new(
            id,
            role,
            Some(self.effective_aria_labelledby()),
            desc,
            st.def().dir,
            st.is_invalid(),
            st.def().disabled,
        )
        .with_required(st.def().required)
    }

    pub fn label_attrs(&self, id_override: Option<String>) -> SegmentFieldLabelAttrs {
        let st = self.state.read();
        let id = id_override
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| self.effective_label_id());
        SegmentFieldLabelAttrs::new(id, st.is_invalid(), st.def().disabled)
    }

    pub fn segment_attrs(
        &self,
        item: &FieldSegmentItem,
        id_override: Option<String>,
    ) -> SegmentFieldSegmentAttrs {
        let st = self.state.read();
        let segs = st.rendered_segments(&self.rels);
        let first_idx = first_interactive_field_segment(&segs).map(|s| s.index);
        let is_first = first_idx == Some(item.index);
        let desc_id = if st.description_text().is_empty() {
            None
        } else {
            Some(self.rels.description_id())
        };
        let template = st.def().locale.field_template();
        let label_id = self.effective_label_id();
        let seg_readonly = st.def().is_segment_read_only(item.kind());
        SegmentFieldSegmentAttrs::new(
            item,
            id_override,
            Some(&label_id),
            desc_id,
            st.def().error_message_id.as_deref(),
            is_first,
            &template,
            st.is_invalid(),
            st.def().disabled,
            seg_readonly,
        )
    }

    pub fn sync_validation_and_notify(&mut self) {
        let (current_val, min_val, max_val) = {
            let st = self.state.peek();
            (st.value(), st.def().min_value, st.def().max_value)
        };
        let is_unavailable = current_val
            .and_then(P::extract_calendar_date)
            .is_some_and(|date| {
                self.is_date_unavailable
                    .try_read()
                    .ok()
                    .and_then(|slot| *slot)
                    .is_some_and(|cb| cb.call(date))
            });
        let custom_errors = if is_unavailable {
            None
        } else {
            current_val.and_then(|v| {
                self.validate
                    .try_read()
                    .ok()
                    .and_then(|slot| *slot)
                    .and_then(|cb| cb.call(v))
            })
        };

        let next_reason =
            P::validate_value(current_val, min_val, max_val, is_unavailable, custom_errors).err();
        if self.state.peek().local_invalid_reason() != next_reason.as_ref() {
            self.state
                .write()
                .set_local_invalid_reason(next_reason.clone());
        }
        let prev_reason = self.last_invalid_reason.peek().clone();
        let prev_value = *self.last_validated_value.peek();
        let reason_changed = next_reason != prev_reason;
        let value_changed = prev_value != Some(current_val);
        if reason_changed {
            self.last_invalid_reason.set(next_reason.clone());
        }
        if value_changed {
            self.last_validated_value.set(Some(current_val));
        }
        if (reason_changed || value_changed)
            && let Some(reason) = next_reason
        {
            let messages = match &reason {
                FieldInvalidReason::Custom(msgs) => msgs.clone(),
                _ => Vec::new(),
            };
            if let Some(handler) = self.on_invalid.try_read().ok().and_then(|slot| *slot) {
                handler.call(FieldInvalidEvent { reason, messages });
            }
        }
    }

    pub fn set_value_from_agent(
        &mut self,
        next: Option<P::Value>,
        ctx: ChangeContext,
    ) -> bool {
        let prev = self.state.peek().value();
        if prev == next {
            return false;
        }
        let outcome = self.value_ctl.set_with_context(next, ctx);
        if outcome.is_canceled() {
            return true;
        }
        if outcome.is_committed() {
            self.state.write().set_value(next);
            self.sync_validation_and_notify();
        }
        false
    }

    fn emit_value_and_placeholder_changes(
        &mut self,
        prev_value: Option<P::Value>,
        prev_placeholder: P::Value,
    ) {
        let (next_value, next_placeholder) = {
            let st = self.state.peek();
            (st.value(), st.placeholder())
        };

        let val_controlled = self.value_ctl.is_controlled();
        let ph_controlled = self.placeholder_ctl.is_controlled();
        let ctx = current_change_context()
            .unwrap_or_else(|| ChangeContext::new(ChangeReason::Input, ChangeSource::Keyboard));

        // Partial-segment invariant: only when a complete value transition occurs (`next_value != prev_value`)
        // under controlled mode do we revert `state` to `prev_value` (zero 1-frame flash on veto)
        // and propose `next_value` via `value_ctl.set_with_context(next_value, ctx)`.
        if next_value != prev_value {
            if val_controlled {
                self.state.write().reset_value(prev_value);
                if next_placeholder != prev_placeholder {
                    self.state.write().set_placeholder(prev_placeholder);
                }
            }
            let outcome = self.value_ctl.set_with_context(next_value, ctx);
            if outcome.is_canceled() {
                cancel_current_agent_action();
                if !val_controlled {
                    self.state.write().reset_value(prev_value);
                    if next_placeholder != prev_placeholder {
                        self.state.write().set_placeholder(prev_placeholder);
                    }
                }
                return;
            }
        }

        if next_placeholder != prev_placeholder {
            if ph_controlled {
                self.state.write().set_placeholder(prev_placeholder);
            }
            if !val_controlled || next_value == prev_value {
                let ph_outcome = self.placeholder_ctl.set_with_context(next_placeholder, ctx);
                if ph_outcome.is_canceled() {
                    cancel_current_agent_action();
                    if !ph_controlled {
                        self.state.write().set_placeholder(prev_placeholder);
                    }
                }
            }
        }
    }

    fn apply_focus_move(&self, current_index: usize, move_dir: SegmentFocusMove) {
        let Ok(state) = self.state.try_peek() else {
            return;
        };
        let segs = state.rendered_segments(&self.rels);
        drop(state);
        match resolve_adjacent_interactive_field_index(&segs, current_index, move_dir) {
            Ok(target_idx) => {
                if let Some(target) = segs.iter().find(|s| s.index == target_idx) {
                    let dom_id = self.resolve_segment_dom_id(target.index, &target.id);
                    self.host
                        .focus()
                        .focus_by_id(&dom_id, FocusRequest::keyboard().with_prevent_scroll(true));
                }
            }
            Err(SegmentFocusMove::Next) => {
                if let Some(handler) = self.on_next_boundary.try_read().ok().and_then(|slot| *slot)
                {
                    handler.call(());
                } else if let Ok(guard) = self.trailing_trigger_id.try_peek()
                    && let Some(trigger_id) = guard.as_deref()
                {
                    self.host
                        .focus()
                        .focus_by_id(trigger_id, FocusRequest::keyboard().with_prevent_scroll(true));
                }
            }
            Err(SegmentFocusMove::Prev) => {
                if let Some(handler) = self.on_prev_boundary.try_read().ok().and_then(|slot| *slot)
                {
                    handler.call(());
                }
            }
        }
    }

    pub fn handle_segment_keydown(&mut self, index: usize, kind: SegmentKind, evt: &KeyboardEvent) {
        if is_ime_composing_key(evt) {
            return;
        }
        // DEF-5C-12: Do not prevent_default() when the field is disabled.
        if self.state.peek().def().disabled {
            return;
        }
        let mods = evt.data().modifiers();
        let has_modifier = mods.ctrl() || mods.meta() || mods.alt();
        let dir = self.state.peek().def().dir;
        let (intent, should_prevent) =
            translate_segment_keydown(&evt.key(), dir, kind, has_modifier);
        if should_prevent {
            evt.prevent_default();
        }
        let Some(intent) = intent else {
            return;
        };

        let (prev_val, prev_ph) = {
            let st = self.state.peek();
            (st.value(), st.placeholder())
        };

        let result = self.state.write().apply_intent(kind, intent);
        if let Some(res) = result {
            if let Some(msg) = res.announcement {
                let desc = self.state.peek().description_text();
                let next_ann = if desc.is_empty() { msg } else { desc };
                if *self.announcement.peek() != next_ann {
                    self.announcement.set(next_ann);
                }
            } else if res.cleared_value {
                let empty = self.state.peek().def().locale.empty_announcement();
                if *self.announcement.peek() != empty {
                    self.announcement.set(empty);
                }
            }
            self.emit_value_and_placeholder_changes(prev_val, prev_ph);
            self.sync_validation_and_notify();

            if let Some(move_dir) = res.move_focus {
                self.apply_focus_move(index, move_dir);
            }
        }
    }

    pub fn handle_segment_blur(&mut self, kind: SegmentKind) {
        let (prev_val, prev_ph) = {
            let st = self.state.peek();
            (st.value(), st.placeholder())
        };
        let _ = self
            .state
            .write()
            .apply_intent(kind, FieldSegmentIntent::Blur);
        self.emit_value_and_placeholder_changes(prev_val, prev_ph);
        self.sync_validation_and_notify();
    }

    pub fn handle_segment_paste(&mut self, kind: SegmentKind, text: &str) -> bool {
        let granularity = self.state.peek().resolved_granularity();
        if !P::can_parse_paste(text, granularity) {
            return false;
        }
        let (prev_val, prev_ph) = {
            let st = self.state.peek();
            (st.value(), st.placeholder())
        };
        let result = self
            .state
            .write()
            .apply_intent(kind, FieldSegmentIntent::Paste(text.to_string()));
        if result.is_some() {
            let desc = self.state.peek().description_text();
            if !desc.is_empty() && *self.announcement.peek() != desc {
                self.announcement.set(desc);
            }
            self.emit_value_and_placeholder_changes(prev_val, prev_ph);
            self.sync_validation_and_notify();
            true
        } else {
            false
        }
    }

    pub fn reset_to_default(&mut self) {
        let (prev_val, prev_ph) = {
            let st = self.state.peek();
            (st.value(), st.placeholder())
        };
        let default_val = self.default_value.try_read().ok().and_then(|v| *v);
        if self.value_ctl.is_controlled() {
            if default_val != prev_val {
                self.value_ctl.set(default_val);
            }
            self.sync_validation_and_notify();
            return;
        }
        self.state.write().reset_value(default_val);
        self.emit_value_and_placeholder_changes(prev_val, prev_ph);
        self.sync_validation_and_notify();
    }

    pub fn reconcile_external_state(
        &mut self,
        external_value: Option<Option<P::Value>>,
        external_placeholder: Option<P::Value>,
        is_invalid_override: Option<bool>,
    ) {
        if let Some(val) = external_value
            && self.state.peek().value() != val
        {
            self.state.write().set_value(val);
        }
        if let Some(ph) = external_placeholder
            && self.state.peek().placeholder() != ph
        {
            self.state.write().set_placeholder(ph);
        }
        if let Some(inv) = is_invalid_override
            && self.state.peek().external_invalid() != inv
        {
            self.state.write().set_external_invalid(inv);
        }
        self.sync_validation_and_notify();
    }
}

/// Dioxus context wrapping [`SegmentFieldRuntime`].
pub struct SegmentFieldContext<P: SegmentFieldUiPolicy>(pub SegmentFieldRuntime<P>);

impl<P: SegmentFieldUiPolicy> Clone for SegmentFieldContext<P> {
    fn clone(&self) -> Self {
        Self(self.0.clone())
    }
}

impl<P: SegmentFieldUiPolicy> PartialEq for SegmentFieldContext<P> {
    fn eq(&self, other: &Self) -> bool {
        self.0 == other.0
    }
}

/// Consumes the nearest ancestor [`SegmentFieldRuntime<P>`] context.
pub fn use_segment_field_context<P: SegmentFieldUiPolicy>() -> SegmentFieldRuntime<P> {
    use_context::<SegmentFieldContext<P>>().0
}

/// Attempts to consume the nearest ancestor [`SegmentFieldRuntime<P>`] context.
pub fn try_use_segment_field_context<P: SegmentFieldUiPolicy>() -> Option<SegmentFieldRuntime<P>> {
    try_consume_context::<SegmentFieldContext<P>>().map(|ctx| ctx.0)
}

/// Reactive runtime for `DateField`.
pub type DateFieldRuntime = SegmentFieldRuntime<DateFieldPolicy>;

/// Dioxus context wrapping [`DateFieldRuntime`].
pub type DateFieldContext = SegmentFieldContext<DateFieldPolicy>;

/// Consumes the nearest ancestor [`DateFieldRuntime`] context (panics if outside `DateFieldRoot`).
pub fn use_date_field_context() -> DateFieldRuntime {
    use_segment_field_context::<DateFieldPolicy>()
}

/// Attempts to consume the nearest ancestor [`DateFieldRuntime`] context.
pub fn try_use_date_field_context() -> Option<DateFieldRuntime> {
    try_use_segment_field_context::<DateFieldPolicy>()
}

/// Resolves the `aria-labelledby` token from enclosing [`FieldControlContext`] / [`FieldContext`].
pub fn resolve_field_labelledby(
    field_ctx: Option<FieldContext>,
    control_ctx: Option<FieldControlContext>,
) -> Option<String> {
    if let Some(ctrl_ctx) = control_ctx {
        ctrl_ctx.mounted_label_id().or_else(|| {
            field_ctx
                .filter(|f| !f.is_fieldset())
                .and_then(|f| f.aria_labelledby())
        })
    } else {
        field_ctx.and_then(|f| f.aria_labelledby())
    }
}

/// Synchronizes a segment field's primary control DOM ID into enclosing `FieldControlContext` or `FieldContext`.
pub fn sync_field_control_target(
    field_ctx: Option<FieldContext>,
    control_ctx: Option<FieldControlContext>,
    role: FieldRangeRole,
    target_id: &str,
) {
    if role == FieldRangeRole::RangeEnd || target_id.trim().is_empty() {
        return;
    }
    if let Some(ctrl_ctx) = control_ctx {
        if !ctrl_ctx.is_explicit_id_locked() {
            ctrl_ctx.sync_control_id(target_id.to_owned());
        }
    } else if let Some(f_ctx) = field_ctx
        && !f_ctx.is_fieldset()
    {
        f_ctx.set_primary_control_id(Some(target_id.to_owned()));
    }
}

/// Host-neutral initialization specification for [`use_segment_field_runtime_with_host`].
pub struct SegmentFieldRuntimeInit<P: SegmentFieldUiPolicy> {
    pub id: Option<String>,
    pub value: Option<Option<P::Value>>,
    pub default_value: Option<P::Value>,
    pub on_value_change: Option<EventHandler<Option<P::Value>>>,
    #[allow(clippy::type_complexity)]
    pub on_value_change_details: Option<EventHandler<ChangeEvent<Option<P::Value>>>>,
    pub placeholder: Option<P::Value>,
    pub has_explicit_default_placeholder: bool,
    pub on_placeholder_change: Option<EventHandler<P::Value>>,
    pub on_placeholder_change_details: Option<EventHandler<ChangeEvent<P::Value>>>,
    pub on_focus_out: Option<EventHandler<FocusEvent>>,
    pub granularity: P::GranularityProp,
    pub hour_cycle: Option<HourCycle>,
    pub locale: CalendarLocale,
    pub hide_time_zone: bool,
    pub min_value: Option<P::Value>,
    pub max_value: Option<P::Value>,
    pub disabled: bool,
    pub read_only: bool,
    pub required: bool,
    pub read_only_segments: Vec<EditableSegmentKind>,
    pub is_date_unavailable: Option<Callback<CalendarDate, bool>>,
    #[allow(clippy::type_complexity)]
    pub validate: Option<Callback<P::Value, Option<Vec<String>>>>,
    pub on_invalid: Option<EventHandler<FieldInvalidEvent>>,
    pub error_message_id: Option<String>,
    pub dir: Option<Direction>,
    pub is_invalid_override: Option<bool>,
    pub range_role: FieldRangeRole,
    pub label_id_override: Option<String>,
    pub on_prev_boundary: Option<EventHandler<()>>,
    pub on_next_boundary: Option<EventHandler<()>>,
}

/// Initializes a [`SegmentFieldRuntime<P>`], wires `FieldContext` inheritance & `aria-labelledby`,
/// `B5`-compliant reactive prop/validate effects, and provides [`SegmentFieldContext<P>`].
pub fn use_segment_field_runtime_with_host<P: SegmentFieldUiPolicy>(
    init: &SegmentFieldRuntimeInit<P>,
    initial_placeholder: P::Value,
    host: HostHandle,
) -> SegmentFieldRuntime<P> {
    let field_ctx = try_use_field_context();
    let control_ctx = try_use_field_control_context();
    let effective_disabled = init.disabled || field_ctx.is_some_and(|f| f.is_disabled());
    let effective_read_only = init.read_only || field_ctx.is_some_and(|f| f.is_read_only());
    let effective_required = init.required || field_ctx.is_some_and(|f| f.is_required());
    let effective_invalid_override = init
        .is_invalid_override
        .or_else(|| field_ctx.map(|f| f.is_invalid()));
    let field_labelledby = resolve_field_labelledby(field_ctx, control_ctx);

    let resolved_dir = use_direction_context(init.dir);
    let stable_id = use_stable_id(init.id.clone().map(Cow::Owned)).into_owned();
    let scope = use_hook(|| ScopeHandle::root(P::SCOPE_PREFIX).child(stable_id.clone()));
    let rels = use_hook(|| FieldRelationships::new(scope.clone()));

    let value_ctl = use_controllable_signal_config_with_host(
        ControllableConfig::new(init.value, init.default_value)
            .with_explicit_default(init.default_value.is_some())
            .with_on_change(init.on_value_change)
            .with_on_change_details(init.on_value_change_details)
            .with_component(P::COMPONENT_NAME)
            .with_prop("value"),
        host,
    );
    let placeholder_ctl = use_controllable_signal_config_with_host(
        ControllableConfig::new(init.placeholder, initial_placeholder)
            .with_explicit_default(init.has_explicit_default_placeholder)
            .with_on_change(init.on_placeholder_change)
            .with_on_change_details(init.on_placeholder_change_details)
            .with_component(P::COMPONENT_NAME)
            .with_prop("placeholder"),
        host,
    );

    let initial_value = value_ctl.peek();

    let def = SegmentFieldDefinition::<P>::new()
        .with_locale(init.locale.clone())
        .with_granularity(init.granularity)
        .with_hour_cycle(init.hour_cycle)
        .with_hide_time_zone(init.hide_time_zone)
        .with_min_value(init.min_value)
        .with_max_value(init.max_value)
        .with_disabled(effective_disabled)
        .with_read_only(effective_read_only)
        .with_required(effective_required)
        .with_readonly_segments(init.read_only_segments.clone())
        .with_error_message_id(init.error_message_id.clone())
        .with_dir(resolved_dir);

    let state = use_signal(|| {
        let mut st = SegmentFieldState::<P>::new(def.clone(), initial_value, initial_placeholder);
        if let Some(inv) = effective_invalid_override {
            st.set_external_invalid(inv);
        }
        st
    });

    let input_dom_id = use_signal(|| rels.input_id().to_string());
    let label_id_override = use_signal(|| init.label_id_override.clone());
    let custom_label_id = use_signal(|| None::<String>);
    let mut field_label_id = use_signal(|| field_labelledby.clone());
    sync_signal(&mut field_label_id, field_labelledby);
    let mounted_internal_labels = use_signal(Vec::<RegistrationToken>::new);
    let trailing_trigger_id = use_signal(|| None::<String>);
    let announcement = use_signal(String::new);
    let last_invalid_reason = use_signal(|| None);
    let last_validated_value = use_signal(|| None);

    let mut range_role = use_hook(|| CopyValue::new(init.range_role));
    range_role.set(init.range_role);

    // Freeze mount-time reset baseline (`use_hook`) from controlled-or-default.
    let default_value = use_hook(|| CopyValue::new(initial_value));

    let mut is_date_unavailable = use_hook(|| CopyValue::new(init.is_date_unavailable));
    is_date_unavailable.set(init.is_date_unavailable);

    let mut validate = use_hook(|| CopyValue::new(init.validate));
    validate.set(init.validate);

    let mut on_invalid = use_hook(|| CopyValue::new(init.on_invalid));
    on_invalid.set(init.on_invalid);

    let mut on_prev_boundary = use_hook(|| CopyValue::new(init.on_prev_boundary));
    on_prev_boundary.set(init.on_prev_boundary);

    let mut on_next_boundary = use_hook(|| CopyValue::new(init.on_next_boundary));
    on_next_boundary.set(init.on_next_boundary);

    let mut on_root_focus_out = use_hook(|| CopyValue::new(init.on_focus_out));
    on_root_focus_out.set(init.on_focus_out);

    let parent_focus_in = use_hook(|| CopyValue::new(None::<EventHandler<FocusEvent>>));
    let parent_focus_out = use_hook(|| CopyValue::new(None::<EventHandler<FocusEvent>>));

    let segment_dom_ids = use_hook(|| Rc::new(RefCell::new(BTreeMap::new())));

    let mut runtime = SegmentFieldRuntime::<P> {
        state,
        rels,
        range_role,
        input_dom_id,
        label_id_override,
        custom_label_id,
        field_label_id,
        mounted_internal_labels,
        trailing_trigger_id,
        segment_dom_ids,
        announcement,
        last_invalid_reason,
        last_validated_value,
        value_ctl,
        placeholder_ctl,
        default_value,
        is_date_unavailable,
        validate,
        on_invalid,
        on_prev_boundary,
        on_next_boundary,
        on_root_focus_out,
        parent_focus_in,
        parent_focus_out,
        host,
    };

    // Synchronous render-time reconciliation for external controlled props & invalid override.
    // Preserves partial segment drafts because `set_value` only fires when `state.value() != val`.
    {
        if let Some(val) = init.value
            && runtime.state.peek().value() != val
        {
            runtime.state.write().set_value(val);
        }
        if let Some(ph) = init.placeholder
            && runtime.state.peek().placeholder() != ph
        {
            runtime.state.write().set_placeholder(ph);
        }
        let ext_inv_now = effective_invalid_override.unwrap_or(false);
        if runtime.state.peek().external_invalid() != ext_inv_now {
            runtime.state.write().set_external_invalid(ext_inv_now);
        }
    }

    let mut predicate_rev = use_signal(|| 0_u64);
    let has_pred = init.is_date_unavailable.is_some() || init.validate.is_some();
    let mut pred_initialized = use_hook(|| CopyValue::new(false));
    let mut prev_had_pred = use_hook(|| CopyValue::new(has_pred));
    if pred_initialized.try_read().is_ok_and(|init| *init) {
        let had_pred = prev_had_pred.try_read().is_ok_and(|had| *had);
        prev_had_pred.set(has_pred);
        if has_pred || had_pred {
            let next_rev = predicate_rev.try_peek().ok().map(|cur| cur.wrapping_add(1));
            if let Some(next_rev) = next_rev {
                sync_signal(&mut predicate_rev, next_rev);
            }
        }
    } else {
        pred_initialized.set(true);
    }

    use_effect(use_reactive(
        (
            &def,
            &init.label_id_override,
            &init.is_date_unavailable,
            &init.validate,
        ),
        {
            let mut rt = runtime.clone();
            move |(next_def, label_override, _next_unavailable, _next_validate)| {
                let _ = *predicate_rev.read();
                if *rt.label_id_override.peek() != label_override {
                    rt.label_id_override.set(label_override);
                }
                if *rt.state.peek().def() != next_def {
                    rt.state.write().sync_definition(next_def);
                }
                rt.sync_validation_and_notify();
            }
        },
    ));

    let eff_inv_bool = effective_invalid_override.unwrap_or(false);
    use_effect(use_reactive(
        (&init.value, &init.placeholder, &eff_inv_bool),
        {
            let mut rt = runtime.clone();
            move |(ext_val, ext_ph, inv_override)| {
                rt.reconcile_external_state(ext_val, ext_ph, Some(inv_override));
            }
        },
    ));

    use_context_provider(|| SegmentFieldContext::<P>(runtime.clone()));
    runtime
}

/// Registers an internal label mount token and optional custom label ID on a [`SegmentFieldRuntime<P>`],
/// with equality-guarded drop cleanup preventing keyed-swap clobber.
pub fn use_segment_field_label_registration<P: SegmentFieldUiPolicy>(
    runtime: &mut SegmentFieldRuntime<P>,
    custom_id: &Option<String>,
) {
    let label_token = use_hook(RegistrationToken::next);
    runtime.register_internal_label(label_token);

    let normalized_id = custom_id.clone().filter(|s| !s.is_empty());
    let latest_label_id = use_hook(|| Rc::new(RefCell::new(normalized_id.clone())));
    {
        let mut prev = latest_label_id.borrow_mut();
        if *prev != normalized_id {
            if let Some(old) = prev.as_deref() {
                runtime.unregister_custom_label_id(old);
            }
            *prev = normalized_id;
        }
    }
    use_effect(use_reactive((custom_id,), {
        let mut rt = runtime.clone();
        move |(next_id,)| {
            rt.register_custom_label_id(next_id);
        }
    }));
    {
        let mut rt_drop = runtime.clone();
        let latest_drop = Rc::clone(&latest_label_id);
        use_drop(move || {
            rt_drop.unregister_internal_label(label_token);
            if let Some(id) = latest_drop.borrow().as_deref() {
                rt_drop.unregister_custom_label_id(id);
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;
    use std::collections::BTreeMap;
    use std::rc::Rc;

    use dioxus::prelude::*;
    use ui_sdk::foundation::date_time::field_policy::{
        DateFieldPolicy, FieldRangeRole, FieldRelationships, SegmentFieldDefinition,
        SegmentFieldState,
    };
    use ui_sdk::foundation::date_time::{CalendarDate, DateValue};
    use ui_sdk::kernel::{ChangeContext, ChangeEvent, ChangeReason, ChangeSource};

    use crate::foundation::{
        agent_dispatch::{enter_agent_dispatch_scope, is_current_agent_action_canceled},
        shared::ScopeHandle,
        state::{ControllableConfig, use_controllable_signal_config_with_host},
    };
    use crate::host::{
        AnnounceHost, ClockHost, FocusHost, FocusOrigin, FocusRequest, HostHandle, HostTimerGuard,
        next_host_lane_id,
    };

    use super::{DateFieldRuntime, SegmentFieldRuntime};

    thread_local! {
        static RECORDED_DF_FOCUS: RefCell<Vec<(String, FocusRequest)>> = const { RefCell::new(Vec::new()) };
    }

    struct RecordingDateFieldHost;

    impl FocusHost for RecordingDateFieldHost {
        fn focus_by_id(&self, id: &str, request: FocusRequest) {
            RECORDED_DF_FOCUS.with(|log| log.borrow_mut().push((id.to_string(), request)));
        }

        fn query_descendant_order(
            &self,
            _root_id: &str,
            _candidate_ids: &[&str],
        ) -> Option<Vec<String>> {
            None
        }

        fn is_focus_within(&self, _id: &str) -> bool {
            false
        }
    }

    impl ClockHost for RecordingDateFieldHost {
        fn now_ms(&self) -> Option<u64> {
            Some(1_000)
        }

        fn local_today_ymd(&self) -> (i32, u8, u8) {
            (2031, 7, 19)
        }

        fn set_timeout(
            &self,
            _delay_ms: u64,
            _on_fire: Rc<dyn Fn()>,
        ) -> Option<HostTimerGuard> {
            None
        }
    }

    impl AnnounceHost for RecordingDateFieldHost {
        fn announce_polite(&self, _text: &str) {}
    }

    static DF_HOST_IMPL: RecordingDateFieldHost = RecordingDateFieldHost;

    #[test]
    fn fm_a6_date_field_focus_prevent_scroll_and_agent_cancellation() {
        RECORDED_DF_FOCUS.with(|log| log.borrow_mut().clear());
        let host = HostHandle::new(
            next_host_lane_id(),
            &DF_HOST_IMPL,
            &DF_HOST_IMPL,
            &DF_HOST_IMPL,
        );

        let captured: Rc<RefCell<Option<DateFieldRuntime>>> = Rc::new(RefCell::new(None));
        let captured_probe = Rc::clone(&captured);

        let mut dom = VirtualDom::new_with_props(
            move |()| {
                let scope = ScopeHandle::root("df-fm-a6");
                let rels = FieldRelationships::new(scope);
                let placeholder = DateValue::Date(CalendarDate::new(2031, 7, 19).unwrap());
                let def = SegmentFieldDefinition::<DateFieldPolicy>::new();
                let st = SegmentFieldState::<DateFieldPolicy>::new(def, None, placeholder);

                let cancel_details = EventHandler::new(|evt: ChangeEvent<Option<DateValue>>| {
                    evt.cancel();
                });
                let value_ctl = use_controllable_signal_config_with_host(
                    ControllableConfig::new(None, None::<DateValue>)
                        .with_on_change_details(Some(cancel_details))
                        .with_component("DateFieldRoot")
                        .with_prop("value"),
                    host,
                );
                let placeholder_ctl = use_controllable_signal_config_with_host(
                    ControllableConfig::new(None, placeholder)
                        .with_component("DateFieldRoot")
                        .with_prop("placeholder"),
                    host,
                );

                let rt = SegmentFieldRuntime::<DateFieldPolicy> {
                    state: use_signal(|| st),
                    rels: rels.clone(),
                    range_role: use_hook(|| CopyValue::new(FieldRangeRole::default())),
                    input_dom_id: use_signal(|| rels.input_id().to_string()),
                    label_id_override: use_signal(|| None),
                    custom_label_id: use_signal(|| None),
                    field_label_id: use_signal(|| None),
                    mounted_internal_labels: use_signal(Vec::new),
                    trailing_trigger_id: use_signal(|| None),
                    segment_dom_ids: use_hook(|| Rc::new(RefCell::new(BTreeMap::new()))),
                    announcement: use_signal(String::new),
                    last_invalid_reason: use_signal(|| None),
                    last_validated_value: use_signal(|| None),
                    value_ctl,
                    placeholder_ctl,
                    default_value: use_hook(|| CopyValue::new(None)),
                    is_date_unavailable: use_hook(|| CopyValue::new(None)),
                    validate: use_hook(|| CopyValue::new(None)),
                    on_invalid: use_hook(|| CopyValue::new(None)),
                    on_prev_boundary: use_hook(|| CopyValue::new(None)),
                    on_next_boundary: use_hook(|| CopyValue::new(None)),
                    on_root_focus_out: use_hook(|| CopyValue::new(None)),
                    parent_focus_in: use_hook(|| CopyValue::new(None)),
                    parent_focus_out: use_hook(|| CopyValue::new(None)),
                    host,
                };
                *captured_probe.borrow_mut() = Some(rt);
                rsx! { div {} }
            },
            (),
        );
        dom.rebuild_in_place();

        let mut rt = captured.borrow().clone().expect("runtime captured");

        // 1. FocusRequest propagates both origin and prevent_scroll: true.
        rt.focus_first_segment_with_origin(false);
        rt.focus_last_segment();
        let recorded = RECORDED_DF_FOCUS.with(|log| log.borrow().clone());
        assert_eq!(recorded.len(), 2);
        assert_eq!(
            recorded[0].1,
            FocusRequest {
                origin: FocusOrigin::Programmatic,
                prevent_scroll: true,
            }
        );
        assert_eq!(
            recorded[1].1,
            FocusRequest {
                origin: FocusOrigin::Keyboard,
                prevent_scroll: true,
            }
        );

        // 2. Agent dispatch cancellation propagates when on_value_change_details calls cancel().
        let ctx = ChangeContext::new(ChangeReason::ValueChange, ChangeSource::Programmatic);
        let canceled = rt.set_value_from_agent(
            Some(DateValue::Date(CalendarDate::new(2031, 8, 1).unwrap())),
            ctx,
        );
        assert!(canceled, "set_value_from_agent returns true when canceled");
        assert_eq!(rt.state.peek().value(), None);

        let _guard = enter_agent_dispatch_scope(ctx);
        assert!(!is_current_agent_action_canceled());
        rt.handle_segment_paste(ui_sdk::foundation::date_time::SegmentKind::Month, "2031-08-01");
        assert!(
            is_current_agent_action_canceled(),
            "canceled date_field edit must mark current agent dispatch scope canceled"
        );
        assert_eq!(rt.state.peek().value(), None);
    }
}
