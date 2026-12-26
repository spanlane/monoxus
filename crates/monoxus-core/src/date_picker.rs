use std::{
    borrow::Cow,
    ops::{Deref, DerefMut},
};

use dioxus::prelude::*;
use ui_sdk::{
    calendar::relationships::CalendarRelationships,
    date_field::state::default_date_field_placeholder,
    date_picker::{
        DatePickerDefinition, DatePickerPolicy, DatePickerRelationships, DatePickerState,
        PickerPolicy, PickerRelationships, PickerState,
    },
    foundation::date_time::{
        CalendarConfig, CalendarDate, CalendarLocale, DateValue, Granularity, MonthFormat, Weekday,
        WeekdayFormat, YearFormat, build_visible_months, resolve_tabbable_date,
    },
    kernel::{ChangeContext, ChangeEvent, ChangeReason, ChangeSource},
};

use crate::{
    calendar::{
        CalendarBaseRuntime, CalendarTodayContext, initial_deterministic_today,
        use_today_context, use_unpinned_date_placeholder_hydration,
    },
    field::try_use_field_context,
    foundation::{
        agent_dispatch::{cancel_current_agent_action, current_change_context},
        config::use_locale_context,
        shared::{Direction, ScopeHandle, use_direction_context, use_stable_id},
        state::{
            ControllableConfig, ControllableSignal, sync_signal,
            use_controllable_signal_config_with_host,
        },
    },
    host::HostHandle,
};

/// Shared calendar configuration forwarded from `DatePickerRoot` to `DatePickerCalendar`.
#[derive(Clone, Debug, PartialEq)]
pub struct DatePickerCalendarConfig {
    pub config: CalendarConfig,
    pub initial_focus: bool,
    pub today: Option<CalendarDate>,
}

impl Deref for DatePickerCalendarConfig {
    type Target = CalendarConfig;

    #[inline]
    fn deref(&self) -> &Self::Target {
        &self.config
    }
}

/// Zero-overhead policy-parameterized runtime core shared by `DatePicker` and `DateRangePicker`.
pub struct PickerRuntimeCore<P: PickerPolicy> {
    pub state: Signal<PickerState<P>>,
    pub rels: PickerRelationships<P>,
    pub value: Signal<P::Value>,
    pub calendar_value: Signal<P::CalendarValue>,
    pub placeholder: Signal<DateValue>,
    pub calendar_placeholder: Signal<CalendarDate>,
    pub open: Signal<bool>,
    pub trigger_dom_id: Signal<Option<String>>,
    pub content_dom_id: Signal<Option<String>>,
    pub calendar_dom_id: CopyValue<Option<String>>,
    pub calendar_base: CopyValue<Option<(String, CalendarBaseRuntime)>>,
    pub value_ctl: ControllableSignal<P::Value>,
    pub placeholder_ctl: ControllableSignal<DateValue>,
    pub open_ctl: ControllableSignal<bool>,
    pub on_composite_focus_in: CopyValue<Option<EventHandler<FocusEvent>>>,
    pub on_composite_focus_out: CopyValue<Option<EventHandler<FocusEvent>>>,
    pub is_date_disabled: Signal<Option<Callback<CalendarDate, bool>>>,
    pub is_date_unavailable: Signal<Option<Callback<CalendarDate, bool>>>,
    pub predicate_rev: Signal<u64>,
}

impl<P: PickerPolicy> Clone for PickerRuntimeCore<P> {
    fn clone(&self) -> Self {
        Self {
            state: self.state,
            rels: self.rels.clone(),
            value: self.value,
            calendar_value: self.calendar_value,
            placeholder: self.placeholder,
            calendar_placeholder: self.calendar_placeholder,
            open: self.open,
            trigger_dom_id: self.trigger_dom_id,
            content_dom_id: self.content_dom_id,
            calendar_dom_id: self.calendar_dom_id,
            calendar_base: self.calendar_base,
            value_ctl: self.value_ctl,
            placeholder_ctl: self.placeholder_ctl,
            open_ctl: self.open_ctl,
            on_composite_focus_in: self.on_composite_focus_in,
            on_composite_focus_out: self.on_composite_focus_out,
            is_date_disabled: self.is_date_disabled,
            is_date_unavailable: self.is_date_unavailable,
            predicate_rev: self.predicate_rev,
        }
    }
}

impl<P: PickerPolicy> PartialEq for PickerRuntimeCore<P> {
    fn eq(&self, other: &Self) -> bool {
        self.rels == other.rels && self.state == other.state
    }
}

impl<P: PickerPolicy> PickerRuntimeCore<P> {
    pub fn snapshot(&self) -> P::Snapshot {
        self.state.read().snapshot()
    }

    pub fn register_trigger_dom_id(&self, id: String) {
        let mut sig = self.trigger_dom_id;
        sync_signal(&mut sig, Some(id));
    }

