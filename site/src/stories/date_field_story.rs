use dioxus::prelude::*;
use monoxus::DateField;
use storybooxus::storycore::{StoryChoice, StoryControls, StoryEntryMeta};
use storybooxus::{ErasedStory, TypedStory, story_rsx};

use super::shared::STORY_CATEGORY;
use super::{STAGE_CLASS, story_presentation};

const FIELD_WRAP_CLASS: &str = "flex flex-col gap-1.5";
const LABEL_CLASS: &str = "text-xs font-medium text-foreground-alt select-none";
const INPUT_CLASS: &str = "inline-flex h-10 items-center rounded-input border border-border-input bg-background px-3 text-sm text-foreground shadow-mini transition-colors hover:border-border-input-hover focus-within:border-border-input-hover focus-within:shadow-date-field-focus data-[disabled]:opacity-50 data-[invalid]:border-destructive";
const SEGMENT_CLASS: &str = "rounded px-0.5 py-0.5 tabular-nums outline-none hover:bg-muted focus:bg-dark focus:text-background data-[placeholder]:text-muted-foreground data-[segment=literal]:px-0.5 data-[segment=literal]:text-muted-foreground data-[segment=literal]:hover:bg-transparent data-[disabled]:pointer-events-none";
const HINT_CLASS: &str = "text-xs text-muted-foreground";
const ERROR_CLASS: &str = "text-xs font-medium text-destructive";

const RENDER_SEGMENTS_HEADLESS: &str = "move |segments: Vec<DateField::SegmentItem>| rsx! {\n    for seg in segments {\n        DateField::Segment {\n            part: seg.kind(),\n            index: seg.index,\n        }\n    }\n}";

/// Returns all 2 `DateField` Storybooxus stories in catalog order.
pub fn stories() -> Vec<ErasedStory> {
    vec![date_field_story(), date_field_validation_story()]
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, StoryChoice)]
pub enum DateGranularityChoice {
    #[default]
    Day,
    Hour,
    Minute,
    Second,
}

impl DateGranularityChoice {
    pub const fn to_granularity(self) -> DateField::Granularity {
        match self {
            Self::Day => DateField::Granularity::Day,
            Self::Hour => DateField::Granularity::Hour,
            Self::Minute => DateField::Granularity::Minute,
            Self::Second => DateField::Granularity::Second,
        }
    }

    pub fn rsx_expr(self, prefix: &str) -> String {
        format!("{prefix}::{}", self.rsx_variant())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, StoryChoice)]
pub enum HourCycleChoice {
    #[default]
    H12,
    H24,
}

impl HourCycleChoice {
    pub const fn to_hour_cycle(self) -> DateField::HourCycle {
        match self {
            Self::H12 => DateField::HourCycle::H12,
            Self::H24 => DateField::HourCycle::H24,
        }
    }

    pub fn rsx_expr(self, prefix: &str) -> String {
        format!("{prefix}::{}", self.rsx_variant())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, StoryChoice)]
pub enum CalendarLocaleChoice {
    #[default]
    EnUs,
    EnGb,
    KoKr,
    Iso,
}

impl CalendarLocaleChoice {
    pub fn to_locale(self) -> DateField::Locale {
        match self {
            Self::EnUs => DateField::Locale::EnUs,
            Self::EnGb => DateField::Locale::EnGb,
            Self::KoKr => DateField::Locale::KoKr,
            Self::Iso => DateField::Locale::Iso,
        }
    }

    pub fn rsx_expr(self, prefix: &str) -> String {
        format!("{prefix}::{}", self.rsx_variant())
    }
}

fn render_date_segments(segments: Vec<DateField::SegmentItem>) -> Element {
    rsx! {
        for seg in segments {
            DateField::Segment {
                key: "{seg.index}",
                part: seg.kind(),
                index: seg.index,
                class: SEGMENT_CLASS,
            }
        }
    }
}

// ---------------------------------------------------------------------------
// 1. date-field (Default — Hero)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, StoryControls)]
pub struct DateFieldStoryState {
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
    pub value: String,
    pub change_count: u32,
}

impl Default for DateFieldStoryState {
    fn default() -> Self {
        Self {
            label: "Birthday".into(),
            disabled: false,
            read_only: false,
            required: false,
            granularity: DateGranularityChoice::Day,
            hour_cycle: HourCycleChoice::H12,
            hide_time_zone: false,
            locale: CalendarLocaleChoice::EnUs,
            value: "2026-05-14".into(),
            change_count: 0,
        }
    }
}

