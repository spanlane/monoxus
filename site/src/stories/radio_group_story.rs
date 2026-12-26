use dioxus::prelude::*;
use monoxus::RadioGroup;
use storybooxus::storycore::{StoryChoice, StoryControls, StoryEntryMeta};
use storybooxus::{ErasedStory, TypedStory, story_rsx};

use super::shared::STORY_CATEGORY;
use super::{STAGE_CLASS, story_presentation};

const GROUP_CLASS: &str = "flex flex-col items-start gap-2 text-foreground data-[orientation=horizontal]:flex-row data-[orientation=horizontal]:flex-wrap data-[orientation=horizontal]:items-center data-[orientation=horizontal]:gap-4";
const CAPTION_CLASS: &str = "w-full text-sm font-medium text-foreground";
const ITEM_LABEL_CLASS: &str = "flex items-center gap-2 text-sm text-foreground select-none";
const RADIO_CLASS: &str = "flex size-4 shrink-0 items-center justify-center rounded-full border border-border-input bg-background text-background outline-none transition-colors data-[checked]:border-dark data-[checked]:bg-dark data-[invalid]:border-destructive data-[disabled]:pointer-events-none data-[disabled]:opacity-50 focus-visible:ring-2 focus-visible:ring-foreground focus-visible:ring-offset-1 focus-visible:ring-offset-background";
const INDICATOR_CLASS: &str = "flex items-center justify-center before:size-1.5 before:rounded-full before:bg-background data-[unchecked]:hidden";

/// Radio group layout and roving-focus orientation mapped to `RadioGroup::Orientation`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, StoryChoice)]
pub enum RadioGroupOrientationChoice {
    #[default]
    Vertical,
    Horizontal,
}

impl RadioGroupOrientationChoice {
    pub const fn to_orientation(self) -> RadioGroup::Orientation {
        match self {
            Self::Vertical => RadioGroup::Orientation::Vertical,
            Self::Horizontal => RadioGroup::Orientation::Horizontal,
        }
    }

    pub fn rsx_expr(self) -> String {
        format!("RadioGroup::Orientation::{}", self.rsx_variant())
    }
}

/// Returns the `Radio Group` Storybooxus story.
pub fn stories() -> Vec<ErasedStory> {
    vec![radio_group_story()]
}

// ---------------------------------------------------------------------------
// 1. radio-group (Default — Hero)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, StoryControls)]
pub struct RadioGroupStoryState {
    #[story(control(
        label = "Caption",
        binding = "children",
        library_value = "Best apple",
        category = "Content"
    ))]
    pub caption: String,
    #[story(control(
        label = "Orientation",
        library_value = RadioGroupOrientationChoice::Vertical,
        category = "Positioning"
    ))]
    pub orientation: RadioGroupOrientationChoice,
    #[story(control(label = "Disabled", library_value = false, category = "State"))]
    pub disabled: bool,
    #[story(control(label = "Read Only", library_value = false, category = "State"))]
    pub read_only: bool,
    #[story(control(label = "Invalid", library_value = false, category = "State"))]
    pub invalid: bool,
    #[story(control(label = "Loop Focus", library_value = true, category = "Behavior"))]
    pub loop_focus: bool,
    #[story(control(
        label = "Disable Third Item",
        library_value = false,
        category = "State"
    ))]
    pub third_item_disabled: bool,
    #[story(control(label = "Keep Mounted", library_value = false, category = "Behavior"))]
    pub keep_mounted: bool,
    /// Live selected radio value (State Inspector only).
    pub live_value: String,
    /// Number of selection transitions observed (State Inspector only).
    pub change_count: u32,
}

impl Default for RadioGroupStoryState {
    fn default() -> Self {
        Self {
            caption: String::from("Best apple"),
            orientation: RadioGroupOrientationChoice::Vertical,
            disabled: false,
            read_only: false,
            invalid: false,
            loop_focus: true,
            third_item_disabled: false,
            keep_mounted: false,
            live_value: String::from("fuji-apple"),
            change_count: 0,
        }
    }
}

pub fn radio_group_story() -> ErasedStory {
    TypedStory::from_view(
        StoryEntryMeta {
            slug: "radio-group",
            title: "Default",
            category: STORY_CATEGORY,
            description: "Mutually exclusive radio group with roving arrow-key navigation and presence-managed selection indicator.",
            component_name: "Radio Group",
            source_file: "ui/monoxus/site/src/stories/radio_group_story.rs",
            source_line: line!(),
            substories: &[],
        },
        RadioGroupStoryState::default(),
        story_rsx! {
            state: |state: &RadioGroupStoryState, ctx|
            imports: [
                "use monoxus::RadioGroup;",
            ],
            preamble: {
                const APPLES: [(&str, &str); 3] = [
                    ("fuji-apple", "Fuji"),
                    ("gala-apple", "Gala"),
                    ("granny-smith-apple", "Granny Smith"),
                ];
            },
            stage_setup: {
                let ctx_val = ctx.clone();
            },
            rsx: {
                #[story(unwrap)]
                div {
                    class: STAGE_CLASS,
                    RadioGroup {
                        default_value: "fuji-apple",
                        "aria-labelledby": "best-apple-caption",
                        #[story(
                            default_if = state.orientation == RadioGroupOrientationChoice::Vertical,
                            code = state.orientation.rsx_expr()
                        )]
                        orientation: state.orientation.to_orientation(),
                        #[story(default = false)]
                        disabled: state.disabled,
                        #[story(default = false)]
                        read_only: state.read_only,
                        #[story(default_if = !state.invalid, code = "true")]
                        invalid: state.invalid.then_some(true),
                        #[story(default = true)]
                        loop_focus: state.loop_focus,
                        class: GROUP_CLASS,
                        #[story(stage)]
                        on_value_change: move |next: String| {
                            ctx_val.update_state(|s, log| {
                                let before = s.live_value.clone();
                                s.live_value = next.clone();
                                s.change_count += 1;
                                log.record_transition(0, "value_change", before, next, None);
                            });
                        },
                        div {
                            id: "best-apple-caption",
                            class: CAPTION_CLASS,
                            "{state.caption}"
                        }
                        for (val, text) in APPLES {
                            label {
                                key: "{val}",
                                class: ITEM_LABEL_CLASS,
                                RadioGroup::Item {
                                    value: val,
                                    #[story(default_if = !state.third_item_disabled, code = "val == \"granny-smith-apple\"")]
                                    disabled: state.third_item_disabled && val == "granny-smith-apple",
                                    class: RADIO_CLASS,
                                    RadioGroup::Indicator {
                                        #[story(default = false)]
                                        keep_mounted: state.keep_mounted,
                                        class: INDICATOR_CLASS,
                                    }
                                }
                                "{text}"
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
        s.live_value = String::from("fuji-apple");
        s.change_count = 0;
    })
    .erase()
}
