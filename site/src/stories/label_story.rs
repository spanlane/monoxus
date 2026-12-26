use dioxus::prelude::*;
use monoxus::Label;
use storybooxus::storycore::{StoryControls, StoryEntryMeta};
use storybooxus::{ErasedStory, TypedStory, story_rsx};

use super::shared::STORY_CATEGORY;
use super::{STAGE_CLASS, story_presentation};

const WRAPPER_CLASS: &str = "flex w-full max-w-64 flex-col items-start gap-1.5";
const LABEL_CLASS: &str = "text-sm font-medium text-foreground select-none data-[disabled]:opacity-50 data-[invalid]:text-destructive";
const INPUT_CLASS: &str = "h-9 w-full rounded-input border border-border-input bg-background px-3 text-sm text-foreground placeholder:text-muted-foreground outline-none transition-colors focus-visible:border-foreground focus-visible:ring-2 focus-visible:ring-foreground/20";

/// Returns the `Label` Storybooxus story.
pub fn stories() -> Vec<ErasedStory> {
    vec![label_story()]
}

// ---------------------------------------------------------------------------
// 1. label (Default — Hero)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, StoryControls)]
pub struct LabelStoryState {
    #[story(control(
        label = "Label",
        binding = "children",
        library_value = "First name",
        category = "Content"
    ))]
    pub label: String,
    #[story(control(label = "Disabled", library_value = false, category = "State"))]
    pub disabled: bool,
    #[story(control(label = "Invalid", library_value = false, category = "State"))]
    pub invalid: bool,
    #[story(control(label = "Required", library_value = false, category = "State"))]
    pub required: bool,
    /// Number of label pointer interactions observed (State Inspector only).
    pub clicks: u32,
}

impl Default for LabelStoryState {
    fn default() -> Self {
        Self {
            label: String::from("First name"),
            disabled: false,
            invalid: false,
            required: false,
            clicks: 0,
        }
    }
}

pub fn label_story() -> ErasedStory {
    TypedStory::from_view(
        StoryEntryMeta {
            slug: "label",
            title: "Default",
            category: STORY_CATEGORY,
            description: "Accessible form label paired with an input via r#for and suppressing text selection on double-click.",
            component_name: "Label",
            source_file: "ui/monoxus/site/src/stories/label_story.rs",
            source_line: line!(),
            substories: &[],
        },
        LabelStoryState::default(),
        story_rsx! {
            state: |state: &LabelStoryState, ctx|
            imports: [
                "use monoxus::Label;",
            ],
            stage_setup: {
                let ctx_down = ctx.clone();
            },
            rsx: {
                #[story(unwrap)]
                div {
                    class: STAGE_CLASS,
                    div {
                        class: WRAPPER_CLASS,
                        Label {
                            r#for: "label-demo-input",
                            #[story(default_if = !state.disabled, code = "true")]
                            disabled: state.disabled.then_some(true),
                            #[story(default_if = !state.invalid, code = "true")]
                            invalid: state.invalid.then_some(true),
                            #[story(default_if = !state.required, code = "true")]
                            required: state.required.then_some(true),
                            class: LABEL_CLASS,
                            #[story(stage)]
                            on_mouse_down: move |_evt: MouseEvent| {
                                ctx_down.update_state(|s, log| {
                                    let before = s.clicks.to_string();
                                    s.clicks += 1;
                                    let after = s.clicks.to_string();
                                    log.record_transition(0, "mouse_down", before, after, None);
                                });
                            },
                            "{state.label}"
                        }
                        input {
                            id: "label-demo-input",
                            r#type: "text",
                            initial_value: "Alex Morgan",
                            placeholder: "Enter first name",
                            class: INPUT_CLASS,
                        }
                    }
                }
            }
        },
    )
    .with_default_presentation(story_presentation())
    .with_state_inspector(|s| vec![(String::from("clicks"), s.clicks.to_string())])
    .with_runtime_reset(|s| {
        s.clicks = 0;
    })
    .erase()
}
