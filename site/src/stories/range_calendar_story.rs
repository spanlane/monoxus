use dioxus::prelude::*;
use iconoxus::lucide::{ChevronLeft, ChevronRight};
use monoxus::RangeCalendar;
use storybooxus::storycore::{StoryControls, StoryEntryMeta};
use storybooxus::{ErasedStory, TypedStory, story_rsx};

use super::calendar_story::{WeekStartsOnChoice, WeekdayFormatChoice};
use super::shared::STORY_CATEGORY;
use super::{STAGE_CLASS, story_presentation};

const ROOT_SINGLE_CLASS: &str =
    "w-72 rounded-card-sm border border-border-card bg-background p-3.5 shadow-mini";
const ROOT_MULTI_CLASS: &str =
    "w-auto rounded-card-sm border border-border-card bg-background p-3.5 shadow-mini";
const HEADER_CLASS: &str = "mb-3 flex items-center justify-between gap-2";
const HEADING_CLASS: &str = "text-sm font-medium text-foreground";
const NAV_BTN_CLASS: &str = "inline-flex h-8 w-8 items-center justify-center rounded-button border border-border-input bg-background text-sm text-foreground transition-colors hover:bg-muted data-[disabled]:pointer-events-none data-[disabled]:opacity-40 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-foreground";
const MONTHS_WRAP_CLASS: &str = "flex flex-col gap-4 sm:flex-row";
const GRID_CLASS: &str = "w-full border-collapse select-none";
const HEAD_ROW_CLASS: &str = "mb-1 grid grid-cols-7";
const HEAD_CELL_CLASS: &str = "py-1 text-center text-xs font-medium text-muted-foreground";
const BODY_ROW_CLASS: &str = "mt-1 grid grid-cols-7";
const CELL_CLASS: &str = "m-0 p-0 text-center";
const DAY_CLASS: &str = "inline-flex h-9 w-full cursor-pointer items-center justify-center rounded-button text-xs font-medium text-foreground outline-none transition-colors hover:bg-muted focus-visible:ring-2 focus-visible:ring-foreground data-[outside-month]:text-muted-foreground/40 data-[today]:border data-[today]:border-border-input data-[highlighted]:rounded-none data-[highlighted]:bg-muted data-[range-middle]:rounded-none data-[range-middle]:bg-muted data-[selection-start]:rounded-button data-[selection-start]:bg-dark data-[selection-start]:text-background data-[selection-end]:rounded-button data-[selection-end]:bg-dark data-[selection-end]:text-background data-[disabled]:pointer-events-none data-[disabled]:opacity-35";

const RENDER_CHILDREN_HEADLESS: &str = "move |snap: RangeCalendar::Snapshot| rsx! {\n    RangeCalendar::Header {\n        RangeCalendar::PrevButton { ChevronLeft { \"aria-hidden\": \"true\" } }\n        RangeCalendar::Heading {}\n        RangeCalendar::NextButton { ChevronRight { \"aria-hidden\": \"true\" } }\n    }\n    for (month_idx, month) in snap.months.iter().enumerate() {\n        RangeCalendar::Grid {\n            month_idx,\n            RangeCalendar::GridHead {\n                RangeCalendar::GridRow {\n                    for weekday in &snap.weekdays {\n                        RangeCalendar::HeadCell { \"{weekday}\" }\n                    }\n                }\n            }\n            RangeCalendar::GridBody {\n                for week in &month.weeks {\n                    RangeCalendar::GridRow {\n                        for date in week {\n                            RangeCalendar::Cell {\n                                date: *date,\n                                month: month.value,\n                                RangeCalendar::Day {}\n                            }\n                        }\n                    }\n                }\n            }\n        }\n    }\n}";

/// Returns all 3 `RangeCalendar` Storybooxus stories in catalog order.
pub fn stories() -> Vec<ErasedStory> {
    vec![
        range_calendar_story(),
        range_calendar_min_max_story(),
        range_calendar_exclude_disabled_story(),
    ]
}

