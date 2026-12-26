use dioxus::prelude::*;
use iconoxus::lucide::Star;
use monoxus::VisuallyHidden;
use storybooxus::storycore::{StoryControls, StoryEntryMeta};
use storybooxus::{ErasedStory, TypedStory, story_rsx};

use super::shared::STORY_CATEGORY;
use super::{STAGE_CLASS, story_presentation};

const ICON_BTN_CLASS: &str = "inline-flex h-10 w-10 items-center justify-center rounded-button border border-border-input bg-background text-foreground shadow-mini transition-colors hover:bg-muted focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-foreground focus-visible:ring-offset-2 focus-visible:ring-offset-background";

/// Returns all `Visually Hidden` Storybooxus stories in catalog order.
pub fn stories() -> Vec<ErasedStory> {
    vec![visually_hidden_story()]
}

#[derive(Debug, Clone, PartialEq, StoryControls)]
pub struct VisuallyHiddenStoryState {
    #[story(control(
        label = "Label",
        binding = "children",
        library_value = "Add to bookmarks",
        category = "Content"
    ))]
    pub label: String,
}

impl Default for VisuallyHiddenStoryState {
    fn default() -> Self {
        Self {
            label: String::from("Add to bookmarks"),
        }
    }
}

pub fn visually_hidden_story() -> ErasedStory {
    TypedStory::from_view(
        StoryEntryMeta {
            slug: "visually-hidden",
            title: "Default",
            category: STORY_CATEGORY,
            description: "Visually clipped text inside an icon button that remains accessible to screen readers.",
            component_name: "Visually Hidden",
            source_file: "ui/monoxus/site/src/stories/visually_hidden_story.rs",
            source_line: line!(),
            substories: &[],
        },
        VisuallyHiddenStoryState::default(),
        story_rsx! {
            state: |state: &VisuallyHiddenStoryState, _ctx|
            imports: [
                "use iconoxus::lucide::Star;",
                "use monoxus::VisuallyHidden;",
            ],
            rsx: {
                #[story(unwrap)]
                div {
                    class: STAGE_CLASS,
                    button {
                        r#type: "button",
                        class: ICON_BTN_CLASS,
                        Star { class: "h-4 w-4", "aria-hidden": "true" }
                        VisuallyHidden { "{state.label}" }
                    }
                }
            }
        },
    )
    .with_default_presentation(story_presentation())
    .erase()
}
