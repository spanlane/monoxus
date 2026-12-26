use dioxus::prelude::*;
use monoxus::DateRangeField;
use storybooxus::storycore::{StoryControls, StoryEntryMeta};
use storybooxus::{ErasedStory, TypedStory, story_rsx};

use super::date_field_story::{
    CalendarLocaleChoice, DateGranularityChoice, HourCycleChoice,
};
use super::shared::STORY_CATEGORY;
use super::{STAGE_CLASS, story_presentation};

const ROOT_CLASS: &str = "flex flex-col gap-1.5";
const LABEL_CLASS: &str = "text-xs font-medium text-foreground-alt select-none";
const SHELL_CLASS: &str = "inline-flex h-10 items-center gap-1.5 rounded-input border border-border-input bg-background px-3 text-sm text-foreground shadow-mini transition-colors hover:border-border-input-hover focus-within:border-border-input-hover focus-within:shadow-date-field-focus data-[disabled]:opacity-50 data-[invalid]:border-destructive";
const INPUT_CLASS: &str = "inline-flex items-center";
const SEP_CLASS: &str = "px-1 text-muted-foreground select-none";
const SEGMENT_CLASS: &str = "rounded px-0.5 py-0.5 tabular-nums outline-none hover:bg-muted focus:bg-dark focus:text-background data-[placeholder]:text-muted-foreground data-[segment=literal]:px-0.5 data-[segment=literal]:text-muted-foreground data-[segment=literal]:hover:bg-transparent data-[disabled]:pointer-events-none";

const RENDER_START_HEADLESS: &str = "move |segments: Vec<DateRangeField::SegmentItem>| rsx! {\n    for seg in segments {\n        DateRangeField::Segment {\n            part: seg.kind(),\n            index: seg.index,\n        }\n    }\n}";

const RENDER_END_HEADLESS: &str = "move |segments: Vec<DateRangeField::SegmentItem>| rsx! {\n    for seg in segments {\n        DateRangeField::Segment {\n            part: seg.kind(),\n            index: seg.index,\n        }\n    }\n}";

/// Returns all `DateRangeField` Storybooxus stories in catalog order.
pub fn stories() -> Vec<ErasedStory> {
    vec![date_range_field_story()]
}

fn render_start_segments(segments: Vec<DateRangeField::SegmentItem>) -> Element {
    rsx! {
        for seg in segments {
            DateRangeField::Segment {
                key: "s-{seg.index}",
                part: seg.kind(),
                index: seg.index,
                class: SEGMENT_CLASS,
            }
        }
    }
}

fn render_end_segments(segments: Vec<DateRangeField::SegmentItem>) -> Element {
    rsx! {
        for seg in segments {
            DateRangeField::Segment {
                key: "e-{seg.index}",
                part: seg.kind(),
                index: seg.index,
                class: SEGMENT_CLASS,
            }
        }
    }
}

// ---------------------------------------------------------------------------
// 1. date-range-field (Default — Hero)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, StoryControls)]
pub struct DateRangeFieldStoryState {
    #[story(control(
        label = "Label",
        binding = "children",
        library_value = "Hotel dates",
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
        label = "Granularity",
        library_value = DateGranularityChoice::Day,
        category = "Behavior"
    ))]
    pub granularity: DateGranularityChoice,
    #[story(control(
        label = "Hour Cycle",
        library_value = HourCycleChoice::H12,
        category = "Behavior"
    ))]
    pub hour_cycle: HourCycleChoice,
    #[story(control(label = "Hide Time Zone", library_value = false, category = "Behavior"))]
    pub hide_time_zone: bool,
    #[story(control(
        label = "Locale",
        library_value = CalendarLocaleChoice::EnUs,
        category = "Content"
    ))]
    pub locale: CalendarLocaleChoice,
    pub range_start: String,
    pub range_end: String,
    pub change_count: u32,
}

impl Default for DateRangeFieldStoryState {
    fn default() -> Self {
        Self {
            label: "Hotel dates".into(),
            disabled: false,
            read_only: false,
            required: false,
            granularity: DateGranularityChoice::Day,
            hour_cycle: HourCycleChoice::H12,
            hide_time_zone: false,
            locale: CalendarLocaleChoice::EnUs,
            range_start: "2026-05-10".into(),
            range_end: "2026-05-16".into(),
            change_count: 0,
        }
    }
}

pub fn date_range_field_story() -> ErasedStory {
    TypedStory::from_view(
        StoryEntryMeta {
            slug: "date-range-field",
            title: "Default",
            category: STORY_CATEGORY,
            description: "Dual-endpoint segmented date range input with cross-boundary arrow navigation and chronological validation.",
            component_name: "Date Range Field",
            source_file: "ui/monoxus/site/src/stories/date_range_field_story.rs",
            source_line: line!(),
            substories: &[],
        },
        DateRangeFieldStoryState::default(),
        story_rsx! {
            state: |state: &DateRangeFieldStoryState, ctx|
            imports: [
                "use monoxus::DateRangeField;",
            ],
            stage_setup: {
                let ctx_val = ctx.clone();
            },
            rsx: {
                #[story(unwrap)]
                div {
                    class: STAGE_CLASS,
                    DateRangeField {
                        default_value: DateRangeField::DateValueRange::between(
                            DateRangeField::Date::from_ymd_clamped(2026, 5, 10),
                            DateRangeField::Date::from_ymd_clamped(2026, 5, 16),
                        ),
                        #[story(stage)]
                        today: DateRangeField::Date::from_ymd_clamped(2026, 5, 14),
                        #[story(default = false)]
                        disabled: state.disabled,
                        #[story(default = false)]
                        read_only: state.read_only,
                        #[story(default = false)]
                        required: state.required,
                        #[story(default_if = state.granularity == DateGranularityChoice::Day, code = state.granularity.rsx_expr("DateRangeField::Granularity"))]
                        granularity: state.granularity.to_granularity(),
                        #[story(default_if = state.hour_cycle == HourCycleChoice::H12, code = state.hour_cycle.rsx_expr("DateRangeField::HourCycle"))]
                        hour_cycle: state.hour_cycle.to_hour_cycle(),
                        #[story(default = false)]
                        hide_time_zone: state.hide_time_zone,
                        #[story(default_if = state.locale == CalendarLocaleChoice::EnUs, code = state.locale.rsx_expr("DateRangeField::Locale"))]
                        locale: state.locale.to_locale(),
                        class: ROOT_CLASS,
                        #[story(stage)]
                        on_value_change: move |next: DateRangeField::DateValueRange| {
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
                        DateRangeField::Label {
                            class: LABEL_CLASS,
                            "{state.label}"
                        }
                        div {
                            class: SHELL_CLASS,
                            DateRangeField::Input {
                                kind: DateRangeField::InputKind::Start,
                                class: INPUT_CLASS,
                                #[story(code = RENDER_START_HEADLESS)]
                                render_children: render_start_segments,
                            }
                            span {
                                class: SEP_CLASS,
                                "aria-hidden": "true",
                                "–"
                            }
                            DateRangeField::Input {
                                kind: DateRangeField::InputKind::End,
                                class: INPUT_CLASS,
                                #[story(code = RENDER_END_HEADLESS)]
                                render_children: render_end_segments,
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
