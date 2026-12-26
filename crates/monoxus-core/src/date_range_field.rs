use std::{borrow::Cow, cell::RefCell, rc::Rc};

use dioxus::prelude::*;
use ui_sdk::foundation::date_time::field_policy::{
    DateFieldPolicy, FieldRangeEndpoint, RangeFieldDefinition, RangeFieldPolicy,
    RangeFieldRelationships, RangeFieldSnapshot, RangeFieldState,
};
use ui_sdk::kernel::{ChangeContext, ChangeEvent, ChangeReason, ChangeSource};

use crate::{
    date_field::{SegmentFieldRuntime, SegmentFieldUiPolicy, resolve_field_labelledby},
    field::{RegistrationToken, try_use_field_context, try_use_field_control_context},
    foundation::{
        agent_dispatch::{cancel_current_agent_action, current_change_context},
        shared::{Direction, ScopeHandle, use_direction_context, use_stable_id},
        state::{
            ControllableConfig, ControllableSignal, sync_signal,
            use_controllable_signal_config_with_host,
        },
    },
    host::{FocusRequest, HostHandle},
};
use ui_sdk::{
    date_range_field::attrs::{RangeFieldLabelAttrs, RangeFieldRootAttrs},
    foundation::date_time::{
        CalendarDate, CalendarLocale, ChronoRange, EditableSegmentKind, FieldInvalidEvent,
        FieldInvalidReason, HourCycle,
    },
};

/// Zero-overhead policy-parameterized reactive runtime shared by `DateRangeField` and `TimeRangeField`.
pub struct RangeFieldRuntime<P: RangeFieldPolicy + SegmentFieldUiPolicy> {
    pub state: Signal<RangeFieldState<P>>,
    pub rels: RangeFieldRelationships,
    pub root_dom_id: Signal<String>,
    pub start_value: Signal<Option<P::Value>>,
    pub end_value: Signal<Option<P::Value>>,
    pub placeholder: Signal<P::Value>,
    pub custom_label_id: Signal<Option<String>>,
    pub field_label_id: Signal<Option<String>>,
    pub mounted_internal_labels: Signal<Vec<RegistrationToken>>,
    pub last_invalid_reason: Signal<Option<FieldInvalidReason>>,
    pub last_validated_value: Signal<Option<ChronoRange<P::Value>>>,
    pub trailing_trigger_id: Signal<Option<String>>,
    pub start_runtime: Rc<RefCell<Option<SegmentFieldRuntime<P>>>>,
    pub end_runtime: Rc<RefCell<Option<SegmentFieldRuntime<P>>>>,
    pub default_value: CopyValue<ChronoRange<P::Value>>,
    pub value_ctl: ControllableSignal<ChronoRange<P::Value>>,
    pub start_ctl: ControllableSignal<Option<P::Value>>,
    pub end_ctl: ControllableSignal<Option<P::Value>>,
    pub placeholder_ctl: ControllableSignal<P::Value>,
    pub on_value_change: CopyValue<Option<EventHandler<ChronoRange<P::Value>>>>,
    #[allow(clippy::type_complexity)]
    pub on_value_change_details:
        CopyValue<Option<EventHandler<ChangeEvent<ChronoRange<P::Value>>>>>,
    pub on_start_value_change: CopyValue<Option<EventHandler<Option<P::Value>>>>,
    #[allow(clippy::type_complexity)]
    pub on_start_value_change_details:
        CopyValue<Option<EventHandler<ChangeEvent<Option<P::Value>>>>>,
    pub on_end_value_change: CopyValue<Option<EventHandler<Option<P::Value>>>>,
    #[allow(clippy::type_complexity)]
    pub on_end_value_change_details: CopyValue<Option<EventHandler<ChangeEvent<Option<P::Value>>>>>,
    pub is_date_unavailable: CopyValue<Option<Callback<CalendarDate, bool>>>,
    #[allow(clippy::type_complexity)]
    pub validate: CopyValue<Option<Callback<ChronoRange<P::Value>, Option<Vec<String>>>>>,
    pub on_invalid: CopyValue<Option<EventHandler<FieldInvalidEvent>>>,
    pub parent_focus_in: CopyValue<Option<EventHandler<FocusEvent>>>,
    pub parent_focus_out: CopyValue<Option<EventHandler<FocusEvent>>>,
    pub host: HostHandle,
}

