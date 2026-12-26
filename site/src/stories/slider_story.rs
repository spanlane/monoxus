use dioxus::prelude::*;
use monoxus::Slider;
use storybooxus::storycore::{StoryChoice, StoryControls, StoryEntryMeta};
use storybooxus::{ErasedStory, TypedStory, story_rsx};

use super::shared::STORY_CATEGORY;
use super::{STAGE_CLASS, story_presentation};

const SLIDER_ROOT_CLASS: &str = "w-56 max-w-full select-none";
const STEPS_ROOT_CLASS: &str = "grid w-56 max-w-full grid-cols-2 gap-y-2 select-none";
const MARKS_ROOT_CLASS: &str = "flex w-56 max-w-full flex-col gap-1 select-none";
const VERTICAL_ROOT_CLASS: &str = "flex justify-center select-none";
const CONTROL_CLASS: &str = "flex w-full touch-none items-center py-3 select-none";
const STEPS_CONTROL_CLASS: &str = "col-span-2 flex w-full touch-none items-center py-3 select-none";
const VERTICAL_CONTROL_CLASS: &str = "flex h-32 touch-none justify-center px-3 select-none";
const TRACK_CLASS: &str = "relative h-1 w-full rounded-full bg-muted select-none";
const VERTICAL_TRACK_CLASS: &str = "relative h-full w-1 rounded-full bg-muted select-none";
const INDICATOR_CLASS: &str = "rounded-full bg-dark select-none";
const THUMB_CLASS: &str = "size-4 cursor-pointer rounded-full border border-dark bg-background shadow-mini outline-none select-none focus-visible:ring-2 focus-visible:ring-foreground focus-visible:ring-offset-2 focus-visible:ring-offset-background data-[disabled]:cursor-not-allowed data-[disabled]:opacity-50";
const LABEL_CLASS: &str = "text-sm font-medium text-foreground";
const VALUE_CLASS: &str = "text-right text-sm text-foreground tabular-nums";
const MARK_CLASS: &str = "pointer-events-none h-2 w-px bg-border-input-hover";
const MARK_LABELS_CLASS: &str = "relative h-4 w-full text-xs text-muted-foreground tabular-nums select-none";

/// Thumb collision behavior choice mapped to `Slider::ThumbCollisionBehavior`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, StoryChoice)]
pub enum SliderCollisionChoice {
    #[default]
    Push,
    Swap,
    None,
}

impl SliderCollisionChoice {
    pub const fn to_behavior(self) -> Slider::ThumbCollisionBehavior {
        match self {
            Self::Push => Slider::ThumbCollisionBehavior::Push,
            Self::Swap => Slider::ThumbCollisionBehavior::Swap,
            Self::None => Slider::ThumbCollisionBehavior::None,
        }
    }

    pub fn rsx_expr(self) -> String {
        format!("Slider::ThumbCollisionBehavior::{}", self.rsx_variant())
    }
}

/// Thumb alignment choice mapped to `Slider::ThumbAlignment`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, StoryChoice)]
pub enum SliderThumbAlignmentChoice {
    Center,
    #[default]
    Edge,
    EdgeClientOnly,
}

impl SliderThumbAlignmentChoice {
    pub const fn to_alignment(self) -> Slider::ThumbAlignment {
        match self {
            Self::Center => Slider::ThumbAlignment::Center,
            Self::Edge => Slider::ThumbAlignment::Edge,
            Self::EdgeClientOnly => Slider::ThumbAlignment::EdgeClientOnly,
        }
    }

    pub fn rsx_expr(self) -> String {
        format!("Slider::ThumbAlignment::{}", self.rsx_variant())
    }
}

fn format_slider_value(val: &Slider::ThumbValue) -> String {
    match val {
        Slider::ThumbValue::Single(v) => format!("{v}"),
        Slider::ThumbValue::Multiple(vs) => vs
            .iter()
            .map(|v| format!("{v}"))
            .collect::<Vec<_>>()
            .join(", "),
    }
}

