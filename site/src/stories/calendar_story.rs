use dioxus::prelude::*;
use iconoxus::lucide::{ChevronLeft, ChevronRight};
use monoxus::foundation::date_time::{
    CalendarDate, MonthFormat, Weekday, WeekdayFormat, YearFormat,
};
use monoxus::{Button, Calendar, Separator};
use storybooxus::storycore::{StoryChoice, StoryControls, StoryEntryMeta};
use storybooxus::{ErasedStory, TypedStory, story_rsx};

use super::shared::STORY_CATEGORY;
use super::{STAGE_CLASS, story_presentation};

const ROOT_SINGLE_CLASS: &str =
    "w-72 rounded-card-sm border border-border-card bg-background p-3.5 shadow-mini";
const ROOT_MULTI_CLASS: &str =
    "w-auto rounded-card-sm border border-border-card bg-background p-3.5 shadow-mini";
const PRESETS_SHELL_CLASS: &str =
    "flex flex-col gap-3 rounded-card-sm border border-border-card bg-background p-3.5 shadow-mini sm:flex-row sm:items-start";
const PRESETS_CALENDAR_CLASS: &str = "w-68";
const PRESETS_RAIL_CLASS: &str = "flex flex-wrap gap-1.5 sm:w-32 sm:flex-col";
const PRESET_BTN_CLASS: &str = "inline-flex h-8 items-center justify-center rounded-button border border-border-input bg-background px-2.5 text-xs font-medium text-foreground shadow-mini transition-colors hover:bg-muted focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-foreground focus-visible:ring-offset-2 focus-visible:ring-offset-background disabled:pointer-events-none disabled:opacity-40 sm:justify-start";
const SEPARATOR_CLASS: &str =
    "h-px w-full bg-border-card sm:h-auto sm:w-px sm:self-stretch";
const HEADER_CLASS: &str = "mb-3 flex items-center justify-between gap-2";
const HEADING_CLASS: &str = "text-sm font-medium text-foreground";
const NAV_BTN_CLASS: &str = "inline-flex h-8 w-8 items-center justify-center rounded-button border border-border-input bg-background text-sm text-foreground transition-colors hover:bg-muted data-[disabled]:pointer-events-none data-[disabled]:opacity-40 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-foreground";
const SELECT_CLASS: &str = "h-8 rounded-input border border-border-input bg-background px-2 text-xs font-medium text-foreground outline-none transition-colors hover:border-border-input-hover focus-visible:ring-2 focus-visible:ring-foreground data-[disabled]:pointer-events-none data-[disabled]:opacity-40";
const MONTHS_WRAP_CLASS: &str = "flex flex-col gap-4 sm:flex-row";
const GRID_CLASS: &str = "w-full border-collapse select-none";
const HEAD_ROW_CLASS: &str = "mb-1 grid grid-cols-7";
const HEAD_CELL_CLASS: &str = "py-1 text-center text-xs font-medium text-muted-foreground";
const BODY_ROW_CLASS: &str = "grid grid-cols-7";
const CELL_CLASS: &str = "p-0.5 text-center";
const DAY_CLASS: &str = "inline-flex h-8 w-8 cursor-pointer items-center justify-center rounded-button text-xs font-medium text-foreground outline-none transition-colors hover:bg-muted focus-visible:ring-2 focus-visible:ring-foreground data-[outside-month]:text-muted-foreground/40 data-[today]:border data-[today]:border-border-input data-[selected]:bg-dark data-[selected]:text-background data-[disabled]:pointer-events-none data-[disabled]:opacity-35";

const RENDER_CHILDREN_HEADLESS: &str = "move |snap: Calendar::Snapshot| rsx! {\n    Calendar::Header {\n        Calendar::PrevButton { ChevronLeft { \"aria-hidden\": \"true\" } }\n        Calendar::Heading {}\n        Calendar::NextButton { ChevronRight { \"aria-hidden\": \"true\" } }\n    }\n    for (month_idx, month) in snap.months.iter().enumerate() {\n        Calendar::Grid {\n            month_idx,\n            Calendar::GridHead {\n                Calendar::GridRow {\n                    for weekday in &snap.weekdays {\n                        Calendar::HeadCell { \"{weekday}\" }\n                    }\n                }\n            }\n            Calendar::GridBody {\n                for week in &month.weeks {\n                    Calendar::GridRow {\n                        for date in week {\n                            Calendar::Cell {\n                                date: *date,\n                                month: month.value,\n                                Calendar::Day {}\n                            }\n                        }\n                    }\n                }\n            }\n        }\n    }\n}";