    pub fn current_trigger_dom_id(&self) -> String {
        self.trigger_dom_id
            .try_read()
            .ok()
            .and_then(|g| g.clone())
            .unwrap_or_else(|| {
                ScopeHandle::root("popover")
                    .child(self.rels.popover_scope().token())
                    .qualify("trigger")
            })
    }

    pub fn register_content_dom_id(&self, id: String) {
        let mut sig = self.content_dom_id;
        sync_signal(&mut sig, Some(id));
    }

    pub fn current_content_dom_id(&self) -> String {
        self.content_dom_id
            .try_read()
            .ok()
            .and_then(|g| g.clone())
            .unwrap_or_else(|| {
                ScopeHandle::root("popover")
                    .child(self.rels.popover_scope().token())
                    .qualify("content")
            })
    }

    pub fn register_calendar_dom_id(&self, id: String) {
        let mut slot = self.calendar_dom_id;
        if slot
            .try_read()
            .is_ok_and(|cur| cur.as_deref() != Some(id.as_str()))
            && let Ok(mut w) = slot.try_write()
        {
            *w = Some(id);
        }
    }

    pub fn unregister_calendar_dom_id(&self, expected: &str) {
        let mut slot = self.calendar_dom_id;
        if slot
            .try_read()
            .is_ok_and(|cur| cur.as_deref() == Some(expected))
            && let Ok(mut w) = slot.try_write()
        {
            *w = None;
        }
    }

    pub fn register_calendar_base(&self, cal_id: String, base: CalendarBaseRuntime) {
        let mut slot = self.calendar_base;
        if let Ok(mut w) = slot.try_write() {
            *w = Some((cal_id, base));
        }
    }

    pub fn unregister_calendar_base(&self, expected_cal_id: &str) {
        let mut slot = self.calendar_base;
        if slot
            .try_read()
            .is_ok_and(|cur| cur.as_ref().is_some_and(|(id, _)| id == expected_cal_id))
            && let Ok(mut w) = slot.try_write()
        {
            *w = None;
        }
    }

    /// Resolves the active tabbable calendar day DOM ID for open-focus targeting, preferring a
    /// mounted synchronized `CalendarBaseRuntime::active_focused_day_id()` and falling back to
    /// deterministic `CalendarRelationships::day_id` computation on frame 0 before the child
    /// calendar mounts.
    pub fn resolve_open_focus_day_id_for_scope(
        &self,
        calendar_scope_root: &'static str,
        cfg: &CalendarConfig,
    ) -> Option<String> {
        if cfg.disabled {
            return None;
        }
        let ph = *self.calendar_placeholder.try_peek().ok()?;
        if let Some((_, base)) = self.calendar_base.try_read().ok().and_then(|g| g.clone())
            && base.placeholder.try_peek().is_ok_and(|bph| *bph == ph)
            && base.config.try_peek().is_ok_and(|bcfg| *bcfg == *cfg)
            && let Some(id) = base.active_focused_day_id()
        {
            return Some(id);
        }

        let months = build_visible_months(
            ph,
            cfg.number_of_months,
            cfg.effective_week_starts_on(),
            cfg.fixed_weeks,
        );
        let is_disabled_cb = self.is_date_disabled.try_peek().ok().and_then(|s| *s);
        let target_date = resolve_tabbable_date(ph, &months, |d| {
            let custom = is_disabled_cb.is_some_and(|cb| cb.call(d));
            cfg.is_date_disabled_with(d, custom)
        });
        let month_idx = months
            .iter()
            .position(|m| m.value.is_same_month(target_date))
            .unwrap_or(0);
        let cal_token = self
            .calendar_dom_id
            .try_read()
            .ok()
            .and_then(|g| g.clone())
            .unwrap_or_else(|| self.rels.calendar_scope().token());
        let cal_rels =
            CalendarRelationships::new(ScopeHandle::root(calendar_scope_root).child(cal_token));
        Some(cal_rels.day_id(month_idx, target_date))
    }

    pub fn set_composite_focus_handlers(
        &self,
        focus_in: Option<EventHandler<FocusEvent>>,
        focus_out: Option<EventHandler<FocusEvent>>,
    ) {
        let mut fi = self.on_composite_focus_in;
        fi.set(focus_in);
        let mut fo = self.on_composite_focus_out;
        fo.set(focus_out);
    }

    pub fn notify_composite_focus_in(&self, evt: FocusEvent) {
        if let Some(cb) = self.on_composite_focus_in.try_read().ok().and_then(|s| *s) {
            cb.call(evt);
        }
    }

    pub fn notify_composite_focus_out(&self, evt: FocusEvent) {
        if let Some(cb) = self.on_composite_focus_out.try_read().ok().and_then(|s| *s) {
            cb.call(evt);
        }
    }

