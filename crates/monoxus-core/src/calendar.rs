use std::{
    borrow::Cow,
    cell::{Cell, RefCell},
    collections::HashMap,
    ops::{Deref, DerefMut},
    rc::Rc,
};

use dioxus::prelude::keyboard_types::{Key, NamedKey};
use dioxus::prelude::*;
use ui_sdk::kernel::{ChangeContext, ChangeEvent, ChangeReason, ChangeSource};

use crate::{
    foundation::{
        agent_dispatch::{cancel_current_agent_action, current_change_context},
        config::use_locale_context,
        shared::{Direction, ScopeHandle, use_direction_context, use_stable_id},
        state::{
            ControllableConfig, ControllableSignal, sync_signal,
            use_controllable_signal_config_with_host,
        },
    },
    host::{FocusRequest, HostHandle, NOOP_HOST, use_monoxus_host_or},
};
use ui_sdk::{
    calendar::{
        attrs::{
            CalendarCellAttrs, CalendarDayAttrs, CalendarGridAttrs, CalendarHeaderAttrs,
            CalendarHeadingAttrs, CalendarNavButtonAttrs, CalendarRootAttrs, CalendarSelectAttrs,
            CalendarSubpartAttrs,
        },
        relationships::CalendarRelationships,
        state::{CalendarDefinition, apply_multiple_click, apply_single_click},
        types::{
            CalendarCellSnapshot, CalendarKind, CalendarMode, CalendarPart, CalendarSelectOption,
            CalendarSnapshot, build_calendar_month_options, build_calendar_year_options,
        },
    },
    foundation::date_time::{
        CalendarConfig, CalendarDate, CalendarLocale, CalendarMonth, CalendarNavKey, MonthFormat,
        Weekday, WeekdayFormat, YearFormat, build_visible_months, default_placeholder_date,
        default_year_range, ensure_non_disabled_placeholder, is_next_page_disabled,
        is_prev_page_disabled, resolve_grid_navigation, resolve_tabbable_date,
        visible_weekday_headers,
    },
};

/// Resolves the host's local calendar date via [`ClockHost::local_today_ymd`].
pub fn local_today_from_host(host: HostHandle) -> CalendarDate {
    let (year, month, day) = host.clock().local_today_ymd();
    CalendarDate::new(year, month, day).unwrap_or(DETERMINISTIC_FALLBACK_TODAY)
}

pub fn calendar_locale_tag(locale: &CalendarLocale) -> &'static str {
    match locale {
        CalendarLocale::EnUs => "en-US",
        CalendarLocale::EnGb => "en-GB",
        CalendarLocale::KoKr => "ko-KR",
        CalendarLocale::Iso => "iso",
        CalendarLocale::Custom(_) => "custom",
    }
}

/// Translates Dioxus `keyboard_types::Key` + Shift modifier into host-neutral [`CalendarNavKey`].
pub fn translate_calendar_nav_key(key: &Key, shift: bool) -> Option<CalendarNavKey> {
    match key {
        Key::Named(NamedKey::ArrowLeft) => Some(CalendarNavKey::Left),
        Key::Named(NamedKey::ArrowRight) => Some(CalendarNavKey::Right),
        Key::Named(NamedKey::ArrowUp) => Some(CalendarNavKey::Up),
        Key::Named(NamedKey::ArrowDown) => Some(CalendarNavKey::Down),
        Key::Named(NamedKey::PageUp) => Some(if shift {
            CalendarNavKey::ShiftPageUp
        } else {
            CalendarNavKey::PageUp
        }),
        Key::Named(NamedKey::PageDown) => Some(if shift {
            CalendarNavKey::ShiftPageDown
        } else {
            CalendarNavKey::PageDown
        }),
        Key::Named(NamedKey::Home) => Some(CalendarNavKey::Home),
        Key::Named(NamedKey::End) => Some(CalendarNavKey::End),
        _ => None,
    }
}