/// Returns all 6 `Slider` Storybooxus stories in catalog order.
pub fn stories() -> Vec<ErasedStory> {
    vec![
        slider_story(),
        slider_range_slider_story(),
        slider_steps_story(),
        slider_marks_story(),
        slider_edge_alignment_story(),
        slider_vertical_story(),
    ]
}

// ---------------------------------------------------------------------------
// 1. slider (Default — Hero)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, StoryControls)]
pub struct SliderStoryState {
    #[story(control(label = "Disabled", library_value = false, category = "State"))]
    pub disabled: bool,
    #[story(control(label = "Read Only", library_value = false, category = "State"))]
    pub read_only: bool,
    #[story(control(label = "Inverted", library_value = false, category = "Behavior"))]
    pub inverted: bool,
    /// Live slider value (State Inspector only).
    pub live_value: String,
    /// Last committed slider value (State Inspector only).
    pub committed_value: String,
    /// Number of value changes observed (State Inspector only).
    pub change_count: u32,
}

impl Default for SliderStoryState {
    fn default() -> Self {
        Self {
            disabled: false,
            read_only: false,
            inverted: false,
            live_value: String::from("25"),
            committed_value: String::from("25"),
            change_count: 0,
        }
    }
}

pub fn slider_story() -> ErasedStory {
    TypedStory::from_view(
        StoryEntryMeta {
            slug: "slider",
            title: "Default",
            category: STORY_CATEGORY,
            description: "Single-thumb horizontal slider supporting pointer drag and keyboard stepping.",
            component_name: "Slider",
            source_file: "ui/monoxus/site/src/stories/slider_story.rs",
            source_line: line!(),
            substories: &[],
        },
        SliderStoryState::default(),
        story_rsx! {
            state: |state: &SliderStoryState, ctx|
            imports: [
                "use monoxus::Slider;",
            ],
            stage_setup: {
                let ctx_change = ctx.clone();
                let ctx_commit = ctx.clone();
            },
            rsx: {
                #[story(unwrap)]
                div {
                    class: STAGE_CLASS,
                    Slider {
                        default_value: 25.0,
                        #[story(default = false)]
                        disabled: state.disabled,
                        #[story(default = false)]
                        read_only: state.read_only,
                        #[story(default = false)]
                        inverted: state.inverted,
                        class: SLIDER_ROOT_CLASS,
                        #[story(stage)]
                        on_value_change: move |next: Slider::ThumbValue| {
                            let formatted = format_slider_value(&next);
                            ctx_change.update_state(|s, log| {
                                let before = s.live_value.clone();
                                s.live_value = formatted.clone();
                                s.change_count += 1;
                                log.record_transition(0, "value_change", before, formatted, None);
                            });
                        },
                        #[story(stage)]
                        on_value_committed: move |next: Slider::ThumbValue| {
                            let formatted = format_slider_value(&next);
                            ctx_commit.update_state(|s, log| {
                                let before = s.committed_value.clone();
                                s.committed_value = formatted.clone();
                                log.record_transition(
                                    0,
                                    "value_committed",
                                    before,
                                    formatted,
                                    None,
                                );
                            });
                        },
                        Slider::Control {
                            class: CONTROL_CLASS,
                            Slider::Track {
                                class: TRACK_CLASS,
                                Slider::Indicator {
                                    class: INDICATOR_CLASS,
                                }
                                Slider::Thumb {
                                    "aria-label": "Volume",
                                    class: THUMB_CLASS,
                                }
                            }
                        }
                    }
                }
            }
        },
    )
    .with_default_presentation(story_presentation())
    .with_state_inspector(|s| {
        vec![
            (String::from("value"), s.live_value.clone()),
            (String::from("committed"), s.committed_value.clone()),
            (String::from("changes"), s.change_count.to_string()),
        ]
    })
    .with_runtime_reset(|s| {
        s.live_value = String::from("25");
        s.committed_value = String::from("25");
        s.change_count = 0;
    })
    .erase()
}

