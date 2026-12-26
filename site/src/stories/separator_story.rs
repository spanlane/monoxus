use dioxus::prelude::*;
use monoxus::Separator;
use storybooxus::storycore::{StoryChoice, StoryControls, StoryEntryMeta};
use storybooxus::{ErasedStory, TypedStory, story_rsx};

use super::shared::STORY_CATEGORY;
use super::{STAGE_CLASS, story_presentation};

const NAV_HORIZONTAL_CLASS: &str = "flex items-center gap-4 whitespace-nowrap";
const NAV_VERTICAL_CLASS: &str = "flex w-44 flex-col items-stretch gap-3 whitespace-nowrap";
const LINK_CLASS: &str = "text-sm text-foreground no-underline decoration-foreground/50 underline-offset-4 hover:underline focus-visible:rounded-xs focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-foreground focus-visible:ring-offset-2 focus-visible:ring-offset-background";
const SEPARATOR_CLASS: &str = "shrink-0 bg-border-input data-[orientation=vertical]:h-4 data-[orientation=vertical]:w-px data-[orientation=horizontal]:h-px data-[orientation=horizontal]:w-full";

/// Separator orientation choice mapped to `Separator::Orientation`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, StoryChoice)]
pub enum SeparatorOrientationChoice {
    Horizontal,
    #[default]
    Vertical,
}

impl SeparatorOrientationChoice {
    pub const fn to_orientation(self) -> Separator::Orientation {
        match self {
            Self::Horizontal => Separator::Orientation::Horizontal,
            Self::Vertical => Separator::Orientation::Vertical,
        }
    }

    pub fn rsx_expr(self) -> String {
        format!("Separator::Orientation::{}", self.rsx_variant())
    }
}

/// Returns the `Separator` Storybooxus story.
pub fn stories() -> Vec<ErasedStory> {
    vec![separator_story()]
}

// ---------------------------------------------------------------------------
// 1. separator (Default — Hero)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, StoryControls)]
pub struct SeparatorStoryState {
    #[story(control(
        label = "Orientation",
        library_value = SeparatorOrientationChoice::Horizontal,
        category = "Behavior"
    ))]
    pub orientation: SeparatorOrientationChoice,
    #[story(control(label = "Decorative", library_value = false, category = "Behavior"))]
    pub decorative: bool,
}

impl Default for SeparatorStoryState {
    fn default() -> Self {
        Self {
            orientation: SeparatorOrientationChoice::Vertical,
            decorative: false,
        }
    }
}

pub fn separator_story() -> ErasedStory {
    TypedStory::from_view(
        StoryEntryMeta {
            slug: "separator",
            title: "Default",
            category: STORY_CATEGORY,
            description: "Horizontal navigation link bar divided into primary links and account actions by a vertical semantic separator.",
            component_name: "Separator",
            source_file: "ui/monoxus/site/src/stories/separator_story.rs",
            source_line: line!(),
            substories: &[],
        },
        SeparatorStoryState::default(),
        story_rsx! {
            state: |state: &SeparatorStoryState, _ctx|
            imports: [
                "use monoxus::Separator;",
            ],
            preamble: {
                const PRIMARY_LINKS: [(&str, &str); 4] = [
                    ("#home", "Home"),
                    ("#pricing", "Pricing"),
                    ("#blog", "Blog"),
                    ("#support", "Support"),
                ];
                const ACCOUNT_LINKS: [(&str, &str); 2] = [
                    ("#login", "Log in"),
                    ("#signup", "Sign up"),
                ];
            },
            setup: {
                let nav_class = if state.orientation == SeparatorOrientationChoice::Horizontal {
                    NAV_VERTICAL_CLASS
                } else {
                    NAV_HORIZONTAL_CLASS
                };
            },
            rsx: {
                #[story(unwrap)]
                div {
                    class: STAGE_CLASS,
                    nav {
                        class: nav_class,
                        "aria-label": "Primary navigation",
                        for (href, label) in PRIMARY_LINKS {
                            a {
                                key: "{href}",
                                href: href,
                                class: LINK_CLASS,
                                #[story(stage)]
                                onclick: move |evt: MouseEvent| evt.prevent_default(),
                                "{label}"
                            }
                        }
                        Separator {
                            #[story(
                                default_if = state.orientation == SeparatorOrientationChoice::Horizontal,
                                code = state.orientation.rsx_expr()
                            )]
                            orientation: state.orientation.to_orientation(),
                            #[story(default = false)]
                            decorative: state.decorative,
                            class: SEPARATOR_CLASS,
                        }
                        for (href, label) in ACCOUNT_LINKS {
                            a {
                                key: "{href}",
                                href: href,
                                class: LINK_CLASS,
                                #[story(stage)]
                                onclick: move |evt: MouseEvent| evt.prevent_default(),
                                "{label}"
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
