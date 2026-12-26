use dioxus::prelude::*;
use iconoxus::lucide::{ChevronDown, ChevronLeft, ChevronRight, ChevronUp};
use monoxus::Carousel;
use storybooxus::storycore::{StoryControls, StoryEntryMeta};
use storybooxus::{ErasedStory, TypedStory, story_rsx};

use super::shared::STORY_CATEGORY;
use super::{STAGE_CLASS, story_presentation};

const WRAPPER_CLASS: &str = "w-full max-w-md";
const ROOT_CLASS: &str = "space-y-3";
const VIEWPORT_CLASS: &str = "rounded-card-sm border border-border-card bg-background-alt";
const VERTICAL_VIEWPORT_CLASS: &str =
    "h-44 rounded-card-sm border border-border-card bg-background-alt";
const SLIDE_CLASS: &str = "min-w-full p-6 text-center";
const VERTICAL_SLIDE_CLASS: &str =
    "flex h-44 min-h-44 flex-col items-center justify-center p-6 text-center";
const SLIDE_NUM_CLASS: &str = "font-mono text-xs font-semibold text-muted-foreground";
const SLIDE_TITLE_CLASS: &str = "mt-1 text-base font-semibold tracking-tight text-foreground";
const SLIDE_DESC_CLASS: &str = "mt-1.5 text-xs leading-relaxed text-muted-foreground";
const CONTROLS_ROW_CLASS: &str = "flex items-center justify-between gap-2";
const NAV_GROUP_CLASS: &str = "flex items-center gap-1.5";
const NAV_BTN_CLASS: &str = "inline-flex h-8 w-8 items-center justify-center rounded-button border border-border-input bg-background text-foreground shadow-mini transition-colors hover:bg-muted data-[disabled]:opacity-40 data-[disabled]:pointer-events-none focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-foreground focus-visible:ring-offset-2 focus-visible:ring-offset-background";
const PLAY_BTN_CLASS: &str = "inline-flex h-8 items-center justify-center rounded-button border border-border-input bg-background px-2.5 text-xs font-medium text-foreground shadow-mini transition-colors hover:bg-muted data-[playing]:bg-dark data-[playing]:text-background focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-foreground focus-visible:ring-offset-2 focus-visible:ring-offset-background";
const INDICATOR_GROUP_CLASS: &str = "flex items-center gap-1.5";
const INDICATOR_CLASS: &str = "h-2 w-2 rounded-full bg-muted-foreground/30 transition-all hover:bg-muted-foreground/50 data-[selected]:w-6 data-[selected]:bg-dark focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-foreground focus-visible:ring-offset-2 focus-visible:ring-offset-background";

/// Returns all `Carousel` Storybooxus stories in catalog order.
pub fn stories() -> Vec<ErasedStory> {
    vec![
        carousel_story(),
        carousel_vertical_story(),
        carousel_autoplay_story(),
    ]
}

// ---------------------------------------------------------------------------
// 1. carousel (Default — 5 slides)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Default, StoryControls)]
pub struct CarouselStoryState {
    #[story(control(label = "Loop Slides", library_value = false, category = "Behavior"))]
    pub loop_slides: bool,
    #[story(control(label = "Disabled", library_value = false, category = "State"))]
    pub disabled: bool,
    /// Active 0-based slide index (State Inspector only).
    pub active_slide: usize,
    /// Number of slide transitions observed (State Inspector only).
    pub select_count: u32,
}

