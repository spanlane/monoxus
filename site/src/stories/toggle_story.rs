use dioxus::prelude::*;
use iconoxus::lucide::Heart;
use monoxus::Toggle;
use storybooxus::storycore::{StoryControls, StoryEntryMeta};
use storybooxus::{ErasedStory, TypedStory, story_rsx};

use super::shared::STORY_CATEGORY;
use super::{STAGE_CLASS, story_presentation};

const TOGGLE_CLASS: &str = "group inline-flex size-8 items-center justify-center rounded-button border border-transparent bg-transparent text-foreground select-none transition-colors hover:not-data-[disabled]:bg-muted active:not-data-[disabled]:bg-muted/80 data-[pressed]:text-foreground data-[disabled]:pointer-events-none data-[disabled]:opacity-50 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-foreground focus-visible:ring-offset-1 focus-visible:ring-offset-background";

/// Returns the `Toggle` Storybooxus story.
pub fn stories() -> Vec<ErasedStory> {
    vec![toggle_story()]
}

// ---------------------------------------------------------------------------
// 1. toggle (Default — Hero)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Default, StoryControls)]
pub struct ToggleStoryState {
    #[story(control(label = "Disabled", library_value = false, category = "State"))]
    pub disabled: bool,
    /// Live pressed state (State Inspector only).
    pub pressed: bool,
    /// Number of press transitions observed (State Inspector only).
    pub toggles: u32,
}

pub fn toggle_story() -> ErasedStory {
    TypedStory::from_view(
        StoryEntryMeta {
            slug: "toggle",
            title: "Default",
            category: STORY_CATEGORY,
            description: "Two-state favorite toggle button transitioning an icon between outline and filled states.",
            component_name: "Toggle",
            source_file: "ui/monoxus/site/src/stories/toggle_story.rs",
            source_line: line!(),
            substories: &[],
        },
        ToggleStoryState::default(),
        story_rsx! {
            state: |state: &ToggleStoryState, ctx|
            imports: [
                "use iconoxus::lucide::Heart;",
                "use monoxus::Toggle;",
            ],
            stage_setup: {
                let ctx_press = ctx.clone();
            },
            rsx: {
                #[story(unwrap)]
                div {
                    class: STAGE_CLASS,
                    Toggle {
                        "aria-label": "Favorite",
                        #[story(default = false)]
                        disabled: state.disabled,
                        class: TOGGLE_CLASS,
                        #[story(stage)]
                        on_pressed_change: move |next: bool| {
                            ctx_press.update_state(|s, log| {
                                let before = s.pressed.to_string();
                                s.pressed = next;
                                s.toggles += 1;
                                log.record_transition(
                                    0,
                                    "pressed_change",
                                    before,
                                    next.to_string(),
                                    None,
                                );
                            });
                        },
                        Heart { class: "size-4 group-data-[pressed]:fill-current" }
                    }
                }
            }
        },
    )
    .with_default_presentation(story_presentation())
    .with_state_inspector(|s| {
        vec![
            (String::from("pressed"), s.pressed.to_string()),
            (String::from("toggles"), s.toggles.to_string()),
        ]
    })
    .with_runtime_reset(|s| {
        s.pressed = false;
        s.toggles = 0;
    })
    .erase()
}