// ---------------------------------------------------------------------------
// 2. slider-range-slider (Range slider)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, StoryControls)]
pub struct SliderRangeStoryState {
    #[story(control(
        label = "Collision Behavior",
        library_value = SliderCollisionChoice::Push,
        category = "Behavior"
    ))]
    pub collision_behavior: SliderCollisionChoice,
    #[story(control(label = "Disabled", library_value = false, category = "State"))]
    pub disabled: bool,
    /// Live range values (State Inspector only).
    pub live_value: String,
    /// Number of value changes observed (State Inspector only).
    pub change_count: u32,
}

impl Default for SliderRangeStoryState {
    fn default() -> Self {
        Self {
            collision_behavior: SliderCollisionChoice::Push,
            disabled: false,
            live_value: String::from("25, 45"),
            change_count: 0,
        }
    }
}

pub fn slider_range_slider_story() -> ErasedStory {
    TypedStory::from_view(
        StoryEntryMeta {
            slug: "slider-range-slider",
            title: "Range slider",
            category: STORY_CATEGORY,
            description: "Two-thumb range slider selecting a minimum and maximum bound with configurable thumb collision handling.",
            component_name: "Slider",
            source_file: "ui/monoxus/site/src/stories/slider_story.rs",
            source_line: line!(),
            substories: &[],
        },
        SliderRangeStoryState::default(),
        story_rsx! {
            state: |state: &SliderRangeStoryState, ctx|
            imports: [
                "use monoxus::Slider;",
            ],
            stage_setup: {
                let ctx_change = ctx.clone();
            },
            rsx: {
                #[story(unwrap)]
                div {
                    class: STAGE_CLASS,
                    Slider {
                        default_value: [25.0, 45.0],
                        #[story(
                            default_if = state.collision_behavior == SliderCollisionChoice::Push,
                            code = state.collision_behavior.rsx_expr()
                        )]
                        thumb_collision_behavior: state.collision_behavior.to_behavior(),
                        #[story(default = false)]
                        disabled: state.disabled,
                        class: SLIDER_ROOT_CLASS,
                        #[story(stage)]
                        on_value_change: move |next: Slider::ThumbValue| {
                            let formatted = format_slider_value(&next);
                            ctx_change.update_state(|s, log| {
                                let before = s.live_value.clone();
                                s.live_value = formatted.clone();
                                s.change_count += 1;
                                log.record_transition(0, "value_change", before, formatted, None);
                            });
                        },
                        Slider::Control {
                            class: CONTROL_CLASS,
                            Slider::Track {
                                class: TRACK_CLASS,
                                Slider::Indicator {
                                    class: INDICATOR_CLASS,
                                }
                                Slider::Thumb {
                                    index: 0, // [ALLOW-DEFAULT-PROP]
                                    "aria-label": "Minimum value",
                                    class: THUMB_CLASS,
                                }
                                Slider::Thumb {
                                    index: 1,
                                    "aria-label": "Maximum value",
                                    class: THUMB_CLASS,
                                }
                            }
                        }
                    }
                }
            }
        },
    )
    .with_default_presentation(story_presentation())
    .with_state_inspector(|s| {
        vec![
            (String::from("value"), s.live_value.clone()),
            (String::from("changes"), s.change_count.to_string()),
        ]
    })
    .with_runtime_reset(|s| {
        s.live_value = String::from("25, 45");
        s.change_count = 0;
    })
    .erase()
}

// ---------------------------------------------------------------------------
// 3. slider-steps (Steps)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, StoryControls)]
pub struct SliderStepsStoryState {
    #[story(control(label = "Disabled", library_value = false, category = "State"))]
    pub disabled: bool,
    /// Live stepped value (State Inspector only).
    pub live_value: String,
    /// Number of value changes observed (State Inspector only).
    pub change_count: u32,
}