/// Returns `true` when `key` activates a focused calendar day cell (`Enter` or `Space`).
pub fn is_calendar_activate_key(key: &Key) -> bool {
    matches!(key, Key::Named(NamedKey::Enter)) || matches!(key, Key::Character(ch) if ch == " ")
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CalendarViewConfig {
    pub week_starts_on: Weekday,
    pub fixed_weeks: bool,
    pub number_of_months: usize,
}

/// Deterministic fallback date used on frame 0 (SSR / initial hydration) when neither
/// an explicit `today` prop/context nor an explicit `placeholder`/`value` is provided.
///
/// Post-hydration `use_effect` resolves host [`local_today`] so SSR and client hydration
/// match identically on frame 0 and update `data-today` / unpinned placeholders cleanly
/// after mount (`ah:01M8KSFY`).
pub const DETERMINISTIC_FALLBACK_TODAY: CalendarDate = CalendarDate {
    year: 1970,
    month: 1,
    day: 1,
};

/// Reactive context pinning "today" for descendant calendar and date-time primitives.
#[derive(Clone, Copy)]
pub struct CalendarTodayContext(pub Signal<Option<CalendarDate>>);

/// Props for [`CalendarTodayProvider`].
#[derive(Clone, PartialEq, Props)]
pub struct CalendarTodayProviderProps {
    #[props(default)]
    pub today: Option<CalendarDate>,
    pub children: Element,
}

/// Zero-wrapper-DOM provider pinning the resolved "today" date for descendant calendar
/// and date-time primitives (`calendar`, `range_calendar`, `date_field`,
/// `date_range_field`, `date_picker`, `date_range_picker`).
///
/// Nested providers inherit any ancestor pinned date when `today` is `None`.
#[component]
pub fn CalendarTodayProvider(props: CalendarTodayProviderProps) -> Element {
    let parent = use_hook(try_consume_context::<CalendarTodayContext>);
    let resolved = props
        .today
        .or_else(|| parent.and_then(|ctx| (ctx.0)()));
    let mut sig = use_signal(|| resolved);
    sync_signal(&mut sig, resolved);
    use_context_provider(|| CalendarTodayContext(sig));
    props.children
}

/// Resolves the explicitly pinned "today" date from `override_today` or the nearest
/// [`CalendarTodayContext`]. Returns `None` when unpinned so frame-0 SSR and client
/// hydration remain deterministic and wall-clock independent.
pub fn use_today_context(override_today: Option<CalendarDate>) -> Option<CalendarDate> {
    let inherited = try_consume_context::<CalendarTodayContext>().and_then(|ctx| (ctx.0)());
    override_today.or(inherited)
}

/// Returns the deterministic frame-0 seed date for unpinned placeholders (never reads wall clock).
#[inline]
pub fn initial_deterministic_today(pinned_today: Option<CalendarDate>) -> CalendarDate {
    pinned_today.unwrap_or(DETERMINISTIC_FALLBACK_TODAY)
}

/// Post-hydration `use_effect` synchronizing an unpinned date placeholder from the deterministic
/// frame-0 fallback ([`DETERMINISTIC_FALLBACK_TODAY`]) to [`ClockHost::local_today_ymd`] (`ah:01M8KSFY`).
///
/// Invokes `apply(resolved_today)` at most once when `pinned_today` is `None` and
/// `placeholder_was_unpinned` is `true`. Shared by `DateField`, `DateRangeField`, `DatePicker`,
/// and `DateRangePicker` across DOM and GPU hosts.
pub fn use_unpinned_date_placeholder_hydration(
    host: HostHandle,
    pinned_today: Option<CalendarDate>,
    placeholder_was_unpinned: bool,
    mut apply: impl FnMut(CalendarDate) + 'static,
) {
    let mut hydrated = use_hook(|| CopyValue::new(false));
    use_effect(use_reactive((&pinned_today,), move |(pinned,)| {
        if pinned.is_none()
            && placeholder_was_unpinned
            && !hydrated.try_read().is_ok_and(|done| *done)
        {
            hydrated.set(true);
            apply(local_today_from_host(host));
        }
    }));
}

fn visible_today_in_months(
    today: Option<CalendarDate>,
    months: &[CalendarMonth],
) -> Option<CalendarDate> {
    let target = today?;
    months
        .iter()
        .any(|m| m.weeks.iter().flatten().any(|d| *d == target))
        .then_some(target)
}

pub type CalendarDayIdOverrides = Rc<RefCell<HashMap<(usize, CalendarDate), (u64, String)>>>;

/// Shared base runtime embedded in both [`CalendarRuntime`] and
/// [`crate::range_calendar::RangeCalendarRuntime`], eliminating the 2-arm dispatch enum.
#[derive(Clone)]
pub struct CalendarBaseRuntime {
    pub kind: CalendarKind,
    pub config: Signal<CalendarConfig>,
    pub rels: CalendarRelationships,
    pub root_dom_id: Signal<String>,
    pub placeholder: Signal<CalendarDate>,
    pub placeholder_ctl: ControllableSignal<CalendarDate>,
    pub months: Signal<Vec<CalendarMonth>>,
    pub announcement: Signal<String>,
    pub today_date: Signal<Option<CalendarDate>>,
    pub visible_today: Signal<Option<CalendarDate>>,
    pub initial_placeholder_year: Signal<i32>,
    pub is_date_disabled_cb: CopyValue<Option<Callback<CalendarDate, bool>>>,
    pub is_date_unavailable_cb: CopyValue<Option<Callback<CalendarDate, bool>>>,
    pub predicate_rev: Signal<u64>,
    pub day_id_overrides: CalendarDayIdOverrides,
    pub next_day_id_token: Rc<Cell<u64>>,
    pub pending_focus_target: Rc<RefCell<Option<CalendarDate>>>,
    pub pending_focus_rev: Signal<u64>,
    pub last_view_config: CopyValue<CalendarViewConfig>,
    pub host: HostHandle,
}

/// Hook initializing a [`CalendarBaseRuntime`] with synchronous frame-1 SSR month grid &
/// non-disabled placeholder resolution and guarded `use_effect` prop reconciliation.
#[allow(clippy::too_many_arguments)]
pub fn use_calendar_base_runtime_with_host(
    kind: CalendarKind,
    rels: CalendarRelationships,
    dom_root_id: String,
    config: CalendarConfig,
    placeholder_prop: Option<CalendarDate>,
    default_placeholder: Option<CalendarDate>,
    initial_default_from_value: Option<CalendarDate>,
    today_override: Option<CalendarDate>,
    initial_focus: bool,
    is_date_disabled: Option<Callback<CalendarDate, bool>>,
    is_date_unavailable: Option<Callback<CalendarDate, bool>>,
    on_placeholder_change: Option<EventHandler<CalendarDate>>,
    on_placeholder_change_details: Option<EventHandler<ChangeEvent<CalendarDate>>>,
    host: HostHandle,
) -> CalendarBaseRuntime {
    let pinned_today = use_today_context(today_override);
    // Frame 0 is 100% wall-clock independent: when `pinned_today` is `None`, `today_date`
    // starts as `None` (no `data-today` divergence between SSR and client hydration) and
    // unpinned placeholders seed deterministically from `DETERMINISTIC_FALLBACK_TODAY`,
    // then synchronize to host `local_today()` inside `use_effect` post-hydration.
    let today_sig = use_signal(|| pinned_today);
    let placeholder_was_unpinned = use_hook(|| {
        placeholder_prop.is_none()
            && default_placeholder.is_none()
            && initial_default_from_value.is_none()
    });
    let seed_today = initial_deterministic_today(pinned_today);

    let effective_week_start = config.effective_week_starts_on();
    let view_config = CalendarViewConfig {
        week_starts_on: effective_week_start,
        fixed_weeks: config.fixed_weeks,
        number_of_months: config.number_of_months,
    };

    // Compute frame-1 placeholder and month grid synchronously so single-pass SSR renders
    // the exact month grid and `tabindex="0"` day cell with zero render-time signal writes
    // and zero per-render `Vec<CalendarMonth>` cloning.
    let (initial_placeholder, months_sig) = use_hook(|| {
        let raw_ph = if let Some(ext_ph) = placeholder_prop {
            ext_ph
        } else if let Some(def_ph) = default_placeholder {
            def_ph.clamp(config.min_value, config.max_value)
        } else {
            default_placeholder_date(
                initial_default_from_value,
                config.min_value,
                config.max_value,
                seed_today,
            )
        };
        let months = build_visible_months(
            raw_ph,
            config.number_of_months,
            effective_week_start,
            config.fixed_weeks,
        );
        let resolved_ph = if placeholder_prop.is_none() {
            ensure_non_disabled_placeholder(raw_ph, &months, |d| {
                let custom = is_date_disabled.is_some_and(|cb| cb.call(d));
                config.is_date_disabled_with(d, custom)
            })
        } else {
            raw_ph
        };
        (resolved_ph, Signal::new(months))
    });

    let component_name = match kind {
        CalendarKind::Calendar => "CalendarRoot",
        CalendarKind::RangeCalendar => "RangeCalendarRoot",
    };
    let placeholder_ctl = use_controllable_signal_config_with_host(
        ControllableConfig::new(placeholder_prop, initial_placeholder)
            .with_explicit_default(default_placeholder.is_some())
            .with_on_change(on_placeholder_change)
            .with_on_change_details(on_placeholder_change_details)
            .with_component(component_name)
            .with_prop("placeholder"),
        host,
    );
    let placeholder_sig = placeholder_ctl.signal();
    let initial_placeholder_year = use_signal(|| initial_placeholder.year);
    let visible_today_sig =
        use_signal(|| visible_today_in_months(pinned_today, &months_sig.peek()));

    let config_sig = use_signal(|| config.clone());
    let root_dom_id_sig = use_signal(|| dom_root_id.clone());
    let announcement_sig = use_signal(String::new);

    let mut is_date_disabled_cb = use_hook(|| CopyValue::new(is_date_disabled));
    let mut is_date_unavailable_cb = use_hook(|| CopyValue::new(is_date_unavailable));
    is_date_disabled_cb.set(is_date_disabled);
    is_date_unavailable_cb.set(is_date_unavailable);
    let mut predicate_rev = use_signal(|| 0_u64);
    let has_pred = is_date_disabled.is_some() || is_date_unavailable.is_some();
    let mut pred_initialized = use_hook(|| CopyValue::new(false));
    let mut prev_had_pred = use_hook(|| CopyValue::new(has_pred));
    // Dioxus 0.8 `Props::memoize` updates `Some(cb1) -> Some(cb2)` in place via
    // `Callback::__point_to`, preserving `GenerationalBox` pointer equality. Bump
    // `predicate_rev` on post-mount re-renders whenever a predicate is (or was)
    // present; `CalendarRoot`/`RangeCalendarRoot` never subscribe to `predicate_rev`,
    // so only cells/days and range reconciliation re-run (zero render loop).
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

    let day_id_overrides = use_hook(|| Rc::new(RefCell::new(HashMap::new())));
    let next_day_id_token = use_hook(|| Rc::new(Cell::new(1_u64)));
    let pending_focus_target = use_hook(|| Rc::new(RefCell::new(None)));
    let pending_focus_rev = use_signal(|| 0_u64);
    let last_view_config = use_hook(|| CopyValue::new(view_config.clone()));

    let base = CalendarBaseRuntime {
        kind,
        config: config_sig,
        rels,
        root_dom_id: root_dom_id_sig,
        placeholder: placeholder_sig,
        placeholder_ctl,
        months: months_sig,
        announcement: announcement_sig,
        today_date: today_sig,
        visible_today: visible_today_sig,
        initial_placeholder_year,
        is_date_disabled_cb,
        is_date_unavailable_cb,
        predicate_rev,
        day_id_overrides,
        next_day_id_token,
        pending_focus_target,
        pending_focus_rev,
        last_view_config,
        host,
    };

    // Guarded `use_effect` prop reconciliation (frame-1 values are already synchronized above).
    {
        let mut rt = base.clone();
        use_effect(use_reactive(
            (&config, &dom_root_id, &view_config),
            move |(next_cfg, next_dom_id, next_view_cfg)| {
                sync_signal(&mut rt.config, next_cfg);
                sync_signal(&mut rt.root_dom_id, next_dom_id);
                let view_changed = rt
                    .last_view_config
                    .try_read()
                    .is_ok_and(|cur| *cur != next_view_cfg);
                if view_changed {
                    rt.last_view_config.set(next_view_cfg);
                    let anchor = rt
                        .months
                        .peek()
                        .first()
                        .map_or(*rt.placeholder.peek(), |m| m.value);
                    rt.rebuild_months_from(anchor);
                }
            },
        ));
    }

    // Post-hydration / reactive `today` synchronization (`ah:01M8KSFY`).
    // Runs before `initial_focus` so an unpinned calendar hydrates to host `local_today()`
    // before focusing its tabbable day cell.
    let hydrated_unpinned_placeholder = use_hook(|| CopyValue::new(false));
    {
        let mut rt = base.clone();
        let mut hydrated_flag = hydrated_unpinned_placeholder;
        use_effect(use_reactive((&pinned_today,), move |(pinned,)| {
            let resolved_today = pinned.unwrap_or_else(|| local_today_from_host(rt.host));
            sync_signal(&mut rt.today_date, Some(resolved_today));

            if pinned.is_none()
                && placeholder_was_unpinned
                && !hydrated_flag.try_read().is_ok_and(|done| *done)
            {
                hydrated_flag.set(true);
                if !rt.placeholder_ctl.is_controlled()
                    && *rt.placeholder.peek() == initial_placeholder
                {
                    let cfg = rt.config.peek().clone();
                    let raw_ph = default_placeholder_date(
                        None,
                        cfg.min_value,
                        cfg.max_value,
                        resolved_today,
                    );
                    let months = build_visible_months(
                        raw_ph,
                        cfg.number_of_months,
                        cfg.effective_week_starts_on(),
                        cfg.fixed_weeks,
                    );
                    let resolved_ph = ensure_non_disabled_placeholder(raw_ph, &months, |d| {
                        let custom = rt
                            .is_date_disabled_cb
                            .try_read()
                            .ok()
                            .and_then(|slot| *slot)
                            .is_some_and(|cb| cb.call(d));
                        cfg.is_date_disabled_with(d, custom)
                    });
                    sync_signal(&mut rt.placeholder, resolved_ph);
                    sync_signal(&mut rt.months, months);
                    sync_signal(&mut rt.initial_placeholder_year, resolved_ph.year);
                }
            }

            let next_visible = visible_today_in_months(Some(resolved_today), &rt.months.peek());
            sync_signal(&mut rt.visible_today, next_visible);
        }));
    }

    // Focus tabbable day cell on initial mount when `initial_focus = true`.
    let did_initial_focus = use_hook(|| CopyValue::new(false));
    {
        let rt = base.clone();
        let disabled = config.disabled;
        let mut did_focus = did_initial_focus;
        use_effect(move || {
            if initial_focus && !disabled && !*did_focus.read() {
                did_focus.set(true);
                let target_date = rt.tabbable_date();
                let month_idx = rt.month_index_for(target_date);
                let day_id = rt.resolve_day_id(month_idx, target_date);
                rt.host
                    .focus()
                    .focus_by_id(&day_id, FocusRequest::programmatic());
            }
        });
    }

    // Focus target day cell after cross-month keyboard paging mounts the new month's cells.
    {
        let rt = base.clone();
        use_effect(move || {
            let _rev = (rt.pending_focus_rev)();
            let ready_target = {
                let months = rt.months.read();
                rt.pending_focus_target.borrow().and_then(|target_date| {
                    months
                        .iter()
                        .position(|m| m.value.is_same_month(target_date))
                        .map(|month_idx| (month_idx, target_date))
                })
            };
            if let Some((month_idx, target_date)) = ready_target {
                let _ = rt.pending_focus_target.borrow_mut().take();
                let target_id = rt.resolve_day_id(month_idx, target_date);
                rt.host
                    .focus()
                    .focus_by_id(&target_id, FocusRequest::keyboard().with_prevent_scroll(true));
            }
        });
    }

    base
}

#[allow(clippy::too_many_arguments)]
pub fn use_calendar_base_runtime(
    kind: CalendarKind,
    rels: CalendarRelationships,
    dom_root_id: String,
    config: CalendarConfig,
    placeholder_prop: Option<CalendarDate>,
    default_placeholder: Option<CalendarDate>,
    initial_default_from_value: Option<CalendarDate>,
    today_override: Option<CalendarDate>,
    initial_focus: bool,
    is_date_disabled: Option<Callback<CalendarDate, bool>>,
    is_date_unavailable: Option<Callback<CalendarDate, bool>>,
    on_placeholder_change: Option<EventHandler<CalendarDate>>,
    on_placeholder_change_details: Option<EventHandler<ChangeEvent<CalendarDate>>>,
) -> CalendarBaseRuntime {
    let host = use_monoxus_host_or(NOOP_HOST);
    use_calendar_base_runtime_with_host(
        kind,
        rels,
        dom_root_id,
        config,
        placeholder_prop,
        default_placeholder,
        initial_default_from_value,
        today_override,
        initial_focus,
        is_date_disabled,
        is_date_unavailable,
        on_placeholder_change,
        on_placeholder_change_details,
        host,
    )
}

impl CalendarBaseRuntime {
    pub const fn kind(&self) -> CalendarKind {
        self.kind
    }

    pub fn disabled(&self) -> bool {
        self.config.read().disabled
    }

    pub fn read_only(&self) -> bool {
        self.config.read().read_only
    }

    pub fn locale(&self) -> CalendarLocale {
        self.config.read().locale.clone()
    }

    pub fn current_placeholder(&self) -> CalendarDate {
        (self.placeholder)()
    }

    pub fn current_month(&self) -> u8 {
        self.current_placeholder().month
    }

    pub fn current_year(&self) -> i32 {
        self.current_placeholder().year
    }

    pub fn current_months(&self) -> Vec<CalendarMonth> {
        (self.months)()
    }

    pub fn month_index_for(&self, month: CalendarDate) -> usize {
        self.months
            .read()
            .iter()
            .position(|m| m.value.is_same_month(month))
            .unwrap_or(0)
    }

    pub fn alloc_day_id_token(&self) -> u64 {
        let token = self.next_day_id_token.get();
        self.next_day_id_token.set(token.wrapping_add(1).max(1));
        token
    }

    pub fn register_day_id(&self, month_idx: usize, date: CalendarDate, token: u64, id: String) {
        self.day_id_overrides
            .borrow_mut()
            .insert((month_idx, date), (token, id));
    }

    pub fn unregister_day_id(&self, month_idx: usize, date: CalendarDate, token: u64) {
        let mut overrides = self.day_id_overrides.borrow_mut();
        if overrides
            .get(&(month_idx, date))
            .is_some_and(|(owner, _)| *owner == token)
        {
            overrides.remove(&(month_idx, date));
        }
    }

    pub fn resolve_day_id(&self, month_idx: usize, date: CalendarDate) -> String {
        self.day_id_overrides
            .borrow()
            .get(&(month_idx, date))
            .map(|(_, id)| id.clone())
            .unwrap_or_else(|| self.rels.day_id(month_idx, date))
    }

    pub fn resolve_tabbable_day_id(&self) -> Option<String> {
        let cfg = self.config.peek().clone();
        if cfg.disabled {
            return None;
        }
        let placeholder = *self.placeholder.peek();
        let months = self.months.peek().clone();
        let target_date = ensure_non_disabled_placeholder(placeholder, &months, |d| {
            let custom = self
                .is_date_disabled_cb
                .try_peek()
                .ok()
                .and_then(|c| *c)
                .is_some_and(|cb| cb.call(d));
            cfg.disabled
                || custom
                || cfg.min_value.is_some_and(|min| d < min)
                || cfg.max_value.is_some_and(|max| d > max)
        });
        let month_idx = months
            .iter()
            .position(|m| m.value.is_same_month(target_date))
            .unwrap_or(0);
        Some(self.resolve_day_id(month_idx, target_date))
    }

    pub fn active_focused_day_id(&self) -> Option<String> {
        self.resolve_tabbable_day_id()
    }

    pub fn predicate_rev(&self) -> u64 {
        *self.predicate_rev.read()
    }

    pub fn is_date_disabled(&self, date: CalendarDate) -> bool {
        let cfg = self.config.read();
        let custom = self
            .is_date_disabled_cb
            .try_read()
            .ok()
            .and_then(|slot| *slot)
            .is_some_and(|cb| cb.call(date));
        cfg.is_date_disabled_with(date, custom)
    }

    pub fn is_date_unavailable(&self, date: CalendarDate) -> bool {
        self.is_date_unavailable_cb
            .try_read()
            .ok()
            .and_then(|slot| *slot)
            .is_some_and(|cb| cb.call(date))
    }

    pub fn is_outside_visible_months(&self, date: CalendarDate) -> bool {
        !self
            .months
            .read()
            .iter()
            .any(|month| month.value.is_same_month(date))
    }

    pub fn tabbable_date(&self) -> CalendarDate {
        let placeholder = self.current_placeholder();
        let months = self.current_months();
        resolve_tabbable_date(placeholder, &months, |d| self.is_date_disabled(d))
    }

    pub fn ensure_valid_initial_placeholder(&mut self) {
        let placeholder = *self.placeholder.peek();
        let months = self.months.peek().clone();
        let next =
            ensure_non_disabled_placeholder(placeholder, &months, |d| self.is_date_disabled(d));
        if next != placeholder {
            self.set_placeholder_internal(next, false);
        }
    }

    pub fn heading_value(&self) -> String {
        let cfg = self.config.read();
        let month_dates: Vec<CalendarDate> = self.months.read().iter().map(|m| m.value).collect();
        cfg.locale
            .heading_label(&month_dates, cfg.month_format, cfg.year_format)
    }

    pub fn full_calendar_label(&self) -> String {
        let label = self.config.read().calendar_label.clone();
        format!("{label} {}", self.heading_value())
    }

    pub fn weekdays(&self) -> Vec<String> {
        let cfg = self.config.read();
        let months = self.months.read();
        if let Some(first) = months.first() {
            visible_weekday_headers(first, &cfg.locale, cfg.weekday_format)
        } else {
            Vec::new()
        }
    }

    pub fn default_years(&self) -> Vec<i32> {
        let cfg = self.config.read();
        let initial_year = *self.initial_placeholder_year.read();
        let current_year = self.today_date.read().map_or(initial_year, |t| t.year);
        default_year_range(initial_year, current_year, cfg.min_value, cfg.max_value)
    }

    pub fn is_prev_disabled(&self) -> bool {
        let cfg = self.config.read();
        let months = self.months.read();
        is_prev_page_disabled(&months, cfg.min_value, cfg.disabled)
    }

    pub fn is_next_disabled(&self) -> bool {
        let cfg = self.config.read();
        let months = self.months.read();
        is_next_page_disabled(&months, cfg.max_value, cfg.disabled)
    }

    pub fn rebuild_months_from(&mut self, start_month: CalendarDate) {
        let cfg = self.config.read().clone();
        let next = build_visible_months(
            start_month,
            cfg.number_of_months,
            cfg.effective_week_starts_on(),
            cfg.fixed_weeks,
        );
        let next_visible = visible_today_in_months(*self.today_date.peek(), &next);
        self.months.set(next);
        sync_signal(&mut self.visible_today, next_visible);
    }

    pub fn set_placeholder(&mut self, next: CalendarDate) {
        self.set_placeholder_internal(next, true);
    }

    pub(crate) fn set_placeholder_internal(
        &mut self,
        next: CalendarDate,
        rebuild_if_outside: bool,
    ) -> bool {
        let ctx = current_change_context()
            .unwrap_or_else(|| ChangeContext::new(ChangeReason::Navigation, ChangeSource::Mouse));
        let outcome = self.placeholder_ctl.set_with_context(next, ctx);
        if outcome.is_canceled() {
            cancel_current_agent_action();
            return false;
        }
        if outcome.is_committed() && rebuild_if_outside {
            let in_view = self
                .months
                .peek()
                .iter()
                .any(|m| m.value.is_same_month(next));
            if !in_view {
                self.rebuild_months_from(next);
            }
        }
        outcome.is_committed()
    }

    /// Unified paging transition: `sign < 0` pages backward, `sign > 0` pages forward.
    pub fn page_by(&mut self, sign: i32) {
        if sign == 0
            || (sign < 0 && self.is_prev_disabled())
            || (sign > 0 && self.is_next_disabled())
        {
            return;
        }
        let cfg = self.config.read().clone();
        let step = if cfg.paged_navigation {
            cfg.number_of_months.max(1) as i32
        } else {
            1
        };
        let first = self
            .months
            .peek()
            .first()
            .map_or(*self.placeholder.peek(), |m| m.value);
        let new_first = first.add_months_clamped(step * sign.signum());
        if self.set_placeholder_internal(new_first, false) {
            self.rebuild_months_from(new_first);
        }
    }

    pub fn prev_page(&mut self) {
        self.page_by(-1);
    }

    pub fn next_page(&mut self) {
        self.page_by(1);
    }

    pub fn set_month(&mut self, month: u8) {
        if self.config.read().disabled {
            return;
        }
        *self.pending_focus_target.borrow_mut() = None;
        let next = self.placeholder.peek().with_month_clamped(month);
        self.set_placeholder(next);
    }

    pub fn set_year(&mut self, year: i32) {
        if self.config.read().disabled {
            return;
        }
        *self.pending_focus_target.borrow_mut() = None;
        let next = self.placeholder.peek().with_year_clamped(year);
        self.set_placeholder(next);
    }

    pub fn handle_nav_key_target(
        &mut self,
        current_date: CalendarDate,
        key: CalendarNavKey,
    ) -> Option<CalendarDate> {
        let cfg = self.config.read().clone();
        let months = self.months.peek().clone();
        let nav = resolve_grid_navigation(
            current_date,
            &months,
            cfg.number_of_months,
            cfg.effective_week_starts_on(),
            cfg.dir,
            key,
            cfg.min_value,
            cfg.max_value,
            cfg.disabled,
            cfg.disable_days_outside_month,
            |d| self.is_date_disabled(d),
        )?;

        if !self.placeholder_ctl.is_controlled()
            && nav.paged
            && let Some(view_start) = nav.next_view_start
        {
            self.rebuild_months_from(view_start);
        }
        self.set_placeholder_internal(nav.next_placeholder, !nav.paged);

        if nav.paged {
            *self.pending_focus_target.borrow_mut() = Some(nav.target_date);
            let next_rev = self.pending_focus_rev.peek().wrapping_add(1);
            self.pending_focus_rev.set(next_rev);
        } else {
            *self.pending_focus_target.borrow_mut() = None;
            let target_month_idx = self.month_index_for(nav.target_date);
            let target_id = self.resolve_day_id(target_month_idx, nav.target_date);
            self.host
                .focus()
                .focus_by_id(&target_id, FocusRequest::keyboard().with_prevent_scroll(true));
        }
        Some(nav.target_date)
    }

    pub fn root_attrs_with_invalid(
        &self,
        is_invalid: bool,
        custom_id: Option<String>,
    ) -> CalendarRootAttrs {
        let cfg = self.config.read();
        let id = custom_id.unwrap_or_else(|| (self.root_dom_id)());
        CalendarRootAttrs::new(
            id,
            self.kind,
            self.full_calendar_label(),
            cfg.dir,
            is_invalid,
            cfg.disabled,
            cfg.read_only,
        )
    }

    pub fn header_attrs(&self, custom_id: Option<String>) -> CalendarHeaderAttrs {
        let id = custom_id.unwrap_or_else(|| self.rels.header_id().to_string());
        CalendarHeaderAttrs::new(id, self.kind, self.disabled(), self.read_only())
    }

    pub fn heading_attrs(&self, custom_id: Option<String>) -> CalendarHeadingAttrs {
        let id = custom_id.unwrap_or_else(|| self.rels.heading_id().to_string());
        CalendarHeadingAttrs::new(id, self.kind, self.disabled(), self.read_only())
    }

    pub fn prev_button_attrs(&self, custom_id: Option<String>) -> CalendarNavButtonAttrs {
        let id = custom_id.unwrap_or_else(|| self.rels.prev_button_id().to_string());
        CalendarNavButtonAttrs::prev(id, self.kind, self.is_prev_disabled())
    }

    pub fn next_button_attrs(&self, custom_id: Option<String>) -> CalendarNavButtonAttrs {
        let id = custom_id.unwrap_or_else(|| self.rels.next_button_id().to_string());
        CalendarNavButtonAttrs::next(id, self.kind, self.is_next_disabled())
    }

    pub fn grid_attrs(&self, month_idx: usize, custom_id: Option<String>) -> CalendarGridAttrs {
        let id = custom_id.unwrap_or_else(|| self.rels.grid_id(month_idx));
        CalendarGridAttrs::new(id, self.kind, self.disabled(), self.read_only())
    }

    pub fn subpart_attrs(
        &self,
        part: CalendarPart,
        default_id: String,
        custom_id: Option<String>,
    ) -> CalendarSubpartAttrs {
        CalendarSubpartAttrs::new(
            custom_id.unwrap_or(default_id),
            self.kind,
            part,
            self.disabled(),
            self.read_only(),
        )
    }

    pub fn month_select_attrs(
        &self,
        custom_id: Option<String>,
        aria_label: Option<String>,
        disabled: bool,
    ) -> CalendarSelectAttrs {
        let id = custom_id.unwrap_or_else(|| self.rels.month_select_id().to_string());
        CalendarSelectAttrs::month(id, self.kind, aria_label, self.disabled() || disabled)
    }

    pub fn year_select_attrs(
        &self,
        custom_id: Option<String>,
        aria_label: Option<String>,
        disabled: bool,
    ) -> CalendarSelectAttrs {
        let id = custom_id.unwrap_or_else(|| self.rels.year_select_id().to_string());
        CalendarSelectAttrs::year(id, self.kind, aria_label, self.disabled() || disabled)
    }

    pub fn month_options(&self, format: MonthFormat) -> Vec<CalendarSelectOption> {
        let locale = &self.config.read().locale;
        build_calendar_month_options(None, locale, format)
    }

    pub fn year_options(&self, format: YearFormat) -> Vec<CalendarSelectOption> {
        let years = self.default_years();
        let locale = &self.config.read().locale;
        build_calendar_year_options(&years, locale, format)
    }
}

/// Reactive runtime for `Calendar`.
#[derive(Clone)]
pub struct CalendarRuntime {
    pub base: CalendarBaseRuntime,
    pub def: Signal<CalendarDefinition>,
    pub value: Signal<Option<CalendarDate>>,
    pub value_ctl: ControllableSignal<Option<CalendarDate>>,
    pub values: Signal<Vec<CalendarDate>>,
    pub values_ctl: ControllableSignal<Vec<CalendarDate>>,
    pub on_date_select: CopyValue<Option<EventHandler<CalendarDate>>>,
}

impl Deref for CalendarRuntime {
    type Target = CalendarBaseRuntime;

    #[inline]
    fn deref(&self) -> &Self::Target {
        &self.base
    }
}

impl DerefMut for CalendarRuntime {
    #[inline]
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.base
    }
}

