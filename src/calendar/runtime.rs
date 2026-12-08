use std::{
    cell::{Cell, RefCell},
    collections::HashMap,
    ops::{Deref, DerefMut},
    rc::Rc,
};

use dioxus::prelude::keyboard_types::{Key, NamedKey};
use dioxus::prelude::*;
use ui_sdk::kernel::{ChangeContext, ChangeEvent, ChangeReason, ChangeSource};

pub use crate::foundation::browser::local_today;

use crate::{
    agent::{cancel_current_agent_action, current_change_context},
    foundation::{
        browser::{FocusOptions, focus_element_by_id, focus_element_sync_or_defer},
        date_time::{
            CalendarConfig, CalendarDate, CalendarLocale, CalendarMonth, CalendarNavKey,
            MonthFormat, YearFormat, build_visible_months, default_placeholder_date,
            default_year_range, ensure_non_disabled_placeholder, is_next_page_disabled,
            is_prev_page_disabled, resolve_grid_navigation, resolve_tabbable_date,
            visible_weekday_headers,
        },
        state::{
            ControllableConfig, ControllableSignal, sync_signal, use_controllable_signal_config,
        },
    },
};

pub(crate) fn calendar_locale_tag(locale: &CalendarLocale) -> &'static str {
    match locale {
        CalendarLocale::EnUs => "en-US",
        CalendarLocale::EnGb => "en-GB",
        CalendarLocale::KoKr => "ko-KR",
        CalendarLocale::Iso => "iso",
        CalendarLocale::Custom(_) => "custom",
    }
}

pub(crate) fn parse_agent_range_arg<T, F>(
    args: &std::collections::BTreeMap<String, crate::agent::SnapshotValue>,
    parse: F,
    kind_label: &str,
) -> Result<(Option<T>, Option<T>), String>
where
    F: Fn(&str) -> Option<T>,
{
    use crate::agent::SnapshotValue;

    let parse_opt = |val: Option<&SnapshotValue>| -> Result<Option<T>, String> {
        match val {
            None | Some(SnapshotValue::Null) => Ok(None),
            Some(SnapshotValue::Text(raw)) => {
                let trimmed = raw.trim();
                if trimmed.is_empty() {
                    return Ok(None);
                }
                parse(trimmed)
                    .map(Some)
                    .ok_or_else(|| format!("invalid ISO {kind_label}: {raw}"))
            }
            Some(_) => Err(format!("expected ISO {kind_label} string or null")),
        }
    };

    if args.contains_key("start") || args.contains_key("end") {
        let start = parse_opt(args.get("start"))?;
        let end = parse_opt(args.get("end"))?;
        return Ok((start, end));
    }

    match args.get("value") {
        Some(SnapshotValue::Null) => Ok((None, None)),
        Some(SnapshotValue::Map(map)) => {
            let start = parse_opt(map.get("start"))?;
            let end = parse_opt(map.get("end"))?;
            Ok((start, end))
        }
        Some(SnapshotValue::Text(raw)) => {
            let trimmed = raw.trim();
            if let Some((s, e)) = trimmed.split_once("..").or_else(|| trimmed.split_once('/')) {
                let start = if s.trim().is_empty() {
                    None
                } else {
                    Some(parse(s.trim()).ok_or_else(|| format!("invalid ISO {kind_label}: {s}"))?)
                };
                let end = if e.trim().is_empty() {
                    None
                } else {
                    Some(parse(e.trim()).ok_or_else(|| format!("invalid ISO {kind_label}: {e}"))?)
                };
                Ok((start, end))
            } else {
                Err(format!(
                    "expected `start`/`end` or range string for {kind_label}"
                ))
            }
        }
        _ => Err(format!(
            "missing range arguments (`start`/`end` or `value`) for {kind_label}"
        )),
    }
}