fn render_range_calendar_children(snap: RangeCalendar::Snapshot) -> Element {
    rsx! {
        RangeCalendar::Header {
            class: HEADER_CLASS,
            RangeCalendar::PrevButton {
                class: NAV_BTN_CLASS,
                ChevronLeft { class: "h-4 w-4", "aria-hidden": "true" }
            }
            RangeCalendar::Heading { class: HEADING_CLASS }
            RangeCalendar::NextButton {
                class: NAV_BTN_CLASS,
                ChevronRight { class: "h-4 w-4", "aria-hidden": "true" }
            }
        }
        div { class: MONTHS_WRAP_CLASS,
            for (month_idx, month) in snap.months.iter().enumerate() {
                RangeCalendar::Grid {
                    key: "{month_idx}",
                    month_idx,
                    class: GRID_CLASS,
                    RangeCalendar::GridHead {
                        RangeCalendar::GridRow {
                            class: HEAD_ROW_CLASS,
                            for (i, weekday) in snap.weekdays.iter().enumerate() {
                                RangeCalendar::HeadCell {
                                    key: "{i}",
                                    class: HEAD_CELL_CLASS,
                                    "{weekday}"
                                }
                            }
                        }
                    }
                    RangeCalendar::GridBody {
                        for (w_idx, week) in month.weeks.iter().enumerate() {
                            RangeCalendar::GridRow {
                                key: "{w_idx}",
                                class: BODY_ROW_CLASS,
                                for date in week {
                                    RangeCalendar::Cell {
                                        key: "{date}",
                                        date: *date,
                                        month: month.value,
                                        class: CELL_CLASS,
                                        RangeCalendar::Day {
                                            class: DAY_CLASS,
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

// ---------------------------------------------------------------------------
// 1. range-calendar (Default — Hero)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, StoryControls)]
pub struct RangeCalendarStoryState {
    #[story(control(label = "Disabled", library_value = false, category = "State"))]
    pub disabled: bool,
    #[story(control(label = "Read Only", library_value = false, category = "State"))]
    pub read_only: bool,
    #[story(control(label = "Prevent Deselect", library_value = false, category = "Behavior"))]
    pub prevent_deselect: bool,
    #[story(control(label = "Fixed Weeks", library_value = false, category = "Behavior"))]
    pub fixed_weeks: bool,
    #[story(control(label = "Paged Navigation", library_value = false, category = "Behavior"))]
    pub paged_navigation: bool,
    #[story(control(
        label = "Disable Outside Days",
        library_value = true,
        category = "Behavior"
    ))]
    pub disable_days_outside_month: bool,
    #[story(control(label = "Exclude Disabled", library_value = false, category = "Behavior"))]
    pub exclude_disabled: bool,
    #[story(control(
        label = "Months",
        min = 1.0,
        max = 2.0,
        step = 1.0,
        library_value = 1.0,
        category = "Positioning"
    ))]
    pub number_of_months: f64,
    #[story(control(
        label = "Week Starts On",
        library_value = WeekStartsOnChoice::Sunday,
        category = "Positioning"
    ))]
    pub week_starts_on: WeekStartsOnChoice,
    #[story(control(
        label = "Weekday Format",
        library_value = WeekdayFormatChoice::Narrow,
        category = "Content"
    ))]
    pub weekday_format: WeekdayFormatChoice,
    pub range_start: String,
    pub range_end: String,
    pub change_count: u32,
}

impl Default for RangeCalendarStoryState {
    fn default() -> Self {
        Self {
            disabled: false,
            read_only: false,
            prevent_deselect: false,
            fixed_weeks: true,
            paged_navigation: false,
            disable_days_outside_month: true,
            exclude_disabled: false,
            number_of_months: 1.0,
            week_starts_on: WeekStartsOnChoice::Sunday,
            weekday_format: WeekdayFormatChoice::Short,
            range_start: "2026-05-10".into(),
            range_end: "2026-05-16".into(),
            change_count: 0,
        }
    }
}