impl CalendarRuntime {
    pub fn is_date_selected(&self, date: CalendarDate) -> bool {
        let mode = self.def.read().mode;
        match mode {
            CalendarMode::Single => self.value.read().is_some_and(|d| d == date),
            CalendarMode::Multiple => self.values.read().contains(&date),
        }
    }

    pub fn is_invalid(&self) -> bool {
        let mode = self.def.read().mode;
        match mode {
            CalendarMode::Single => self
                .value
                .read()
                .is_some_and(|d| self.is_date_disabled(d) || self.is_date_unavailable(d)),
            CalendarMode::Multiple => self
                .values
                .read()
                .iter()
                .any(|d| self.is_date_disabled(*d) || self.is_date_unavailable(*d)),
        }
    }

    pub fn snapshot(&self) -> CalendarSnapshot {
        CalendarSnapshot {
            locale: self.locale(),
            placeholder: self.current_placeholder(),
            months: self.current_months(),
            weekdays: self.weekdays(),
            heading: self.heading_value(),
            full_label: self.full_calendar_label(),
            is_invalid: self.is_invalid(),
            is_prev_disabled: self.is_prev_disabled(),
            is_next_disabled: self.is_next_disabled(),
            tabbable_date: self.tabbable_date(),
        }
    }

    pub fn activate_date(&mut self, date: CalendarDate) {
        let def = self.def.read().clone();
        let is_disabled = self.is_date_disabled(date);
        let is_unavailable = self.is_date_unavailable(date);

        match def.mode {
            CalendarMode::Single => {
                let prev = *self.value.peek();
                let Some(update) = apply_single_click(
                    prev,
                    date,
                    def.prevent_deselect,
                    def.read_only,
                    is_disabled,
                    is_unavailable,
                    &def.locale,
                ) else {
                    return;
                };
                let ctx = current_change_context().unwrap_or_else(|| {
                    ChangeContext::new(ChangeReason::Selection, ChangeSource::Mouse)
                });
                let outcome = self.value_ctl.set_with_context(update.next_value, ctx);
                if outcome.is_canceled() {
                    cancel_current_agent_action();
                    return;
                }
                if outcome.is_committed() {
                    if let Some(next_ph) = update.next_placeholder {
                        self.set_placeholder(next_ph);
                    }
                    self.announcement.set(update.announcement);
                }
                if outcome.is_accepted()
                    && let Some(selected) = update.date_selected
                    && let Some(handler) =
                        self.on_date_select.try_read().ok().and_then(|slot| *slot)
                {
                    handler.call(selected);
                }
            }
            CalendarMode::Multiple => {
                let prev = self.values.peek().clone();
                let Some(update) = apply_multiple_click(
                    &prev,
                    date,
                    def.prevent_deselect,
                    def.max_days,
                    def.read_only,
                    is_disabled,
                    is_unavailable,
                ) else {
                    return;
                };
                let ctx = current_change_context().unwrap_or_else(|| {
                    ChangeContext::new(ChangeReason::Selection, ChangeSource::Mouse)
                });
                let outcome = self.values_ctl.set_with_context(update.next_values, ctx);
                if outcome.is_canceled() {
                    cancel_current_agent_action();
                    return;
                }
                if outcome.is_committed()
                    && let Some(next_ph) = update.next_placeholder
                {
                    self.set_placeholder(next_ph);
                }
            }
        }
    }

