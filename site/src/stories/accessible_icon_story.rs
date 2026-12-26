use dioxus::prelude::*;
use iconoxus::lucide::Search;
use monoxus::{AccessibleIcon, Button};
use storybooxus::storycore::{StoryControls, StoryEntryMeta};
use storybooxus::{ErasedStory, TypedStory, story_rsx};

use super::shared::STORY_CATEGORY;
use super::{STAGE_CLASS, story_presentation};

const ICON_BTN_CLASS: &str = "inline-flex h-10 w-10 items-center justify-center rounded-button border border-border-input bg-background text-foreground shadow-mini transition-colors hover:bg-muted focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-foreground focus-visible:ring-offset-2 focus-visible:ring-offset-background";

/// Returns all `Accessible Icon` Storybooxus stories in catalog order.
pub fn stories() -> Vec<ErasedStory> {
    vec![accessible_icon_story()]
}

#[derive(Debug, Clone, PartialEq, StoryControls)]
pub struct AccessibleIconStoryState {
    #[story(control(label = "Label", library_value = "Search", category = "Content"))]
    pub label: String,
}

impl Default for AccessibleIconStoryState {
    fn default() -> Self {
        Self {
            label: String::from("Search"),
        }
    }
}

pub fn accessible_icon_story() -> ErasedStory {
    TypedStory::from_view(
        StoryEntryMeta {
            slug: "accessible-icon",
            title: "Default",
            category: STORY_CATEGORY,
            description: "Icon-only button pairing a decorative icon with a visually hidden screen-reader label.",
            component_name: "Accessible Icon",
            source_file: "ui/monoxus/site/src/stories/accessible_icon_story.rs",
            source_line: line!(),
            substories: &[],
        },
        AccessibleIconStoryState::default(),
        story_rsx! {
            state: |state: &AccessibleIconStoryState, _ctx|
            imports: [
                "use iconoxus::lucide::Search;",
                "use monoxus::{AccessibleIcon, Button};",
            ],
            rsx: {
                #[story(unwrap)]
                div {
                    class: STAGE_CLASS,
                    Button {
                        class: ICON_BTN_CLASS,
                        AccessibleIcon {
                            #[story(eval)]
                            label: state.label.clone(),
                            #[story(code = "move |props: Vec<Attribute>| rsx! { Search { attributes: props } }")]
                            child: move |props: Vec<Attribute>| rsx! {
                                Search { class: "h-4 w-4", attributes: props }
                            },
                        }
                    }
                }
            }
        },
    )
    .with_default_presentation(story_presentation())
    .erase()
}