const RENDER_CHILDREN_SELECTS_HEADLESS: &str = "move |snap: Calendar::Snapshot| rsx! {\n    Calendar::Header {\n        Calendar::MonthSelect {}\n        Calendar::YearSelect {}\n    }\n    for (month_idx, month) in snap.months.iter().enumerate() {\n        Calendar::Grid {\n            month_idx,\n            Calendar::GridHead {\n                Calendar::GridRow {\n                    for weekday in &snap.weekdays {\n                        Calendar::HeadCell { \"{weekday}\" }\n                    }\n                }\n            }\n            Calendar::GridBody {\n                for week in &month.weeks {\n                    Calendar::GridRow {\n                        for date in week {\n                            Calendar::Cell {\n                                date: *date,\n                                month: month.value,\n                                Calendar::Day {}\n                            }\n                        }\n                    }\n                }\n            }\n        }\n    }\n}";

/// Returns all 4 `Calendar` Storybooxus stories in catalog order.
pub fn stories() -> Vec<ErasedStory> {
    vec![
        calendar_story(),
        calendar_selects_story(),
        calendar_presets_story(),
        calendar_max_days_story(),
    ]
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, StoryChoice)]
pub enum WeekdayFormatChoice {
    Narrow,
    #[default]
    Short,
    Long,
}

impl WeekdayFormatChoice {
    pub const fn to_weekday_format(self) -> WeekdayFormat {
        match self {
            Self::Narrow => WeekdayFormat::Narrow,
            Self::Short => WeekdayFormat::Short,
            Self::Long => WeekdayFormat::Long,
        }
    }

    pub fn rsx_expr(self, prefix: &str) -> String {
        format!("{prefix}::{}", self.rsx_variant())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, StoryChoice)]
pub enum WeekStartsOnChoice {
    #[default]
    Sunday,
    Monday,
    Saturday,
}

impl WeekStartsOnChoice {
    pub const fn to_weekday(self) -> Weekday {
        match self {
            Self::Sunday => Weekday::Sunday,
            Self::Monday => Weekday::Monday,
            Self::Saturday => Weekday::Saturday,
        }
    }

    pub fn rsx_expr(self, prefix: &str) -> String {
        format!("{prefix}::{}", self.rsx_variant())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, StoryChoice)]
pub enum MonthFormatChoice {
    #[default]
    Long,
    Short,
    Numeric,
}

impl MonthFormatChoice {
    pub const fn to_month_format(self) -> MonthFormat {
        match self {
            Self::Long => MonthFormat::Long,
            Self::Short => MonthFormat::Short,
            Self::Numeric => MonthFormat::Numeric,
        }
    }

    pub fn rsx_expr(self, prefix: &str) -> String {
        format!("{prefix}::{}", self.rsx_variant())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, StoryChoice)]
pub enum YearFormatChoice {
    #[default]
    Numeric,
    TwoDigit,
}

impl YearFormatChoice {
    pub const fn to_year_format(self) -> YearFormat {
        match self {
            Self::Numeric => YearFormat::Numeric,
            Self::TwoDigit => YearFormat::TwoDigit,
        }
    }

    pub fn rsx_expr(self, prefix: &str) -> String {
        format!("{prefix}::{}", self.rsx_variant())
    }
}