impl Default for SliderStepsStoryState {
    fn default() -> Self {
        Self {
            disabled: false,
            live_value: String::from("400"),
            change_count: 0,
        }
    }
}

pub fn slider_steps_story() -> ErasedStory {
    TypedStory::from_view(
        StoryEntryMeta {
            slug: "slider-steps",
            title: "Steps",
            category: STORY_CATEGORY,
            description: "Discrete stepped slider pairing Slider::Label and Slider::Value with custom step and large_step increments.",
            component_name: "Slider",
            source_file: "ui/monoxus/site/src/stories/slider_story.rs",
            source_line: line!(),
            substories: &[],
        },
        SliderStepsStoryState::default(),
        story_rsx! {
            state: |state: &SliderStepsStoryState, ctx|
            imports: [
                "use monoxus::Slider;",
            ],
            stage_setup: {
                let ctx_change = ctx.clone();
            },
            rsx: {
                #[story(unwrap)]
                div {
                    class: STAGE_CLASS,
                    Slider {
                        min: 100.0,
                        max: 900.0,
                        step: 100.0,
                        large_step: 200.0,
                        default_value: 400.0,
                        #[story(default = false)]
                        disabled: state.disabled,
                        class: STEPS_ROOT_CLASS,
                        #[story(stage)]
                        on_value_change: move |next: Slider::ThumbValue| {
                            let formatted = format_slider_value(&next);
                            ctx_change.update_state(|s, log| {
                                let before = s.live_value.clone();
                                s.live_value = formatted.clone();
                                s.change_count += 1;
                                log.record_transition(0, "value_change", before, formatted, None);
                            });
                        },
                        Slider::Label {
                            class: LABEL_CLASS,
                            "Font weight"
                        }
                        Slider::Value {
                            class: VALUE_CLASS,
                        }
                        Slider::Control {
                            class: STEPS_CONTROL_CLASS,
                            Slider::Track {
                                class: TRACK_CLASS,
                                Slider::Indicator {
                                    class: INDICATOR_CLASS,
                                }
                                Slider::Thumb {
                                    "aria-label": "Font weight",
                                    class: THUMB_CLASS,
                                }
                            }
                        }
                    }
                }
            }
        },
    )
    .with_default_presentation(story_presentation())
    .with_state_inspector(|s| {
        vec![
            (String::from("value"), s.live_value.clone()),
            (String::from("changes"), s.change_count.to_string()),
        ]
    })
    .with_runtime_reset(|s| {
        s.live_value = String::from("400");
        s.change_count = 0;
    })
    .erase()
}

// ---------------------------------------------------------------------------
// 4. slider-marks (Marks)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, StoryControls)]
pub struct SliderMarksStoryState {
    #[story(control(label = "Disabled", library_value = false, category = "State"))]
    pub disabled: bool,
    /// Live slider value (State Inspector only).
    pub live_value: String,
    /// Number of value changes observed (State Inspector only).
    pub change_count: u32,
}

impl Default for SliderMarksStoryState {
    fn default() -> Self {
        Self {
            disabled: false,
            live_value: String::from("40"),
            change_count: 0,
        }
    }
}

