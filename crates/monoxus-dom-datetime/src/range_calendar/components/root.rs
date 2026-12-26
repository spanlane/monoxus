use std::{cell::Cell, rc::Rc};

use dioxus::prelude::keyboard_types::{Key, NamedKey};
use dioxus::prelude::*;
use ui_sdk::kernel::ChangeEvent;

use crate::calendar::{
    components::root::render_calendar_internal_children,
    runtime::{calendar_locale_tag, parse_agent_range_arg, range_snapshot_value},
};
use monoxus_core::range_calendar::{RangeCalendarRuntimeInit, use_range_calendar_runtime_with_host};
use monoxus_dom_foundation::{
    agent::{
        ActionDescriptor, AgentHints, AgentSurface, ComponentSnapshot, DispatchExecResult,
        SnapshotValue, SurfaceMetaDefaults, use_agent_surface,
    },
    foundation::{
        compose::{collect_user_attrs, merge_props, push_attr_opt, push_event_handler},
        date_time::{
            CalendarDate, CalendarLocale, DateRange, MonthFormat, Weekday, WeekdayFormat,
            YearFormat,
        },
        host::dom_host,
        keyboard::is_ime_composing_key,
        overlay::OverlayEscapeGuardContext,
        shared::Direction,
    },
};

use super::super::{runtime::RangeCalendarRuntime, types::RangeCalendarSnapshot};

#[derive(Clone, PartialEq, Props)]
pub struct RangeCalendarRootProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default)]
    pub value: Option<DateRange>,
    #[props(default)]
    pub default_value: Option<DateRange>,
    #[props(default)]
    pub on_value_change: Option<EventHandler<DateRange>>,
    #[props(default)]
    pub on_value_change_details: Option<EventHandler<ChangeEvent<DateRange>>>,
    #[props(default)]
    pub start_value: Option<Option<CalendarDate>>,
    #[props(default)]
    pub on_start_value_change: Option<EventHandler<Option<CalendarDate>>>,
    #[props(default)]
    pub on_start_value_change_details: Option<EventHandler<ChangeEvent<Option<CalendarDate>>>>,
    #[props(default)]
    pub end_value: Option<Option<CalendarDate>>,
    #[props(default)]
    pub on_end_value_change: Option<EventHandler<Option<CalendarDate>>>,
    #[props(default)]
    pub on_end_value_change_details: Option<EventHandler<ChangeEvent<Option<CalendarDate>>>>,
    #[props(default)]
    pub on_range_select: Option<EventHandler<DateRange>>,
    #[props(default)]
    pub min_days: Option<usize>,
    #[props(default)]
    pub max_days: Option<usize>,
    #[props(default = false)]
    pub exclude_disabled: bool,
    #[props(default)]
    pub placeholder: Option<CalendarDate>,
    #[props(default)]
    pub default_placeholder: Option<CalendarDate>,
    #[props(default)]
    pub today: Option<CalendarDate>,
    #[props(default)]
    pub on_placeholder_change: Option<EventHandler<CalendarDate>>,
    #[props(default)]
    pub on_placeholder_change_details: Option<EventHandler<ChangeEvent<CalendarDate>>>,
    #[props(default)]
    pub min_value: Option<CalendarDate>,
    #[props(default)]
    pub max_value: Option<CalendarDate>,
    #[props(default = false)]
    pub disabled: bool,
    #[props(default = false)]
    pub read_only: bool,
    #[props(default = false)]
    pub prevent_deselect: bool,
    #[props(default = false)]
    pub paged_navigation: bool,
    #[props(default = false)]
    pub fixed_weeks: bool,
    #[props(default = 1)]
    pub number_of_months: usize,
    #[props(default)]
    pub week_starts_on: Option<Weekday>,
    #[props(default)]
    pub weekday_format: WeekdayFormat,
    #[props(default)]
    pub month_format: MonthFormat,
    #[props(default)]
    pub year_format: YearFormat,
    #[props(default)]
    pub locale: Option<CalendarLocale>,
    #[props(default = String::from("Event"), into)]
    pub calendar_label: String,
    #[props(default)]
    pub dir: Option<Direction>,
    #[props(default = true)]
    pub disable_days_outside_month: bool,
    #[props(default = false)]
    pub initial_focus: bool,
    #[props(default)]
    pub is_date_disabled: Option<Callback<CalendarDate, bool>>,
    #[props(default)]
    pub is_date_unavailable: Option<Callback<CalendarDate, bool>>,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(default)]
    pub render_children: Option<Callback<RangeCalendarSnapshot, Element>>,
    #[props(default)]
    pub on_key_down: Option<EventHandler<KeyboardEvent>>,
    #[props(default)]
    pub on_mounted: Option<EventHandler<MountedEvent>>,
    #[props(default)]
    pub agent: Option<AgentHints>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub children: Element,
}