    pub fn sync_signals_from_state(&mut self) {
        let (val, cal_val, ph, cal_ph, open) = {
            let st = self.state.peek();
            (
                st.value(),
                st.calendar_value(),
                st.placeholder(),
                st.calendar_placeholder(),
                st.is_open(),
            )
        };
        if *self.value.peek() != val {
            self.value.set(val);
        }
        if *self.calendar_value.peek() != cal_val {
            self.calendar_value.set(cal_val);
        }
        if *self.placeholder.peek() != ph {
            self.placeholder.set(ph);
        }
        if *self.calendar_placeholder.peek() != cal_ph {
            self.calendar_placeholder.set(cal_ph);
        }
        if *self.open.peek() != open {
            self.open.set(open);
        }
    }

    pub fn set_open(&mut self, next: bool) {
        let ctx = current_change_context()
            .unwrap_or_else(|| ChangeContext::new(ChangeReason::ValueChange, ChangeSource::Mouse));
        let _ = self.set_open_with_context(next, ctx);
    }

    pub fn set_open_with_context(&mut self, next: bool, ctx: ChangeContext) -> bool {
        let prev = self.state.peek().is_open();
        let mut candidate = self.state.peek().clone();
        let effective = candidate.set_open(next);
        if effective == prev {
            return false;
        }
        let outcome = self.open_ctl.set_with_context(effective, ctx);
        if outcome.is_canceled() {
            cancel_current_agent_action();
            return true;
        }
        if outcome.is_committed() {
            self.state.write().set_open(effective);
            self.sync_signals_from_state();
        }
        false
    }

    pub fn handle_popover_open_change(&mut self, next: bool) {
        self.set_open(next);
    }

    /// Forwards a `PopoverRoot` `ChangeEvent<bool>` while preserving `ChangeContext`,
    /// `cancel()`, and `allow_propagation()` flags across the picker's `open_ctl`, and
    /// canceling any active agent dispatch action when `outcome.is_canceled()`.
    pub fn handle_popover_open_change_event(&mut self, event: &ChangeEvent<bool>) {
        let next = *event.value();
        let prev = self.state.peek().is_open();
        let mut candidate = self.state.peek().clone();
        let effective = candidate.set_open(next);
        if effective == prev {
            if next != effective {
                event.cancel();
            }
            return;
        }
        let outcome = self.open_ctl.set_with_event(effective, event);
        if outcome.is_canceled() {
            cancel_current_agent_action();
            return;
        }
        if outcome.is_committed() {
            self.state.write().set_open(effective);
            self.sync_signals_from_state();
        }
    }

    pub fn handle_field_placeholder_change(&mut self, next: DateValue) {
        if self.state.peek().placeholder() == next {
            return;
        }
        let ctx = current_change_context()
            .unwrap_or_else(|| ChangeContext::new(ChangeReason::ValueChange, ChangeSource::Mouse));
        let outcome = self.placeholder_ctl.set_with_context(next, ctx);
        if outcome.is_canceled() {
            cancel_current_agent_action();
            return;
        }
        if outcome.is_committed() {
            self.state.write().set_placeholder(next);
            self.sync_signals_from_state();
        }
    }

    pub fn handle_calendar_placeholder_change(&mut self, next_date: CalendarDate) {
        let prev_ph = self.state.peek().placeholder();
        let mut candidate = self.state.peek().clone();
        let next_ph = candidate.set_calendar_placeholder(next_date);
        if next_ph == prev_ph {
            return;
        }
        let ctx = current_change_context()
            .unwrap_or_else(|| ChangeContext::new(ChangeReason::ValueChange, ChangeSource::Mouse));
        let outcome = self.placeholder_ctl.set_with_context(next_ph, ctx);
        if outcome.is_canceled() {
            cancel_current_agent_action();
            return;
        }
        if outcome.is_committed() {
            self.state.write().set_placeholder(next_ph);
            self.sync_signals_from_state();
        }
    }
}

/// Reactive runtime coordinating `DateField`, `Popover`, and `Calendar` for `DatePicker`.
#[derive(Clone)]
pub struct DatePickerRuntime {
    pub core: PickerRuntimeCore<DatePickerPolicy>,
    pub calendar_config: Signal<DatePickerCalendarConfig>,
}

impl Deref for DatePickerRuntime {
    type Target = PickerRuntimeCore<DatePickerPolicy>;

    #[inline]
    fn deref(&self) -> &Self::Target {
        &self.core
    }
}

impl DerefMut for DatePickerRuntime {
    #[inline]
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.core
    }
}

impl PartialEq for DatePickerRuntime {
    fn eq(&self, other: &Self) -> bool {
        self.core == other.core
    }
}