pub fn slider_marks_story() -> ErasedStory {
    TypedStory::from_view(
        StoryEntryMeta {
            slug: "slider-marks",
            title: "Marks",
            category: STORY_CATEGORY,
            description: "Slider displaying reference marks along the track paired with aligned numeric labels underneath.",
            component_name: "Slider",
            source_file: "ui/monoxus/site/src/stories/slider_story.rs",
            source_line: line!(),
            substories: &[],
        },
        SliderMarksStoryState::default(),
        story_rsx! {
            state: |state: &SliderMarksStoryState, ctx|
            imports: [
                "use monoxus::Slider;",
            ],
            preamble: {
                const MARKS: [f64; 5] = [0.0, 25.0, 50.0, 75.0, 100.0];
            },
            stage_setup: {
                let ctx_change = ctx.clone();
            },
            rsx: {
                #[story(unwrap)]
                div {
                    class: STAGE_CLASS,
                    Slider {
                        default_value: 40.0,
                        #[story(default = false)]
                        disabled: state.disabled,
                        class: MARKS_ROOT_CLASS,
                        #[story(stage)]
                        on_value_change: move |next: Slider::ThumbValue| {
                            let formatted = format_slider_value(&next);
                            ctx_change.update_state(|s, log| {
                                let before = s.live_value.clone();
                                s.live_value = formatted.clone();
                                s.change_count += 1;
                                log.record_transition(0, "value_change", before, formatted, None);
                            });
                        },
                        Slider::Control {
                            class: CONTROL_CLASS,
                            Slider::Track {
                                class: TRACK_CLASS,
                                Slider::Indicator {
                                    class: INDICATOR_CLASS,
                                }
                                for mark in MARKS {
                                    Slider::Mark {
                                        value: mark,
                                        class: MARK_CLASS,
                                    }
                                }
                                Slider::Thumb {
                                    "aria-label": "Progress mark",
                                    class: THUMB_CLASS,
                                }
                            }
                        }
                        div {
                            "aria-hidden": "true",
                            class: MARK_LABELS_CLASS,
                            for mark in MARKS {
                                Slider::MarkLabel {
                                    value: mark,
                                    "{mark}"
                                }
                            }
                        }
                    }
                }
            }
        },
    )
    .with_default_presentation(story_presentation())
    .with_state_inspector(|s| {
        vec![
            (String::from("value"), s.live_value.clone()),
            (String::from("changes"), s.change_count.to_string()),
        ]
    })
    .with_runtime_reset(|s| {
        s.live_value = String::from("40");
        s.change_count = 0;
    })
    .erase()
}

// ---------------------------------------------------------------------------
// 5. slider-edge-alignment (Thumb alignment)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, StoryControls)]
pub struct SliderEdgeAlignmentStoryState {
    #[story(control(
        label = "Thumb Alignment",
        library_value = SliderThumbAlignmentChoice::Center,
        category = "Behavior"
    ))]
    pub thumb_alignment: SliderThumbAlignmentChoice,
    #[story(control(label = "Disabled", library_value = false, category = "State"))]
    pub disabled: bool,
    /// Live slider value (State Inspector only).
    pub live_value: String,
    /// Number of value changes observed (State Inspector only).
    pub change_count: u32,
}

impl Default for SliderEdgeAlignmentStoryState {
    fn default() -> Self {
        Self {
            thumb_alignment: SliderThumbAlignmentChoice::Edge,
            disabled: false,
            live_value: String::from("25"),
            change_count: 0,
        }
    }
}

pub fn slider_edge_alignment_story() -> ErasedStory {
    TypedStory::from_view(
        StoryEntryMeta {
            slug: "slider-edge-alignment",
            title: "Thumb alignment",
            category: STORY_CATEGORY,
            description: "Keeps the slider thumb inset within track boundaries at both extremes using edge thumb alignment.",
            component_name: "Slider",
            source_file: "ui/monoxus/site/src/stories/slider_story.rs",
            source_line: line!(),
            substories: &[],
        },
        SliderEdgeAlignmentStoryState::default(),
        story_rsx! {
            state: |state: &SliderEdgeAlignmentStoryState, ctx|
            imports: [
                "use monoxus::Slider;",
            ],
            stage_setup: {
                let ctx_change = ctx.clone();
            },
            rsx: {
                #[story(unwrap)]
                div {
                    class: STAGE_CLASS,
                    Slider {
                        default_value: 25.0,
                        #[story(
                            default_if = state.thumb_alignment == SliderThumbAlignmentChoice::Center,
                            code = state.thumb_alignment.rsx_expr()
                        )]
                        thumb_alignment: state.thumb_alignment.to_alignment(),
                        #[story(default = false)]
                        disabled: state.disabled,
                        class: SLIDER_ROOT_CLASS,
                        #[story(stage)]
                        on_value_change: move |next: Slider::ThumbValue| {
                            let formatted = format_slider_value(&next);
                            ctx_change.update_state(|s, log| {
                                let before = s.live_value.clone();
                                s.live_value = formatted.clone();
                                s.change_count += 1;
                                log.record_transition(0, "value_change", before, formatted, None);
                            });
                        },
                        Slider::Control {
                            class: CONTROL_CLASS,
                            Slider::Track {
                                class: TRACK_CLASS,
                                Slider::Indicator {
                                    class: INDICATOR_CLASS,
                                }
                                Slider::Thumb {
                                    "aria-label": "Volume",
                                    class: THUMB_CLASS,
                                }
                            }
                        }
                    }
                }
            }
        },
    )
    .with_default_presentation(story_presentation())
    .with_state_inspector(|s| {
        vec![
            (String::from("value"), s.live_value.clone()),
            (String::from("changes"), s.change_count.to_string()),
        ]
    })
    .with_runtime_reset(|s| {
        s.live_value = String::from("25");
        s.change_count = 0;
    })
    .erase()
}