pub fn range_calendar_story() -> ErasedStory {
    TypedStory::from_view(
        StoryEntryMeta {
            slug: "range-calendar",
            title: "Default",
            category: STORY_CATEGORY,
            description: "Contiguous date range calendar with live hover preview, Escape partial-range cancelation, and deterministic May 2026 bounds.",
            component_name: "Range Calendar",
            source_file: "ui/monoxus/site/src/stories/range_calendar_story.rs",
            source_line: line!(),
            substories: &[],
        },
        RangeCalendarStoryState::default(),
        story_rsx! {
            state: |state: &RangeCalendarStoryState, ctx|
            imports: [
                "use iconoxus::lucide::{ChevronLeft, ChevronRight};",
                "use monoxus::RangeCalendar;",
            ],
            setup: {
                let months_count = state.number_of_months.round().clamp(1.0, 2.0) as usize;
                let root_class = if months_count > 1 {
                    ROOT_MULTI_CLASS
                } else {
                    ROOT_SINGLE_CLASS
                };
            },
            stage_setup: {
                let ctx_val = ctx.clone();
            },
            rsx: {
                #[story(unwrap)]
                div {
                    class: STAGE_CLASS,
                    RangeCalendar {
                        default_value: RangeCalendar::DateRange::between(
                            RangeCalendar::Date::from_ymd_clamped(2026, 5, 10),
                            RangeCalendar::Date::from_ymd_clamped(2026, 5, 16),
                        ),
                        #[story(stage)]
                        today: RangeCalendar::Date::from_ymd_clamped(2026, 5, 14),
                        #[story(default = false)]
                        disabled: state.disabled,
                        #[story(default = false)]
                        read_only: state.read_only,
                        #[story(default = false)]
                        prevent_deselect: state.prevent_deselect,
                        #[story(default = false)]
                        fixed_weeks: state.fixed_weeks,
                        #[story(default = false)]
                        paged_navigation: state.paged_navigation,
                        #[story(default = true)]
                        disable_days_outside_month: state.disable_days_outside_month,
                        #[story(default = false)]
                        exclude_disabled: state.exclude_disabled,
                        #[story(default_if = months_count == 1, code = months_count.to_string())]
                        number_of_months: months_count,
                        #[story(default_if = state.week_starts_on == WeekStartsOnChoice::Sunday, code = state.week_starts_on.rsx_expr("RangeCalendar::Weekday"))]
                        week_starts_on: state.week_starts_on.to_weekday(),
                        #[story(default_if = state.weekday_format == WeekdayFormatChoice::Narrow, code = state.weekday_format.rsx_expr("RangeCalendar::WeekdayFormat"))]
                        weekday_format: state.weekday_format.to_weekday_format(),
                        class: root_class,
                        #[story(stage)]
                        on_value_change: move |next: RangeCalendar::DateRange| {
                            ctx_val.update_state(|s, log| {
                                let before = format!("{}..{}", s.range_start, s.range_end);
                                s.range_start = next.start.map(|d| d.to_string()).unwrap_or_else(|| "none".into());
                                s.range_end = next.end.map(|d| d.to_string()).unwrap_or_else(|| "none".into());
                                s.change_count += 1;
                                log.record_transition(
                                    0,
                                    "range_change",
                                    before,
                                    format!("{}..{}", s.range_start, s.range_end),
                                    None,
                                );
                            });
                        },
                        #[story(code = RENDER_CHILDREN_HEADLESS)]
                        render_children: render_range_calendar_children,
                    }
                }
            }
        },
    )
    .with_state_inspector(|state| {
        vec![
            ("start".into(), state.range_start.clone()),
            ("end".into(), state.range_end.clone()),
            ("change_count".into(), state.change_count.to_string()),
        ]
    })
    .with_runtime_reset(|state| {
        state.range_start = "2026-05-10".into();
        state.range_end = "2026-05-16".into();
        state.change_count = 0;
    })
    .with_default_presentation(story_presentation())
    .erase()
}

// ---------------------------------------------------------------------------
// 2. range-calendar-min-max (Min and max days)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, StoryControls)]
pub struct RangeCalendarMinMaxStoryState {
    #[story(control(
        label = "Min Days",
        min = 2.0,
        max = 7.0,
        step = 1.0,
        library_value = 3.0,
        category = "Behavior"
    ))]
    pub min_days: f64,
    #[story(control(
        label = "Max Days",
        min = 5.0,
        max = 14.0,
        step = 1.0,
        library_value = 10.0,
        category = "Behavior"
    ))]
    pub max_days: f64,
    #[story(control(label = "Fixed Weeks", library_value = false, category = "Behavior"))]
    pub fixed_weeks: bool,
    pub range_start: String,
    pub range_end: String,
    pub change_count: u32,
}