pub(crate) fn range_snapshot_value(
    start: Option<String>,
    end: Option<String>,
) -> crate::agent::SnapshotValue {
    use crate::agent::SnapshotValue;
    let mut map = std::collections::BTreeMap::new();
    map.insert(
        String::from("start"),
        start
            .map(SnapshotValue::Text)
            .unwrap_or(SnapshotValue::Null),
    );
    map.insert(
        String::from("end"),
        end.map(SnapshotValue::Text).unwrap_or(SnapshotValue::Null),
    );
    SnapshotValue::Map(map)
}

use super::{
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
};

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
pub(crate) struct CalendarViewConfig {
    pub week_starts_on: crate::foundation::date_time::Weekday,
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
    let parent = use_hook(|| try_consume_context::<CalendarTodayContext>());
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
pub(crate) fn initial_deterministic_today(pinned_today: Option<CalendarDate>) -> CalendarDate {
    pinned_today.unwrap_or(DETERMINISTIC_FALLBACK_TODAY)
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

/// Shared base runtime embedded in both [`CalendarRuntime`] and
/// [`crate::range_calendar::RangeCalendarRuntime`], eliminating the 2-arm dispatch enum.
#[derive(Clone)]
pub struct CalendarBaseRuntime {
    pub kind: CalendarKind,
    pub config: Signal<CalendarConfig>,
    pub rels: CalendarRelationships,
    pub root_dom_id: Signal<String>,
    pub placeholder: Signal<CalendarDate>,
    pub(crate) placeholder_ctl: ControllableSignal<CalendarDate>,
    pub months: Signal<Vec<CalendarMonth>>,
    pub announcement: Signal<String>,
    pub today_date: Signal<Option<CalendarDate>>,
    pub(crate) visible_today: Signal<Option<CalendarDate>>,
    pub initial_placeholder_year: Signal<i32>,
    pub is_date_disabled_cb: CopyValue<Option<Callback<CalendarDate, bool>>>,
    pub is_date_unavailable_cb: CopyValue<Option<Callback<CalendarDate, bool>>>,
    pub predicate_rev: Signal<u64>,
    pub day_id_overrides: Rc<RefCell<HashMap<(usize, CalendarDate), (u64, String)>>>,
    pub(crate) next_day_id_token: Rc<Cell<u64>>,
    pub(crate) pending_focus_target: Rc<RefCell<Option<CalendarDate>>>,
    pub(crate) pending_focus_rev: Signal<u64>,
    pub(crate) last_view_config: CopyValue<CalendarViewConfig>,
}

/// Hook initializing a [`CalendarBaseRuntime`] with synchronous frame-1 SSR month grid &
/// non-disabled placeholder resolution and guarded `use_effect` prop reconciliation.
#[allow(clippy::too_many_arguments)]
pub(crate) fn use_calendar_base_runtime(
    kind: CalendarKind,
    rels: CalendarRelationships,
    dom_root_id: String,
    config: CalendarConfig,
    placeholder_prop: Option<CalendarDate>,
    default_placeholder: Option<CalendarDate>,
    initial_default_from_value: Option<CalendarDate>,
    pinned_today: Option<CalendarDate>,
    initial_focus: bool,
    is_date_disabled: Option<Callback<CalendarDate, bool>>,
    is_date_unavailable: Option<Callback<CalendarDate, bool>>,
    on_placeholder_change: Option<EventHandler<CalendarDate>>,
    on_placeholder_change_details: Option<EventHandler<ChangeEvent<CalendarDate>>>,
) -> CalendarBaseRuntime {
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
    let placeholder_ctl = use_controllable_signal_config(
        ControllableConfig::new(placeholder_prop, initial_placeholder)
            .with_explicit_default(default_placeholder.is_some())
            .with_on_change(on_placeholder_change)
            .with_on_change_details(on_placeholder_change_details)
            .with_component(component_name)
            .with_prop("placeholder"),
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
            let resolved_today = pinned.unwrap_or_else(local_today);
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
                focus_element_by_id(&day_id);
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
                focus_element_sync_or_defer(&target_id, FocusOptions::new(true));
            }
        });
    }

    base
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

    pub(crate) fn alloc_day_id_token(&self) -> u64 {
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
            focus_element_sync_or_defer(&target_id, FocusOptions::new(true));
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
    pub(crate) value_ctl: ControllableSignal<Option<CalendarDate>>,
    pub values: Signal<Vec<CalendarDate>>,
    pub(crate) values_ctl: ControllableSignal<Vec<CalendarDate>>,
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

#[cfg(test)]
mod tests {
    use std::{
        future::Future,
        pin::Pin,
        task::{Context, Waker},
    };

    use super::*;
    use crate::{
        calendar::components::{
            CalendarCell, CalendarDay, CalendarGrid, CalendarGridBody, CalendarGridRow,
            CalendarRoot,
        },
        date_picker::{
            DatePickerCalendar, DatePickerCell, DatePickerContentStatic, DatePickerDay,
            DatePickerGrid, DatePickerGridBody, DatePickerGridRow, DatePickerRoot,
            DatePickerTrigger,
        },
        foundation::{
            date_time::DateValue,
            overlay::{active_overlay_layers_snapshot, unregister_active_overlay_layer},
        },
    };

    struct Slot<T>(Rc<RefCell<Option<T>>>);

    impl<T> Clone for Slot<T> {
        fn clone(&self) -> Self {
            Self(Rc::clone(&self.0))
        }
    }

    impl<T> PartialEq for Slot<T> {
        fn eq(&self, other: &Self) -> bool {
            Rc::ptr_eq(&self.0, &other.0)
        }
    }

    impl<T> Slot<T> {
        fn new() -> Self {
            Self(Rc::new(RefCell::new(None)))
        }

        fn set(&self, val: T) {
            *self.0.borrow_mut() = Some(val);
        }

        fn get(&self) -> Option<T>
        where
            T: Clone,
        {
            self.0.borrow().clone()
        }
    }

    fn d(y: i32, m: u8, day: u8) -> CalendarDate {
        CalendarDate::new(y, m, day).expect("valid test date")
    }

    fn poll_once<F: Future>(fut: F) {
        let waker = Waker::noop();
        let mut cx = Context::from_waker(waker);
        let mut fut = std::pin::pin!(fut);
        let _ = Pin::as_mut(&mut fut).poll(&mut cx);
    }

    fn flush_vdom(dom: &mut VirtualDom) {
        for _ in 0..16 {
            poll_once(dom.wait_for_work());
            dom.render_immediate(&mut dioxus::core::NoOpMutations);
        }
    }

    fn clear_active_overlay_stack() {
        for layer_id in active_overlay_layers_snapshot() {
            unregister_active_overlay_layer(&layer_id);
        }
    }

    #[component]
    fn CaptureCalendarRuntime(slot: Slot<CalendarRuntime>) -> Element {
        let ctx = use_calendar_context();
        slot.set(ctx.runtime.clone());
        rsx! {}
    }

    #[test]
    fn d1_day_id_override_token_guards_stale_drop_and_allows_matching_cleanup() {
        #[component]
        fn Host(rt_slot: Slot<CalendarRuntime>) -> Element {
            rsx! {
                CalendarRoot {
                    id: "d1-unit-cal",
                    locale: CalendarLocale::EnUs,
                    default_placeholder: d(2024, 1, 15),
                    CaptureCalendarRuntime { slot: rt_slot }
                }
            }
        }

        let rt_slot = Slot::new();
        let mut dom = VirtualDom::new_with_props(
            Host,
            HostProps {
                rt_slot: rt_slot.clone(),
            },
        );
        dom.rebuild_in_place();

        let rt = rt_slot.get().expect("calendar runtime captured");
        let feb1 = d(2024, 2, 1);

        let stale_row4_token = rt.base.alloc_day_id_token();
        let fresh_row0_token = rt.base.alloc_day_id_token();
        assert_eq!(stale_row4_token, 1);
        assert_eq!(fresh_row0_token, 2);

        // Stale row-4 mounts first, then new month row-0 mounts the same (0, feb1) before row-4 drops.
        rt.base
            .register_day_id(0, feb1, stale_row4_token, String::from("row4-feb1"));
        assert_eq!(rt.base.resolve_day_id(0, feb1), "row4-feb1");

        rt.base
            .register_day_id(0, feb1, fresh_row0_token, String::from("row0-feb1"));
        assert_eq!(rt.base.resolve_day_id(0, feb1), "row0-feb1");

        // Stale row-4 drop must not remove row-0's newer registration.
        rt.base.unregister_day_id(0, feb1, stale_row4_token);
        assert_eq!(rt.base.resolve_day_id(0, feb1), "row0-feb1");

        // Matching owner token removes the override and restores the default relationship ID.
        rt.base.unregister_day_id(0, feb1, fresh_row0_token);
        assert_eq!(rt.base.resolve_day_id(0, feb1), rt.base.rels.day_id(0, feb1));
    }

    #[test]
    fn d2_controlled_placeholder_pending_focus_waits_for_target_month_and_resolves_day_id() {
        #[component]
        fn ControlledHost(
            rt_slot: Slot<CalendarRuntime>,
            ph_slot: Slot<Signal<CalendarDate>>,
            requested_slot: Slot<CalendarDate>,
        ) -> Element {
            let placeholder = use_signal(|| d(2024, 1, 31));
            ph_slot.set(placeholder);
            let requested_cb = requested_slot.clone();
            let rt_render = rt_slot.clone();
            rsx! {
                CalendarRoot {
                    id: "d2-unit-cal",
                    locale: CalendarLocale::EnUs,
                    placeholder: Some(placeholder()),
                    on_placeholder_change: move |next: CalendarDate| {
                        requested_cb.set(next);
                    },
                    render_children: move |snap: CalendarSnapshot| {
                        let rt_for_probe = rt_render.clone();
                        rsx! {
                            CaptureCalendarRuntime { slot: rt_for_probe }
                            for (m_idx, month) in snap.months.iter().enumerate() {
                                CalendarGrid {
                                    key: "{m_idx}",
                                    month_idx: Some(m_idx),
                                    CalendarGridBody {
                                        for (r_idx, week) in month.weeks.iter().enumerate() {
                                            CalendarGridRow {
                                                key: "{r_idx}",
                                                for date in week.iter().copied() {
                                                    CalendarCell {
                                                        key: "{date}",
                                                        date,
                                                        month: month.value,
                                                        CalendarDay {
                                                            id: "d2-day-{m_idx}-{date}",
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }

        let rt_slot = Slot::new();
        let ph_slot = Slot::new();
        let requested_slot = Slot::new();
        let mut dom = VirtualDom::new_with_props(
            ControlledHost,
            ControlledHostProps {
                rt_slot: rt_slot.clone(),
                ph_slot: ph_slot.clone(),
                requested_slot: requested_slot.clone(),
            },
        );
        dom.rebuild_in_place();
        flush_vdom(&mut dom);

        let mut rt = rt_slot.get().expect("calendar runtime captured");
        let jan31 = d(2024, 1, 31);
        let feb1 = d(2024, 2, 1);

        // Frame 1: ArrowRight crosses Jan 31 -> Feb 1, requesting controlled placeholder update.
        let nav_target = dom.in_scope(ScopeId::APP, || {
            rt.base.handle_nav_key_target(jan31, CalendarNavKey::Right)
        });
        assert_eq!(nav_target, Some(feb1));
        assert_eq!(requested_slot.get(), Some(feb1));

        // Flush effects BEFORE parent commits the controlled placeholder update.
        // `months` still shows January 2024, so `pending_focus_target` must stay intact.
        flush_vdom(&mut dom);
        let month_before_commit = dom.in_scope(ScopeId::APP, || rt.base.months.peek()[0].value.month);
        assert_eq!(month_before_commit, 1);
        assert_eq!(*rt.base.pending_focus_target.borrow(), Some(feb1));

        // Frame 2: Parent commits controlled placeholder to Feb 1; months rebuilds to Feb 2024,
        // row-0 mounts before stale row-4 drops (D1), and pending_focus_target is consumed (D2).
        let mut ph_sig = ph_slot.get().expect("placeholder signal captured");
        dom.in_scope(ScopeId::APP, || ph_sig.set(feb1));
        flush_vdom(&mut dom);

        let month_after_commit = dom.in_scope(ScopeId::APP, || rt.base.months.peek()[0].value.month);
        assert_eq!(month_after_commit, 2);
        assert_eq!(*rt.base.pending_focus_target.borrow(), None);
        assert_eq!(rt.base.resolve_day_id(0, feb1), "d2-day-0-2024-02-01");
    }

    #[test]
    fn d2_date_picker_controlled_calendar_month_crossing_consumes_pending_focus_and_resolves_day_id()
    {
        clear_active_overlay_stack();

        #[component]
        fn DatePickerHost(rt_slot: Slot<CalendarRuntime>) -> Element {
            let rt_render = rt_slot.clone();
            rsx! {
                DatePickerRoot {
                    id: "d2-dp-unit",
                    locale: CalendarLocale::EnUs,
                    default_placeholder: DateValue::Date(d(2024, 1, 31)),
                    default_open: true,
                    DatePickerTrigger { "Open" }
                    DatePickerContentStatic {
                        DatePickerCalendar {
                            render_children: move |snap: CalendarSnapshot| {
                                let rt_for_probe = rt_render.clone();
                                rsx! {
                                    CaptureCalendarRuntime { slot: rt_for_probe }
                                    for (m_idx, month) in snap.months.iter().enumerate() {
                                        DatePickerGrid {
                                            key: "{m_idx}",
                                            month_idx: Some(m_idx),
                                            DatePickerGridBody {
                                                for (r_idx, week) in month.weeks.iter().enumerate() {
                                                    DatePickerGridRow {
                                                        key: "{r_idx}",
                                                        for date in week.iter().copied() {
                                                            DatePickerCell {
                                                                key: "{date}",
                                                                date,
                                                                month: month.value,
                                                                DatePickerDay {
                                                                    id: "dp-d2-day-{m_idx}-{date}",
                                                                }
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }

        let rt_slot = Slot::new();
        let mut dom = VirtualDom::new_with_props(
            DatePickerHost,
            DatePickerHostProps {
                rt_slot: rt_slot.clone(),
            },
        );
        dom.rebuild_in_place();
        flush_vdom(&mut dom);

        let mut rt = rt_slot.get().expect("date picker calendar runtime captured");
        let jan31 = d(2024, 1, 31);
        let feb1 = d(2024, 2, 1);

        let nav_target = dom.in_scope(ScopeId::APP, || {
            rt.base.handle_nav_key_target(jan31, CalendarNavKey::Right)
        });
        assert_eq!(nav_target, Some(feb1));
        let month_before_flush = dom.in_scope(ScopeId::APP, || rt.base.months.peek()[0].value.month);
        assert_eq!(month_before_flush, 1);
        assert_eq!(*rt.base.pending_focus_target.borrow(), Some(feb1));

        flush_vdom(&mut dom);

        let month_after_flush = dom.in_scope(ScopeId::APP, || rt.base.months.peek()[0].value.month);
        assert_eq!(month_after_flush, 2);
        assert_eq!(*rt.base.pending_focus_target.borrow(), None);
        assert_eq!(rt.base.resolve_day_id(0, feb1), "dp-d2-day-0-2024-02-01");

        drop(dom);
        clear_active_overlay_stack();
    }
}