pub fn carousel_story() -> ErasedStory {
    TypedStory::from_view(
        StoryEntryMeta {
            slug: "carousel",
            title: "Default",
            category: STORY_CATEGORY,
            description: "Five-slide horizontal carousel with previous/next controls, indicator tablist, keyboard navigation, and inert off-screen slides.",
            component_name: "Carousel",
            source_file: "ui/monoxus/site/src/stories/carousel_story.rs",
            source_line: line!(),
            substories: &[],
        },
        CarouselStoryState::default(),
        story_rsx! {
            state: |state: &CarouselStoryState, ctx|
            imports: [
                "use iconoxus::lucide::{ChevronLeft, ChevronRight};",
                "use monoxus::Carousel;",
            ],
            preamble: {
                const SLIDES: [(&str, &str, &str); 5] = [
                    ("01", "Composable Parts", "Root, Viewport, Content, Item, controls, and indicator tablist."),
                    ("02", "Keyboard Navigation", "Arrow keys, Home, and End move across slides smoothly."),
                    ("03", "Inert Off-Screen Slides", "Inactive slides set inert and aria-hidden automatically."),
                    ("04", "Pointer Drag Support", "Drag along the active axis with threshold snap resolution."),
                    ("05", "Imperative API", "Inspect snap progress and scroll programmatically via Carousel::Api."),
                ];
            },
            stage_setup: {
                let ctx_select = ctx.clone();
            },
            rsx: {
                #[story(unwrap)]
                div {
                    class: STAGE_CLASS,
                    #[story(unwrap)]
                    div {
                        class: WRAPPER_CLASS,
                        Carousel {
                            #[story(default = false)]
                            loop_slides: state.loop_slides,
                            #[story(default = false)]
                            disabled: state.disabled,
                            class: ROOT_CLASS,
                            #[story(stage)]
                            on_select: move |idx: usize| {
                                ctx_select.update_state(|s, log| {
                                    let before = s.active_slide.to_string();
                                    s.active_slide = idx;
                                    s.select_count += 1;
                                    log.record_transition(
                                        0,
                                        "select",
                                        before,
                                        idx.to_string(),
                                        None,
                                    );
                                });
                            },
                            Carousel::Viewport {
                                class: VIEWPORT_CLASS,
                                Carousel::Content {
                                    for (idx, (num, title, desc)) in SLIDES.iter().enumerate() {
                                        Carousel::Item {
                                            key: "{idx}",
                                            index: idx,
                                            class: SLIDE_CLASS,
                                            span { class: SLIDE_NUM_CLASS, "Slide {num}" }
                                            h4 { class: SLIDE_TITLE_CLASS, "{title}" }
                                            p { class: SLIDE_DESC_CLASS, "{desc}" }
                                        }
                                    }
                                }
                            }
                            div {
                                class: CONTROLS_ROW_CLASS,
                                div {
                                    class: NAV_GROUP_CLASS,
                                    Carousel::Previous {
                                        class: NAV_BTN_CLASS,
                                        aria_label: "Previous slide",
                                        ChevronLeft { class: "h-4 w-4", "aria-hidden": "true" }
                                    }
                                    Carousel::Next {
                                        class: NAV_BTN_CLASS,
                                        aria_label: "Next slide",
                                        ChevronRight { class: "h-4 w-4", "aria-hidden": "true" }
                                    }
                                }
                                Carousel::IndicatorGroup {
                                    class: INDICATOR_GROUP_CLASS,
                                    for idx in 0..SLIDES.len() {
                                        Carousel::Indicator {
                                            key: "{idx}",
                                            index: idx,
                                            class: INDICATOR_CLASS,
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        },
    )
    .with_state_inspector(|state| {
        vec![
            ("active_slide".into(), state.active_slide.to_string()),
            ("select_count".into(), state.select_count.to_string()),
        ]
    })
    .with_runtime_reset(|state| {
        state.active_slide = 0;
        state.select_count = 0;
    })
    .with_default_presentation(story_presentation())
    .erase()
}

// ---------------------------------------------------------------------------
// 2. carousel-vertical (Vertical)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Default, StoryControls)]
pub struct CarouselVerticalStoryState {
    #[story(control(label = "Loop Slides", library_value = false, category = "Behavior"))]
    pub loop_slides: bool,
    #[story(control(label = "Disabled", library_value = false, category = "State"))]
    pub disabled: bool,
    /// Active 0-based slide index (State Inspector only).
    pub active_slide: usize,
    /// Number of slide transitions observed (State Inspector only).
    pub select_count: u32,
}

pub fn carousel_vertical_story() -> ErasedStory {
    TypedStory::from_view(
        StoryEntryMeta {
            slug: "carousel-vertical",
            title: "Vertical",
            category: STORY_CATEGORY,
            description: "Vertical-axis carousel supporting ArrowUp/ArrowDown navigation and vertical pointer drag.",
            component_name: "Carousel",
            source_file: "ui/monoxus/site/src/stories/carousel_story.rs",
            source_line: line!(),
            substories: &[],
        },
        CarouselVerticalStoryState::default(),
        story_rsx! {
            state: |state: &CarouselVerticalStoryState, ctx|
            imports: [
                "use iconoxus::lucide::{ChevronDown, ChevronUp};",
                "use monoxus::Carousel;",
            ],
            preamble: {
                const VERTICAL_SLIDES: [(&str, &str, &str); 3] = [
                    ("01", "Vertical Axis", "Slides translate along the Y axis with fixed viewport height."),
                    ("02", "ArrowUp / ArrowDown", "Vertical orientation maps keyboard controls automatically."),
                    ("03", "Synchronized Indicators", "Indicator tablist reflects active slide and orientation."),
                ];
            },
            stage_setup: {
                let ctx_select = ctx.clone();
            },
            rsx: {
                #[story(unwrap)]
                div {
                    class: STAGE_CLASS,
                    #[story(unwrap)]
                    div {
                        class: WRAPPER_CLASS,
                        Carousel {
                            orientation: Carousel::Orientation::Vertical,
                            #[story(default = false)]
                            loop_slides: state.loop_slides,
                            #[story(default = false)]
                            disabled: state.disabled,
                            class: ROOT_CLASS,
                            #[story(stage)]
                            on_select: move |idx: usize| {
                                ctx_select.update_state(|s, log| {
                                    let before = s.active_slide.to_string();
                                    s.active_slide = idx;
                                    s.select_count += 1;
                                    log.record_transition(
                                        0,
                                        "select",
                                        before,
                                        idx.to_string(),
                                        None,
                                    );
                                });
                            },
                            Carousel::Viewport {
                                class: VERTICAL_VIEWPORT_CLASS,
                                Carousel::Content {
                                    for (idx, (num, title, desc)) in VERTICAL_SLIDES.iter().enumerate() {
                                        Carousel::Item {
                                            key: "{idx}",
                                            index: idx,
                                            class: VERTICAL_SLIDE_CLASS,
                                            span { class: SLIDE_NUM_CLASS, "Slide {num}" }
                                            h4 { class: SLIDE_TITLE_CLASS, "{title}" }
                                            p { class: SLIDE_DESC_CLASS, "{desc}" }
                                        }
                                    }
                                }
                            }
                            div {
                                class: CONTROLS_ROW_CLASS,
                                div {
                                    class: NAV_GROUP_CLASS,
                                    Carousel::Previous {
                                        class: NAV_BTN_CLASS,
                                        aria_label: "Previous slide",
                                        ChevronUp { class: "h-4 w-4", "aria-hidden": "true" }
                                    }
                                    Carousel::Next {
                                        class: NAV_BTN_CLASS,
                                        aria_label: "Next slide",
                                        ChevronDown { class: "h-4 w-4", "aria-hidden": "true" }
                                    }
                                }
                                Carousel::IndicatorGroup {
                                    class: INDICATOR_GROUP_CLASS,
                                    for idx in 0..VERTICAL_SLIDES.len() {
                                        Carousel::Indicator {
                                            key: "{idx}",
                                            index: idx,
                                            class: INDICATOR_CLASS,
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        },
    )
    .with_state_inspector(|state| {
        vec![
            ("active_slide".into(), state.active_slide.to_string()),
            ("select_count".into(), state.select_count.to_string()),
        ]
    })
    .with_runtime_reset(|state| {
        state.active_slide = 0;
        state.select_count = 0;
    })
    .with_default_presentation(story_presentation())
    .erase()
}

// ---------------------------------------------------------------------------
// 3. carousel-autoplay (Autoplay)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, StoryControls)]
pub struct CarouselAutoplayStoryState {
    #[story(control(label = "Loop Slides", library_value = true, category = "Behavior"))]
    pub loop_slides: bool,
    #[story(control(label = "Disabled", library_value = false, category = "State"))]
    pub disabled: bool,
    /// Active 0-based slide index (State Inspector only).
    pub active_slide: usize,
    /// Number of slide transitions observed (State Inspector only).
    pub select_count: u32,
}

impl Default for CarouselAutoplayStoryState {
    fn default() -> Self {
        Self {
            loop_slides: true,
            disabled: false,
            active_slide: 0,
            select_count: 0,
        }
    }
}

pub fn carousel_autoplay_story() -> ErasedStory {
    TypedStory::from_view(
        StoryEntryMeta {
            slug: "carousel-autoplay",
            title: "Autoplay",
            category: STORY_CATEGORY,
            description: "Carousel with PlayToggle autoplay controls that automatically pause on hover, focus, or hidden tabs.",
            component_name: "Carousel",
            source_file: "ui/monoxus/site/src/stories/carousel_story.rs",
            source_line: line!(),
            substories: &[],
        },
        CarouselAutoplayStoryState::default(),
        story_rsx! {
            state: |state: &CarouselAutoplayStoryState, ctx|
            imports: [
                "use iconoxus::lucide::{ChevronLeft, ChevronRight};",
                "use monoxus::Carousel;",
            ],
            preamble: {
                const AUTOPLAY_SLIDES: [(&str, &str, &str); 3] = [
                    ("01", "Controlled Autoplay", "PlayToggle starts and stops automatic slide advancement."),
                    ("02", "Pause-Aware Timer", "Hovering or focusing inside the region pauses advancement."),
                    ("03", "Seamless Looping", "Enable loop_slides to wrap smoothly from the last slide to the first."),
                ];
            },
            stage_setup: {
                let ctx_select = ctx.clone();
            },
            rsx: {
                #[story(unwrap)]
                div {
                    class: STAGE_CLASS,
                    #[story(unwrap)]
                    div {
                        class: WRAPPER_CLASS,
                        Carousel {
                            #[story(code = "Carousel::Options { autoplay: true, interval_ms: 4000, ..Carousel::Options::default() }")]
                            opts: Carousel::Options {
                                autoplay: true,
                                interval_ms: 4000,
                                ..Carousel::Options::default()
                            },
                            #[story(default = false)]
                            loop_slides: state.loop_slides,
                            #[story(default = false)]
                            disabled: state.disabled,
                            class: ROOT_CLASS,
                            #[story(stage)]
                            on_select: move |idx: usize| {
                                ctx_select.update_state(|s, log| {
                                    let before = s.active_slide.to_string();
                                    s.active_slide = idx;
                                    s.select_count += 1;
                                    log.record_transition(
                                        0,
                                        "select",
                                        before,
                                        idx.to_string(),
                                        None,
                                    );
                                });
                            },
                            Carousel::Viewport {
                                class: VIEWPORT_CLASS,
                                Carousel::Content {
                                    for (idx, (num, title, desc)) in AUTOPLAY_SLIDES.iter().enumerate() {
                                        Carousel::Item {
                                            key: "{idx}",
                                            index: idx,
                                            class: SLIDE_CLASS,
                                            span { class: SLIDE_NUM_CLASS, "Slide {num}" }
                                            h4 { class: SLIDE_TITLE_CLASS, "{title}" }
                                            p { class: SLIDE_DESC_CLASS, "{desc}" }
                                        }
                                    }
                                }
                            }
                            div {
                                class: CONTROLS_ROW_CLASS,
                                div {
                                    class: NAV_GROUP_CLASS,
                                    Carousel::Previous {
                                        class: NAV_BTN_CLASS,
                                        aria_label: "Previous slide",
                                        ChevronLeft { class: "h-4 w-4", "aria-hidden": "true" }
                                    }
                                    Carousel::Next {
                                        class: NAV_BTN_CLASS,
                                        aria_label: "Next slide",
                                        ChevronRight { class: "h-4 w-4", "aria-hidden": "true" }
                                    }
                                    Carousel::PlayToggle {
                                        class: PLAY_BTN_CLASS,
                                        "Autoplay"
                                    }
                                }
                                Carousel::IndicatorGroup {
                                    class: INDICATOR_GROUP_CLASS,
                                    for idx in 0..AUTOPLAY_SLIDES.len() {
                                        Carousel::Indicator {
                                            key: "{idx}",
                                            index: idx,
                                            class: INDICATOR_CLASS,
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        },
    )
    .with_state_inspector(|state| {
        vec![
            ("active_slide".into(), state.active_slide.to_string()),
            ("select_count".into(), state.select_count.to_string()),
        ]
    })
    .with_runtime_reset(|state| {
        state.active_slide = 0;
        state.select_count = 0;
    })
    .with_default_presentation(story_presentation())
    .erase()
}