fn render_calendar_grid(snap: Calendar::Snapshot) -> Element {
    rsx! {
        div { class: MONTHS_WRAP_CLASS,
            for (month_idx, month) in snap.months.iter().enumerate() {
                Calendar::Grid {
                    key: "{month_idx}",
                    month_idx,
                    class: GRID_CLASS,
                    Calendar::GridHead {
                        Calendar::GridRow {
                            class: HEAD_ROW_CLASS,
                            for (i, weekday) in snap.weekdays.iter().enumerate() {
                                Calendar::HeadCell {
                                    key: "{i}",
                                    class: HEAD_CELL_CLASS,
                                    "{weekday}"
                                }
                            }
                        }
                    }
                    Calendar::GridBody {
                        for (w_idx, week) in month.weeks.iter().enumerate() {
                            Calendar::GridRow {
                                key: "{w_idx}",
                                class: BODY_ROW_CLASS,
                                for date in week {
                                    Calendar::Cell {
                                        key: "{date}",
                                        date: *date,
                                        month: month.value,
                                        class: CELL_CLASS,
                                        Calendar::Day {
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

fn render_calendar_children(snap: Calendar::Snapshot) -> Element {
    rsx! {
        Calendar::Header {
            class: HEADER_CLASS,
            Calendar::PrevButton {
                class: NAV_BTN_CLASS,
                ChevronLeft { class: "h-4 w-4", "aria-hidden": "true" }
            }
            Calendar::Heading { class: HEADING_CLASS }
            Calendar::NextButton {
                class: NAV_BTN_CLASS,
                ChevronRight { class: "h-4 w-4", "aria-hidden": "true" }
            }
        }
        {render_calendar_grid(snap)}
    }
}

// ---------------------------------------------------------------------------
// 1. calendar (Default — Hero)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, StoryControls)]
pub struct CalendarStoryState {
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
    pub selected: String,
    pub placeholder: String,
    pub change_count: u32,
}

impl Default for CalendarStoryState {
    fn default() -> Self {
        Self {
            disabled: false,
            read_only: false,
            prevent_deselect: false,
            fixed_weeks: true,
            paged_navigation: false,
            disable_days_outside_month: true,
            number_of_months: 1.0,
            week_starts_on: WeekStartsOnChoice::Sunday,
            weekday_format: WeekdayFormatChoice::Short,
            selected: "2026-05-14".into(),
            placeholder: "2026-05-14".into(),
            change_count: 0,
        }
    }
}

pub fn calendar_story() -> ErasedStory {
    TypedStory::from_view(
        StoryEntryMeta {
            slug: "calendar",
            title: "Default",
            category: STORY_CATEGORY,
            description: "Single-date calendar grid with month navigation, roving keyboard focus, and deterministic May 2026 SSR state.",
            component_name: "Calendar",
            source_file: "ui/monoxus/site/src/stories/calendar_story.rs",
            source_line: line!(),
            substories: &[],
        },
        CalendarStoryState::default(),
        story_rsx! {
            state: |state: &CalendarStoryState, ctx|
            imports: [
                "use iconoxus::lucide::{ChevronLeft, ChevronRight};",
                "use monoxus::Calendar;",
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
                let ctx_ph = ctx.clone();
            },
            rsx: {
                #[story(unwrap)]
                div {
                    class: STAGE_CLASS,
                    Calendar {
                        default_value: Calendar::Date::from_ymd_clamped(2026, 5, 14),
                        #[story(stage)]
                        today: Calendar::Date::from_ymd_clamped(2026, 5, 14),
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
                        #[story(default_if = months_count == 1, code = months_count.to_string())]
                        number_of_months: months_count,
                        #[story(default_if = state.week_starts_on == WeekStartsOnChoice::Sunday, code = state.week_starts_on.rsx_expr("Calendar::Weekday"))]
                        week_starts_on: state.week_starts_on.to_weekday(),
                        #[story(default_if = state.weekday_format == WeekdayFormatChoice::Narrow, code = state.weekday_format.rsx_expr("Calendar::WeekdayFormat"))]
                        weekday_format: state.weekday_format.to_weekday_format(),
                        class: root_class,
                        #[story(stage)]
                        on_value_change: move |next: Option<CalendarDate>| {
                            ctx_val.update_state(|s, log| {
                                let before = s.selected.clone();
                                s.selected = next.map(|d| d.to_string()).unwrap_or_else(|| "none".into());
                                s.change_count += 1;
                                log.record_transition(0, "value_change", before, s.selected.clone(), None);
                            });
                        },
                        #[story(stage)]
                        on_placeholder_change: move |next: CalendarDate| {
                            ctx_ph.update_state(|s, _log| {
                                s.placeholder = next.to_string();
                            });
                        },
                        #[story(code = RENDER_CHILDREN_HEADLESS)]
                        render_children: render_calendar_children,
                    }
                }
            }
        },
    )
    .with_state_inspector(|state| {
        vec![
            ("selected".into(), state.selected.clone()),
            ("placeholder".into(), state.placeholder.clone()),
            ("change_count".into(), state.change_count.to_string()),
        ]
    })
    .with_runtime_reset(|state| {
        state.selected = "2026-05-14".into();
        state.placeholder = "2026-05-14".into();
        state.change_count = 0;
    })
    .with_default_presentation(story_presentation())
    .erase()
}

// ---------------------------------------------------------------------------
// 2. calendar-selects (Month and year selects)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, StoryControls)]
pub struct CalendarSelectsStoryState {
    #[story(control(label = "Disabled", library_value = false, category = "State"))]
    pub disabled: bool,
    #[story(control(label = "Read Only", library_value = false, category = "State"))]
    pub read_only: bool,
    #[story(control(label = "Fixed Weeks", library_value = false, category = "Behavior"))]
    pub fixed_weeks: bool,
    #[story(control(
        label = "Month Format",
        library_value = MonthFormatChoice::Long,
        category = "Content"
    ))]
    pub month_format: MonthFormatChoice,
    #[story(control(
        label = "Year Format",
        library_value = YearFormatChoice::Numeric,
        category = "Content"
    ))]
    pub year_format: YearFormatChoice,
    pub selected: String,
    pub placeholder: String,
    pub change_count: u32,
}

impl Default for CalendarSelectsStoryState {
    fn default() -> Self {
        Self {
            disabled: false,
            read_only: false,
            fixed_weeks: true,
            month_format: MonthFormatChoice::Long,
            year_format: YearFormatChoice::Numeric,
            selected: "2026-05-14".into(),
            placeholder: "2026-05-14".into(),
            change_count: 0,
        }
    }
}

pub fn calendar_selects_story() -> ErasedStory {
    TypedStory::from_view(
        StoryEntryMeta {
            slug: "calendar-selects",
            title: "Month and year selects",
            category: STORY_CATEGORY,
            description: "Calendar header using native MonthSelect and YearSelect dropdowns to jump directly across months and years.",
            component_name: "Calendar",
            source_file: "ui/monoxus/site/src/stories/calendar_story.rs",
            source_line: line!(),
            substories: &[],
        },
        CalendarSelectsStoryState::default(),
        story_rsx! {
            state: |state: &CalendarSelectsStoryState, ctx|
            imports: [
                "use monoxus::Calendar;",
            ],
            setup: {
                let month_fmt = state.month_format.to_month_format();
                let year_fmt = state.year_format.to_year_format();
            },
            stage_setup: {
                let ctx_val = ctx.clone();
                let ctx_ph = ctx.clone();
            },
            rsx: {
                #[story(unwrap)]
                div {
                    class: STAGE_CLASS,
                    Calendar {
                        default_value: Calendar::Date::from_ymd_clamped(2026, 5, 14),
                        #[story(stage)]
                        today: Calendar::Date::from_ymd_clamped(2026, 5, 14),
                        weekday_format: Calendar::WeekdayFormat::Short,
                        #[story(default = false)]
                        disabled: state.disabled,
                        #[story(default = false)]
                        read_only: state.read_only,
                        #[story(default = false)]
                        fixed_weeks: state.fixed_weeks,
                        #[story(default_if = state.month_format == MonthFormatChoice::Long, code = state.month_format.rsx_expr("Calendar::MonthFormat"))]
                        month_format: month_fmt,
                        #[story(default_if = state.year_format == YearFormatChoice::Numeric, code = state.year_format.rsx_expr("Calendar::YearFormat"))]
                        year_format: year_fmt,
                        class: ROOT_SINGLE_CLASS,
                        #[story(stage)]
                        on_value_change: move |next: Option<CalendarDate>| {
                            ctx_val.update_state(|s, log| {
                                let before = s.selected.clone();
                                s.selected = next.map(|d| d.to_string()).unwrap_or_else(|| "none".into());
                                s.change_count += 1;
                                log.record_transition(0, "value_change", before, s.selected.clone(), None);
                            });
                        },
                        #[story(stage)]
                        on_placeholder_change: move |next: CalendarDate| {
                            ctx_ph.update_state(|s, _log| {
                                s.placeholder = next.to_string();
                            });
                        },
                        #[story(code = RENDER_CHILDREN_SELECTS_HEADLESS)]
                        render_children: move |snap: Calendar::Snapshot| rsx! {
                            Calendar::Header {
                                class: HEADER_CLASS,
                                Calendar::MonthSelect {
                                    month_format: month_fmt,
                                    class: SELECT_CLASS,
                                }
                                Calendar::YearSelect {
                                    year_format: year_fmt,
                                    class: SELECT_CLASS,
                                }
                            }
                            {render_calendar_grid(snap)}
                        },
                    }
                }
            }
        },
    )
    .with_state_inspector(|state| {
        vec![
            ("selected".into(), state.selected.clone()),
            ("placeholder".into(), state.placeholder.clone()),
            ("change_count".into(), state.change_count.to_string()),
        ]
    })
    .with_runtime_reset(|state| {
        state.selected = "2026-05-14".into();
        state.placeholder = "2026-05-14".into();
        state.change_count = 0;
    })
    .with_default_presentation(story_presentation())
    .erase()
}

// ---------------------------------------------------------------------------
// 3. calendar-presets (Preset dates)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, StoryControls)]
pub struct CalendarPresetsStoryState {
    #[story(control(label = "Disabled", library_value = false, category = "State"))]
    pub disabled: bool,
    #[story(control(label = "Fixed Weeks", library_value = false, category = "Behavior"))]
    pub fixed_weeks: bool,
    pub selected: String,
    pub change_count: u32,
}

impl Default for CalendarPresetsStoryState {
    fn default() -> Self {
        Self {
            disabled: false,
            fixed_weeks: true,
            selected: "2026-05-14".into(),
            change_count: 0,
        }
    }
}

pub fn calendar_presets_story() -> ErasedStory {
    TypedStory::from_view(
        StoryEntryMeta {
            slug: "calendar-presets",
            title: "Preset dates",
            category: STORY_CATEGORY,
            description: "Controlled calendar paired with quick preset buttons anchored to the deterministic May 14, 2026 base date.",
            component_name: "Calendar",
            source_file: "ui/monoxus/site/src/stories/calendar_story.rs",
            source_line: line!(),
            substories: &[],
        },
        CalendarPresetsStoryState::default(),
        story_rsx! {
            state: |state: &CalendarPresetsStoryState, ctx|
            imports: [
                "use iconoxus::lucide::{ChevronLeft, ChevronRight};",
                "use monoxus::{Button, Calendar, Separator};",
            ],
            preamble: {
                let base_date = Calendar::Date::from_ymd_clamped(2026, 5, 14);
                let mut selected = use_signal(|| Some(base_date));
                let presets: [(&str, Calendar::Date); 6] = [
                    ("Today", base_date),
                    ("Tomorrow", base_date.add_days(1)),
                    ("In 3 days", base_date.add_days(3)),
                    ("In a week", base_date.add_days(7)),
                    ("In a month", base_date.add_months_clamped(1)),
                    ("In a year", base_date.add_years_clamped(1)),
                ];
            },
            stage_setup: {
                let ctx_val = ctx.clone();
                let ctx_btn = ctx.clone();
            },
            rsx: {
                #[story(unwrap)]
                div {
                    class: STAGE_CLASS,
                    div {
                        class: PRESETS_SHELL_CLASS,
                        Calendar {
                            value: selected(),
                            #[story(stage)]
                            today: base_date,
                            weekday_format: Calendar::WeekdayFormat::Short,
                            #[story(default = false)]
                            disabled: state.disabled,
                            #[story(default = false)]
                            fixed_weeks: state.fixed_weeks,
                            class: PRESETS_CALENDAR_CLASS,
                            #[story(code = "move |next| selected.set(next)")]
                            on_value_change: move |next: Option<CalendarDate>| {
                                selected.set(next);
                                ctx_val.update_state(|s, log| {
                                    let before = s.selected.clone();
                                    s.selected = next.map(|d| d.to_string()).unwrap_or_else(|| "none".into());
                                    s.change_count += 1;
                                    log.record_transition(0, "value_change", before, s.selected.clone(), None);
                                });
                            },
                            #[story(code = RENDER_CHILDREN_HEADLESS)]
                            render_children: render_calendar_children,
                        }
                        Separator { class: SEPARATOR_CLASS }
                        div {
                            class: PRESETS_RAIL_CLASS,
                            for (label, target_date) in presets {
                                Button {
                                    key: "{label}",
                                    #[story(default = false)]
                                    disabled: state.disabled,
                                    class: PRESET_BTN_CLASS,
                                    #[story(code = "move |_| selected.set(Some(target_date))")]
                                    on_click: {
                                        let ctx_preset = ctx_btn.clone();
                                        move |_| {
                                            selected.set(Some(target_date));
                                            ctx_preset.update_state(|s, log| {
                                                let before = s.selected.clone();
                                                s.selected = target_date.to_string();
                                                s.change_count += 1;
                                                log.record_transition(0, "preset_select", before, s.selected.clone(), None);
                                            });
                                        }
                                    },
                                    "{label}"
                                }
                            }
                        }
                    }
                }
            }
        },
    )
    .with_state_inspector(|state| {
        vec![
            ("selected".into(), state.selected.clone()),
            ("change_count".into(), state.change_count.to_string()),
        ]
    })
    .with_runtime_reset(|state| {
        state.selected = "2026-05-14".into();
        state.change_count = 0;
    })
    .with_default_presentation(story_presentation())
    .erase()
}

// ---------------------------------------------------------------------------
// 4. calendar-max-days (Max days)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, StoryControls)]
pub struct CalendarMaxDaysStoryState {
    #[story(control(label = "Disabled", library_value = false, category = "State"))]
    pub disabled: bool,
    #[story(control(label = "Read Only", library_value = false, category = "State"))]
    pub read_only: bool,
    #[story(control(label = "Fixed Weeks", library_value = false, category = "Behavior"))]
    pub fixed_weeks: bool,
    #[story(control(
        label = "Max Days",
        min = 2.0,
        max = 7.0,
        step = 1.0,
        library_value = 3.0,
        category = "Behavior"
    ))]
    pub max_days: f64,
    pub selected_count: usize,
    pub change_count: u32,
}

impl Default for CalendarMaxDaysStoryState {
    fn default() -> Self {
        Self {
            disabled: false,
            read_only: false,
            fixed_weeks: true,
            max_days: 3.0,
            selected_count: 2,
            change_count: 0,
        }
    }
}

pub fn calendar_max_days_story() -> ErasedStory {
    TypedStory::from_view(
        StoryEntryMeta {
            slug: "calendar-max-days",
            title: "Max days",
            category: STORY_CATEGORY,
            description: "Multiple-date selection calendar capped by max_days; selecting beyond the cap resets to the newly picked day.",
            component_name: "Calendar",
            source_file: "ui/monoxus/site/src/stories/calendar_story.rs",
            source_line: line!(),
            substories: &[],
        },
        CalendarMaxDaysStoryState::default(),
        story_rsx! {
            state: |state: &CalendarMaxDaysStoryState, ctx|
            imports: [
                "use iconoxus::lucide::{ChevronLeft, ChevronRight};",
                "use monoxus::Calendar;",
            ],
            setup: {
                let max_days_limit = state.max_days.round().clamp(2.0, 7.0) as usize;
            },
            stage_setup: {
                let ctx_vals = ctx.clone();
            },
            rsx: {
                #[story(unwrap)]
                div {
                    class: STAGE_CLASS,
                    Calendar {
                        mode: Calendar::Mode::Multiple,
                        default_values: vec![
                            Calendar::Date::from_ymd_clamped(2026, 5, 12),
                            Calendar::Date::from_ymd_clamped(2026, 5, 14),
                        ],
                        #[story(stage)]
                        today: Calendar::Date::from_ymd_clamped(2026, 5, 14),
                        weekday_format: Calendar::WeekdayFormat::Short,
                        #[story(code = max_days_limit.to_string())]
                        max_days: max_days_limit,
                        #[story(default = false)]
                        disabled: state.disabled,
                        #[story(default = false)]
                        read_only: state.read_only,
                        #[story(default = false)]
                        fixed_weeks: state.fixed_weeks,
                        class: ROOT_SINGLE_CLASS,
                        #[story(stage)]
                        on_values_change: move |next: Vec<CalendarDate>| {
                            ctx_vals.update_state(|s, log| {
                                let before = s.selected_count.to_string();
                                s.selected_count = next.len();
                                s.change_count += 1;
                                log.record_transition(0, "values_change", before, s.selected_count.to_string(), None);
                            });
                        },
                        #[story(code = RENDER_CHILDREN_HEADLESS)]
                        render_children: render_calendar_children,
                    }
                }
            }
        },
    )
    .with_state_inspector(|state| {
        vec![
            ("selected_count".into(), state.selected_count.to_string()),
            ("change_count".into(), state.change_count.to_string()),
        ]
    })
    .with_runtime_reset(|state| {
        state.selected_count = 2;
        state.change_count = 0;
    })
    .with_default_presentation(story_presentation())
    .erase()
}
