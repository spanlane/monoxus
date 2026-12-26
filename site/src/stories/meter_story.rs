use dioxus::prelude::*;
use monoxus::Meter;
use storybooxus::storycore::{StoryControls, StoryEntryMeta};
use storybooxus::{ErasedStory, TypedStory, story_rsx};

use super::shared::STORY_CATEGORY;
use super::{STAGE_CLASS, story_presentation};

const METER_CLASS: &str = "grid w-60 max-w-full grid-cols-2 gap-y-2";
const LABEL_CLASS: &str = "text-sm font-medium text-foreground";
const VALUE_CLASS: &str = "text-right text-sm text-foreground tabular-nums";
const TRACK_CLASS: &str = "col-span-2 h-3 w-full overflow-hidden rounded-full bg-muted shadow-mini-inset";
const INDICATOR_CLASS: &str = "block rounded-full bg-dark transition-[width] duration-500";

/// Returns the `Meter` Storybooxus story.
pub fn stories() -> Vec<ErasedStory> {
    vec![meter_story()]
}

// ---------------------------------------------------------------------------
// 1. meter (Default — Hero)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, StoryControls)]
pub struct MeterStoryState {
    #[story(control(
        label = "Label",
        binding = "children",
        library_value = "Storage Used",
        category = "Content"
    ))]
    pub label: String,
    #[story(control(
        label = "Value",
        min = 0.0,
        max = 100.0,
        step = 1.0,
        library_value = 0.0,
        category = "State"
    ))]
    pub value: f64,
    #[story(control(
        label = "Min",
        min = 0.0,
        max = 50.0,
        step = 5.0,
        library_value = 0.0,
        category = "Behavior"
    ))]
    pub min: f64,
    #[story(control(
        label = "Max",
        min = 50.0,
        max = 200.0,
        step = 10.0,
        library_value = 100.0,
        category = "Behavior"
    ))]
    pub max: f64,
}

impl Default for MeterStoryState {
    fn default() -> Self {
        Self {
            label: String::from("Storage Used"),
            value: 24.0,
            min: 0.0,
            max: 100.0,
        }
    }
}

pub fn meter_story() -> ErasedStory {
    TypedStory::from_view(
        StoryEntryMeta {
            slug: "meter",
            title: "Default",
            category: STORY_CATEGORY,
            description: "Graphical scalar measurement displaying storage usage with an accessible label, formatted percentage readout, and proportional indicator bar.",
            component_name: "Meter",
            source_file: "ui/monoxus/site/src/stories/meter_story.rs",
            source_line: line!(),
            substories: &[],
        },
        MeterStoryState::default(),
        story_rsx! {
            state: |state: &MeterStoryState, _ctx|
            imports: [
                "use monoxus::Meter;",
            ],
            rsx: {
                #[story(unwrap)]
                div {
                    class: STAGE_CLASS,
                    Meter {
                        #[story(code = format!("{:.1}", state.value))]
                        value: state.value,
                        #[story(default = 0.0)]
                        min: state.min,
                        #[story(default = 100.0)]
                        max: state.max,
                        class: METER_CLASS,
                        Meter::Label {
                            class: LABEL_CLASS,
                            "{state.label}"
                        }
                        Meter::Value {
                            class: VALUE_CLASS,
                        }
                        Meter::Track {
                            class: TRACK_CLASS,
                            Meter::Indicator {
                                class: INDICATOR_CLASS,
                            }
                        }
                    }
                }
            }
        },
    )
    .with_default_presentation(story_presentation())
    .erase()
}
