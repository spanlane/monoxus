use dioxus::prelude::*;
use monoxus::Switch;
use storybooxus::storycore::{StoryControls, StoryEntryMeta};
use storybooxus::{ErasedStory, TypedStory, story_rsx};

use super::shared::STORY_CATEGORY;
use super::{STAGE_CLASS, story_presentation};

const LABEL_CLASS: &str = "flex items-center gap-2.5 text-sm text-foreground select-none";
const SWITCH_CLASS: &str = "relative flex h-5 w-9 shrink-0 items-center rounded-full border border-border-input bg-muted p-0.5 outline-none transition-colors duration-150 data-[checked]:border-dark data-[checked]:bg-dark data-[invalid]:border-destructive data-[disabled]:pointer-events-none data-[disabled]:opacity-50 focus-visible:ring-2 focus-visible:ring-foreground focus-visible:ring-offset-1 focus-visible:ring-offset-background";
const THUMB_CLASS: &str = "block size-3.5 rounded-full bg-background shadow-mini transition-[translate,background-color] duration-150 data-[checked]:translate-x-4";

/// Returns the `Switch` Storybooxus story.
pub fn stories() -> Vec<ErasedStory> {
    vec![switch_story()]
}

// ---------------------------------------------------------------------------
// 1. switch (Default — Hero)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, StoryControls)]
pub struct SwitchStoryState {
    #[story(control(
        label = "Label",
        binding = "children",
        library_value = "Notifications",
        category = "Content"
    ))]
    pub label: String,
    #[story(control(label = "Disabled", library_value = false, category = "State"))]
    pub disabled: bool,
    #[story(control(label = "Read Only", library_value = false, category = "State"))]
    pub read_only: bool,
    #[story(control(label = "Invalid", library_value = false, category = "State"))]
    pub invalid: bool,
    /// Live checked state (State Inspector only).
    pub live_checked: bool,
    /// Number of toggle transitions observed (State Inspector only).
    pub change_count: u32,
}

impl Default for SwitchStoryState {
    fn default() -> Self {
        Self {
            label: String::from("Notifications"),
            disabled: false,
            read_only: false,
            invalid: false,
            live_checked: true,
            change_count: 0,
        }
    }
}

pub fn switch_story() -> ErasedStory {
    TypedStory::from_view(
        StoryEntryMeta {
            slug: "switch",
            title: "Default",
            category: STORY_CATEGORY,
            description: "Two-state WAI-ARIA switch control with a sliding thumb indicator and label pairing.",
            component_name: "Switch",
            source_file: "ui/monoxus/site/src/stories/switch_story.rs",
            source_line: line!(),
            substories: &[],
        },
        SwitchStoryState::default(),
        story_rsx! {
            state: |state: &SwitchStoryState, ctx|
            imports: [
                "use monoxus::Switch;",
            ],
            stage_setup: {
                let ctx_change = ctx.clone();
            },
            rsx: {
                #[story(unwrap)]
                div {
                    class: STAGE_CLASS,
                    label {
                        class: LABEL_CLASS,
                        Switch {
                            default_checked: true,
                            #[story(default = false)]
                            disabled: state.disabled,
                            #[story(default = false)]
                            read_only: state.read_only,
                            #[story(default_if = !state.invalid, code = "true")]
                            invalid: state.invalid.then_some(true),
                            class: SWITCH_CLASS,
                            #[story(stage)]
                            on_checked_change: move |next: bool| {
                                ctx_change.update_state(|s, log| {
                                    let before = s.live_checked.to_string();
                                    s.live_checked = next;
                                    s.change_count += 1;
                                    log.record_transition(
                                        0,
                                        "checked_change",
                                        before,
                                        next.to_string(),
                                        None,
                                    );
                                });
                            },
                            Switch::Thumb {
                                class: THUMB_CLASS,
                            }
                        }
                        "{state.label}"
                    }
                }
            }
        },
    )
    .with_default_presentation(story_presentation())
    .with_state_inspector(|s| {
        vec![
            (String::from("checked"), s.live_checked.to_string()),
            (String::from("changes"), s.change_count.to_string()),
        ]
    })
    .with_runtime_reset(|s| {
        s.live_checked = true;
        s.change_count = 0;
    })
    .erase()
}