impl Default for RangeCalendarMinMaxStoryState {
    fn default() -> Self {
        Self {
            min_days: 3.0,
            max_days: 10.0,
            fixed_weeks: true,
            range_start: "2026-05-10".into(),
            range_end: "2026-05-16".into(),
            change_count: 0,
        }
    }
}

pub fn range_calendar_min_max_story() -> ErasedStory {
    TypedStory::from_view(
        StoryEntryMeta {
            slug: "range-calendar-min-max",
            title: "Min and max days",
            category: STORY_CATEGORY,
            description: "Range calendar enforcing inclusive min_days and max_days span limits within May 4–25, 2026.",
            component_name: "Range Calendar",
            source_file: "ui/monoxus/site/src/stories/range_calendar_story.rs",
            source_line: line!(),
            substories: &[],
        },
        RangeCalendarMinMaxStoryState::default(),
        story_rsx! {
            state: |state: &RangeCalendarMinMaxStoryState, ctx|
            imports: [
                "use iconoxus::lucide::{ChevronLeft, ChevronRight};",
                "use monoxus::RangeCalendar;",
            ],
            setup: {
                let min_span = state.min_days.round().clamp(2.0, 7.0) as usize;
                let max_span = state.max_days.round().clamp(5.0, 14.0) as usize;
            },
            stage_setup: {
                let ctx_val = ctx.clone();
            },
            rsx: {
                #[story(unwrap)]
                div {
                    class: STAGE_CLASS,
                    RangeCalendar {
                        default_value: RangeCalendar::DateRange::between(
                            RangeCalendar::Date::from_ymd_clamped(2026, 5, 10),
                            RangeCalendar::Date::from_ymd_clamped(2026, 5, 16),
                        ),
                        #[story(stage)]
                        today: RangeCalendar::Date::from_ymd_clamped(2026, 5, 14),
                        min_value: RangeCalendar::Date::from_ymd_clamped(2026, 5, 4),
                        max_value: RangeCalendar::Date::from_ymd_clamped(2026, 5, 25),
                        weekday_format: RangeCalendar::WeekdayFormat::Short,
                        #[story(code = min_span.to_string())]
                        min_days: min_span,
                        #[story(code = max_span.to_string())]
                        max_days: max_span,
                        #[story(default = false)]
                        fixed_weeks: state.fixed_weeks,
                        class: ROOT_SINGLE_CLASS,
                        #[story(stage)]
                        on_value_change: move |next: RangeCalendar::DateRange| {
                            ctx_val.update_state(|s, log| {
                                let before = format!("{}..{}", s.range_start, s.range_end);
                                s.range_start = next.start.map(|d| d.to_string()).unwrap_or_else(|| "none".into());
                                s.range_end = next.end.map(|d| d.to_string()).unwrap_or_else(|| "none".into());
                                s.change_count += 1;
                                log.record_transition(
                                    0,
                                    "range_change",
                                    before,
                                    format!("{}..{}", s.range_start, s.range_end),
                                    None,
                                );
                            });
                        },
                        #[story(code = RENDER_CHILDREN_HEADLESS)]
                        render_children: render_range_calendar_children,
                    }
                }
            }
        },
    )
    .with_state_inspector(|state| {
        vec![
            ("start".into(), state.range_start.clone()),
            ("end".into(), state.range_end.clone()),
            ("change_count".into(), state.change_count.to_string()),
        ]
    })
    .with_runtime_reset(|state| {
        state.range_start = "2026-05-10".into();
        state.range_end = "2026-05-16".into();
        state.change_count = 0;
    })
    .with_default_presentation(story_presentation())
    .erase()
}

