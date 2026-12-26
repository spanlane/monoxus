use dioxus::prelude::*;
use monoxus::Avatar;
use storybooxus::storycore::{StoryControls, StoryEntryMeta};
use storybooxus::{ErasedStory, TypedStory, story_rsx};

use super::shared::STORY_CATEGORY;
use super::{STAGE_CLASS, story_presentation};

const MONOXUS_AVATAR: &str = concat!(
    "data:image/svg+xml,",
    "%3Csvg%20xmlns=%22http://www.w3.org/2000/svg%22%20viewBox=%220%200%20256%20256%22%3E",
    "%3Crect%20width=%22256%22%20height=%22256%22%20fill=%22%2318181b%22%20/%3E",
    "%3Cdefs%3E",
    "%3CclipPath%20id=%22horizontalCut%22%3E",
    "%3Crect%20x=%220%22%20y=%2224%22%20width=%22256%22%20height=%22208%22%20/%3E",
    "%3C/clipPath%3E",
    "%3Cmask%20id=%22strandCutout%22%3E",
    "%3Crect%20width=%22256%22%20height=%22256%22%20fill=%22white%22%20/%3E",
    "%3Cpath%20d=%22M%20184,12%20C%20184,55%20135,76%2092,106%20C%2066,120%2066,136%2092,150%20C%20135,180%20184,201%20184,244%22%20fill=%22none%22%20stroke=%22black%22%20stroke-width=%2242%22%20stroke-linecap=%22butt%22%20stroke-linejoin=%22round%22%20/%3E",
    "%3C/mask%3E",
    "%3C/defs%3E",
    "%3Cg%20mask=%22url(%23strandCutout)%22%20stroke=%22%23e4e4e7%22%20stroke-width=%2216%22%20stroke-linecap=%22butt%22%3E",
    "%3Cline%20x1=%2268%22%20y1=%2252%22%20x2=%22188%22%20y2=%2252%22%20/%3E",
    "%3Cline%20x1=%2268%22%20y1=%2284%22%20x2=%22188%22%20y2=%2284%22%20/%3E",
    "%3Cline%20x1=%2268%22%20y1=%22116%22%20x2=%22188%22%20y2=%22116%22%20/%3E",
    "%3Cline%20x1=%2268%22%20y1=%22148%22%20x2=%22188%22%20y2=%22148%22%20/%3E",
    "%3Cline%20x1=%2268%22%20y1=%22180%22%20x2=%22188%22%20y2=%22180%22%20/%3E",
    "%3Cline%20x1=%2268%22%20y1=%22212%22%20x2=%22188%22%20y2=%22212%22%20/%3E",
    "%3C/g%3E",
    "%3Cg%20clip-path=%22url(%23horizontalCut)%22%3E",
    "%3Cpath%20d=%22M%20184,12%20C%20184,55%20135,76%2092,106%20C%2066,120%2066,136%2092,150%20C%20135,180%20184,201%20184,244%22%20fill=%22none%22%20stroke=%22%2300a8d6%22%20stroke-width=%2226%22%20stroke-linecap=%22butt%22%20stroke-linejoin=%22round%22%20/%3E",
    "%3C/g%3E",
    "%3C/svg%3E"
);

const ROW_CLASS: &str = "flex items-center gap-4";
const ROOT_CLASS: &str = "inline-flex size-12 items-center justify-center overflow-hidden rounded-full bg-muted text-base font-medium text-foreground select-none";
const IMAGE_CLASS: &str = "size-full object-cover";
const FALLBACK_CLASS: &str = "flex size-full items-center justify-center text-base font-medium text-foreground";

/// Returns the `Avatar` Storybooxus story.
pub fn stories() -> Vec<ErasedStory> {
    vec![avatar_story()]
}

// ---------------------------------------------------------------------------
// 1. avatar (Default — Hero)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, StoryControls)]
pub struct AvatarStoryState {
    #[story(control(
        label = "Initials",
        binding = "children",
        library_value = "LT",
        category = "Content"
    ))]
    pub initials: String,
    #[story(control(
        label = "Fallback Delay (ms)",
        min = 0,
        max = 2000,
        step = 100,
        library_value = 0,
        category = "Behavior"
    ))]
    pub delay: u64,
    #[story(control(label = "Keep Mounted", library_value = false, category = "Behavior"))]
    pub keep_mounted: bool,
    /// Live loading status reported by `Avatar::Image` (State Inspector only).
    pub live_status: String,
    /// Number of loading status transitions observed (State Inspector only).
    pub transition_count: u32,
}

impl Default for AvatarStoryState {
    fn default() -> Self {
        Self {
            initials: String::from("LT"),
            delay: 600,
            keep_mounted: false,
            live_status: String::from("idle"),
            transition_count: 0,
        }
    }
}

pub fn avatar_story() -> ErasedStory {
    TypedStory::from_view(
        StoryEntryMeta {
            slug: "avatar",
            title: "Default",
            category: STORY_CATEGORY,
            description: "Circular user avatar displaying an image with delayed fallback initials alongside a standalone initials avatar.",
            component_name: "Avatar",
            source_file: "ui/monoxus/site/src/stories/avatar_story.rs",
            source_line: line!(),
            substories: &[],
        },
        AvatarStoryState::default(),
        story_rsx! {
            state: |state: &AvatarStoryState, ctx|
            imports: [
                "use monoxus::Avatar;",
            ],
            stage_setup: {
                let ctx_status = ctx.clone();
            },
            rsx: {
                #[story(unwrap)]
                div {
                    class: STAGE_CLASS,
                    div {
                        class: ROW_CLASS,
                        Avatar {
                            class: ROOT_CLASS,
                            Avatar::Image {
                                #[story(code = "\"/assets/monoxus-avatar.svg\"")]
                                src: MONOXUS_AVATAR.to_string(),
                                alt: "User avatar",
                                width: "48",
                                height: "48",
                                #[story(default = false)]
                                keep_mounted: state.keep_mounted,
                                class: IMAGE_CLASS,
                                #[story(stage)]
                                on_loading_status_change: move |next: Avatar::ImageLoadingStatus| {
                                    ctx_status.update_state(|s, log| {
                                        let before = s.live_status.clone();
                                        let after = next.as_str().to_string();
                                        s.live_status = after.clone();
                                        s.transition_count += 1;
                                        log.record_transition(
                                            0,
                                            "loading_status_change",
                                            before,
                                            after,
                                            None,
                                        );
                                    });
                                },
                            }
                            Avatar::Fallback {
                                #[story(
                                    default_if = state.delay == 0,
                                    code = state.delay.to_string()
                                )]
                                delay: (state.delay > 0).then_some(state.delay),
                                class: FALLBACK_CLASS,
                                "{state.initials}"
                            }
                        }
                        Avatar {
                            class: ROOT_CLASS,
                            "{state.initials}"
                        }
                    }
                }
            }
        },
    )
    .with_default_presentation(story_presentation())
    .with_state_inspector(|s| {
        vec![
            (String::from("loading_status"), s.live_status.clone()),
            (String::from("transitions"), s.transition_count.to_string()),
        ]
    })
    .with_runtime_reset(|s| {
        s.live_status = String::from("idle");
        s.transition_count = 0;
    })
    .erase()
}