    pub fn handle_nav_key(&mut self, current_date: CalendarDate, key: CalendarNavKey) -> bool {
        self.base.handle_nav_key_target(current_date, key).is_some()
    }

    pub fn root_attrs(&self, custom_id: Option<String>) -> CalendarRootAttrs {
        self.base
            .root_attrs_with_invalid(self.is_invalid(), custom_id)
    }

    pub fn cell_attrs(
        &self,
        date: CalendarDate,
        month: CalendarDate,
        custom_id: Option<String>,
    ) -> CalendarCellAttrs {
        let cfg = self.config.read();
        let month_idx = self.month_index_for(month);
        let id = custom_id.unwrap_or_else(|| self.rels.cell_id(month_idx, date));
        let is_outside_month = !date.is_same_month(month);
        CalendarCellAttrs::new(
            id,
            date,
            self.is_date_selected(date),
            self.is_date_disabled(date),
            self.is_date_unavailable(date),
            self.visible_today.read().is_some_and(|t| date == t),
            is_outside_month,
            self.is_outside_visible_months(date),
            date == self.current_placeholder(),
            cfg.disable_days_outside_month,
        )
    }

    pub fn day_attrs(
        &self,
        date: CalendarDate,
        month: CalendarDate,
        cell_attrs: &CalendarCellAttrs,
        custom_id: Option<String>,
    ) -> CalendarDayAttrs {
        let cfg = self.config.read();
        let month_idx = self.month_index_for(month);
        let id = custom_id.unwrap_or_else(|| self.rels.day_id(month_idx, date));
        let is_tabbable = date == self.tabbable_date();
        CalendarDayAttrs::from_cell(id, date, &cfg.locale, cell_attrs, is_tabbable)
    }