impl DatePickerRuntime {
    pub fn resolve_open_focus_day_id(&self) -> Option<String> {
        let cfg = self.calendar_config.try_peek().ok()?.config.clone();
        self.core
            .resolve_open_focus_day_id_for_scope("calendar", &cfg)
    }

    pub fn handle_field_value_change(&mut self, next: Option<DateValue>) {
        let ctx = current_change_context()
            .unwrap_or_else(|| ChangeContext::new(ChangeReason::ValueChange, ChangeSource::Mouse));
        let _ = self.handle_field_value_change_with_context(next, ctx);
    }

    pub fn handle_field_value_change_with_context(
        &mut self,
        next: Option<DateValue>,
        ctx: ChangeContext,
    ) -> bool {
        let (prev_val, prev_ph) = {
            let st = self.state.peek();
            (st.value(), st.placeholder())
        };
        if prev_val == next {
            return false;
        }

        let outcome = self.value_ctl.set_with_context(next, ctx);
        if outcome.is_canceled() {
            cancel_current_agent_action();
            return true;
        }
        if outcome.is_committed() {
            self.state.write().set_field_value(next);
            let next_ph = self.state.peek().placeholder();
            if next_ph != prev_ph {
                let ph_outcome = self.placeholder_ctl.set_with_context(next_ph, ctx);
                if !ph_outcome.is_committed() {
                    self.state.write().set_placeholder(prev_ph);
                }
            }
            self.sync_signals_from_state();
        }
        false
    }

    pub fn handle_calendar_value_change(&mut self, next: Option<CalendarDate>) {
        let (prev_val, prev_ph) = {
            let st = self.state.peek();
            (st.value(), st.placeholder())
        };

        let mut candidate = self.state.peek().clone();
        let outcome = candidate.apply_calendar_value(next);
        let ctx = current_change_context()
            .unwrap_or_else(|| ChangeContext::new(ChangeReason::ValueChange, ChangeSource::Mouse));

        if outcome.next_value != prev_val {
            let val_outcome = self.value_ctl.set_with_context(outcome.next_value, ctx);
            if val_outcome.is_canceled() {
                cancel_current_agent_action();
                return;
            }
            if val_outcome.is_committed() {
                self.state.write().set_field_value(outcome.next_value);
            }
        }
        if outcome.next_placeholder != prev_ph && !self.value_ctl.is_controlled() {
            let ph_outcome = self
                .placeholder_ctl
                .set_with_context(outcome.next_placeholder, ctx);
            if ph_outcome.is_committed() {
                self.state.write().set_placeholder(outcome.next_placeholder);
            } else {
                self.state.write().set_placeholder(prev_ph);
            }
        } else if self.placeholder_ctl.is_controlled() && self.state.peek().placeholder() != prev_ph
        {
            self.state.write().set_placeholder(prev_ph);
        }

        self.sync_signals_from_state();
    }

    pub fn handle_calendar_date_select(&mut self, selected: CalendarDate) {
        let (prev_val, prev_ph, prev_open) = {
            let st = self.state.peek();
            (st.value(), st.placeholder(), st.is_open())
        };

        let mut candidate = self.state.peek().clone();
        let outcome = candidate.commit_calendar_date_select(selected);
        let next_open = candidate.is_open();
        let ctx = current_change_context()
            .unwrap_or_else(|| ChangeContext::new(ChangeReason::ValueChange, ChangeSource::Mouse));

        if outcome.next_value != prev_val {
            let val_outcome = self.value_ctl.set_with_context(outcome.next_value, ctx);
            if val_outcome.is_canceled() {
                cancel_current_agent_action();
                return;
            }
            if val_outcome.is_committed() {
                self.state.write().set_field_value(outcome.next_value);
            }
        }
        if outcome.next_placeholder != prev_ph && !self.value_ctl.is_controlled() {
            let ph_outcome = self
                .placeholder_ctl
                .set_with_context(outcome.next_placeholder, ctx);
            if ph_outcome.is_committed() {
                self.state.write().set_placeholder(outcome.next_placeholder);
            } else {
                self.state.write().set_placeholder(prev_ph);
            }
        } else if self.placeholder_ctl.is_controlled() && self.state.peek().placeholder() != prev_ph
        {
            self.state.write().set_placeholder(prev_ph);
        }
        if next_open != prev_open {
            let open_outcome = self.open_ctl.set_with_context(next_open, ctx);
            if open_outcome.is_committed() {
                self.state.write().set_open(next_open);
            }
        }

        self.sync_signals_from_state();
    }