// ---------------------------------------------------------------------------
// 6. slider-vertical (Vertical)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, StoryControls)]
pub struct SliderVerticalStoryState {
    #[story(control(label = "Disabled", library_value = false, category = "State"))]
    pub disabled: bool,
    /// Live slider value (State Inspector only).
    pub live_value: String,
    /// Number of value changes observed (State Inspector only).
    pub change_count: u32,
}

impl Default for SliderVerticalStoryState {
    fn default() -> Self {
        Self {
            disabled: false,
            live_value: String::from("35"),
            change_count: 0,
        }
    }
}

pub fn slider_vertical_story() -> ErasedStory {
    TypedStory::from_view(
        StoryEntryMeta {
            slug: "slider-vertical",
            title: "Vertical",
            category: STORY_CATEGORY,
            description: "Vertical slider oriented bottom-to-top with vertical keyboard and pointer interaction.",
            component_name: "Slider",
            source_file: "ui/monoxus/site/src/stories/slider_story.rs",
            source_line: line!(),
            substories: &[],
        },
        SliderVerticalStoryState::default(),
        story_rsx! {
            state: |state: &SliderVerticalStoryState, ctx|
            imports: [
                "use monoxus::Slider;",
            ],
            stage_setup: {
                let ctx_change = ctx.clone();
            },
            rsx: {
                #[story(unwrap)]
                div {
                    class: STAGE_CLASS,
                    Slider {
                        orientation: Slider::Orientation::Vertical,
                        default_value: 35.0,
                        #[story(default = false)]
                        disabled: state.disabled,
                        class: VERTICAL_ROOT_CLASS,
                        #[story(stage)]
                        on_value_change: move |next: Slider::ThumbValue| {
                            let formatted = format_slider_value(&next);
                            ctx_change.update_state(|s, log| {
                                let before = s.live_value.clone();
                                s.live_value = formatted.clone();
                                s.change_count += 1;
                                log.record_transition(0, "value_change", before, formatted, None);
                            });
                        },
                        Slider::Control {
                            class: VERTICAL_CONTROL_CLASS,
                            Slider::Track {
                                class: VERTICAL_TRACK_CLASS,
                                Slider::Indicator {
                                    class: INDICATOR_CLASS,
                                }
                                Slider::Thumb {
                                    "aria-label": "Volume",
                                    class: THUMB_CLASS,
                                }
                            }
                        }
                    }
                }
            }
        },
    )
    .with_default_presentation(story_presentation())
    .with_state_inspector(|s| {
        vec![
            (String::from("value"), s.live_value.clone()),
            (String::from("changes"), s.change_count.to_string()),
        ]
    })
    .with_runtime_reset(|s| {
        s.live_value = String::from("35");
        s.change_count = 0;
    })
    .erase()
}
