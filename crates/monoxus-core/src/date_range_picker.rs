use std::{
    borrow::Cow,
    ops::{Deref, DerefMut},
};

use dioxus::prelude::*;
use ui_sdk::{
    date_field::state::default_date_field_placeholder,
    date_range_picker::{
        DateRangePickerDefinition, DateRangePickerPolicy, DateRangePickerRelationships,
        DateRangePickerState,
    },
    foundation::date_time::{
        CalendarConfig, CalendarDate, CalendarLocale, DateRange, DateValue, DateValueRange,
        Granularity, MonthFormat, Weekday, WeekdayFormat, YearFormat,
    },
    kernel::{ChangeContext, ChangeEvent, ChangeReason, ChangeSource},
};

use crate::{
    calendar::{
        CalendarTodayContext, initial_deterministic_today, use_today_context,
        use_unpinned_date_placeholder_hydration,
    },
    date_picker::PickerRuntimeCore,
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

/// Shared calendar configuration forwarded from `DateRangePickerRoot` to `DateRangePickerCalendar`.
#[derive(Clone, Debug, PartialEq)]
pub struct DateRangePickerCalendarConfig {
    pub config: CalendarConfig,
    pub min_days: Option<usize>,
    pub max_days: Option<usize>,
    pub exclude_disabled: bool,
    pub initial_focus: bool,
    pub today: Option<CalendarDate>,
}

impl Deref for DateRangePickerCalendarConfig {
    type Target = CalendarConfig;

    #[inline]
    fn deref(&self) -> &Self::Target {
        &self.config
    }
}

/// Reactive runtime coordinating `DateRangeField`, `Popover`, and `RangeCalendar`.
#[derive(Clone)]
pub struct DateRangePickerRuntime {
    pub core: PickerRuntimeCore<DateRangePickerPolicy>,
    pub calendar_start: Signal<Option<CalendarDate>>,
    pub calendar_end: Signal<Option<CalendarDate>>,
    pub calendar_config: Signal<DateRangePickerCalendarConfig>,
    pub start_ctl: ControllableSignal<Option<DateValue>>,
    pub end_ctl: ControllableSignal<Option<DateValue>>,
    pub on_value_change: CopyValue<Option<EventHandler<DateValueRange>>>,
    pub on_value_change_details: CopyValue<Option<EventHandler<ChangeEvent<DateValueRange>>>>,
    pub on_start_value_change: CopyValue<Option<EventHandler<Option<DateValue>>>>,
    pub on_start_value_change_details:
        CopyValue<Option<EventHandler<ChangeEvent<Option<DateValue>>>>>,
    pub on_end_value_change: CopyValue<Option<EventHandler<Option<DateValue>>>>,
    pub on_end_value_change_details:
        CopyValue<Option<EventHandler<ChangeEvent<Option<DateValue>>>>>,
}

impl Deref for DateRangePickerRuntime {
    type Target = PickerRuntimeCore<DateRangePickerPolicy>;

    #[inline]
    fn deref(&self) -> &Self::Target {
        &self.core
    }
}

impl DerefMut for DateRangePickerRuntime {
    #[inline]
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.core
    }
}

impl PartialEq for DateRangePickerRuntime {
    fn eq(&self, other: &Self) -> bool {
        self.core == other.core
    }
}

impl DateRangePickerRuntime {
    pub fn resolve_open_focus_day_id(&self) -> Option<String> {
        let cfg = self.calendar_config.try_peek().ok()?.config.clone();
        self.core
            .resolve_open_focus_day_id_for_scope("range-calendar", &cfg)
    }