    pub fn reconcile_external_state(
        &mut self,
        external_value: Option<Option<DateValue>>,
        external_placeholder: Option<DateValue>,
        external_open: Option<bool>,
    ) {
        if let Some(val) = external_value
            && self.state.peek().value() != val
        {
            self.state.write().set_field_value(val);
        }
        if let Some(ph) = external_placeholder
            && self.state.peek().placeholder() != ph
        {
            self.state.write().set_placeholder(ph);
        }
        if let Some(open) = external_open
            && self.state.peek().is_open() != open
        {
            self.state.write().set_open(open);
        }
        self.sync_signals_from_state();
    }
}

/// Dioxus context wrapping [`DatePickerRuntime`].
#[derive(Clone, PartialEq)]
pub struct DatePickerContext(pub DatePickerRuntime);

/// Consumes the nearest ancestor [`DatePickerRuntime`] context (panics if outside `DatePickerRoot`).
pub fn use_date_picker_context() -> DatePickerRuntime {
    use_context::<DatePickerContext>().0
}

/// Attempts to consume the nearest ancestor [`DatePickerRuntime`] context.
pub fn try_use_date_picker_context() -> Option<DatePickerRuntime> {
    try_consume_context::<DatePickerContext>().map(|ctx| ctx.0)
}

/// Host-neutral initialization specification for [`use_date_picker_runtime_with_host`].
pub struct DatePickerRuntimeInit {
    pub id: Option<String>,
    pub value: Option<Option<DateValue>>,
    pub default_value: Option<DateValue>,
    pub on_value_change: Option<EventHandler<Option<DateValue>>>,
    pub on_value_change_details: Option<EventHandler<ChangeEvent<Option<DateValue>>>>,
    pub placeholder: Option<DateValue>,
    pub default_placeholder: Option<DateValue>,
    pub on_placeholder_change: Option<EventHandler<DateValue>>,
    pub on_placeholder_change_details: Option<EventHandler<ChangeEvent<DateValue>>>,
    pub open: Option<bool>,
    pub default_open: bool,
    pub on_open_change: Option<EventHandler<bool>>,
    pub on_open_change_details: Option<EventHandler<ChangeEvent<bool>>>,
    pub close_on_date_select: bool,
    pub granularity: Option<Granularity>,
    pub min_value: Option<DateValue>,
    pub max_value: Option<DateValue>,
    pub disabled: bool,
    pub read_only: bool,
    pub required: bool,
    pub prevent_deselect: bool,
    pub paged_navigation: bool,
    pub fixed_weeks: bool,
    pub number_of_months: usize,
    pub week_starts_on: Option<Weekday>,
    pub weekday_format: WeekdayFormat,
    pub month_format: MonthFormat,
    pub year_format: YearFormat,
    pub locale: Option<CalendarLocale>,
    pub calendar_label: String,
    pub dir: Option<Direction>,
    pub disable_days_outside_month: bool,
    pub initial_focus: bool,
    pub today: Option<CalendarDate>,
    pub is_date_disabled: Option<Callback<CalendarDate, bool>>,
    pub is_date_unavailable: Option<Callback<CalendarDate, bool>>,
}

/// Resolved host-neutral setup returned by [`use_date_picker_runtime_with_host`].
pub struct DatePickerRuntimeSetup {
    pub runtime: DatePickerRuntime,
    pub effective_disabled: bool,
    pub effective_read_only: bool,
    pub effective_required: bool,
    pub effective_invalid_override: Option<bool>,
    pub resolved_dir: Direction,
    pub resolved_locale: CalendarLocale,
    pub initial_placeholder: DateValue,
    pub has_unavailable_pred: bool,
    pub pinned_today: Option<CalendarDate>,
}