/// Plain Rust render surface for `RangeCalendarRoot` and `DateRangePickerCalendar` (zero nested
/// `#[component]` taking `Option<Callback|EventHandler>` per `Dioxus #5894`).
pub(crate) fn render_range_calendar_root(props: RangeCalendarRootProps) -> Element {
    let RangeCalendarRootProps {
        id,
        class,
        style,
        value,
        default_value,
        on_value_change,
        on_value_change_details,
        start_value,
        on_start_value_change,
        on_start_value_change_details,
        end_value,
        on_end_value_change,
        on_end_value_change_details,
        on_range_select,
        min_days,
        max_days,
        exclude_disabled,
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
        child,
        render_children,
        on_key_down,
        on_mounted,
        agent,
        attributes,
        children,
    } = props;

    let default_label = if calendar_label.trim().is_empty() {
        String::from("Range calendar")
    } else {
        calendar_label.clone()
    };

    let runtime = use_range_calendar_runtime_with_host(
        RangeCalendarRuntimeInit {
            id,
            value,
            default_value,
            on_value_change,
            on_value_change_details,
            start_value,
            on_start_value_change,
            on_start_value_change_details,
            end_value,
            on_end_value_change,
            on_end_value_change_details,
            on_range_select,
            min_days,
            max_days,
            exclude_disabled,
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
        },
        dom_host(),
    );

    {
        fn build_rc_snap(rt: &RangeCalendarRuntime) -> ComponentSnapshot {
            let start = rt
                .start_value
                .try_peek()
                .ok()
                .and_then(|v| *v)
                .map(|d| d.to_iso_string());
            let end = rt
                .end_value
                .try_peek()
                .ok()
                .and_then(|v| *v)
                .map(|d| d.to_iso_string());
            let ph = rt
                .placeholder
                .try_peek()
                .map(|p| p.to_iso_string())
                .unwrap_or_default();
            let loc = rt
                .config
                .try_peek()
                .map(|c| calendar_locale_tag(&c.locale))
                .unwrap_or("en-US");
            let ro = rt.config.try_peek().map(|c| c.read_only).unwrap_or(false);
            ComponentSnapshot::new()
                .with_field("value", range_snapshot_value(start, end))
                .with_field("placeholder", SnapshotValue::Text(ph))
                .with_field("locale", SnapshotValue::Text(String::from(loc)))
                .with_field("read_only", SnapshotValue::Bool(ro))
        }

        let rt_for_surface = runtime.clone();
        let rt_for_dispatch = runtime.clone();
        let rt_for_reader = runtime.clone();

        use_agent_surface(
            agent.as_ref(),
            SurfaceMetaDefaults::default(),
            || {
                let mut actions = Vec::new();
                if !read_only {
                    actions.push(ActionDescriptor::new(
                        "set",
                        "Set calendar date range (ISO YYYY-MM-DD start/end)",
                        true,
                    ));
                    actions.push(ActionDescriptor::new(
                        "clear",
                        "Clear selected date range",
                        false,
                    ));
                }
                AgentSurface::new("range-calendar", default_label)
                    .with_disabled(disabled)
                    .with_snapshot(build_rc_snap(&rt_for_surface))
                    .with_actions(actions)
            },
            || {
                let rt_handle = rt_for_dispatch;
                Rc::new(move |dispatch| {
                    let mut rt = rt_handle.clone();
                    match dispatch.action.as_str() {
                        "set" => {
                            match parse_agent_range_arg(
                                &dispatch.args,
                                CalendarDate::from_iso_str,
                                "date",
                            ) {
                                Ok((start, end)) => {
                                    let canceled = rt.set_range_from_agent(
                                        DateRange { start, end },
                                        dispatch.ctx,
                                    );
                                    DispatchExecResult::ok().with_canceled(canceled)
                                }
                                Err(err) => DispatchExecResult::ok().with_host_error(err),
                            }
                        }
                        "clear" => {
                            let canceled = rt.set_range_from_agent(
                                DateRange {
                                    start: None,
                                    end: None,
                                },
                                dispatch.ctx,
                            );
                            DispatchExecResult::ok().with_canceled(canceled)
                        }
                        other => DispatchExecResult::ok()
                            .with_host_error(format!("unsupported range-calendar action: {other}")),
                    }
                })
            },
            || {
                let rt = rt_for_reader;
                Rc::new(move || build_rc_snap(&rt))
            },
        );
    }

    let overlay_escape_guard = try_consume_context::<OverlayEscapeGuardContext>();
    let guard_consumed_escape = use_hook(|| Rc::new(Cell::new(false)));
    {
        let guard_ctx = overlay_escape_guard.clone();
        let guard_id = runtime.rels.root_id().to_string();
        let mut rt_for_guard = runtime.clone();
        let consumed_flag = Rc::clone(&guard_consumed_escape);
        use_hook(move || {
            if let Some(ref ctx) = guard_ctx {
                ctx.register_mut(guard_id, move || {
                    let handled = rt_for_guard.handle_escape();
                    consumed_flag.set(handled);
                    handled
                });
            }
        });
    }
    {
        let guard_ctx = overlay_escape_guard;
        let guard_id = runtime.rels.root_id().to_string();
        use_drop(move || {
            if let Some(ref ctx) = guard_ctx {
                ctx.unregister(&guard_id);
            }
        });
    }

    let root_attrs = runtime.root_attrs(None);
    let announcement_text = (runtime.announcement)();
    let (full_label, body) = if let Some(ref render_children) = render_children {
        let snapshot = runtime.snapshot();
        let label = snapshot.full_label.clone();
        (label, render_children.call(snapshot))
    } else {
        (runtime.full_calendar_label(), children)
    };
    let internal_children = render_calendar_internal_children(
        runtime.rels.accessible_heading_id(),
        runtime.rels.live_region_id(),
        &full_label,
        &announcement_text,
        body,
    );

    let base_on_key_down = use_hook(|| {
        let mut rt_for_key = runtime.clone();
        let consumed_flag = Rc::clone(&guard_consumed_escape);
        EventHandler::new(move |evt: KeyboardEvent| {
            if evt.default_action_enabled()
                && !is_ime_composing_key(&evt)
                && evt.key() == Key::Named(NamedKey::Escape)
                && !monoxus_dom_foundation::foundation::overlay::is_overlay_escape_consumed()
                && (consumed_flag.replace(false) || rt_for_key.handle_escape())
            {
                monoxus_dom_foundation::foundation::overlay::mark_overlay_escape_consumed();
                evt.prevent_default();
                evt.stop_propagation();
            }
        })
    });

    let mut base_attrs = Vec::with_capacity(9);
    base_attrs.push(Attribute::new("id", root_attrs.id, None, false));
    base_attrs.push(Attribute::new("role", root_attrs.role, None, false));
    base_attrs.push(Attribute::new(
        "aria-label",
        root_attrs.aria_label,
        None,
        false,
    ));
    base_attrs.push(Attribute::new("dir", root_attrs.dir, None, false));
    push_attr_opt(
        &mut base_attrs,
        "data-range-calendar-root",
        root_attrs.data_range_calendar_root,
    );
    push_attr_opt(&mut base_attrs, "data-invalid", root_attrs.data_invalid);
    push_attr_opt(&mut base_attrs, "data-disabled", root_attrs.data_disabled);
    push_attr_opt(&mut base_attrs, "data-readonly", root_attrs.data_readonly);
    push_event_handler(&mut base_attrs, "onkeydown", Some(base_on_key_down));

    let mut user = collect_user_attrs(class, style, attributes);
    push_event_handler(&mut user, "onkeydown", on_key_down);
    push_event_handler(&mut user, "onmounted", on_mounted);

    let merged = merge_props(base_attrs, user);

    if let Some(child) = child {
        return child.call(merged);
    }

    rsx! {
        div {
            ..merged,
            {internal_children}
        }
    }
}

#[component]
pub fn RangeCalendarRoot(props: RangeCalendarRootProps) -> Element {
    render_range_calendar_root(props)
}

pub use RangeCalendarRoot as RangeCalendar;