    pub fn cell_snapshot(
        &self,
        date: CalendarDate,
        month: CalendarDate,
        cell_attrs: &CalendarCellAttrs,
    ) -> CalendarCellSnapshot {
        CalendarCellSnapshot {
            date,
            month,
            day_text: date.day.to_string(),
            is_disabled: cell_attrs.data_disabled.is_some(),
            is_unavailable: cell_attrs.data_unavailable.is_some(),
            is_selected: cell_attrs.data_selected.is_some(),
            is_today: cell_attrs.data_today.is_some(),
            is_outside_month: cell_attrs.data_outside_month.is_some(),
            is_outside_visible_months: cell_attrs.data_outside_visible_months.is_some(),
            is_focused: cell_attrs.data_focused.is_some(),
        }
    }
}

#[derive(Clone)]
pub struct CalendarContext {
    pub runtime: CalendarRuntime,
}

impl CalendarContext {
    pub fn snapshot(&self) -> CalendarSnapshot {
        self.runtime.snapshot()
    }

    pub fn months(&self) -> Vec<CalendarMonth> {
        self.runtime.current_months()
    }

    pub fn weekdays(&self) -> Vec<String> {
        self.runtime.weekdays()
    }

    pub fn heading(&self) -> String {
        self.runtime.heading_value()
    }

