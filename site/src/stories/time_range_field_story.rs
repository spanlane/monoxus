use dioxus::prelude::*;
use monoxus::TimeRangeField;
use storybooxus::storycore::{StoryControls, StoryEntryMeta};
use storybooxus::{ErasedStory, TypedStory, story_rsx};

use super::date_field_story::{CalendarLocaleChoice, HourCycleChoice};
use super::shared::STORY_CATEGORY;
use super::time_field_story::TimeGranularityChoice;
use super::{STAGE_CLASS, story_presentation};

const ROOT_CLASS: &str = "flex flex-col gap-1.5";
const LABEL_CLASS: &str = "text-xs font-medium text-foreground-alt select-none";
const SHELL_CLASS: &str = "inline-flex h-10 items-center gap-1.5 rounded-input border border-border-input bg-background px-3 text-sm text-foreground shadow-mini transition-colors hover:border-border-input-hover focus-within:border-border-input-hover focus-within:shadow-date-field-focus data-[disabled]:opacity-50 data-[invalid]:border-destructive";
const INPUT_CLASS: &str = "inline-flex items-center";
const SEP_CLASS: &str = "px-1 text-muted-foreground select-none";
const SEGMENT_CLASS: &str = "rounded px-0.5 py-0.5 tabular-nums outline-none hover:bg-muted focus:bg-dark focus:text-background data-[placeholder]:text-muted-foreground data-[segment=literal]:px-0.5 data-[segment=literal]:text-muted-foreground data-[segment=literal]:hover:bg-transparent data-[disabled]:pointer-events-none";

const RENDER_START_HEADLESS: &str = "move |segments: Vec<TimeRangeField::SegmentItem>| rsx! {\n    for seg in segments {\n        TimeRangeField::Segment {\n            part: seg.kind(),\n            index: seg.index,\n        }\n    }\n}";

const RENDER_END_HEADLESS: &str = "move |segments: Vec<TimeRangeField::SegmentItem>| rsx! {\n    for seg in segments {\n        TimeRangeField::Segment {\n            part: seg.kind(),\n            index: seg.index,\n        }\n    }\n}";

/// Returns all `TimeRangeField` Storybooxus stories in catalog order.
pub fn stories() -> Vec<ErasedStory> {
    vec![time_range_field_story()]
}

fn render_start_segments(segments: Vec<TimeRangeField::SegmentItem>) -> Element {
    rsx! {
        for seg in segments {
            TimeRangeField::Segment {
                key: "s-{seg.index}",
                part: seg.kind(),
                index: seg.index,
                class: SEGMENT_CLASS,
            }
        }
    }
}

fn render_end_segments(segments: Vec<TimeRangeField::SegmentItem>) -> Element {
    rsx! {
        for seg in segments {
            TimeRangeField::Segment {
                key: "e-{seg.index}",
                part: seg.kind(),
                index: seg.index,
                class: SEGMENT_CLASS,
            }
        }
    }
}

// ---------------------------------------------------------------------------
// 1. time-range-field (Default — Hero)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, StoryControls)]
pub struct TimeRangeFieldStoryState {
    #[story(control(
        label = "Label",
        binding = "children",
        library_value = "Business hours",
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
        library_value = TimeGranularityChoice::Minute,
        category = "Behavior"
    ))]
    pub granularity: TimeGranularityChoice,
    #[story(control(
        label = "Hour Cycle",
        library_value = HourCycleChoice::H12,
        category = "Behavior"
    ))]
    pub hour_cycle: HourCycleChoice,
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

impl Default for TimeRangeFieldStoryState {
    fn default() -> Self {
        Self {
            label: "Business hours".into(),
            disabled: false,
            read_only: false,
            required: false,
            granularity: TimeGranularityChoice::Minute,
            hour_cycle: HourCycleChoice::H12,
            locale: CalendarLocaleChoice::EnUs,
            range_start: "09:00:00".into(),
            range_end: "17:30:00".into(),
            change_count: 0,
        }
    }
}

pub fn time_range_field_story() -> ErasedStory {
    TypedStory::from_view(
        StoryEntryMeta {
            slug: "time-range-field",
            title: "Default",
            category: STORY_CATEGORY,
            description: "Dual-endpoint segmented wall-clock time range input with cross-boundary arrow navigation and 12/24-hour support.",
            component_name: "Time Range Field",
            source_file: "ui/monoxus/site/src/stories/time_range_field_story.rs",
            source_line: line!(),
            substories: &[],
        },
        TimeRangeFieldStoryState::default(),
        story_rsx! {
            state: |state: &TimeRangeFieldStoryState, ctx|
            imports: [
                "use monoxus::TimeRangeField;",
            ],
            stage_setup: {
                let ctx_val = ctx.clone();
            },
            rsx: {
                #[story(unwrap)]
                div {
                    class: STAGE_CLASS,
                    TimeRangeField {
                        default_value: TimeRangeField::TimeRange::between(
                            TimeRangeField::Time::from_hms_clamped(9, 0, 0),
                            TimeRangeField::Time::from_hms_clamped(17, 30, 0),
                        ),
                        #[story(default = false)]
                        disabled: state.disabled,
                        #[story(default = false)]
                        read_only: state.read_only,
                        #[story(default = false)]
                        required: state.required,
                        #[story(default_if = state.granularity == TimeGranularityChoice::Minute, code = state.granularity.rsx_expr("TimeRangeField::TimeGranularity"))]
                        granularity: state.granularity.to_granularity(),
                        #[story(default_if = state.hour_cycle == HourCycleChoice::H12, code = state.hour_cycle.rsx_expr("TimeRangeField::HourCycle"))]
                        hour_cycle: state.hour_cycle.to_hour_cycle(),
                        #[story(default_if = state.locale == CalendarLocaleChoice::EnUs, code = state.locale.rsx_expr("TimeRangeField::Locale"))]
                        locale: state.locale.to_locale(),
                        class: ROOT_CLASS,
                        #[story(stage)]
                        on_value_change: move |next: TimeRangeField::TimeRange| {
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
                        TimeRangeField::Label {
                            class: LABEL_CLASS,
                            "{state.label}"
                        }
                        div {
                            class: SHELL_CLASS,
                            TimeRangeField::Input {
                                kind: TimeRangeField::InputKind::Start,
                                class: INPUT_CLASS,
                                #[story(code = RENDER_START_HEADLESS)]
                                render_children: render_start_segments,
                            }
                            span {
                                class: SEP_CLASS,
                                "aria-hidden": "true",
                                "to"
                            }
                            TimeRangeField::Input {
                                kind: TimeRangeField::InputKind::End,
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
        state.range_start = "09:00:00".into();
        state.range_end = "17:30:00".into();
        state.change_count = 0;
    })
    .with_default_presentation(story_presentation())
    .erase()
}
