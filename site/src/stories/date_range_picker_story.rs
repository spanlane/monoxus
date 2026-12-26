use dioxus::prelude::*;
use iconoxus::lucide::{Calendar as CalendarIcon, ChevronLeft, ChevronRight};
use monoxus::DateRangePicker;
use storybooxus::storycore::{StoryControls, StoryEntryMeta};
use storybooxus::{ErasedStory, TypedStory, story_rsx};

use super::shared::{AlignChoice, STORY_CATEGORY, SideChoice};
use super::{STAGE_CLASS, story_presentation};

const ROOT_CLASS: &str = "flex flex-col gap-1.5";
const LABEL_CLASS: &str = "text-xs font-medium text-foreground-alt select-none";
const SHELL_CLASS: &str = "inline-flex h-10 items-center gap-1 rounded-input border border-border-input bg-background pl-3 pr-1.5 text-sm text-foreground shadow-mini transition-colors hover:border-border-input-hover focus-within:border-border-input-hover focus-within:shadow-date-field-focus data-[disabled]:opacity-50 data-[invalid]:border-destructive";
const INPUT_CLASS: &str = "inline-flex items-center";
const SEP_CLASS: &str = "px-0.5 text-muted-foreground select-none";
const SEGMENT_CLASS: &str = "rounded px-0.5 py-0.5 tabular-nums outline-none hover:bg-muted focus:bg-dark focus:text-background data-[placeholder]:text-muted-foreground data-[segment=literal]:text-muted-foreground data-[segment=literal]:hover:bg-transparent data-[disabled]:pointer-events-none";
const TRIGGER_CLASS: &str = "ml-1 inline-flex h-7 w-7 cursor-pointer items-center justify-center rounded-button text-muted-foreground transition-colors hover:bg-muted hover:text-foreground focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-foreground data-[disabled]:pointer-events-none data-[disabled]:opacity-40";
const CONTENT_SINGLE_CLASS: &str = "z-50 w-72 rounded-card-sm border border-border-card bg-background p-3.5 shadow-popover outline-none origin-(--monoxus-popover-content-transform-origin) transition-[scale,opacity] duration-150 ease-out data-[starting-style]:scale-95 data-[starting-style]:opacity-0 data-[ending-style]:scale-95 data-[ending-style]:opacity-0";
const CONTENT_MULTI_CLASS: &str = "z-50 w-auto rounded-card-sm border border-border-card bg-background p-3.5 shadow-popover outline-none origin-(--monoxus-popover-content-transform-origin) transition-[scale,opacity] duration-150 ease-out data-[starting-style]:scale-95 data-[starting-style]:opacity-0 data-[ending-style]:scale-95 data-[ending-style]:opacity-0";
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

const RENDER_START_HEADLESS: &str = "move |segments: Vec<DateRangePicker::SegmentItem>| rsx! {\n    for seg in segments {\n        DateRangePicker::Segment {\n            part: seg.kind(),\n            index: seg.index,\n        }\n    }\n}";

const RENDER_END_HEADLESS: &str = "move |segments: Vec<DateRangePicker::SegmentItem>| rsx! {\n    for seg in segments {\n        DateRangePicker::Segment {\n            part: seg.kind(),\n            index: seg.index,\n        }\n    }\n}";

const RENDER_CALENDAR_HEADLESS: &str = "move |snap: DateRangePicker::Snapshot| rsx! {\n    DateRangePicker::Header {\n        DateRangePicker::PrevButton { ChevronLeft { \"aria-hidden\": \"true\" } }\n        DateRangePicker::Heading {}\n        DateRangePicker::NextButton { ChevronRight { \"aria-hidden\": \"true\" } }\n    }\n    for (month_idx, month) in snap.months.iter().enumerate() {\n        DateRangePicker::Grid {\n            month_idx,\n            DateRangePicker::GridHead {\n                DateRangePicker::GridRow {\n                    for weekday in &snap.weekdays {\n                        DateRangePicker::HeadCell { \"{weekday}\" }\n                    }\n                }\n            }\n            DateRangePicker::GridBody {\n                for week in &month.weeks {\n                    DateRangePicker::GridRow {\n                        for date in week {\n                            DateRangePicker::Cell {\n                                date: *date,\n                                month: month.value,\n                                DateRangePicker::Day {}\n                            }\n                        }\n                    }\n                }\n            }\n        }\n    }\n}";

/// Returns all `DateRangePicker` Storybooxus stories in catalog order.
pub fn stories() -> Vec<ErasedStory> {
    vec![date_range_picker_story()]
}

