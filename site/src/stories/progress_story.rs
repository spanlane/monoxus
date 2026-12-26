use dioxus::prelude::*;
use monoxus::Progress;
use storybooxus::storycore::{StoryControls, StoryEntryMeta};
use storybooxus::{ErasedStory, TypedStory, story_rsx};

use super::shared::STORY_CATEGORY;
use super::{STAGE_CLASS, story_presentation};

const PROGRESS_CLASS: &str = "grid w-60 max-w-full grid-cols-2 gap-y-2";
const LABEL_CLASS: &str = "text-sm font-medium text-foreground";
const VALUE_CLASS: &str = "text-right text-sm text-foreground tabular-nums";
const TRACK_CLASS: &str = "col-span-2 h-1 w-full overflow-hidden rounded-full bg-muted shadow-mini-inset";
const INDICATOR_CLASS: &str = "block rounded-full bg-dark transition-[width] duration-500";

/// Returns the `Progress` Storybooxus story.
pub fn stories() -> Vec<ErasedStory> {
    vec![progress_story()]
}

// ---------------------------------------------------------------------------
// 1. progress (Default — Hero)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, StoryControls)]
pub struct ProgressStoryState {
    #[story(control(
        label = "Label",
        binding = "children",
        library_value = "Export data",
        category = "Content"
    ))]
    pub label: String,
    #[story(control(
        label = "Value",
        min = 0.0,
        max = 100.0,
        step = 5.0,
        library_value = 20.0,
        category = "State"
    ))]
    pub value: f64,
    #[story(control(label = "Indeterminate", library_value = false, category = "State"))]
    pub indeterminate: bool,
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

impl Default for ProgressStoryState {
    fn default() -> Self {
        Self {
            label: String::from("Export data"),
            value: 20.0,
            indeterminate: false,
            min: 0.0,
            max: 100.0,
        }
    }
}

pub fn progress_story() -> ErasedStory {
    TypedStory::from_view(
        StoryEntryMeta {
            slug: "progress",
            title: "Default",
            category: STORY_CATEGORY,
            description: "Determinate and indeterminate progress indicator with a linked label, live percentage readout, and animated fill track.",
            component_name: "Progress",
            source_file: "ui/monoxus/site/src/stories/progress_story.rs",
            source_line: line!(),
            substories: &[],
        },
        ProgressStoryState::default(),
        story_rsx! {
            state: |state: &ProgressStoryState, _ctx|
            imports: [
                "use monoxus::Progress;",
            ],
            stage_setup: {
                #[allow(unused_mut)]
                let mut animated_value = use_signal(|| state.value);
                let mut synced_control = use_signal(|| state.value);
                if (*synced_control.peek() - state.value).abs() > f64::EPSILON {
                    synced_control.set(state.value);
                    animated_value.set(state.value);
                }
                #[cfg(target_arch = "wasm32")]
                {
                    let is_indeterminate = state.indeterminate;
                    let max_bound = state.max;
                    use_effect(move || {
                        if is_indeterminate {
                            return;
                        }
                        spawn(async move {
                            loop {
                                futures_timer::Delay::new(std::time::Duration::from_millis(1000))
                                    .await;
                                let Ok(mut current) = animated_value.try_write() else {
                                    break;
                                };
                                if *current >= max_bound {
                                    break;
                                }
                                *current = (*current + 20.0).min(max_bound);
                            }
                        });
                    });
                }
                let live_value = animated_value();
            },
            rsx: {
                #[story(unwrap)]
                div {
                    class: STAGE_CLASS,
                    Progress {
                        #[story(
                            default_if = state.indeterminate,
                            code = if state.indeterminate {
                                String::from("None")
                            } else {
                                format!("{:.1}", state.value)
                            }
                        )]
                        value: if state.indeterminate { None } else { Some(live_value) },
                        #[story(default = 0.0)]
                        min: state.min,
                        #[story(default = 100.0)]
                        max: state.max,
                        class: PROGRESS_CLASS,
                        Progress::Label {
                            class: LABEL_CLASS,
                            "{state.label}"
                        }
                        Progress::Value {
                            class: VALUE_CLASS,
                        }
                        Progress::Track {
                            class: TRACK_CLASS,
                            Progress::Indicator {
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