impl<P: RangeFieldPolicy + SegmentFieldUiPolicy> Clone for RangeFieldRuntime<P> {
    fn clone(&self) -> Self {
        Self {
            state: self.state,
            rels: self.rels.clone(),
            root_dom_id: self.root_dom_id,
            start_value: self.start_value,
            end_value: self.end_value,
            placeholder: self.placeholder,
            custom_label_id: self.custom_label_id,
            field_label_id: self.field_label_id,
            mounted_internal_labels: self.mounted_internal_labels,
            last_invalid_reason: self.last_invalid_reason,
            last_validated_value: self.last_validated_value,
            trailing_trigger_id: self.trailing_trigger_id,
            start_runtime: Rc::clone(&self.start_runtime),
            end_runtime: Rc::clone(&self.end_runtime),
            default_value: self.default_value,
            value_ctl: self.value_ctl,
            start_ctl: self.start_ctl,
            end_ctl: self.end_ctl,
            placeholder_ctl: self.placeholder_ctl,
            on_value_change: self.on_value_change,
            on_value_change_details: self.on_value_change_details,
            on_start_value_change: self.on_start_value_change,
            on_start_value_change_details: self.on_start_value_change_details,
            on_end_value_change: self.on_end_value_change,
            on_end_value_change_details: self.on_end_value_change_details,
            is_date_unavailable: self.is_date_unavailable,
            validate: self.validate,
            on_invalid: self.on_invalid,
            parent_focus_in: self.parent_focus_in,
            parent_focus_out: self.parent_focus_out,
            host: self.host,
        }
    }
}

impl<P: RangeFieldPolicy + SegmentFieldUiPolicy> PartialEq for RangeFieldRuntime<P> {
    fn eq(&self, other: &Self) -> bool {
        self.rels == other.rels && self.state == other.state
    }
}

impl<P: RangeFieldPolicy + SegmentFieldUiPolicy> RangeFieldRuntime<P> {
    pub fn snapshot(&self) -> RangeFieldSnapshot<P> {
        self.state.read().snapshot()
    }

    pub fn current_root_dom_id(&self) -> String {
        self.root_dom_id
            .try_read()
            .map(|g| g.clone())
            .unwrap_or_else(|_| self.rels.root_id().to_string())
    }

    pub fn set_root_dom_id(&self, id: String) {
        let mut sig = self.root_dom_id;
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
            .unwrap_or_else(|| self.rels.label_id().to_string())
    }

    /// Registers a custom `id` from `*RangeFieldLabel` so `aria-labelledby` stays synced (`DEF-5C-07`).
    pub fn effective_aria_labelledby(&self) -> String {
        if let Some(custom) = self.custom_label_id.read().clone().filter(|s| !s.is_empty()) {
            return custom;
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

    /// Clears `custom_label_id` only if it still matches `expected`, preventing keyed label swaps
    /// from clobbering the replacement label's ID.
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

    pub fn default_part_value(&self, kind: FieldRangeEndpoint) -> Option<P::Value> {
        let dv = self
            .default_value
            .try_read()
            .map(|v| *v)
            .unwrap_or_default();
        match kind {
            FieldRangeEndpoint::Start => dv.start,
            FieldRangeEndpoint::End => dv.end,
        }
    }

    pub fn is_part_invalid(&self, kind: FieldRangeEndpoint) -> bool {
        self.state.read().is_part_invalid(kind)
    }

    pub fn root_attrs(&self, id_override: Option<String>) -> RangeFieldRootAttrs {
        let st = self.state.read();
        let id = id_override
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| self.rels.root_id().to_string());
        RangeFieldRootAttrs::new(
            id,
            self.effective_aria_labelledby(),
            st.def().dir,
            st.is_invalid(),
            st.def().disabled,
        )
    }

    pub fn label_attrs(&self, id_override: Option<String>) -> RangeFieldLabelAttrs {
        let st = self.state.read();
        let id = id_override
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| self.effective_label_id());
        RangeFieldLabelAttrs::new(id, st.is_invalid(), st.def().disabled)
    }

