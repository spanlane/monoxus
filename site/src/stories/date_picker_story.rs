use dioxus::prelude::*;
use iconoxus::lucide::{Calendar as CalendarIcon, ChevronLeft, ChevronRight};
use monoxus::DatePicker;
use storybooxus::storycore::{StoryControls, StoryEntryMeta};
use storybooxus::{ErasedStory, TypedStory, story_rsx};

use super::shared::{AlignChoice, STORY_CATEGORY, SideChoice};
use super::{STAGE_CLASS, story_presentation};

const FIELD_WRAP_CLASS: &str = "flex flex-col gap-1.5";
const LABEL_CLASS: &str = "text-xs font-medium text-foreground-alt select-none";
const SHELL_CLASS: &str = "inline-flex h-10 items-center gap-1 rounded-input border border-border-input bg-background pl-3 pr-1.5 text-sm text-foreground shadow-mini transition-colors hover:border-border-input-hover focus-within:border-border-input-hover focus-within:shadow-date-field-focus data-[disabled]:opacity-50 data-[invalid]:border-destructive";
const INPUT_CLASS: &str = "inline-flex items-center";
const SEGMENT_CLASS: &str = "rounded px-0.5 py-0.5 tabular-nums outline-none hover:bg-muted focus:bg-dark focus:text-background data-[placeholder]:text-muted-foreground data-[segment=literal]:px-0.5 data-[segment=literal]:text-muted-foreground data-[segment=literal]:hover:bg-transparent data-[disabled]:pointer-events-none";
const TRIGGER_CLASS: &str = "ml-1 inline-flex h-7 w-7 cursor-pointer items-center justify-center rounded-button text-muted-foreground transition-colors hover:bg-muted hover:text-foreground focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-foreground data-[disabled]:pointer-events-none data-[disabled]:opacity-40";
const CONTENT_CLASS: &str = "z-50 w-72 rounded-card-sm border border-border-card bg-background p-3.5 shadow-popover outline-none origin-(--monoxus-popover-content-transform-origin) transition-[scale,opacity] duration-150 ease-out data-[starting-style]:scale-95 data-[starting-style]:opacity-0 data-[ending-style]:scale-95 data-[ending-style]:opacity-0";
const HEADER_CLASS: &str = "mb-3 flex items-center justify-between gap-2";
const HEADING_CLASS: &str = "text-sm font-medium text-foreground";
const NAV_BTN_CLASS: &str = "inline-flex h-8 w-8 items-center justify-center rounded-button border border-border-input bg-background text-sm text-foreground transition-colors hover:bg-muted data-[disabled]:pointer-events-none data-[disabled]:opacity-40 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-foreground";
const GRID_CLASS: &str = "w-full border-collapse select-none";
const HEAD_ROW_CLASS: &str = "mb-1 grid grid-cols-7";
const HEAD_CELL_CLASS: &str = "py-1 text-center text-xs font-medium text-muted-foreground";
const BODY_ROW_CLASS: &str = "grid grid-cols-7";
const CELL_CLASS: &str = "p-0.5 text-center";
const DAY_CLASS: &str = "inline-flex h-8 w-8 cursor-pointer items-center justify-center rounded-button text-xs font-medium text-foreground outline-none transition-colors hover:bg-muted focus-visible:ring-2 focus-visible:ring-foreground data-[outside-month]:text-muted-foreground/40 data-[today]:border data-[today]:border-border-input data-[selected]:bg-dark data-[selected]:text-background data-[disabled]:pointer-events-none data-[disabled]:opacity-35";

const RENDER_SEGMENTS_HEADLESS: &str = "move |segments: Vec<DatePicker::SegmentItem>| rsx! {\n    for seg in segments {\n        DatePicker::Segment {\n            part: seg.kind(),\n            index: seg.index,\n        }\n    }\n}";