    fn sync_all_signals(&mut self) {
        self.core.sync_signals_from_state();
        let cal_val = self.state.peek().calendar_value();
        if *self.calendar_start.peek() != cal_val.start {
            self.calendar_start.set(cal_val.start);
        }
        if *self.calendar_end.peek() != cal_val.end {
            self.calendar_end.set(cal_val.end);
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

    fn propose_range_value_change(
        &self,
        prev: DateValueRange,
        next: DateValueRange,
        ctx: ChangeContext,
    ) -> bool {
        let start_controlled = self.value_ctl.is_controlled() || self.start_ctl.is_controlled();
        let end_controlled = self.value_ctl.is_controlled() || self.end_ctl.is_controlled();
        let any_controlled = start_controlled || end_controlled;

        if prev != next {
            if !any_controlled || self.value_ctl.is_controlled() {
                if self.value_ctl.set_with_context(next, ctx).is_canceled() {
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
        false
    }

    pub fn handle_field_value_change(&mut self, next: DateValueRange) {
        let ctx = current_change_context()
            .unwrap_or_else(|| ChangeContext::new(ChangeReason::ValueChange, ChangeSource::Mouse));
        let _ = self.handle_field_value_change_with_context(next, ctx);
    }

    pub fn handle_field_value_change_with_context(
        &mut self,
        next: DateValueRange,
        ctx: ChangeContext,
    ) -> bool {
        let (prev_val, prev_ph) = {
            let st = self.state.peek();
            (st.value(), st.placeholder())
        };
        if prev_val == next {
            return false;
        }

        if self.propose_range_value_change(prev_val, next, ctx) {
            return true;
        }

        let start_controlled = self.value_ctl.is_controlled() || self.start_ctl.is_controlled();
        let end_controlled = self.value_ctl.is_controlled() || self.end_ctl.is_controlled();

        let mut immediate = prev_val;
        if !start_controlled {
            immediate.start = next.start;
        }
        if !end_controlled {
            immediate.end = next.end;
        }
        if immediate != prev_val {
            self.state.write().set_field_value(immediate);
        }
        let next_ph = self.state.peek().placeholder();
        if next_ph != prev_ph {
            if !(start_controlled || end_controlled) {
                let ph_outcome = self.placeholder_ctl.set_with_context(next_ph, ctx);
                if !ph_outcome.is_committed() {
                    self.state.write().set_placeholder(prev_ph);
                }
            } else if self.placeholder_ctl.is_controlled() {
                self.state.write().set_placeholder(prev_ph);
            }
        }

        self.sync_all_signals();
        false
    }

    pub fn handle_calendar_value_change(&mut self, next: DateRange) {
        let (prev_val, prev_ph) = {
            let st = self.state.peek();
            (st.value(), st.placeholder())
        };

        let mut candidate = self.state.peek().clone();
        let outcome = candidate.apply_calendar_range(next);
        let ctx = current_change_context()
            .unwrap_or_else(|| ChangeContext::new(ChangeReason::ValueChange, ChangeSource::Mouse));

        if outcome.next_value != prev_val
            && self.propose_range_value_change(prev_val, outcome.next_value, ctx)
        {
            return;
        }

        let start_controlled = self.value_ctl.is_controlled() || self.start_ctl.is_controlled();
        let end_controlled = self.value_ctl.is_controlled() || self.end_ctl.is_controlled();

        let mut immediate = prev_val;
        if !start_controlled {
            immediate.start = outcome.next_value.start;
        }
        if !end_controlled {
            immediate.end = outcome.next_value.end;
        }
        if immediate != prev_val {
            self.state.write().set_field_value(immediate);
        }
        if outcome.next_placeholder != prev_ph && !(start_controlled || end_controlled) {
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

        self.sync_all_signals();
    }

    pub fn handle_calendar_range_select(&mut self, completed: DateRange) {
        let (prev_val, prev_ph, prev_open) = {
            let st = self.state.peek();
            (st.value(), st.placeholder(), st.is_open())
        };

        let mut candidate = self.state.peek().clone();
        let outcome = candidate.commit_calendar_range_select(completed);
        let next_open = candidate.is_open();
        let ctx = current_change_context()
            .unwrap_or_else(|| ChangeContext::new(ChangeReason::ValueChange, ChangeSource::Mouse));

        if outcome.next_value != prev_val
            && self.propose_range_value_change(prev_val, outcome.next_value, ctx)
        {
            return;
        }

        let start_controlled = self.value_ctl.is_controlled() || self.start_ctl.is_controlled();
        let end_controlled = self.value_ctl.is_controlled() || self.end_ctl.is_controlled();

        let mut immediate = prev_val;
        if !start_controlled {
            immediate.start = outcome.next_value.start;
        }
        if !end_controlled {
            immediate.end = outcome.next_value.end;
        }
        if immediate != prev_val {
            self.state.write().set_field_value(immediate);
        }
        if outcome.next_placeholder != prev_ph && !(start_controlled || end_controlled) {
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

        self.sync_all_signals();
    }

    pub fn reconcile_external_state(
        &mut self,
        external_value: Option<DateValueRange>,
        external_start: Option<Option<DateValue>>,
        external_end: Option<Option<DateValue>>,
        external_placeholder: Option<DateValue>,
        external_open: Option<bool>,
    ) {
        let mut target_val = external_value.unwrap_or_else(|| self.state.peek().value());
        if let Some(s) = external_start {
            target_val.start = s;
        }
        if let Some(e) = external_end {
            target_val.end = e;
        }
        if self.state.peek().value() != target_val {
            self.state.write().set_field_value(target_val);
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
        self.sync_all_signals();
    }
}

/// Dioxus context wrapping [`DateRangePickerRuntime`].
#[derive(Clone, PartialEq)]
pub struct DateRangePickerContext(pub DateRangePickerRuntime);

/// Consumes the nearest ancestor [`DateRangePickerRuntime`] context (panics if outside `DateRangePickerRoot`).
pub fn use_date_range_picker_context() -> DateRangePickerRuntime {
    use_context::<DateRangePickerContext>().0
}

/// Attempts to consume the nearest ancestor [`DateRangePickerRuntime`] context.
pub fn try_use_date_range_picker_context() -> Option<DateRangePickerRuntime> {
    try_consume_context::<DateRangePickerContext>().map(|ctx| ctx.0)
}

/// Host-neutral initialization specification for [`use_date_range_picker_runtime_with_host`].
pub struct DateRangePickerRuntimeInit {
    pub id: Option<String>,
    pub value: Option<DateValueRange>,
    pub default_value: Option<DateValueRange>,
    pub on_value_change: Option<EventHandler<DateValueRange>>,
    pub on_value_change_details: Option<EventHandler<ChangeEvent<DateValueRange>>>,
    pub start_value: Option<Option<DateValue>>,
    pub on_start_value_change: Option<EventHandler<Option<DateValue>>>,
    pub on_start_value_change_details: Option<EventHandler<ChangeEvent<Option<DateValue>>>>,
    pub end_value: Option<Option<DateValue>>,
    pub on_end_value_change: Option<EventHandler<Option<DateValue>>>,
    pub on_end_value_change_details: Option<EventHandler<ChangeEvent<Option<DateValue>>>>,
    pub placeholder: Option<DateValue>,
    pub default_placeholder: Option<DateValue>,
    pub on_placeholder_change: Option<EventHandler<DateValue>>,
    pub on_placeholder_change_details: Option<EventHandler<ChangeEvent<DateValue>>>,
    pub open: Option<bool>,
    pub default_open: bool,
    pub on_open_change: Option<EventHandler<bool>>,
    pub on_open_change_details: Option<EventHandler<ChangeEvent<bool>>>,
    pub close_on_range_select: bool,
    pub min_days: Option<usize>,
    pub max_days: Option<usize>,
    pub exclude_disabled: bool,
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

/// Resolved host-neutral setup returned by [`use_date_range_picker_runtime_with_host`].
pub struct DateRangePickerRuntimeSetup {
    pub runtime: DateRangePickerRuntime,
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

/// Initializes a [`DateRangePickerRuntime`] with `FieldContext` inheritance, `CalendarTodayContext`
/// read + re-provision, deterministic frame-0 placeholder seeding + post-hydration
/// `host.clock().local_today_ymd()` synchronization (`ah:01M8KSFY`), controllable aggregate &
/// endpoint signals, predicate revision tracking, prop sync effects, and
/// [`DateRangePickerContext`] provision.
pub fn use_date_range_picker_runtime_with_host(
    init: DateRangePickerRuntimeInit,
    host: HostHandle,
) -> DateRangePickerRuntimeSetup {
    let field_ctx = try_use_field_context();
    let effective_disabled = init.disabled || field_ctx.is_some_and(|f| f.is_disabled());
    let effective_read_only = init.read_only || field_ctx.is_some_and(|f| f.is_read_only());
    let effective_required = init.required || field_ctx.is_some_and(|f| f.is_required());
    let effective_invalid_override = field_ctx.map(|f| f.is_invalid());

    let resolved_dir = use_direction_context(init.dir);
    let resolved_locale = use_locale_context(init.locale);
    let stable_id = use_stable_id(init.id.map(Cow::Owned)).into_owned();
    let scope = use_hook(|| ScopeHandle::root("date-range-picker").child(stable_id.clone()));
    let rels = use_hook(|| DateRangePickerRelationships::new(scope.clone()));

    let pinned_today = use_today_context(init.today);
    let mut today_ctx_sig = use_signal(|| pinned_today);
    sync_signal(&mut today_ctx_sig, pinned_today);
    use_context_provider(|| CalendarTodayContext(today_ctx_sig));
    let seed_today = initial_deterministic_today(pinned_today);

    let default_range = init.default_value.unwrap_or_default();
    let initial_start = init
        .start_value
        .unwrap_or_else(|| init.value.map_or(default_range.start, |v| v.start));
    let initial_end = init
        .end_value
        .unwrap_or_else(|| init.value.map_or(default_range.end, |v| v.end));
    let initial_value = DateValueRange {
        start: initial_start,
        end: initial_end,
    };

    let value_ctl = use_controllable_signal_config_with_host(
        ControllableConfig::new(init.value, initial_value)
            .with_explicit_default(init.default_value.is_some())
            .with_on_change(init.on_value_change)
            .with_on_change_details(init.on_value_change_details)
            .with_component("DateRangePickerRoot")
            .with_prop("value"),
        host,
    );
    let start_ctl = use_controllable_signal_config_with_host(
        ControllableConfig::new(init.start_value, initial_start)
            .with_on_change(init.on_start_value_change)
            .with_on_change_details(init.on_start_value_change_details)
            .with_component("DateRangePickerRoot")
            .with_prop("start_value"),
        host,
    );
    let end_ctl = use_controllable_signal_config_with_host(
        ControllableConfig::new(init.end_value, initial_end)
            .with_on_change(init.on_end_value_change)
            .with_on_change_details(init.on_end_value_change_details)
            .with_component("DateRangePickerRoot")
            .with_prop("end_value"),
        host,
    );

    let has_explicit_default_placeholder = init.default_placeholder.is_some();
    let placeholder_was_unpinned = use_hook(|| {
        init.placeholder.is_none()
            && init.default_placeholder.is_none()
            && initial_value.start.is_none()
            && initial_value.end.is_none()
    });
    let initial_placeholder = init
        .placeholder
        .or(init.default_placeholder)
        .unwrap_or_else(|| {
            default_date_field_placeholder(
                initial_value.start.or(initial_value.end),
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
            .with_component("DateRangePickerRoot")
            .with_prop("placeholder"),
        host,
    );
    let open_ctl = use_controllable_signal_config_with_host(
        ControllableConfig::new(init.open, init.default_open)
            .with_explicit_default(init.default_open)
            .with_on_change(init.on_open_change)
            .with_on_change_details(init.on_open_change_details)
            .with_component("DateRangePickerRoot")
            .with_prop("open"),
        host,
    );
    let initial_open = open_ctl.peek();

    let def = DateRangePickerDefinition::new()
        .with_close_on_range_select(init.close_on_range_select)
        .with_disabled(effective_disabled)
        .with_read_only(effective_read_only)
        .with_required(effective_required)
        .with_dir(resolved_dir);

    let state = use_signal(|| {
        DateRangePickerState::new(
            def.clone(),
            initial_value,
            initial_placeholder,
            initial_open,
        )
    });
    let value_sig = use_signal(|| initial_value);
    let initial_cal_range = initial_value.to_date_range();
    let calendar_value_sig = use_signal(|| initial_cal_range);
    let calendar_start_sig = use_signal(|| initial_cal_range.start);
    let calendar_end_sig = use_signal(|| initial_cal_range.end);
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

    let next_cal_cfg = DateRangePickerCalendarConfig {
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
        min_days: init.min_days,
        max_days: init.max_days,
        exclude_disabled: init.exclude_disabled,
        initial_focus: init.initial_focus,
        today: pinned_today,
    };
    let calendar_config = use_signal(|| next_cal_cfg.clone());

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

    let mut runtime = DateRangePickerRuntime {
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
        calendar_start: calendar_start_sig,
        calendar_end: calendar_end_sig,
        calendar_config,
        start_ctl,
        end_ctl,
        on_value_change,
        on_value_change_details,
        on_start_value_change,
        on_start_value_change_details,
        on_end_value_change,
        on_end_value_change_details,
    };

    // Synchronous render-time reconciliation for external controlled props.
    runtime.reconcile_external_state(
        init.value,
        init.start_value,
        init.end_value,
        init.placeholder,
        init.open,
    );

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
                    && rt.state.peek().value().start.is_none()
                    && rt.state.peek().value().end.is_none()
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
                    rt.reconcile_external_state(None, None, None, None, None);
                }
            }
        },
    ));

    use_effect(use_reactive(
        (
            &init.value,
            &init.start_value,
            &init.end_value,
            &init.placeholder,
            &init.open,
        ),
        {
            let mut rt = runtime.clone();
            move |(ext_val, ext_start, ext_end, ext_ph, ext_open)| {
                rt.reconcile_external_state(ext_val, ext_start, ext_end, ext_ph, ext_open);
            }
        },
    ));

    use_context_provider(|| DateRangePickerContext(runtime.clone()));

    DateRangePickerRuntimeSetup {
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

    use super::{
        DateRangePickerRuntime, DateRangePickerRuntimeInit,
        use_date_range_picker_runtime_with_host,
    };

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
            (2033, 11, 22)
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
    fn range_picker_hydration_today_context_and_popover_cancel_parity() {
        let host = HostHandle::new(
            next_host_lane_id(),
            &FIXED_CLOCK_HOST,
            &FIXED_CLOCK_HOST,
            &FIXED_CLOCK_HOST,
        );
        let captured: Rc<RefCell<Option<(DateRangePickerRuntime, DateValue)>>> =
            Rc::new(RefCell::new(None));
        let captured_probe = Rc::clone(&captured);

        let mut dom = VirtualDom::new_with_props(
            move |()| {
                let setup = use_date_range_picker_runtime_with_host(
                    DateRangePickerRuntimeInit {
                        id: Some("drp-test".to_string()),
                        value: None,
                        default_value: None,
                        on_value_change: None,
                        on_value_change_details: None,
                        start_value: None,
                        on_start_value_change: None,
                        on_start_value_change_details: None,
                        end_value: None,
                        on_end_value_change: None,
                        on_end_value_change_details: None,
                        placeholder: None,
                        default_placeholder: None,
                        on_placeholder_change: None,
                        on_placeholder_change_details: None,
                        open: None,
                        default_open: false,
                        on_open_change: None,
                        on_open_change_details: Some(EventHandler::new(
                            |evt: ChangeEvent<bool>| evt.cancel(),
                        )),
                        close_on_range_select: true,
                        min_days: None,
                        max_days: None,
                        exclude_disabled: false,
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

        dom.rebuild_in_place();
        let (mut rt, frame0_ph) = captured.borrow().clone().expect("runtime captured");
        assert_eq!(frame0_ph, DateValue::Date(DETERMINISTIC_FALLBACK_TODAY));

        dom.render_immediate(&mut dioxus::core::NoOpMutations);
        assert_eq!(
            *rt.placeholder.peek(),
            DateValue::Date(CalendarDate::new(2033, 11, 22).unwrap())
        );
        assert_eq!(
            *rt.calendar_placeholder.peek(),
            CalendarDate::new(2033, 11, 22).unwrap()
        );

        let _guard = enter_agent_dispatch_scope(ChangeContext::new(
            ChangeReason::OutsidePress,
            ChangeSource::Mouse,
        ));
        let evt = ChangeEvent::new(
            true,
            ChangeContext::new(ChangeReason::OutsidePress, ChangeSource::Mouse),
        );
        rt.handle_popover_open_change_event(&evt);
        assert!(evt.is_canceled());
        assert!(is_current_agent_action_canceled());
        assert!(!*rt.open.peek());
    }
}