// ---------------------------------------------------------------------------
// 3. range-calendar-exclude-disabled (Exclude disabled)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, StoryControls)]
pub struct RangeCalendarExcludeDisabledStoryState {
    #[story(control(label = "Exclude Disabled", library_value = false, category = "Behavior"))]
    pub exclude_disabled: bool,
    #[story(control(label = "Disabled", library_value = false, category = "State"))]
    pub disabled: bool,
    #[story(control(label = "Fixed Weeks", library_value = false, category = "Behavior"))]
    pub fixed_weeks: bool,
    pub range_start: String,
    pub range_end: String,
    pub change_count: u32,
}

impl Default for RangeCalendarExcludeDisabledStoryState {
    fn default() -> Self {
        Self {
            exclude_disabled: true,
            disabled: false,
            fixed_weeks: true,
            range_start: "2026-05-11".into(),
            range_end: "2026-05-15".into(),
            change_count: 0,
        }
    }
}

pub fn range_calendar_exclude_disabled_story() -> ErasedStory {
    TypedStory::from_view(
        StoryEntryMeta {
            slug: "range-calendar-exclude-disabled",
            title: "Exclude disabled",
            category: STORY_CATEGORY,
            description: "Weekday-only range calendar that disables weekends and rejects spans crossing disabled dates when exclude_disabled is enabled.",
            component_name: "Range Calendar",
            source_file: "ui/monoxus/site/src/stories/range_calendar_story.rs",
            source_line: line!(),
            substories: &[],
        },
        RangeCalendarExcludeDisabledStoryState::default(),
        story_rsx! {
            state: |state: &RangeCalendarExcludeDisabledStoryState, ctx|
            imports: [
                "use iconoxus::lucide::{ChevronLeft, ChevronRight};",
                "use monoxus::RangeCalendar;",
            ],
            stage_setup: {
                let ctx_val = ctx.clone();
            },
            rsx: {
                #[story(unwrap)]
                div {
                    class: STAGE_CLASS,
                    RangeCalendar {
                        default_value: RangeCalendar::DateRange::between(
                            RangeCalendar::Date::from_ymd_clamped(2026, 5, 11),
                            RangeCalendar::Date::from_ymd_clamped(2026, 5, 15),
                        ),
                        #[story(stage)]
                        today: RangeCalendar::Date::from_ymd_clamped(2026, 5, 14),
                        weekday_format: RangeCalendar::WeekdayFormat::Short,
                        #[story(default = false)]
                        exclude_disabled: state.exclude_disabled,
                        #[story(default = false)]
                        disabled: state.disabled,
                        #[story(default = false)]
                        fixed_weeks: state.fixed_weeks,
                        #[story(code = "move |d: RangeCalendar::Date| matches!(d.weekday(), RangeCalendar::Weekday::Saturday | RangeCalendar::Weekday::Sunday)")]
                        is_date_disabled: move |d: RangeCalendar::Date| {
                            matches!(d.weekday(), RangeCalendar::Weekday::Saturday | RangeCalendar::Weekday::Sunday)
                        },
                        class: ROOT_SINGLE_CLASS,
                        #[story(stage)]
                        on_value_change: move |next: RangeCalendar::DateRange| {
                            ctx_val.update_state(|s, log| {
                                let before = format!("{}..{}", s.range_start, s.range_end);
                                s.range_start = next.start.map(|d| d.to_string()).unwrap_or_else(|| "none".into());
                                s.range_end = next.end.map(|d| d.to_string()).unwrap_or_else(|| "none".into());
                                s.change_count += 1;
                                log.record_transition(
                                    0,
                                    "range_change",
                                    before,
                                    format!("{}..{}", s.range_start, s.range_end),
                                    None,
                                );
                            });
                        },
                        #[story(code = RENDER_CHILDREN_HEADLESS)]
                        render_children: render_range_calendar_children,
                    }
                }
            }
        },
    )
    .with_state_inspector(|state| {
        vec![
            ("start".into(), state.range_start.clone()),
            ("end".into(), state.range_end.clone()),
            ("change_count".into(), state.change_count.to_string()),
        ]
    })
    .with_runtime_reset(|state| {
        state.range_start = "2026-05-11".into();
        state.range_end = "2026-05-15".into();
        state.change_count = 0;
    })
    .with_default_presentation(story_presentation())
    .erase()
}