    pub fn prev_page(&mut self) {
        self.runtime.prev_page();
    }

    pub fn next_page(&mut self) {
        self.runtime.next_page();
    }

    pub fn current_month(&self) -> u8 {
        self.runtime.current_month()
    }

    pub fn current_year(&self) -> i32 {
        self.runtime.current_year()
    }

    pub fn set_month(&mut self, month: u8) {
        self.runtime.set_month(month);
    }

    pub fn set_year(&mut self, year: i32) {
        self.runtime.set_year(year);
    }

    pub fn default_years(&self) -> Vec<i32> {
        self.runtime.default_years()
    }

    pub fn month_options(&self, format: MonthFormat) -> Vec<CalendarSelectOption> {
        self.runtime.month_options(format)
    }

    pub fn year_options(&self, format: YearFormat) -> Vec<CalendarSelectOption> {
        self.runtime.year_options(format)
    }
}

pub fn use_calendar_context() -> CalendarContext {
    use_context::<CalendarContext>()
}

pub fn try_use_calendar_context() -> Option<CalendarContext> {
    try_consume_context::<CalendarContext>()
}

#[derive(Clone)]
pub struct CalendarSharedContext {
    pub runtime: CalendarBaseRuntime,
}

pub fn use_calendar_shared_context() -> CalendarSharedContext {
    use_context::<CalendarSharedContext>()
}