pub fn date_field_story() -> ErasedStory {
    TypedStory::from_view(
        StoryEntryMeta {
            slug: "date-field",
            title: "Default",
            category: STORY_CATEGORY,
            description: "Segmented date spinbutton input with locale formatting, keyboard stepping, and deterministic May 14, 2026 initial value.",
            component_name: "Date Field",
            source_file: "ui/monoxus/site/src/stories/date_field_story.rs",
            source_line: line!(),
            substories: &[],
        },
        DateFieldStoryState::default(),
        story_rsx! {
            state: |state: &DateFieldStoryState, ctx|
            imports: [
                "use monoxus::DateField;",
            ],
            stage_setup: {
                let ctx_val = ctx.clone();
            },
            rsx: {
                #[story(unwrap)]
                div {
                    class: STAGE_CLASS,
                    DateField {
                        default_value: DateField::Date::from_ymd_clamped(2026, 5, 14),
                        #[story(stage)]
                        today: DateField::Date::from_ymd_clamped(2026, 5, 14),
                        #[story(default = false)]
                        disabled: state.disabled,
                        #[story(default = false)]
                        read_only: state.read_only,
                        #[story(default = false)]
                        required: state.required,
                        #[story(default_if = state.granularity == DateGranularityChoice::Day, code = state.granularity.rsx_expr("DateField::Granularity"))]
                        granularity: state.granularity.to_granularity(),
                        #[story(default_if = state.hour_cycle == HourCycleChoice::H12, code = state.hour_cycle.rsx_expr("DateField::HourCycle"))]
                        hour_cycle: state.hour_cycle.to_hour_cycle(),
                        #[story(default = false)]
                        hide_time_zone: state.hide_time_zone,
                        #[story(default_if = state.locale == CalendarLocaleChoice::EnUs, code = state.locale.rsx_expr("DateField::Locale"))]
                        locale: state.locale.to_locale(),
                        #[story(stage)]
                        on_value_change: move |next: Option<DateField::DateValue>| {
                            ctx_val.update_state(|s, log| {
                                let before = s.value.clone();
                                s.value = next.map(|v| v.to_iso_string()).unwrap_or_else(|| "empty".into());
                                s.change_count += 1;
                                log.record_transition(0, "value_change", before, s.value.clone(), None);
                            });
                        },
                        div {
                            class: FIELD_WRAP_CLASS,
                            DateField::Label {
                                class: LABEL_CLASS,
                                "{state.label}"
                            }
                            DateField::Input {
                                class: INPUT_CLASS,
                                #[story(code = RENDER_SEGMENTS_HEADLESS)]
                                render_children: render_date_segments,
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
        state.value = "2026-05-14".into();
        state.change_count = 0;
    })
    .with_default_presentation(story_presentation())
    .erase()
}

// ---------------------------------------------------------------------------
// 2. date-field-validation (Validation)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, StoryControls)]
pub struct DateFieldValidationStoryState {
    #[story(control(label = "Disabled", library_value = false, category = "State"))]
    pub disabled: bool,
    #[story(control(label = "Read Only", library_value = false, category = "State"))]
    pub read_only: bool,
    #[story(control(label = "Required", library_value = false, category = "State"))]
    pub required: bool,
    pub value: String,
    pub invalid_reason: String,
    pub change_count: u32,
}

impl Default for DateFieldValidationStoryState {
    fn default() -> Self {
        Self {
            disabled: false,
            read_only: false,
            required: false,
            value: "2026-05-14".into(),
            invalid_reason: "valid".into(),
            change_count: 0,
        }
    }
}

pub fn date_field_validation_story() -> ErasedStory {
    TypedStory::from_view(
        StoryEntryMeta {
            slug: "date-field-validation",
            title: "Validation",
            category: STORY_CATEGORY,
            description: "Date field constrained to May 4–25, 2026 with live out-of-range invalid state feedback.",
            component_name: "Date Field",
            source_file: "ui/monoxus/site/src/stories/date_field_story.rs",
            source_line: line!(),
            substories: &[],
        },
        DateFieldValidationStoryState::default(),
        story_rsx! {
            state: |state: &DateFieldValidationStoryState, ctx|
            imports: [
                "use monoxus::DateField;",
            ],
            stage_setup: {
                let ctx_val = ctx.clone();
                let ctx_inv = ctx.clone();
            },
            rsx: {
                #[story(unwrap)]
                div {
                    class: STAGE_CLASS,
                    DateField {
                        default_value: DateField::Date::from_ymd_clamped(2026, 5, 14),
                        #[story(stage)]
                        today: DateField::Date::from_ymd_clamped(2026, 5, 14),
                        min_value: DateField::Date::from_ymd_clamped(2026, 5, 4),
                        max_value: DateField::Date::from_ymd_clamped(2026, 5, 25),
                        #[story(default = false)]
                        disabled: state.disabled,
                        #[story(default = false)]
                        read_only: state.read_only,
                        #[story(default = false)]
                        required: state.required,
                        #[story(stage)]
                        on_value_change: move |next: Option<DateField::DateValue>| {
                            ctx_val.update_state(|s, log| {
                                let before = s.value.clone();
                                s.value = next.map(|v| v.to_iso_string()).unwrap_or_else(|| "empty".into());
                                s.invalid_reason = "valid".into();
                                s.change_count += 1;
                                log.record_transition(0, "value_change", before, s.value.clone(), None);
                            });
                        },
                        #[story(stage)]
                        on_invalid: move |evt: DateField::InvalidEvent| {
                            ctx_inv.update_state(|s, _log| {
                                s.invalid_reason = format!("{:?}", evt.reason);
                            });
                        },
                        div {
                            class: FIELD_WRAP_CLASS,
                            DateField::Label {
                                class: LABEL_CLASS,
                                "Event date"
                            }
                            DateField::Input {
                                class: INPUT_CLASS,
                                #[story(code = RENDER_SEGMENTS_HEADLESS)]
                                render_children: render_date_segments,
                            }
                            p {
                                class: HINT_CLASS,
                                "Allowed: May 4, 2026 – May 25, 2026"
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
        state.value = "2026-05-14".into();
        state.invalid_reason = "valid".into();
        state.change_count = 0;
    })
    .with_default_presentation(story_presentation())
    .erase()
}