const RENDER_CALENDAR_HEADLESS: &str = "move |snap: DatePicker::Snapshot| rsx! {\n    DatePicker::Header {\n        DatePicker::PrevButton { ChevronLeft { \"aria-hidden\": \"true\" } }\n        DatePicker::Heading {}\n        DatePicker::NextButton { ChevronRight { \"aria-hidden\": \"true\" } }\n    }\n    for (month_idx, month) in snap.months.iter().enumerate() {\n        DatePicker::Grid {\n            month_idx,\n            DatePicker::GridHead {\n                DatePicker::GridRow {\n                    for weekday in &snap.weekdays {\n                        DatePicker::HeadCell { \"{weekday}\" }\n                    }\n                }\n            }\n            DatePicker::GridBody {\n                for week in &month.weeks {\n                    DatePicker::GridRow {\n                        for date in week {\n                            DatePicker::Cell {\n                                date: *date,\n                                month: month.value,\n                                DatePicker::Day {}\n                            }\n                        }\n                    }\n                }\n            }\n        }\n    }\n}";

/// Returns all `DatePicker` Storybooxus stories in catalog order.
pub fn stories() -> Vec<ErasedStory> {
    vec![date_picker_story()]
}

fn render_picker_segments(segments: Vec<DatePicker::SegmentItem>) -> Element {
    rsx! {
        for seg in segments {
            DatePicker::Segment {
                key: "{seg.index}",
                part: seg.kind(),
                index: seg.index,
                class: SEGMENT_CLASS,
            }
        }
    }
}