    pub fn register_part_runtime(&self, kind: FieldRangeEndpoint, rt: SegmentFieldRuntime<P>) {
        match kind {
            FieldRangeEndpoint::Start => *self.start_runtime.borrow_mut() = Some(rt),
            FieldRangeEndpoint::End => *self.end_runtime.borrow_mut() = Some(rt),
        }
    }

    /// Clears `start_runtime` or `end_runtime` only when the registered runtime still matches
    /// `expected`, preventing keyed endpoint replacements from being clobbered on drop.
    pub fn unregister_part_runtime(
        &self,
        kind: FieldRangeEndpoint,
        expected: &SegmentFieldRuntime<P>,
    ) {
        let slot = match kind {
            FieldRangeEndpoint::Start => &self.start_runtime,
            FieldRangeEndpoint::End => &self.end_runtime,
        };
        let mut guard = slot.borrow_mut();
        if guard.as_ref().is_some_and(|cur| cur == expected) {
            *guard = None;
        }
    }

    /// Registers an optional trailing picker trigger ID (`DateRangePickerTrigger`)
    /// so navigating past the last `End` segment focuses the trigger.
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

    /// Clears `trailing_trigger_id` only if it still matches `expected`, preventing keyed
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

    pub fn focus_first_segment(&self) {
        self.focus_first_segment_with_origin(true);
    }

