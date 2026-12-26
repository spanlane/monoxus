use dioxus::prelude::*;
use monoxus::TimeField;
use storybooxus::storycore::{StoryChoice, StoryControls, StoryEntryMeta};
use storybooxus::{ErasedStory, TypedStory, story_rsx};

use super::date_field_story::{CalendarLocaleChoice, HourCycleChoice};
use super::shared::STORY_CATEGORY;
use super::{STAGE_CLASS, story_presentation};

const FIELD_WRAP_CLASS: &str = "flex flex-col gap-1.5";
const LABEL_CLASS: &str = "text-xs font-medium text-foreground-alt select-none";
const INPUT_CLASS: &str = "inline-flex h-10 items-center rounded-input border border-border-input bg-background px-3 text-sm text-foreground shadow-mini transition-colors hover:border-border-input-hover focus-within:border-border-input-hover focus-within:shadow-date-field-focus data-[disabled]:opacity-50 data-[invalid]:border-destructive";
const SEGMENT_CLASS: &str = "rounded px-0.5 py-0.5 tabular-nums outline-none hover:bg-muted focus:bg-dark focus:text-background data-[placeholder]:text-muted-foreground data-[segment=literal]:px-0.5 data-[segment=literal]:text-muted-foreground data-[segment=literal]:hover:bg-transparent data-[disabled]:pointer-events-none";
const HINT_CLASS: &str = "text-xs text-muted-foreground";
const ERROR_CLASS: &str = "text-xs font-medium text-destructive";

const RENDER_SEGMENTS_HEADLESS: &str = "move |segments: Vec<TimeField::SegmentItem>| rsx! {\n    for seg in segments {\n        TimeField::Segment {\n            part: seg.kind(),\n            index: seg.index,\n        }\n    }\n}";

/// Returns all 2 `TimeField` Storybooxus stories in catalog order.
pub fn stories() -> Vec<ErasedStory> {
    vec![time_field_story(), time_field_validation_story()]
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, StoryChoice)]
pub enum TimeGranularityChoice {
    Hour,
    #[default]
    Minute,
    Second,
}

impl TimeGranularityChoice {
    pub const fn to_granularity(self) -> TimeField::TimeGranularity {
        match self {
            Self::Hour => TimeField::TimeGranularity::Hour,
            Self::Minute => TimeField::TimeGranularity::Minute,
            Self::Second => TimeField::TimeGranularity::Second,
        }
    }

    pub fn rsx_expr(self, prefix: &str) -> String {
        format!("{prefix}::{}", self.rsx_variant())
    }
}

fn render_time_segments(segments: Vec<TimeField::SegmentItem>) -> Element {
    rsx! {
        for seg in segments {
            TimeField::Segment {
                key: "{seg.index}",
                part: seg.kind(),
                index: seg.index,
                class: SEGMENT_CLASS,
            }
        }
    }
}

// ---------------------------------------------------------------------------
// 1. time-field (Default — Hero)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, StoryControls)]
pub struct TimeFieldStoryState {
    #[story(control(
        label = "Label",
        binding = "children",
        library_value = "Appointment time",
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
    pub value: String,
    pub change_count: u32,
}

impl Default for TimeFieldStoryState {
    fn default() -> Self {
        Self {
            label: "Appointment time".into(),
            disabled: false,
            read_only: false,
            required: false,
            granularity: TimeGranularityChoice::Minute,
            hour_cycle: HourCycleChoice::H12,
            locale: CalendarLocaleChoice::EnUs,
            value: "09:30:00".into(),
            change_count: 0,
        }
    }
}