pub fn try_use_calendar_shared_context() -> Option<CalendarSharedContext> {
    try_consume_context::<CalendarSharedContext>()
}

/// Host-neutral initialization specification for [`use_calendar_runtime_with_host`].
pub struct CalendarRuntimeInit {
    pub id: Option<String>,
    pub mode: CalendarMode,
    pub value: Option<Option<CalendarDate>>,
    pub default_value: Option<CalendarDate>,
    pub on_value_change: Option<EventHandler<Option<CalendarDate>>>,
    pub on_value_change_details: Option<EventHandler<ChangeEvent<Option<CalendarDate>>>>,
    pub values: Option<Vec<CalendarDate>>,
    pub default_values: Option<Vec<CalendarDate>>,
    pub on_values_change: Option<EventHandler<Vec<CalendarDate>>>,
    pub on_values_change_details: Option<EventHandler<ChangeEvent<Vec<CalendarDate>>>>,
    pub on_date_select: Option<EventHandler<CalendarDate>>,
    pub max_days: Option<usize>,
    pub placeholder: Option<CalendarDate>,
    pub default_placeholder: Option<CalendarDate>,
    pub today: Option<CalendarDate>,
    pub on_placeholder_change: Option<EventHandler<CalendarDate>>,
    pub on_placeholder_change_details: Option<EventHandler<ChangeEvent<CalendarDate>>>,
    pub min_value: Option<CalendarDate>,
    pub max_value: Option<CalendarDate>,
    pub disabled: bool,
    pub read_only: bool,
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
    pub is_date_disabled: Option<Callback<CalendarDate, bool>>,
    pub is_date_unavailable: Option<Callback<CalendarDate, bool>>,
}