fn render_start_segments(segments: Vec<DateRangePicker::SegmentItem>) -> Element {
    rsx! {
        for seg in segments {
            DateRangePicker::Segment {
                key: "s-{seg.index}",
                part: seg.kind(),
                index: seg.index,
                class: SEGMENT_CLASS,
            }
        }
    }
}

fn render_end_segments(segments: Vec<DateRangePicker::SegmentItem>) -> Element {
    rsx! {
        for seg in segments {
            DateRangePicker::Segment {
                key: "e-{seg.index}",
                part: seg.kind(),
                index: seg.index,
                class: SEGMENT_CLASS,
            }
        }
    }
}

fn render_range_picker_calendar(snap: DateRangePicker::Snapshot) -> Element {
    rsx! {
        DateRangePicker::Header {
            class: HEADER_CLASS,
            DateRangePicker::PrevButton {
                class: NAV_BTN_CLASS,
                ChevronLeft { class: "h-4 w-4", "aria-hidden": "true" }
            }
            DateRangePicker::Heading { class: HEADING_CLASS }
            DateRangePicker::NextButton {
                class: NAV_BTN_CLASS,
                ChevronRight { class: "h-4 w-4", "aria-hidden": "true" }
            }
        }
        div { class: MONTHS_WRAP_CLASS,
            for (month_idx, month) in snap.months.iter().enumerate() {
                DateRangePicker::Grid {
                    key: "{month_idx}",
                    month_idx,
                    class: GRID_CLASS,
                    DateRangePicker::GridHead {
                        DateRangePicker::GridRow {
                            class: HEAD_ROW_CLASS,
                            for (i, weekday) in snap.weekdays.iter().enumerate() {
                                DateRangePicker::HeadCell {
                                    key: "{i}",
                                    class: HEAD_CELL_CLASS,
                                    "{weekday}"
                                }
                            }
                        }
                    }
                    DateRangePicker::GridBody {
                        for (w_idx, week) in month.weeks.iter().enumerate() {
                            DateRangePicker::GridRow {
                                key: "{w_idx}",
                                class: BODY_ROW_CLASS,
                                for date in week {
                                    DateRangePicker::Cell {
                                        key: "{date}",
                                        date: *date,
                                        month: month.value,
                                        class: CELL_CLASS,
                                        DateRangePicker::Day {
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
// 1. date-range-picker (Default — Hero)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, StoryControls)]
pub struct DateRangePickerStoryState {
    #[story(control(
        label = "Label",
        binding = "children",
        library_value = "Rental days",
        category = "Content"
    ))]
    pub label: String,
    #[story(control(label = "Disabled", library_value = false, category = "State"))]
    pub disabled: bool,
    #[story(control(label = "Read Only", library_value = false, category = "State"))]
    pub read_only: bool,
    #[story(control(label = "Required", library_value = false, category = "State"))]
    pub required: bool,
    #[story(control(
        label = "Close On Range Select",
        library_value = true,
        category = "Behavior"
    ))]
    pub close_on_range_select: bool,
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
        label = "Side",
        library_value = SideChoice::Bottom,
        category = "Positioning"
    ))]
    pub side: SideChoice,
    #[story(control(
        label = "Align",
        library_value = AlignChoice::Center,
        category = "Positioning"
    ))]
    pub align: AlignChoice,
    #[story(control(
        label = "Side Offset",
        min = 0.0,
        max = 24.0,
        step = 1.0,
        library_value = 6.0,
        category = "Positioning"
    ))]
    pub side_offset: f64,
    pub range_start: String,
    pub range_end: String,
    pub open: bool,
    pub change_count: u32,
}

impl Default for DateRangePickerStoryState {
    fn default() -> Self {
        Self {
            label: "Rental days".into(),
            disabled: false,
            read_only: false,
            required: false,
            close_on_range_select: true,
            prevent_deselect: false,
            fixed_weeks: true,
            paged_navigation: false,
            disable_days_outside_month: true,
            exclude_disabled: false,
            number_of_months: 1.0,
            side: SideChoice::Bottom,
            align: AlignChoice::Center,
            side_offset: 6.0,
            range_start: "2026-05-10".into(),
            range_end: "2026-05-16".into(),
            open: false,
            change_count: 0,
        }
    }
}

