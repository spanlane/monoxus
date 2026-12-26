use dioxus::prelude::*;
use monoxus::AspectRatio;
use storybooxus::storycore::{StoryChoice, StoryControls, StoryEntryMeta};
use storybooxus::{ErasedStory, TypedStory, story_rsx};

use super::shared::STORY_CATEGORY;
use super::{STAGE_CLASS, story_presentation};

const FRAME_CLASS: &str = "w-full max-w-sm overflow-hidden rounded-card-sm border border-border-card bg-background-alt shadow-mini";
const SQUARE_FRAME_CLASS: &str = "w-full max-w-64 overflow-hidden rounded-card-sm border border-border-card bg-background-alt shadow-mini";
const RATIO_SURFACE_CLASS: &str = "flex items-center justify-center bg-muted/60";
const LABEL_STACK_CLASS: &str = "flex flex-col items-center gap-1 text-center";
const RATIO_TITLE_CLASS: &str = "text-lg font-semibold tracking-tight text-foreground";
const RATIO_SUBTITLE_CLASS: &str = "text-xs text-muted-foreground";

/// Returns all `Aspect Ratio` Storybooxus stories in catalog order.
pub fn stories() -> Vec<ErasedStory> {
    vec![aspect_ratio_story(), aspect_ratio_square_story()]
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, StoryChoice)]
pub enum AspectRatioChoice {
    #[default]
    Widescreen,
    Classic,
    Square,
    Portrait,
}

impl AspectRatioChoice {
    pub const fn to_ratio(self) -> f64 {
        match self {
            Self::Widescreen => 16.0 / 9.0,
            Self::Classic => 4.0 / 3.0,
            Self::Square => 1.0,
            Self::Portrait => 3.0 / 4.0,
        }
    }

    pub const fn label(self) -> &'static str {
        match self {
            Self::Widescreen => "16:9",
            Self::Classic => "4:3",
            Self::Square => "1:1",
            Self::Portrait => "3:4",
        }
    }

    pub const fn rsx_expr(self) -> &'static str {
        match self {
            Self::Widescreen => "16.0 / 9.0",
            Self::Classic => "4.0 / 3.0",
            Self::Square => "1.0",
            Self::Portrait => "3.0 / 4.0",
        }
    }
}

// ---------------------------------------------------------------------------
// 1. aspect-ratio (Default — 16:9)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, StoryControls)]
pub struct AspectRatioStoryState {
    #[story(control(label = "Ratio", category = "Positioning"))]
    pub ratio: AspectRatioChoice,
    #[story(control(
        label = "Caption",
        binding = "children",
        library_value = "Fixed aspect ratio frame",
        category = "Content"
    ))]
    pub caption: String,
}

impl Default for AspectRatioStoryState {
    fn default() -> Self {
        Self {
            ratio: AspectRatioChoice::Widescreen,
            caption: String::from("Fixed aspect ratio frame"),
        }
    }
}

pub fn aspect_ratio_story() -> ErasedStory {
    TypedStory::from_view(
        StoryEntryMeta {
            slug: "aspect-ratio",
            title: "Default",
            category: STORY_CATEGORY,
            description: "Responsive 16:9 media frame preserving a fixed width-to-height ratio.",
            component_name: "Aspect Ratio",
            source_file: "ui/monoxus/site/src/stories/aspect_ratio_story.rs",
            source_line: line!(),
            substories: &[],
        },
        AspectRatioStoryState::default(),
        story_rsx! {
            state: |state: &AspectRatioStoryState, _ctx|
            imports: [
                "use monoxus::AspectRatio;",
            ],
            setup: {
                let ratio_label = state.ratio.label();
            },
            rsx: {
                #[story(unwrap)]
                div {
                    class: STAGE_CLASS,
                    div {
                        class: FRAME_CLASS,
                        AspectRatio {
                            #[story(default_if = state.ratio == AspectRatioChoice::Square, code = state.ratio.rsx_expr())]
                            ratio: state.ratio.to_ratio(),
                            class: RATIO_SURFACE_CLASS,
                            div {
                                class: LABEL_STACK_CLASS,
                                span { class: RATIO_TITLE_CLASS, "{ratio_label}" }
                                span { class: RATIO_SUBTITLE_CLASS, "{state.caption}" }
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

// ---------------------------------------------------------------------------
// 2. aspect-ratio-square (Square — 1:1)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, StoryControls)]
pub struct AspectRatioSquareStoryState {
    #[story(control(
        label = "Caption",
        binding = "children",
        library_value = "Square media frame",
        category = "Content"
    ))]
    pub caption: String,
}

impl Default for AspectRatioSquareStoryState {
    fn default() -> Self {
        Self {
            caption: String::from("Square media frame"),
        }
    }
}

pub fn aspect_ratio_square_story() -> ErasedStory {
    TypedStory::from_view(
        StoryEntryMeta {
            slug: "aspect-ratio-square",
            title: "Square",
            category: STORY_CATEGORY,
            description: "1:1 square aspect ratio container suitable for avatars, album covers, or thumbnails.",
            component_name: "Aspect Ratio",
            source_file: "ui/monoxus/site/src/stories/aspect_ratio_story.rs",
            source_line: line!(),
            substories: &[],
        },
        AspectRatioSquareStoryState::default(),
        story_rsx! {
            state: |state: &AspectRatioSquareStoryState, _ctx|
            imports: [
                "use monoxus::AspectRatio;",
            ],
            rsx: {
                #[story(unwrap)]
                div {
                    class: STAGE_CLASS,
                    div {
                        class: SQUARE_FRAME_CLASS,
                        AspectRatio {
                            #[story(default = 1.0)]
                            ratio: 1.0,
                            class: RATIO_SURFACE_CLASS,
                            div {
                                class: LABEL_STACK_CLASS,
                                span { class: RATIO_TITLE_CLASS, "1:1" }
                                span { class: RATIO_SUBTITLE_CLASS, "{state.caption}" }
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