/// Initializes a [`CalendarRuntime`], wires controllable value/placeholder signals, definition
/// sync, value-to-placeholder tracking, and provides [`CalendarContext`] + [`CalendarSharedContext`].
pub fn use_calendar_runtime_with_host(
    init: CalendarRuntimeInit,
    host: HostHandle,
) -> CalendarRuntime {
    let CalendarRuntimeInit {
        id,
        mode,
        value,
        default_value,
        on_value_change,
        on_value_change_details,
        values,
        default_values,
        on_values_change,
        on_values_change_details,
        on_date_select,
        max_days,
        placeholder,
        default_placeholder,
        today,
        on_placeholder_change,
        on_placeholder_change_details,
        min_value,
        max_value,
        disabled,
        read_only,
        prevent_deselect,
        paged_navigation,
        fixed_weeks,
        number_of_months,
        week_starts_on,
        weekday_format,
        month_format,
        year_format,
        locale,
        calendar_label,
        dir,
        disable_days_outside_month,
        initial_focus,
        is_date_disabled,
        is_date_unavailable,
    } = init;

    let resolved_dir = use_direction_context(dir);
    let resolved_locale = use_locale_context(locale);
    let pinned_today = use_today_context(today);
    let stable_id = use_stable_id(id.clone().map(Cow::Owned)).into_owned();
    let scope = use_hook(|| ScopeHandle::root("calendar").child(stable_id.clone()));
    let rels = use_hook(|| CalendarRelationships::new(scope.clone()));
    let dom_root_id = id.unwrap_or_else(|| rels.root_id().to_string());

    let value_ctl = use_controllable_signal_config_with_host(
        ControllableConfig::new(value, default_value)
            .with_explicit_default(default_value.is_some())
            .with_on_change(on_value_change)
            .with_on_change_details(on_value_change_details)
            .with_component("CalendarRoot")
            .with_prop("value"),
        host,
    );
    let value_sig = value_ctl.signal();

    let has_explicit_default_values = default_values.is_some();
    let values_ctl = use_controllable_signal_config_with_host(
        ControllableConfig::new(values, default_values.unwrap_or_default())
            .with_explicit_default(has_explicit_default_values)
            .with_on_change(on_values_change)
            .with_on_change_details(on_values_change_details)
            .with_component("CalendarRoot")
            .with_prop("values"),
        host,
    );
    let values_sig = values_ctl.signal();

    let initial_single = *value_sig.peek();
    let initial_multiple = values_sig.peek().clone();
    let initial_default_from_value = match mode {
        CalendarMode::Single => initial_single,
        CalendarMode::Multiple => initial_multiple.last().copied(),
    };

    let def = CalendarDefinition::new(scope)
        .with_mode(mode)
        .with_min_value(min_value)
        .with_max_value(max_value)
        .with_disabled(disabled)
        .with_read_only(read_only)
        .with_prevent_deselect(prevent_deselect)
        .with_paged_navigation(paged_navigation)
        .with_fixed_weeks(fixed_weeks)
        .with_number_of_months(number_of_months)
        .with_week_starts_on(week_starts_on)
        .with_weekday_format(weekday_format)
        .with_month_format(month_format)
        .with_year_format(year_format)
        .with_locale(resolved_locale)
        .with_calendar_label(calendar_label)
        .with_direction(resolved_dir)
        .with_disable_days_outside_month(disable_days_outside_month)
        .with_max_days(max_days);

    let base = use_calendar_base_runtime_with_host(
        CalendarKind::Calendar,
        rels,
        dom_root_id,
        def.config.clone(),
        placeholder,
        default_placeholder,
        initial_default_from_value,
        pinned_today,
        initial_focus,
        is_date_disabled,
        is_date_unavailable,
        on_placeholder_change,
        on_placeholder_change_details,
        host,
    );

    let mut def_sig = use_signal(|| def.clone());
    let mut on_date_select_slot = use_hook(|| CopyValue::new(on_date_select));
    on_date_select_slot.set(on_date_select);

    use_effect(use_reactive(&def, move |next_def| {
        sync_signal(&mut def_sig, next_def);
    }));

    let runtime = CalendarRuntime {
        base: base.clone(),
        def: def_sig,
        value: value_sig,
        value_ctl,
        values: values_sig,
        values_ctl,
        on_date_select: on_date_select_slot,
    };

    let mut last_single_seen = use_hook(|| CopyValue::new(initial_single));
    let mut last_multiple_seen = use_hook(|| CopyValue::new(initial_multiple));
    {
        let mut rt = runtime.clone();
        use_effect(move || {
            let mode = rt.def.read().mode;
            match mode {
                CalendarMode::Single => {
                    let current = *rt.value.read();
                    if *last_single_seen.read() != current {
                        last_single_seen.set(current);
                        if let Some(d) = current
                            && *rt.placeholder.peek() != d
                        {
                            rt.set_placeholder(d);
                        }
                    }
                }
                CalendarMode::Multiple => {
                    let current = rt.values.read().clone();
                    if *last_multiple_seen.read() != current {
                        last_multiple_seen.set(current.clone());
                        if let Some(last) = current.last().copied()
                            && *rt.placeholder.peek() != last
                        {
                            rt.set_placeholder(last);
                        }
                    }
                }
            }
            let ph = *rt.placeholder.read();
            let in_view = rt.months.peek().iter().any(|m| m.value.is_same_month(ph));
            if !in_view {
                rt.rebuild_months_from(ph);
            }
        });
    }

    use_context_provider(|| CalendarContext {
        runtime: runtime.clone(),
    });
    use_context_provider(|| CalendarSharedContext { runtime: base });

    runtime
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;
    use std::rc::Rc;

    use dioxus::prelude::*;
    use ui_sdk::foundation::date_time::{CalendarConfig, CalendarDate, CalendarNavKey};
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

    use super::{
        CalendarDefinition, CalendarKind, CalendarMode, CalendarRelationships, CalendarRuntime,
        local_today_from_host, use_calendar_base_runtime_with_host,
    };

    thread_local! {
        static RECORDED_FOCUS: RefCell<Vec<(String, FocusRequest)>> = const { RefCell::new(Vec::new()) };
    }

    struct DeterministicCalendarHost;

    impl FocusHost for DeterministicCalendarHost {
        fn focus_by_id(&self, id: &str, request: FocusRequest) {
            RECORDED_FOCUS.with(|log| log.borrow_mut().push((id.to_string(), request)));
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

    impl ClockHost for DeterministicCalendarHost {
        fn now_ms(&self) -> Option<u64> {
            Some(42_000)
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

    impl AnnounceHost for DeterministicCalendarHost {
        fn announce_polite(&self, _text: &str) {}
    }

    static DET_HOST_IMPL: DeterministicCalendarHost = DeterministicCalendarHost;

    fn det_host() -> HostHandle {
        HostHandle::new(
            next_host_lane_id(),
            &DET_HOST_IMPL,
            &DET_HOST_IMPL,
            &DET_HOST_IMPL,
        )
    }

    #[test]
    fn fm_a6_calendar_clock_host_today_focus_prevent_scroll_and_agent_cancellation() {
        RECORDED_FOCUS.with(|log| log.borrow_mut().clear());
        let host = det_host();
        assert_eq!(
            local_today_from_host(host),
            CalendarDate::new(2031, 7, 19).unwrap()
        );

        let captured: Rc<RefCell<Option<CalendarRuntime>>> = Rc::new(RefCell::new(None));
        let captured_probe = Rc::clone(&captured);

        let mut dom = VirtualDom::new_with_props(
            move |()| {
                let scope = ScopeHandle::root("cal-fm-a6");
                let rels = CalendarRelationships::new(scope.clone());
                let cfg = CalendarConfig::default();
                let def = CalendarDefinition::new(scope).with_mode(CalendarMode::Single);
                let base = use_calendar_base_runtime_with_host(
                    CalendarKind::Calendar,
                    rels,
                    String::from("cal-fm-a6-root"),
                    cfg,
                    None,
                    None,
                    None,
                    None,
                    false,
                    None,
                    None,
                    None,
                    None,
                    host,
                );
                let cancel_details = EventHandler::new(|evt: ChangeEvent<Option<CalendarDate>>| {
                    evt.cancel();
                });
                let value_ctl = use_controllable_signal_config_with_host(
                    ControllableConfig::new(None, None::<CalendarDate>)
                        .with_on_change_details(Some(cancel_details))
                        .with_component("CalendarRoot")
                        .with_prop("value"),
                    host,
                );
                let values_ctl = use_controllable_signal_config_with_host(
                    ControllableConfig::new(None, Vec::<CalendarDate>::new())
                        .with_component("CalendarRoot")
                        .with_prop("values"),
                    host,
                );
                let rt = CalendarRuntime {
                    base,
                    def: use_signal(|| def),
                    value: value_ctl.signal(),
                    value_ctl,
                    values: values_ctl.signal(),
                    values_ctl,
                    on_date_select: use_hook(|| CopyValue::new(None)),
                };
                *captured_probe.borrow_mut() = Some(rt);
                rsx! { div {} }
            },
            (),
        );
        dom.rebuild_in_place();
        // Flush post-hydration effect so `ClockHost::local_today_ymd()` hydrates `today_date`.
        dom.render_immediate(&mut dioxus::core::NoOpMutations);

        let mut rt = captured.borrow().clone().expect("runtime captured");
        assert_eq!(
            *rt.today_date.peek(),
            Some(CalendarDate::new(2031, 7, 19).unwrap()),
            "unpinned calendar must hydrate today_date from ClockHost::local_today_ymd()"
        );
        assert_eq!(
            *rt.placeholder.peek(),
            CalendarDate::new(2031, 7, 19).unwrap(),
            "unpinned calendar placeholder must hydrate from ClockHost::local_today_ymd()"
        );

        // Keyboard navigation within month must dispatch FocusRequest { Keyboard, prevent_scroll: true }.
        assert!(rt.handle_nav_key(
            CalendarDate::new(2031, 7, 19).unwrap(),
            CalendarNavKey::Right,
        ));
        assert_eq!(
            *rt.placeholder.peek(),
            CalendarDate::new(2031, 7, 20).unwrap()
        );
        let recorded = RECORDED_FOCUS.with(|log| log.borrow().clone());
        assert_eq!(recorded.len(), 1);
        assert_eq!(
            recorded[0].1,
            FocusRequest {
                origin: FocusOrigin::Keyboard,
                prevent_scroll: true,
            }
        );

        // Agent dispatch cancellation must propagate when on_value_change_details calls prevent_default().
        let _guard = enter_agent_dispatch_scope(ChangeContext::new(
            ChangeReason::Selection,
            ChangeSource::Programmatic,
        ));
        assert!(!is_current_agent_action_canceled());
        rt.activate_date(CalendarDate::new(2031, 7, 20).unwrap());
        assert!(
            is_current_agent_action_canceled(),
            "canceled calendar value change must mark current agent dispatch scope canceled"
        );
        assert_eq!(*rt.value.peek(), None);
    }
}