fn render_picker_calendar(snap: DatePicker::Snapshot) -> Element {
    rsx! {
        DatePicker::Header {
            class: HEADER_CLASS,
            DatePicker::PrevButton {
                class: NAV_BTN_CLASS,
                ChevronLeft { class: "h-4 w-4", "aria-hidden": "true" }
            }
            DatePicker::Heading { class: HEADING_CLASS }
            DatePicker::NextButton {
                class: NAV_BTN_CLASS,
                ChevronRight { class: "h-4 w-4", "aria-hidden": "true" }
            }
        }
        for (month_idx, month) in snap.months.iter().enumerate() {
            DatePicker::Grid {
                key: "{month_idx}",
                month_idx,
                class: GRID_CLASS,
                DatePicker::GridHead {
                    DatePicker::GridRow {
                        class: HEAD_ROW_CLASS,
                        for (i, weekday) in snap.weekdays.iter().enumerate() {
                            DatePicker::HeadCell {
                                key: "{i}",
                                class: HEAD_CELL_CLASS,
                                "{weekday}"
                            }
                        }
                    }
                }
                DatePicker::GridBody {
                    for (w_idx, week) in month.weeks.iter().enumerate() {
                        DatePicker::GridRow {
                            key: "{w_idx}",
                            class: BODY_ROW_CLASS,
                            for date in week {
                                DatePicker::Cell {
                                    key: "{date}",
                                    date: *date,
                                    month: month.value,
                                    class: CELL_CLASS,
                                    DatePicker::Day {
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

// ---------------------------------------------------------------------------
// 1. date-picker (Default — Hero)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, StoryControls)]
pub struct DatePickerStoryState {
    #[story(control(
        label = "Label",
        binding = "children",
        library_value = "Birthday",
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
        label = "Close On Date Select",
        library_value = true,
        category = "Behavior"
    ))]
    pub close_on_date_select: bool,
    #[story(control(label = "Prevent Deselect", library_value = false, category = "Behavior"))]
    pub prevent_deselect: bool,
    #[story(control(label = "Fixed Weeks", library_value = false, category = "Behavior"))]
    pub fixed_weeks: bool,
    #[story(control(
        label = "Disable Outside Days",
        library_value = true,
        category = "Behavior"
    ))]
    pub disable_days_outside_month: bool,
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
    pub value: String,
    pub open: bool,
    pub change_count: u32,
}

impl Default for DatePickerStoryState {
    fn default() -> Self {
        Self {
            label: "Birthday".into(),
            disabled: false,
            read_only: false,
            required: false,
            close_on_date_select: true,
            prevent_deselect: false,
            fixed_weeks: true,
            disable_days_outside_month: true,
            side: SideChoice::Bottom,
            align: AlignChoice::Center,
            side_offset: 6.0,
            value: "2026-05-14".into(),
            open: false,
            change_count: 0,
        }
    }
}

pub fn date_picker_story() -> ErasedStory {
    TypedStory::from_view(
        StoryEntryMeta {
            slug: "date-picker",
            title: "Default",
            category: STORY_CATEGORY,
            description: "Segmented date field paired with a floating popover calendar, synchronized value state, and focus return.",
            component_name: "Date Picker",
            source_file: "ui/monoxus/site/src/stories/date_picker_story.rs",
            source_line: line!(),
            substories: &[],
        },
        DatePickerStoryState::default(),
        story_rsx! {
            state: |state: &DatePickerStoryState, ctx|
            imports: [
                "use iconoxus::lucide::{Calendar as CalendarIcon, ChevronLeft, ChevronRight};",
                "use monoxus::DatePicker;",
            ],
            setup: {
                let offset = state.side_offset as f32;
            },
            stage_setup: {
                let ctx_val = ctx.clone();
                let ctx_open = ctx.clone();
            },
            rsx: {
                #[story(unwrap)]
                div {
                    class: STAGE_CLASS,
                    DatePicker {
                        default_value: DatePicker::Date::from_ymd_clamped(2026, 5, 14),
                        #[story(stage)]
                        today: DatePicker::Date::from_ymd_clamped(2026, 5, 14),
                        weekday_format: DatePicker::WeekdayFormat::Short,
                        #[story(default = false)]
                        disabled: state.disabled,
                        #[story(default = false)]
                        read_only: state.read_only,
                        #[story(default = false)]
                        required: state.required,
                        #[story(default = true)]
                        close_on_date_select: state.close_on_date_select,
                        #[story(default = false)]
                        prevent_deselect: state.prevent_deselect,
                        #[story(default = false)]
                        fixed_weeks: state.fixed_weeks,
                        #[story(default = true)]
                        disable_days_outside_month: state.disable_days_outside_month,
                        #[story(stage)]
                        on_value_change: move |next: Option<DatePicker::DateValue>| {
                            ctx_val.update_state(|s, log| {
                                let before = s.value.clone();
                                s.value = next.map(|v| v.to_iso_string()).unwrap_or_else(|| "empty".into());
                                s.change_count += 1;
                                log.record_transition(0, "value_change", before, s.value.clone(), None);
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
                        div {
                            class: FIELD_WRAP_CLASS,
                            DatePicker::Label {
                                class: LABEL_CLASS,
                                "{state.label}"
                            }
                            div {
                                class: SHELL_CLASS,
                                DatePicker::Input {
                                    class: INPUT_CLASS,
                                    #[story(code = RENDER_SEGMENTS_HEADLESS)]
                                    render_children: render_picker_segments,
                                }
                                DatePicker::Trigger {
                                    aria_label: "Open calendar",
                                    class: TRIGGER_CLASS,
                                    CalendarIcon { class: "h-4 w-4", "aria-hidden": "true" }
                                }
                            }
                        }
                        DatePicker::Portal {
                            DatePicker::Content {
                                #[story(default_if = state.side == SideChoice::Bottom, code = state.side.rsx_expr("DatePicker::Side"))]
                                side: state.side.to_placement_side(),
                                #[story(default_if = state.align == AlignChoice::Center, code = state.align.rsx_expr("DatePicker::Align"))]
                                align: state.align.to_placement_align(),
                                #[story(code = format!("{offset:.1}"))]
                                side_offset: offset,
                                class: CONTENT_CLASS,
                                DatePicker::Calendar {
                                    #[story(code = RENDER_CALENDAR_HEADLESS)]
                                    render_children: render_picker_calendar,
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
            ("value".into(), state.value.clone()),
            ("open".into(), state.open.to_string()),
            ("change_count".into(), state.change_count.to_string()),
        ]
    })
    .with_runtime_reset(|state| {
        state.value = "2026-05-14".into();
        state.open = false;
        state.change_count = 0;
    })
    .with_default_presentation(story_presentation())
    .erase()
}