pub fn date_range_picker_story() -> ErasedStory {
    TypedStory::from_view(
        StoryEntryMeta {
            slug: "date-range-picker",
            title: "Default",
            category: STORY_CATEGORY,
            description: "Dual-endpoint date range field paired with a floating range calendar dialog, layered Escape cancelation, and focus return.",
            component_name: "Date Range Picker",
            source_file: "ui/monoxus/site/src/stories/date_range_picker_story.rs",
            source_line: line!(),
            substories: &[],
        },
        DateRangePickerStoryState::default(),
        story_rsx! {
            state: |state: &DateRangePickerStoryState, ctx|
            imports: [
                "use iconoxus::lucide::{Calendar as CalendarIcon, ChevronLeft, ChevronRight};",
                "use monoxus::DateRangePicker;",
            ],
            setup: {
                let months_count = state.number_of_months.round().clamp(1.0, 2.0) as usize;
                let offset = state.side_offset as f32;
                let content_class = if months_count > 1 {
                    CONTENT_MULTI_CLASS
                } else {
                    CONTENT_SINGLE_CLASS
                };
            },
            stage_setup: {
                let ctx_val = ctx.clone();
                let ctx_open = ctx.clone();
            },
            rsx: {
                #[story(unwrap)]
                div {
                    class: STAGE_CLASS,
                    DateRangePicker {
                        default_value: DateRangePicker::DateValueRange::between(
                            DateRangePicker::Date::from_ymd_clamped(2026, 5, 10),
                            DateRangePicker::Date::from_ymd_clamped(2026, 5, 16),
                        ),
                        #[story(stage)]
                        today: DateRangePicker::Date::from_ymd_clamped(2026, 5, 14),
                        weekday_format: DateRangePicker::WeekdayFormat::Short,
                        #[story(default = false)]
                        disabled: state.disabled,
                        #[story(default = false)]
                        read_only: state.read_only,
                        #[story(default = false)]
                        required: state.required,
                        #[story(default = true)]
                        close_on_range_select: state.close_on_range_select,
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
                        class: ROOT_CLASS,
                        #[story(stage)]
                        on_value_change: move |next: DateRangePicker::DateValueRange| {
                            ctx_val.update_state(|s, log| {
                                let before = format!("{}..{}", s.range_start, s.range_end);
                                s.range_start = next.start.map(|v| v.to_iso_string()).unwrap_or_else(|| "empty".into());
                                s.range_end = next.end.map(|v| v.to_iso_string()).unwrap_or_else(|| "empty".into());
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
                        #[story(stage)]
                        on_open_change: move |is_open: bool| {
                            ctx_open.update_state(|s, log| {
                                let before = s.open.to_string();
                                s.open = is_open;
                                log.record_transition(0, "open_change", before, is_open.to_string(), None);
                            });
                        },
                        DateRangePicker::Label {
                            class: LABEL_CLASS,
                            "{state.label}"
                        }
                        div {
                            class: SHELL_CLASS,
                            DateRangePicker::Input {
                                kind: DateRangePicker::InputKind::Start,
                                class: INPUT_CLASS,
                                #[story(code = RENDER_START_HEADLESS)]
                                render_children: render_start_segments,
                            }
                            span {
                                class: SEP_CLASS,
                                "aria-hidden": "true",
                                "–"
                            }
                            DateRangePicker::Input {
                                kind: DateRangePicker::InputKind::End,
                                class: INPUT_CLASS,
                                #[story(code = RENDER_END_HEADLESS)]
                                render_children: render_end_segments,
                            }
                            DateRangePicker::Trigger {
                                aria_label: "Open calendar",
                                class: TRIGGER_CLASS,
                                CalendarIcon { class: "h-4 w-4", "aria-hidden": "true" }
                            }
                        }
                        DateRangePicker::Portal {
                            DateRangePicker::Content {
                                #[story(default_if = state.side == SideChoice::Bottom, code = state.side.rsx_expr("DateRangePicker::Side"))]
                                side: state.side.to_placement_side(),
                                #[story(default_if = state.align == AlignChoice::Center, code = state.align.rsx_expr("DateRangePicker::Align"))]
                                align: state.align.to_placement_align(),
                                #[story(code = format!("{offset:.1}"))]
                                side_offset: offset,
                                class: content_class,
                                DateRangePicker::Calendar {
                                    #[story(code = RENDER_CALENDAR_HEADLESS)]
                                    render_children: render_range_picker_calendar,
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
            ("start".into(), state.range_start.clone()),
            ("end".into(), state.range_end.clone()),
            ("open".into(), state.open.to_string()),
            ("change_count".into(), state.change_count.to_string()),
        ]
    })
    .with_runtime_reset(|state| {
        state.range_start = "2026-05-10".into();
        state.range_end = "2026-05-16".into();
        state.open = false;
        state.change_count = 0;
    })
    .with_default_presentation(story_presentation())
    .erase()
}