pub fn time_field_story() -> ErasedStory {
    TypedStory::from_view(
        StoryEntryMeta {
            slug: "time-field",
            title: "Default",
            category: STORY_CATEGORY,
            description: "Segmented wall-clock time spinbutton input supporting 12/24-hour cycles, granularity options, and keyboard stepping.",
            component_name: "Time Field",
            source_file: "ui/monoxus/site/src/stories/time_field_story.rs",
            source_line: line!(),
            substories: &[],
        },
        TimeFieldStoryState::default(),
        story_rsx! {
            state: |state: &TimeFieldStoryState, ctx|
            imports: [
                "use monoxus::TimeField;",
            ],
            stage_setup: {
                let ctx_val = ctx.clone();
            },
            rsx: {
                #[story(unwrap)]
                div {
                    class: STAGE_CLASS,
                    TimeField {
                        default_value: TimeField::Time::from_hms_clamped(9, 30, 0),
                        #[story(default = false)]
                        disabled: state.disabled,
                        #[story(default = false)]
                        read_only: state.read_only,
                        #[story(default = false)]
                        required: state.required,
                        #[story(default_if = state.granularity == TimeGranularityChoice::Minute, code = state.granularity.rsx_expr("TimeField::TimeGranularity"))]
                        granularity: state.granularity.to_granularity(),
                        #[story(default_if = state.hour_cycle == HourCycleChoice::H12, code = state.hour_cycle.rsx_expr("TimeField::HourCycle"))]
                        hour_cycle: state.hour_cycle.to_hour_cycle(),
                        #[story(default_if = state.locale == CalendarLocaleChoice::EnUs, code = state.locale.rsx_expr("TimeField::Locale"))]
                        locale: state.locale.to_locale(),
                        #[story(stage)]
                        on_value_change: move |next: Option<TimeField::TimeValue>| {
                            ctx_val.update_state(|s, log| {
                                let before = s.value.clone();
                                s.value = next.map(|v| v.to_iso_string()).unwrap_or_else(|| "empty".into());
                                s.change_count += 1;
                                log.record_transition(0, "value_change", before, s.value.clone(), None);
                            });
                        },
                        div {
                            class: FIELD_WRAP_CLASS,
                            TimeField::Label {
                                class: LABEL_CLASS,
                                "{state.label}"
                            }
                            TimeField::Input {
                                class: INPUT_CLASS,
                                #[story(code = RENDER_SEGMENTS_HEADLESS)]
                                render_children: render_time_segments,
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
            ("change_count".into(), state.change_count.to_string()),
        ]
    })
    .with_runtime_reset(|state| {
        state.value = "09:30:00".into();
        state.change_count = 0;
    })
    .with_default_presentation(story_presentation())
    .erase()
}

// ---------------------------------------------------------------------------
// 2. time-field-validation (Business hours)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, StoryControls)]
pub struct TimeFieldValidationStoryState {
    #[story(control(label = "Disabled", library_value = false, category = "State"))]
    pub disabled: bool,
    #[story(control(label = "Read Only", library_value = false, category = "State"))]
    pub read_only: bool,
    #[story(control(label = "Required", library_value = false, category = "State"))]
    pub required: bool,
    #[story(control(
        label = "Hour Cycle",
        library_value = HourCycleChoice::H12,
        category = "Behavior"
    ))]
    pub hour_cycle: HourCycleChoice,
    pub value: String,
    pub invalid_reason: String,
    pub change_count: u32,
}

impl Default for TimeFieldValidationStoryState {
    fn default() -> Self {
        Self {
            disabled: false,
            read_only: false,
            required: false,
            hour_cycle: HourCycleChoice::H12,
            value: "09:30:00".into(),
            invalid_reason: "valid".into(),
            change_count: 0,
        }
    }
}

pub fn time_field_validation_story() -> ErasedStory {
    TypedStory::from_view(
        StoryEntryMeta {
            slug: "time-field-validation",
            title: "Business hours",
            category: STORY_CATEGORY,
            description: "Time field restricted to business hours (09:00–17:00) with min/max validation feedback.",
            component_name: "Time Field",
            source_file: "ui/monoxus/site/src/stories/time_field_story.rs",
            source_line: line!(),
            substories: &[],
        },
        TimeFieldValidationStoryState::default(),
        story_rsx! {
            state: |state: &TimeFieldValidationStoryState, ctx|
            imports: [
                "use monoxus::TimeField;",
            ],
            stage_setup: {
                let ctx_val = ctx.clone();
                let ctx_inv = ctx.clone();
            },
            rsx: {
                #[story(unwrap)]
                div {
                    class: STAGE_CLASS,
                    TimeField {
                        default_value: TimeField::Time::from_hms_clamped(9, 30, 0),
                        min_value: TimeField::Time::from_hms_clamped(9, 0, 0),
                        max_value: TimeField::Time::from_hms_clamped(17, 0, 0),
                        #[story(default = false)]
                        disabled: state.disabled,
                        #[story(default = false)]
                        read_only: state.read_only,
                        #[story(default = false)]
                        required: state.required,
                        #[story(default_if = state.hour_cycle == HourCycleChoice::H12, code = state.hour_cycle.rsx_expr("TimeField::HourCycle"))]
                        hour_cycle: state.hour_cycle.to_hour_cycle(),
                        #[story(stage)]
                        on_value_change: move |next: Option<TimeField::TimeValue>| {
                            ctx_val.update_state(|s, log| {
                                let before = s.value.clone();
                                s.value = next.map(|v| v.to_iso_string()).unwrap_or_else(|| "empty".into());
                                s.invalid_reason = "valid".into();
                                s.change_count += 1;
                                log.record_transition(0, "value_change", before, s.value.clone(), None);
                            });
                        },
                        #[story(stage)]
                        on_invalid: move |evt: TimeField::InvalidEvent| {
                            ctx_inv.update_state(|s, _log| {
                                s.invalid_reason = format!("{:?}", evt.reason);
                            });
                        },
                        div {
                            class: FIELD_WRAP_CLASS,
                            TimeField::Label {
                                class: LABEL_CLASS,
                                "Business hours"
                            }
                            TimeField::Input {
                                class: INPUT_CLASS,
                                #[story(code = RENDER_SEGMENTS_HEADLESS)]
                                render_children: render_time_segments,
                            }
                            p {
                                class: HINT_CLASS,
                                "Allowed: 09:00 AM – 05:00 PM"
                            }
                            #[story(stage)]
                            if state.invalid_reason != "valid" {
                                p {
                                    class: ERROR_CLASS,
                                    "Validation state: {state.invalid_reason}"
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
            ("invalid_reason".into(), state.invalid_reason.clone()),
            ("change_count".into(), state.change_count.to_string()),
        ]
    })
    .with_runtime_reset(|state| {
        state.value = "09:30:00".into();
        state.invalid_reason = "valid".into();
        state.change_count = 0;
    })
    .with_default_presentation(story_presentation())
    .erase()
}