    pub fn focus_first_segment_with_origin(&self, via_keyboard: bool) {
        let target = self
            .start_runtime
            .borrow()
            .as_ref()
            .and_then(|rt| rt.first_interactive_segment_id())
            .or_else(|| {
                self.end_runtime
                    .borrow()
                    .as_ref()
                    .and_then(|rt| rt.first_interactive_segment_id())
            });
        if let Some(id) = target {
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
        let target = self
            .end_runtime
            .borrow()
            .as_ref()
            .and_then(|rt| rt.last_interactive_segment_id())
            .or_else(|| {
                self.start_runtime
                    .borrow()
                    .as_ref()
                    .and_then(|rt| rt.last_interactive_segment_id())
            });
        if let Some(id) = target {
            self.host
                .focus()
                .focus_by_id(&id, FocusRequest::keyboard().with_prevent_scroll(true));
        }
    }

    pub fn handle_part_next_boundary(&self, kind: FieldRangeEndpoint) {
        match kind {
            FieldRangeEndpoint::Start => {
                let target = self
                    .end_runtime
                    .borrow()
                    .as_ref()
                    .and_then(|rt| rt.first_interactive_segment_id());
                if let Some(id) = target {
                    self.host
                        .focus()
                        .focus_by_id(&id, FocusRequest::keyboard().with_prevent_scroll(true));
                } else if let Ok(guard) = self.trailing_trigger_id.try_peek()
                    && let Some(trigger_id) = guard.as_deref()
                {
                    self.host
                        .focus()
                        .focus_by_id(trigger_id, FocusRequest::keyboard().with_prevent_scroll(true));
                }
            }
            FieldRangeEndpoint::End => {
                if let Ok(guard) = self.trailing_trigger_id.try_peek()
                    && let Some(trigger_id) = guard.as_deref()
                {
                    self.host
                        .focus()
                        .focus_by_id(trigger_id, FocusRequest::keyboard().with_prevent_scroll(true));
                }
            }
        }
    }

    pub fn handle_part_prev_boundary(&self, kind: FieldRangeEndpoint) {
        if kind == FieldRangeEndpoint::End {
            let target = self
                .start_runtime
                .borrow()
                .as_ref()
                .and_then(|rt| rt.last_interactive_segment_id());
            if let Some(id) = target {
                self.host
                    .focus()
                    .focus_by_id(&id, FocusRequest::keyboard().with_prevent_scroll(true));
            }
        }
    }

    pub fn sync_validation_and_notify(&mut self) {
        let (range, min_val, max_val) = {
            let st = self.state.peek();
            (st.value(), st.def().min_value, st.def().max_value)
        };
        let (start_unavailable, end_unavailable) = if P::SUPPORTS_UNAVAILABLE {
            if let Some(cb) = self
                .is_date_unavailable
                .try_read()
                .ok()
                .and_then(|slot| *slot)
            {
                (
                    range
                        .start
                        .and_then(P::extract_calendar_date)
                        .is_some_and(|d| cb.call(d)),
                    range
                        .end
                        .and_then(P::extract_calendar_date)
                        .is_some_and(|d| cb.call(d)),
                )
            } else {
                (false, false)
            }
        } else {
            (false, false)
        };
        let is_unavailable = start_unavailable || end_unavailable;
        let custom_errors = if !is_unavailable && range.is_complete() {
            self.validate
                .try_read()
                .ok()
                .and_then(|slot| *slot)
                .and_then(|cb| cb.call(range))
        } else {
            None
        };

        let next_reason =
            P::validate_range(range, min_val, max_val, is_unavailable, custom_errors).err();
        let needs_state_update = {
            let st = self.state.peek();
            st.invalid_reason() != next_reason.as_ref()
                || st.unavailable_endpoints() != (start_unavailable, end_unavailable)
        };
        if needs_state_update {
            let mut st = self.state.write();
            st.set_unavailable_endpoints(start_unavailable, end_unavailable);
            st.set_local_invalid_reason(next_reason.clone());
        }
        let prev_reason = self.last_invalid_reason.peek().clone();
        let prev_value = *self.last_validated_value.peek();
        let reason_changed = next_reason != prev_reason;
        let value_changed = prev_value != Some(range);
        if reason_changed {
            self.last_invalid_reason.set(next_reason.clone());
        }
        if value_changed {
            self.last_validated_value.set(Some(range));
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

    fn notify_controlled_fallback<T: Clone + 'static>(
        next: T,
        ctx: ChangeContext,
        on_details: CopyValue<Option<EventHandler<ChangeEvent<T>>>>,
        on_legacy: CopyValue<Option<EventHandler<T>>>,
    ) -> bool {
        let event = ChangeEvent::new(next.clone(), ctx);
        if let Some(handler) = on_details.try_read().ok().and_then(|slot| *slot) {
            handler.call(event.clone());
        }
        if event.is_canceled() {
            return true;
        }
        if let Some(handler) = on_legacy.try_read().ok().and_then(|slot| *slot) {
            handler.call(next);
        }
        false
    }

    pub fn set_range_from_agent(
        &mut self,
        next: ChronoRange<P::Value>,
        ctx: ChangeContext,
    ) -> bool {
        let prev = self.state.peek().value();
        if prev == next {
            return false;
        }

        let start_controlled = self.value_ctl.is_controlled() || self.start_ctl.is_controlled();
        let end_controlled = self.value_ctl.is_controlled() || self.end_ctl.is_controlled();
        let any_controlled = start_controlled || end_controlled;

        if !any_controlled || self.value_ctl.is_controlled() {
            let outcome = self.value_ctl.set_with_context(next, ctx);
            if outcome.is_canceled() {
                cancel_current_agent_action();
                return true;
            }
        } else if Self::notify_controlled_fallback(
            next,
            ctx,
            self.on_value_change_details,
            self.on_value_change,
        ) {
            cancel_current_agent_action();
            return true;
        }

        if prev.start != next.start {
            if !start_controlled || self.start_ctl.is_controlled() {
                let _ = self.start_ctl.set_with_context(next.start, ctx);
            } else {
                let _ = Self::notify_controlled_fallback(
                    next.start,
                    ctx,
                    self.on_start_value_change_details,
                    self.on_start_value_change,
                );
            }
        }
        if prev.end != next.end {
            if !end_controlled || self.end_ctl.is_controlled() {
                let _ = self.end_ctl.set_with_context(next.end, ctx);
            } else {
                let _ = Self::notify_controlled_fallback(
                    next.end,
                    ctx,
                    self.on_end_value_change_details,
                    self.on_end_value_change,
                );
            }
        }

        if !any_controlled {
            self.state.write().set_value(next);
        }
        self.sync_validation_and_notify();
        false
    }

    pub fn update_part_value(&mut self, kind: FieldRangeEndpoint, next: Option<P::Value>) {
        let prev_range = self.state.peek().value();
        let prev_part = match kind {
            FieldRangeEndpoint::Start => prev_range.start,
            FieldRangeEndpoint::End => prev_range.end,
        };
        if prev_part == next {
            return;
        }

        let mut next_range = prev_range;
        match kind {
            FieldRangeEndpoint::Start => next_range.start = next,
            FieldRangeEndpoint::End => next_range.end = next,
        }

        let start_controlled = self.value_ctl.is_controlled() || self.start_ctl.is_controlled();
        let end_controlled = self.value_ctl.is_controlled() || self.end_ctl.is_controlled();
        let part_controlled = match kind {
            FieldRangeEndpoint::Start => start_controlled,
            FieldRangeEndpoint::End => end_controlled,
        };
        let ctx = current_change_context()
            .unwrap_or_else(|| ChangeContext::new(ChangeReason::Input, ChangeSource::Keyboard));

        if !part_controlled {
            let value_canceled = if !self.value_ctl.is_controlled() {
                self.value_ctl
                    .set_with_context(next_range, ctx)
                    .is_canceled()
            } else {
                Self::notify_controlled_fallback(
                    next_range,
                    ctx,
                    self.on_value_change_details,
                    self.on_value_change,
                )
            };
            if value_canceled {
                cancel_current_agent_action();
                return;
            }
            let part_outcome = match kind {
                FieldRangeEndpoint::Start => self.start_ctl.set_with_context(next, ctx),
                FieldRangeEndpoint::End => self.end_ctl.set_with_context(next, ctx),
            };
            if part_outcome.is_canceled() {
                cancel_current_agent_action();
                return;
            }
            self.state.write().set_part_value(kind, next);
        } else {
            let value_canceled = if self.value_ctl.is_controlled() {
                self.value_ctl
                    .set_with_context(next_range, ctx)
                    .is_canceled()
            } else {
                Self::notify_controlled_fallback(
                    next_range,
                    ctx,
                    self.on_value_change_details,
                    self.on_value_change,
                )
            };
            if value_canceled {
                cancel_current_agent_action();
                return;
            }
            match kind {
                FieldRangeEndpoint::Start => {
                    if self.start_ctl.is_controlled() {
                        let _ = self.start_ctl.set_with_context(next, ctx);
                    } else {
                        let _ = Self::notify_controlled_fallback(
                            next,
                            ctx,
                            self.on_start_value_change_details,
                            self.on_start_value_change,
                        );
                    }
                }
                FieldRangeEndpoint::End => {
                    if self.end_ctl.is_controlled() {
                        let _ = self.end_ctl.set_with_context(next, ctx);
                    } else {
                        let _ = Self::notify_controlled_fallback(
                            next,
                            ctx,
                            self.on_end_value_change_details,
                            self.on_end_value_change,
                        );
                    }
                }
            }
        }

        self.sync_validation_and_notify();
    }

    pub fn update_placeholder(&mut self, next: P::Value) {
        if *self.placeholder.peek() == next {
            return;
        }
        let ctx = current_change_context()
            .unwrap_or_else(|| ChangeContext::new(ChangeReason::Input, ChangeSource::Keyboard));
        let outcome = self.placeholder_ctl.set_with_context(next, ctx);
        if outcome.is_canceled() {
            cancel_current_agent_action();
            return;
        }
        if outcome.is_committed() {
            self.state.write().set_placeholder(next);
        }
    }

    pub fn reconcile_external_state(
        &mut self,
        external_value: Option<ChronoRange<P::Value>>,
        external_start: Option<Option<P::Value>>,
        external_end: Option<Option<P::Value>>,
        external_placeholder: Option<P::Value>,
        is_invalid_override: Option<bool>,
    ) {
        let mut target_val = external_value.unwrap_or_else(|| self.state.peek().value());
        if let Some(s) = external_start {
            target_val.start = s;
        }
        if let Some(e) = external_end {
            target_val.end = e;
        }
        if self.state.peek().value() != target_val {
            self.state.write().set_value(target_val);
            if *self.start_value.peek() != target_val.start {
                self.start_value.set(target_val.start);
            }
            if *self.end_value.peek() != target_val.end {
                self.end_value.set(target_val.end);
            }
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

/// Dioxus context wrapping [`RangeFieldRuntime`].
pub struct RangeFieldContext<P: RangeFieldPolicy + SegmentFieldUiPolicy>(pub RangeFieldRuntime<P>);

impl<P: RangeFieldPolicy + SegmentFieldUiPolicy> Clone for RangeFieldContext<P> {
    fn clone(&self) -> Self {
        Self(self.0.clone())
    }
}

impl<P: RangeFieldPolicy + SegmentFieldUiPolicy> PartialEq for RangeFieldContext<P> {
    fn eq(&self, other: &Self) -> bool {
        self.0 == other.0
    }
}

/// Consumes the nearest ancestor [`RangeFieldRuntime<P>`] context.
pub fn use_range_field_context<P: RangeFieldPolicy + SegmentFieldUiPolicy>() -> RangeFieldRuntime<P>
{
    use_context::<RangeFieldContext<P>>().0
}

/// Attempts to consume the nearest ancestor [`RangeFieldRuntime<P>`] context.
pub fn try_use_range_field_context<P: RangeFieldPolicy + SegmentFieldUiPolicy>()
-> Option<RangeFieldRuntime<P>> {
    try_consume_context::<RangeFieldContext<P>>().map(|ctx| ctx.0)
}

/// Reactive runtime for `DateRangeField`.
pub type DateRangeFieldRuntime = RangeFieldRuntime<DateFieldPolicy>;

/// Dioxus context wrapping [`DateRangeFieldRuntime`].
pub type DateRangeFieldContext = RangeFieldContext<DateFieldPolicy>;

/// Consumes the nearest ancestor [`DateRangeFieldRuntime`] context (panics if outside `DateRangeFieldRoot`).
pub fn use_date_range_field_context() -> DateRangeFieldRuntime {
    use_range_field_context::<DateFieldPolicy>()
}

/// Attempts to consume the nearest ancestor [`DateRangeFieldRuntime`] context.
pub fn try_use_date_range_field_context() -> Option<DateRangeFieldRuntime> {
    try_use_range_field_context::<DateFieldPolicy>()
}

/// Host-neutral initialization specification for [`use_range_field_runtime_with_host`].
pub struct RangeFieldRuntimeInit<P: RangeFieldPolicy + SegmentFieldUiPolicy> {
    pub id: Option<String>,
    pub value: Option<ChronoRange<P::Value>>,
    pub default_value: Option<ChronoRange<P::Value>>,
    pub on_value_change: Option<EventHandler<ChronoRange<P::Value>>>,
    #[allow(clippy::type_complexity)]
    pub on_value_change_details: Option<EventHandler<ChangeEvent<ChronoRange<P::Value>>>>,
    pub start_value: Option<Option<P::Value>>,
    pub on_start_value_change: Option<EventHandler<Option<P::Value>>>,
    #[allow(clippy::type_complexity)]
    pub on_start_value_change_details: Option<EventHandler<ChangeEvent<Option<P::Value>>>>,
    pub end_value: Option<Option<P::Value>>,
    pub on_end_value_change: Option<EventHandler<Option<P::Value>>>,
    #[allow(clippy::type_complexity)]
    pub on_end_value_change_details: Option<EventHandler<ChangeEvent<Option<P::Value>>>>,
    pub placeholder: Option<P::Value>,
    pub has_explicit_default_placeholder: bool,
    pub on_placeholder_change: Option<EventHandler<P::Value>>,
    pub on_placeholder_change_details: Option<EventHandler<ChangeEvent<P::Value>>>,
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
    pub validate: Option<Callback<ChronoRange<P::Value>, Option<Vec<String>>>>,
    pub on_invalid: Option<EventHandler<FieldInvalidEvent>>,
    pub error_message_id: Option<String>,
    pub dir: Option<Direction>,
    pub is_invalid_override: Option<bool>,
}

/// Initializes a [`RangeFieldRuntime<P>`], wires `FieldContext` inheritance & `aria-labelledby`,
/// `B5`-compliant reactive prop/validate effects, and provides [`RangeFieldContext<P>`].
pub fn use_range_field_runtime_with_host<P>(
    init: &RangeFieldRuntimeInit<P>,
    initial_placeholder: P::Value,
    host: HostHandle,
) -> RangeFieldRuntime<P>
where
    P: RangeFieldPolicy + SegmentFieldUiPolicy,
{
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
    let scope = use_hook(|| ScopeHandle::root(P::RANGE_SCOPE_PREFIX).child(stable_id.clone()));
    let rels = use_hook(|| RangeFieldRelationships::new(scope.clone()));

    let default_range = init.default_value.unwrap_or_default();
    let initial_start = init
        .start_value
        .unwrap_or_else(|| init.value.map_or(default_range.start, |v| v.start));
    let initial_end = init
        .end_value
        .unwrap_or_else(|| init.value.map_or(default_range.end, |v| v.end));
    let initial_value = ChronoRange {
        start: initial_start,
        end: initial_end,
    };

    let value_ctl = use_controllable_signal_config_with_host(
        ControllableConfig::new(init.value, initial_value)
            .with_explicit_default(init.default_value.is_some())
            .with_on_change(init.on_value_change)
            .with_on_change_details(init.on_value_change_details)
            .with_component(P::RANGE_COMPONENT_NAME)
            .with_prop("value"),
        host,
    );
    let start_ctl = use_controllable_signal_config_with_host(
        ControllableConfig::new(init.start_value, initial_start)
            .with_on_change(init.on_start_value_change)
            .with_on_change_details(init.on_start_value_change_details)
            .with_component(P::RANGE_COMPONENT_NAME)
            .with_prop("start_value"),
        host,
    );
    let end_ctl = use_controllable_signal_config_with_host(
        ControllableConfig::new(init.end_value, initial_end)
            .with_on_change(init.on_end_value_change)
            .with_on_change_details(init.on_end_value_change_details)
            .with_component(P::RANGE_COMPONENT_NAME)
            .with_prop("end_value"),
        host,
    );
    let placeholder_ctl = use_controllable_signal_config_with_host(
        ControllableConfig::new(init.placeholder, initial_placeholder)
            .with_explicit_default(init.has_explicit_default_placeholder)
            .with_on_change(init.on_placeholder_change)
            .with_on_change_details(init.on_placeholder_change_details)
            .with_component(P::RANGE_COMPONENT_NAME)
            .with_prop("placeholder"),
        host,
    );

    let mut start_value = start_ctl.signal();
    let mut end_value = end_ctl.signal();
    let placeholder = placeholder_ctl.signal();

    let def = RangeFieldDefinition::<P>::new()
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
        let mut st = RangeFieldState::<P>::new(def.clone(), initial_value, initial_placeholder);
        if let Some(inv) = effective_invalid_override {
            st.set_external_invalid(inv);
        }
        st
    });

    let root_dom_id = use_signal(|| rels.root_id().to_string());
    let custom_label_id = use_signal(|| None::<String>);
    let mut field_label_id = use_signal(|| field_labelledby.clone());
    sync_signal(&mut field_label_id, field_labelledby);
    let mounted_internal_labels = use_signal(Vec::<RegistrationToken>::new);
    let last_invalid_reason = use_signal(|| None);
    let last_validated_value = use_signal(|| None);
    let trailing_trigger_id = use_signal(|| None::<String>);

    let start_runtime = use_hook(|| Rc::new(RefCell::new(None)));
    let end_runtime = use_hook(|| Rc::new(RefCell::new(None)));

    // Freeze mount-time reset baseline (`use_hook`) from controlled-or-default.
    let default_value = use_hook(|| CopyValue::new(initial_value));

    let mut on_value_change = use_hook(|| CopyValue::new(init.on_value_change));
    on_value_change.set(init.on_value_change);
    let mut on_value_change_details = use_hook(|| CopyValue::new(init.on_value_change_details));
    on_value_change_details.set(init.on_value_change_details);

    let mut on_start_value_change = use_hook(|| CopyValue::new(init.on_start_value_change));
    on_start_value_change.set(init.on_start_value_change);
    let mut on_start_value_change_details =
        use_hook(|| CopyValue::new(init.on_start_value_change_details));
    on_start_value_change_details.set(init.on_start_value_change_details);

    let mut on_end_value_change = use_hook(|| CopyValue::new(init.on_end_value_change));
    on_end_value_change.set(init.on_end_value_change);
    let mut on_end_value_change_details =
        use_hook(|| CopyValue::new(init.on_end_value_change_details));
    on_end_value_change_details.set(init.on_end_value_change_details);

    let mut is_date_unavailable = use_hook(|| CopyValue::new(init.is_date_unavailable));
    is_date_unavailable.set(init.is_date_unavailable);

    let mut validate = use_hook(|| CopyValue::new(init.validate));
    validate.set(init.validate);

    let mut on_invalid = use_hook(|| CopyValue::new(init.on_invalid));
    on_invalid.set(init.on_invalid);

    let parent_focus_in = use_hook(|| CopyValue::new(None::<EventHandler<FocusEvent>>));
    let parent_focus_out = use_hook(|| CopyValue::new(None::<EventHandler<FocusEvent>>));

    let mut runtime = RangeFieldRuntime::<P> {
        state,
        rels,
        root_dom_id,
        start_value,
        end_value,
        placeholder,
        custom_label_id,
        field_label_id,
        mounted_internal_labels,
        last_invalid_reason,
        last_validated_value,
        trailing_trigger_id,
        start_runtime,
        end_runtime,
        default_value,
        value_ctl,
        start_ctl,
        end_ctl,
        placeholder_ctl,
        on_value_change,
        on_value_change_details,
        on_start_value_change,
        on_start_value_change_details,
        on_end_value_change,
        on_end_value_change_details,
        is_date_unavailable,
        validate,
        on_invalid,
        parent_focus_in,
        parent_focus_out,
        host,
    };

    // Synchronous render-time reconciliation for external controlled props & invalid override.
    {
        let mut target_val = init.value.unwrap_or_else(|| runtime.state.peek().value());
        if let Some(s) = init.start_value {
            target_val.start = s;
        }
        if let Some(e) = init.end_value {
            target_val.end = e;
        }
        if runtime.state.peek().value() != target_val {
            runtime.state.write().set_value(target_val);
        }
        if !start_ctl.is_controlled() && *start_value.peek() != target_val.start {
            sync_signal(&mut start_value, target_val.start);
        }
        if !end_ctl.is_controlled() && *end_value.peek() != target_val.end {
            sync_signal(&mut end_value, target_val.end);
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
        (&def, &init.is_date_unavailable, &init.validate),
        {
            let mut rt = runtime.clone();
            move |(next_def, _next_unavailable, _next_validate)| {
                let _ = *predicate_rev.read();
                if *rt.state.peek().def() != next_def {
                    rt.state.write().sync_definition(next_def);
                }
                rt.sync_validation_and_notify();
            }
        },
    ));

    let eff_inv_bool = effective_invalid_override.unwrap_or(false);
    use_effect(use_reactive(
        (
            &init.value,
            &init.start_value,
            &init.end_value,
            &init.placeholder,
            &eff_inv_bool,
        ),
        {
            let mut rt = runtime.clone();
            move |(ext_val, ext_start, ext_end, ext_ph, inv_override)| {
                rt.reconcile_external_state(
                    ext_val,
                    ext_start,
                    ext_end,
                    ext_ph,
                    Some(inv_override),
                );
            }
        },
    ));

    use_context_provider(|| RangeFieldContext::<P>(runtime.clone()));
    runtime
}

/// Registers an internal label mount token and optional custom label ID on a [`RangeFieldRuntime<P>`],
/// with equality-guarded drop cleanup preventing keyed-swap clobber.
pub fn use_range_field_label_registration<P>(
    runtime: &mut RangeFieldRuntime<P>,
    custom_id: &Option<String>,
) where
    P: RangeFieldPolicy + SegmentFieldUiPolicy,
{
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