/// Initializes a [`DatePickerRuntime`] with `FieldContext` inheritance, `CalendarTodayContext`
/// read + re-provision, deterministic frame-0 placeholder seeding + post-hydration
/// `host.clock().local_today_ymd()` synchronization (`ah:01M8KSFY`), controllable signals,
/// predicate revision tracking, prop sync effects, and [`DatePickerContext`] provision.
pub fn use_date_picker_runtime_with_host(
    init: DatePickerRuntimeInit,
    host: HostHandle,
) -> DatePickerRuntimeSetup {
    let field_ctx = try_use_field_context();
    let effective_disabled = init.disabled || field_ctx.is_some_and(|f| f.is_disabled());
    let effective_read_only = init.read_only || field_ctx.is_some_and(|f| f.is_read_only());
    let effective_required = init.required || field_ctx.is_some_and(|f| f.is_required());
    let effective_invalid_override = field_ctx.map(|f| f.is_invalid());

    let resolved_dir = use_direction_context(init.dir);
    let resolved_locale = use_locale_context(init.locale);
    let stable_id = use_stable_id(init.id.map(Cow::Owned)).into_owned();
    let scope = use_hook(|| ScopeHandle::root("date-picker").child(stable_id.clone()));
    let rels = use_hook(|| DatePickerRelationships::new(scope.clone()));

    let pinned_today = use_today_context(init.today);
    let mut today_ctx_sig = use_signal(|| pinned_today);
    sync_signal(&mut today_ctx_sig, pinned_today);
    use_context_provider(|| CalendarTodayContext(today_ctx_sig));
    let seed_today = initial_deterministic_today(pinned_today);

    let value_ctl = use_controllable_signal_config_with_host(
        ControllableConfig::new(init.value, init.default_value)
            .with_explicit_default(init.default_value.is_some())
            .with_on_change(init.on_value_change)
            .with_on_change_details(init.on_value_change_details)
            .with_component("DatePickerRoot")
            .with_prop("value"),
        host,
    );
    let initial_value = value_ctl.peek();
    let has_explicit_default_placeholder = init.default_placeholder.is_some();
    let placeholder_was_unpinned = use_hook(|| {
        init.placeholder.is_none() && init.default_placeholder.is_none() && initial_value.is_none()
    });
    let initial_placeholder = init
        .placeholder
        .or(init.default_placeholder)
        .unwrap_or_else(|| {
            default_date_field_placeholder(
                initial_value,
                init.granularity,
                init.min_value,
                init.max_value,
                seed_today,
            )
        });
    let placeholder_ctl = use_controllable_signal_config_with_host(
        ControllableConfig::new(init.placeholder, initial_placeholder)
            .with_explicit_default(has_explicit_default_placeholder)
            .with_on_change(init.on_placeholder_change)
            .with_on_change_details(init.on_placeholder_change_details)
            .with_component("DatePickerRoot")
            .with_prop("placeholder"),
        host,
    );
    let open_ctl = use_controllable_signal_config_with_host(
        ControllableConfig::new(init.open, init.default_open)
            .with_explicit_default(init.default_open)
            .with_on_change(init.on_open_change)
            .with_on_change_details(init.on_open_change_details)
            .with_component("DatePickerRoot")
            .with_prop("open"),
        host,
    );
    let initial_open = open_ctl.peek();

    let def = DatePickerDefinition::new()
        .with_close_on_date_select(init.close_on_date_select)
        .with_disabled(effective_disabled)
        .with_read_only(effective_read_only)
        .with_required(effective_required)
        .with_dir(resolved_dir);

    let state = use_signal(|| {
        DatePickerState::new(
            def.clone(),
            initial_value,
            initial_placeholder,
            initial_open,
        )
    });
    let value_sig = use_signal(|| initial_value);
    let calendar_value_sig = use_signal(|| initial_value.map(|v| v.date()));
    let placeholder_sig = use_signal(|| initial_placeholder);
    let calendar_placeholder_sig = use_signal(|| initial_placeholder.date());
    let open_sig = use_signal(|| {
        if effective_disabled {
            false
        } else {
            initial_open
        }
    });
    let trigger_dom_id = use_signal(|| None::<String>);
    let content_dom_id = use_signal(|| None::<String>);
    let calendar_dom_id = use_hook(|| CopyValue::new(None::<String>));
    let calendar_base = use_hook(|| CopyValue::new(None));

    let next_cal_cfg = DatePickerCalendarConfig {
        config: CalendarConfig::new()
            .with_min_value(init.min_value.map(|v| v.date()))
            .with_max_value(init.max_value.map(|v| v.date()))
            .with_disabled(effective_disabled)
            .with_read_only(effective_read_only)
            .with_prevent_deselect(init.prevent_deselect)
            .with_paged_navigation(init.paged_navigation)
            .with_fixed_weeks(init.fixed_weeks)
            .with_number_of_months(init.number_of_months)
            .with_week_starts_on(init.week_starts_on)
            .with_weekday_format(init.weekday_format)
            .with_month_format(init.month_format)
            .with_year_format(init.year_format)
            .with_locale(resolved_locale.clone())
            .with_calendar_label(init.calendar_label)
            .with_direction(resolved_dir)
            .with_disable_days_outside_month(init.disable_days_outside_month),
        initial_focus: init.initial_focus,
        today: pinned_today,
    };
    let calendar_config = use_signal(|| next_cal_cfg.clone());

    let on_composite_focus_in = use_hook(|| CopyValue::new(None::<EventHandler<FocusEvent>>));
    let on_composite_focus_out = use_hook(|| CopyValue::new(None::<EventHandler<FocusEvent>>));

    let mut is_date_disabled = use_signal(|| init.is_date_disabled);
    let mut is_date_unavailable = use_signal(|| init.is_date_unavailable);
    let mut predicate_rev = use_signal(|| 0_u64);
    let has_unavailable_pred =
        init.is_date_disabled.is_some() || init.is_date_unavailable.is_some();
    let mut pred_initialized = use_hook(|| CopyValue::new(false));
    let mut prev_had_pred = use_hook(|| CopyValue::new(has_unavailable_pred));
    if pred_initialized.try_read().is_ok_and(|initialized| *initialized) {
        sync_signal(&mut is_date_disabled, init.is_date_disabled);
        sync_signal(&mut is_date_unavailable, init.is_date_unavailable);
        let had_pred = prev_had_pred.try_read().is_ok_and(|had| *had);
        prev_had_pred.set(has_unavailable_pred);
        if has_unavailable_pred || had_pred {
            let next_rev = predicate_rev.try_peek().ok().map(|cur| cur.wrapping_add(1));
            if let Some(next_rev) = next_rev {
                sync_signal(&mut predicate_rev, next_rev);
            }
        }
    } else {
        pred_initialized.set(true);
    }

    let mut runtime = DatePickerRuntime {
        core: PickerRuntimeCore {
            state,
            rels,
            value: value_sig,
            calendar_value: calendar_value_sig,
            placeholder: placeholder_sig,
            calendar_placeholder: calendar_placeholder_sig,
            open: open_sig,
            trigger_dom_id,
            content_dom_id,
            calendar_dom_id,
            calendar_base,
            value_ctl,
            placeholder_ctl,
            open_ctl,
            on_composite_focus_in,
            on_composite_focus_out,
            is_date_disabled,
            is_date_unavailable,
            predicate_rev,
        },
        calendar_config,
    };

    // Synchronous render-time reconciliation for external controlled props.
    runtime.reconcile_external_state(init.value, init.placeholder, init.open);

    {
        let mut rt = runtime.clone();
        let granularity = init.granularity;
        let min_value = init.min_value;
        let max_value = init.max_value;
        use_unpinned_date_placeholder_hydration(
            host,
            pinned_today,
            placeholder_was_unpinned,
            move |resolved_today| {
                if !rt.placeholder_ctl.is_controlled()
                    && rt.state.peek().value().is_none()
                    && rt.state.peek().placeholder() == initial_placeholder
                {
                    let next_ph = default_date_field_placeholder(
                        None,
                        granularity,
                        min_value,
                        max_value,
                        resolved_today,
                    );
                    let mut ph_sig = rt.placeholder_ctl.signal();
                    sync_signal(&mut ph_sig, next_ph);
                    sync_signal(&mut rt.placeholder, next_ph);
                    sync_signal(&mut rt.calendar_placeholder, next_ph.date());
                    rt.state.write().set_placeholder(next_ph);
                }
            },
        );
    }

    use_effect(use_reactive(
        (
            &def,
            &next_cal_cfg,
            &init.is_date_disabled,
            &init.is_date_unavailable,
        ),
        {
            let mut rt = runtime.clone();
            move |(next_def, next_cfg, next_disabled, next_unavailable)| {
                if *rt.calendar_config.peek() != next_cfg {
                    rt.calendar_config.set(next_cfg);
                }
                if *rt.is_date_disabled.peek() != next_disabled {
                    rt.is_date_disabled.set(next_disabled);
                }
                if *rt.is_date_unavailable.peek() != next_unavailable {
                    rt.is_date_unavailable.set(next_unavailable);
                }
                if *rt.state.peek().def() != next_def {
                    rt.state.write().sync_definition(next_def);
                    rt.reconcile_external_state(None, None, None);
                }
            }
        },
    ));

    use_effect(use_reactive(
        (&init.value, &init.placeholder, &init.open),
        {
            let mut rt = runtime.clone();
            move |(ext_val, ext_ph, ext_open)| {
                rt.reconcile_external_state(ext_val, ext_ph, ext_open);
            }
        },
    ));

    use_context_provider(|| DatePickerContext(runtime.clone()));

    DatePickerRuntimeSetup {
        runtime,
        effective_disabled,
        effective_read_only,
        effective_required,
        effective_invalid_override,
        resolved_dir,
        resolved_locale,
        initial_placeholder,
        has_unavailable_pred,
        pinned_today,
    }
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;
    use std::rc::Rc;

    use dioxus::prelude::*;
    use ui_sdk::foundation::date_time::{
        CalendarDate, DateValue, MonthFormat, WeekdayFormat, YearFormat,
    };
    use ui_sdk::kernel::{ChangeContext, ChangeEvent, ChangeReason, ChangeSource};

    use crate::{
        calendar::{DETERMINISTIC_FALLBACK_TODAY, use_today_context},
        foundation::agent_dispatch::{
            enter_agent_dispatch_scope, is_current_agent_action_canceled,
        },
        host::{
            AnnounceHost, ClockHost, FocusHost, FocusRequest, HostHandle, HostTimerGuard,
            next_host_lane_id,
        },
    };

    use super::{DatePickerRuntime, DatePickerRuntimeInit, use_date_picker_runtime_with_host};

    struct FixedClockHost;

    impl FocusHost for FixedClockHost {
        fn focus_by_id(&self, _id: &str, _req: FocusRequest) {}
        fn is_focus_within(&self, _id: &str) -> bool {
            false
        }
        fn query_descendant_order(
            &self,
            _root_id: &str,
            _candidate_ids: &[&str],
        ) -> Option<Vec<String>> {
            None
        }
    }

    impl ClockHost for FixedClockHost {
        fn now_ms(&self) -> Option<u64> {
            Some(1_000)
        }
        fn local_today_ymd(&self) -> (i32, u8, u8) {
            (2032, 9, 14)
        }
        fn set_timeout(
            &self,
            _delay_ms: u64,
            _on_fire: Rc<dyn Fn()>,
        ) -> Option<HostTimerGuard> {
            None
        }
    }

    impl AnnounceHost for FixedClockHost {
        fn announce_polite(&self, _text: &str) {}
    }

    static FIXED_CLOCK_HOST: FixedClockHost = FixedClockHost;

    #[test]
    fn picker_hydration_today_context_and_popover_cancel_parity() {
        let host = HostHandle::new(
            next_host_lane_id(),
            &FIXED_CLOCK_HOST,
            &FIXED_CLOCK_HOST,
            &FIXED_CLOCK_HOST,
        );
        let captured: Rc<RefCell<Option<(DatePickerRuntime, DateValue)>>> =
            Rc::new(RefCell::new(None));
        let captured_probe = Rc::clone(&captured);
        let observed_reason: Rc<RefCell<Option<ChangeReason>>> = Rc::new(RefCell::new(None));
        let reason_slot = Rc::clone(&observed_reason);

        let mut dom = VirtualDom::new_with_props(
            move |()| {
                let reason_cb = Rc::clone(&reason_slot);
                let setup = use_date_picker_runtime_with_host(
                    DatePickerRuntimeInit {
                        id: Some("dp-test".to_string()),
                        value: None,
                        default_value: None,
                        on_value_change: None,
                        on_value_change_details: None,
                        placeholder: None,
                        default_placeholder: None,
                        on_placeholder_change: None,
                        on_placeholder_change_details: None,
                        open: None,
                        default_open: false,
                        on_open_change: None,
                        on_open_change_details: Some(EventHandler::new(
                            move |evt: ChangeEvent<bool>| {
                                *reason_cb.borrow_mut() = Some(evt.reason());
                                evt.cancel();
                            },
                        )),
                        close_on_date_select: true,
                        granularity: None,
                        min_value: None,
                        max_value: None,
                        disabled: false,
                        read_only: false,
                        required: false,
                        prevent_deselect: false,
                        paged_navigation: false,
                        fixed_weeks: false,
                        number_of_months: 1,
                        week_starts_on: None,
                        weekday_format: WeekdayFormat::Narrow,
                        month_format: MonthFormat::Long,
                        year_format: YearFormat::Numeric,
                        locale: None,
                        calendar_label: String::from("Event"),
                        dir: None,
                        disable_days_outside_month: true,
                        initial_focus: false,
                        today: None,
                        is_date_disabled: None,
                        is_date_unavailable: None,
                    },
                    host,
                );
                assert_eq!(use_today_context(None), None);
                *captured_probe.borrow_mut() =
                    Some((setup.runtime.clone(), setup.initial_placeholder));
                rsx! { div {} }
            },
            (),
        );

        // Frame 0: deterministic fallback seed.
        dom.rebuild_in_place();
        let (mut rt, frame0_ph) = captured.borrow().clone().expect("runtime captured");
        assert_eq!(frame0_ph, DateValue::Date(DETERMINISTIC_FALLBACK_TODAY));

        // Post-hydration flush: placeholder updates from ClockHost::local_today_ymd().
        dom.render_immediate(&mut dioxus::core::NoOpMutations);
        assert_eq!(
            *rt.placeholder.peek(),
            DateValue::Date(CalendarDate::new(2032, 9, 14).unwrap())
        );
        assert_eq!(
            *rt.calendar_placeholder.peek(),
            CalendarDate::new(2032, 9, 14).unwrap()
        );

        // handle_popover_open_change_event preserves ChangeReason, cancels event, and cancels agent action.
        let _guard = enter_agent_dispatch_scope(ChangeContext::new(
            ChangeReason::EscapeKey,
            ChangeSource::Keyboard,
        ));
        let evt = ChangeEvent::new(
            true,
            ChangeContext::new(ChangeReason::EscapeKey, ChangeSource::Keyboard),
        );
        rt.handle_popover_open_change_event(&evt);
        assert_eq!(*observed_reason.borrow(), Some(ChangeReason::EscapeKey));
        assert!(evt.is_canceled());
        assert!(is_current_agent_action_canceled());
        assert!(!*rt.open.peek());
    }
}
