use dioxus::prelude::*;
use monoxus::ScrollArea;
use storybooxus::storycore::{StoryChoice, StoryControls, StoryEntryMeta};
use storybooxus::{ErasedStory, TypedStory, story_rsx};

use super::shared::STORY_CATEGORY;
use super::{STAGE_CLASS, story_presentation};

pub const SCROLL_AREA_ROOT_CLASS: &str = "h-[8.5rem] w-96 max-w-[calc(100vw-8rem)] bg-background";
pub const SCROLL_AREA_VIEWPORT_CLASS: &str = "h-full border border-border-card focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-inset focus-visible:ring-foreground";
pub const SCROLL_AREA_CONTENT_CLASS: &str =
    "flex flex-col gap-4 py-2 pr-5 pl-3 text-sm leading-[1.375rem] text-foreground";
pub const SCROLL_AREA_SCROLLBAR_CLASS: &str = "flex w-2 touch-none select-none p-0.5 opacity-0 transition-opacity duration-150 pointer-events-none data-[hovering]:opacity-100 data-[hovering]:pointer-events-auto data-[scrolling]:opacity-100 data-[scrolling]:duration-0 data-[scrolling]:pointer-events-auto";
pub const SCROLL_AREA_THUMB_CLASS: &str = "relative rounded-full bg-dark-40 hover:bg-foreground/60";

pub const SCROLL_AREA_BOTH_ROOT_CLASS: &str = "h-80 w-80 max-w-[calc(100vw-8rem)] bg-background";
pub const SCROLL_AREA_BOTH_CONTENT_CLASS: &str = "pt-3 pr-6 pb-6 pl-3";
pub const SCROLL_AREA_BOTH_GRID_CLASS: &str =
    "m-0 grid list-none grid-cols-[repeat(10,6.25rem)] grid-rows-[repeat(10,6.25rem)] gap-3 p-0";
pub const SCROLL_AREA_BOTH_CELL_CLASS: &str =
    "flex items-center justify-center bg-muted text-sm font-bold text-muted-foreground";
pub const SCROLL_AREA_BOTH_SCROLLBAR_CLASS: &str = "flex touch-none select-none p-0.5 opacity-0 transition-opacity duration-150 pointer-events-none data-[orientation=vertical]:w-2 data-[orientation=horizontal]:h-2 data-[hovering]:pointer-events-auto data-[hovering]:opacity-100 data-[scrolling]:pointer-events-auto data-[scrolling]:opacity-100 data-[scrolling]:duration-0";

pub const SCROLL_AREA_FADE_ROOT_CLASS: &str = "h-48 w-96 max-w-[calc(100vw-8rem)] bg-muted has-[[data-monoxus-scroll-area-viewport]:focus-visible]:ring-2 has-[[data-monoxus-scroll-area-viewport]:focus-visible]:ring-foreground";
pub const SCROLL_AREA_FADE_VIEWPORT_CLASS: &str = "h-full bg-muted outline-none mask-linear-[to_bottom,transparent_0,black_min(40px,var(--scroll-area-overflow-y-start,0px)),black_calc(100%_-_min(40px,var(--scroll-area-overflow-y-end,40px))),transparent_100%] mask-no-repeat";
pub const SCROLL_AREA_FADE_SCROLLBAR_CLASS: &str = "flex w-2 touch-none select-none p-0.5 opacity-0 transition-opacity duration-150 pointer-events-none data-[hovering]:opacity-100 data-[hovering]:pointer-events-auto data-[scrolling]:opacity-100 data-[scrolling]:duration-0 data-[scrolling]:pointer-events-auto";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, StoryChoice)]
pub enum ScrollAreaTypeChoice {
    Hover,
    Scroll,
    #[default]
    Auto,
    Always,
}

impl ScrollAreaTypeChoice {
    pub const fn to_scroll_type(self) -> ScrollArea::Type {
        match self {
            Self::Hover => ScrollArea::Type::Hover,
            Self::Scroll => ScrollArea::Type::Scroll,
            Self::Auto => ScrollArea::Type::Auto,
            Self::Always => ScrollArea::Type::Always,
        }
    }

    pub fn rsx_expr(self) -> String {
        format!("ScrollArea::Type::{}", self.rsx_variant())
    }
}

/// Returns all 3 official Base UI `ScrollArea` Storybooxus stories in catalog order.
pub fn stories() -> Vec<ErasedStory> {
    vec![
        scroll_area_story(),
        scroll_area_both_story(),
        scroll_area_scroll_fade_story(),
    ]
}

// ---------------------------------------------------------------------------
// 1. scroll-area (Default — Hero)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, StoryControls)]
pub struct ScrollAreaStoryState {
    #[story(control(
        label = "Type",
        library_value = ScrollAreaTypeChoice::Auto,
        category = "Behavior"
    ))]
    pub scroll_type: ScrollAreaTypeChoice,
    #[story(control(
        label = "Scroll Hide Delay (ms)",
        min = 0,
        max = 2000,
        step = 100,
        library_value = 600,
        category = "Behavior"
    ))]
    pub scroll_hide_delay: u64,
    #[story(control(
        label = "Overflow Edge Threshold (px)",
        min = 0.0,
        max = 64.0,
        step = 2.0,
        library_value = 0.0,
        category = "Behavior"
    ))]
    pub overflow_edge_threshold: f64,
    /// Count of viewport scroll events recorded on stage (State Inspector only).
    pub scroll_count: u32,
}

impl Default for ScrollAreaStoryState {
    fn default() -> Self {
        Self {
            scroll_type: ScrollAreaTypeChoice::Auto,
            scroll_hide_delay: 600,
            overflow_edge_threshold: 0.0,
            scroll_count: 0,
        }
    }
}

pub fn scroll_area_story() -> ErasedStory {
    TypedStory::from_view(
        StoryEntryMeta {
            slug: "scroll-area",
            title: "Default",
            category: STORY_CATEGORY,
            description: "A native scroll container with custom scrollbars that fade in on hover or scroll and expose overflow edge attributes.",
            component_name: "Scroll Area",
            source_file: "ui/monoxus/site/src/stories/scroll_area_story.rs",
            source_line: line!(),
            substories: &[],
        },
        ScrollAreaStoryState::default(),
        story_rsx! {
            state: |state: &ScrollAreaStoryState, ctx|
            imports: [
                "use monoxus::ScrollArea;",
            ],
            stage_setup: {
                let ctx_scroll = ctx.clone();
            },
            rsx: {
                #[story(unwrap)]
                div {
                    class: STAGE_CLASS,
                    ScrollArea {
                        #[story(
                            default_if = state.scroll_type == ScrollAreaTypeChoice::Auto,
                            code = state.scroll_type.rsx_expr()
                        )]
                        r#type: state.scroll_type.to_scroll_type(),
                        #[story(default = 600_u64)]
                        scroll_hide_delay: state.scroll_hide_delay,
                        #[story(
                            default_if = state.overflow_edge_threshold == 0.0,
                            code = format!(
                                "ScrollArea::OverflowEdgeThreshold::all({:.1})",
                                state.overflow_edge_threshold
                            )
                        )]
                        overflow_edge_threshold: (state.overflow_edge_threshold > 0.0)
                            .then(|| ScrollArea::OverflowEdgeThreshold::all(state.overflow_edge_threshold)),
                        class: SCROLL_AREA_ROOT_CLASS,
                        ScrollArea::Viewport {
                            class: SCROLL_AREA_VIEWPORT_CLASS,
                            #[story(stage)]
                            on_scroll: move |_| {
                                ctx_scroll.update_state(|s, log| {
                                    let before = s.scroll_count.to_string();
                                    s.scroll_count += 1;
                                    log.record_transition(
                                        0,
                                        "scroll",
                                        before,
                                        s.scroll_count.to_string(),
                                        None,
                                    );
                                });
                            },
                            ScrollArea::Content {
                                class: SCROLL_AREA_CONTENT_CLASS,
                                p {
                                    "Vernacular architecture is building done outside any academic tradition, and without professional guidance. It is not a particular architectural movement or style, but rather a broad category, encompassing a wide range and variety of building types, with differing methods of construction, from around the world, both historical and extant and classical and modern. Vernacular architecture constitutes 95% of the world's built environment, as estimated in 1995 by Amos Rapoport, as measured against the small percentage of new buildings every year designed by architects and built by engineers."
                                }
                                p {
                                    "This type of architecture usually serves immediate, local needs, is constrained by the materials available in its particular region and reflects local traditions and cultural practices. The study of vernacular architecture does not examine formally schooled architects, but instead that of the design skills and tradition of local builders, who were rarely given any attribution for the work. More recently, vernacular architecture has been examined by designers and the building industry in an effort to be more energy conscious with contemporary design and construction—part of a broader interest in sustainable design."
                                }
                            }
                        }
                        ScrollArea::Scrollbar {
                            class: SCROLL_AREA_SCROLLBAR_CLASS,
                            ScrollArea::Thumb {
                                class: SCROLL_AREA_THUMB_CLASS,
                            }
                        }
                    }
                }
            }
        },
    )
    .with_default_presentation(story_presentation())
    .with_state_inspector(|s| vec![(String::from("scroll_count"), s.scroll_count.to_string())])
    .with_runtime_reset(|s| {
        s.scroll_count = 0;
    })
    .erase()
}

// ---------------------------------------------------------------------------
// 2. scroll-area-both (Both scrollbars)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Default, PartialEq, StoryControls)]
pub struct ScrollAreaBothStoryState {
    #[story(control(
        label = "Keep Mounted",
        library_value = false,
        category = "Behavior"
    ))]
    pub keep_mounted: bool,
    /// Count of viewport scroll events recorded on stage (State Inspector only).
    pub scroll_count: u32,
}

pub fn scroll_area_both_story() -> ErasedStory {
    TypedStory::from_view(
        StoryEntryMeta {
            slug: "scroll-area-both",
            title: "Both scrollbars",
            category: STORY_CATEGORY,
            description: "A 2D scrollable 10x10 grid with independent vertical and horizontal scrollbars coordinated by a corner intersection.",
            component_name: "Scroll Area",
            source_file: "ui/monoxus/site/src/stories/scroll_area_story.rs",
            source_line: line!(),
            substories: &[],
        },
        ScrollAreaBothStoryState::default(),
        story_rsx! {
            state: |state: &ScrollAreaBothStoryState, ctx|
            imports: [
                "use monoxus::ScrollArea;",
            ],
            stage_setup: {
                let ctx_scroll = ctx.clone();
            },
            rsx: {
                #[story(unwrap)]
                div {
                    class: STAGE_CLASS,
                    ScrollArea {
                        class: SCROLL_AREA_BOTH_ROOT_CLASS,
                        ScrollArea::Viewport {
                            class: SCROLL_AREA_VIEWPORT_CLASS,
                            #[story(stage)]
                            on_scroll: move |_| {
                                ctx_scroll.update_state(|s, log| {
                                    let before = s.scroll_count.to_string();
                                    s.scroll_count += 1;
                                    log.record_transition(
                                        0,
                                        "scroll",
                                        before,
                                        s.scroll_count.to_string(),
                                        None,
                                    );
                                });
                            },
                            ScrollArea::Content {
                                class: SCROLL_AREA_BOTH_CONTENT_CLASS,
                                ul {
                                    class: SCROLL_AREA_BOTH_GRID_CLASS,
                                    for idx in 1..=100 {
                                        li {
                                            key: "{idx}",
                                            class: SCROLL_AREA_BOTH_CELL_CLASS,
                                            "{idx}"
                                        }
                                    }
                                }
                            }
                        }
                        ScrollArea::Scrollbar {
                            #[story(default = false)]
                            keep_mounted: state.keep_mounted,
                            class: SCROLL_AREA_BOTH_SCROLLBAR_CLASS,
                            ScrollArea::Thumb {
                                class: SCROLL_AREA_THUMB_CLASS,
                            }
                        }
                        ScrollArea::Scrollbar {
                            orientation: ScrollArea::Orientation::Horizontal,
                            #[story(default = false)]
                            keep_mounted: state.keep_mounted,
                            class: SCROLL_AREA_BOTH_SCROLLBAR_CLASS,
                            ScrollArea::Thumb {
                                class: SCROLL_AREA_THUMB_CLASS,
                            }
                        }
                        ScrollArea::Corner {}
                    }
                }
            }
        },
    )
    .with_default_presentation(story_presentation())
    .with_state_inspector(|s| vec![(String::from("scroll_count"), s.scroll_count.to_string())])
    .with_runtime_reset(|s| {
        s.scroll_count = 0;
    })
    .erase()
}

// ---------------------------------------------------------------------------
// 3. scroll-area-scroll-fade (Gradient scroll fade)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Default, PartialEq, StoryControls)]
pub struct ScrollAreaScrollFadeStoryState {
    #[story(control(
        label = "Overflow Edge Threshold (px)",
        min = 0.0,
        max = 64.0,
        step = 2.0,
        library_value = 0.0,
        category = "Behavior"
    ))]
    pub overflow_edge_threshold: f64,
    /// Count of viewport scroll events recorded on stage (State Inspector only).
    pub scroll_count: u32,
}

pub fn scroll_area_scroll_fade_story() -> ErasedStory {
    TypedStory::from_view(
        StoryEntryMeta {
            slug: "scroll-area-scroll-fade",
            title: "Gradient scroll fade",
            category: STORY_CATEGORY,
            description: "Applies a dynamic CSS linear mask driven by --scroll-area-overflow-y-start and --scroll-area-overflow-y-end to fade overflowing edges.",
            component_name: "Scroll Area",
            source_file: "ui/monoxus/site/src/stories/scroll_area_story.rs",
            source_line: line!(),
            substories: &[],
        },
        ScrollAreaScrollFadeStoryState::default(),
        story_rsx! {
            state: |state: &ScrollAreaScrollFadeStoryState, ctx|
            imports: [
                "use monoxus::ScrollArea;",
            ],
            stage_setup: {
                let ctx_scroll = ctx.clone();
            },
            rsx: {
                #[story(unwrap)]
                div {
                    class: STAGE_CLASS,
                    ScrollArea {
                        #[story(
                            default_if = state.overflow_edge_threshold == 0.0,
                            code = format!(
                                "ScrollArea::OverflowEdgeThreshold::all({:.1})",
                                state.overflow_edge_threshold
                            )
                        )]
                        overflow_edge_threshold: (state.overflow_edge_threshold > 0.0)
                            .then(|| ScrollArea::OverflowEdgeThreshold::all(state.overflow_edge_threshold)),
                        class: SCROLL_AREA_FADE_ROOT_CLASS,
                        ScrollArea::Viewport {
                            class: SCROLL_AREA_FADE_VIEWPORT_CLASS,
                            #[story(stage)]
                            on_scroll: move |_| {
                                ctx_scroll.update_state(|s, log| {
                                    let before = s.scroll_count.to_string();
                                    s.scroll_count += 1;
                                    log.record_transition(
                                        0,
                                        "scroll",
                                        before,
                                        s.scroll_count.to_string(),
                                        None,
                                    );
                                });
                            },
                            ScrollArea::Content {
                                class: SCROLL_AREA_CONTENT_CLASS,
                                p {
                                    "Vernacular architecture is building done outside any academic tradition, and without professional guidance. It is not a particular architectural movement or style, but rather a broad category, encompassing a wide range and variety of building types, with differing methods of construction, from around the world, both historical and extant and classical and modern. Vernacular architecture constitutes 95% of the world's built environment, as estimated in 1995 by Amos Rapoport, as measured against the small percentage of new buildings every year designed by architects and built by engineers."
                                }
                                p {
                                    "This type of architecture usually serves immediate, local needs, is constrained by the materials available in its particular region and reflects local traditions and cultural practices. The study of vernacular architecture does not examine formally schooled architects, but instead that of the design skills and tradition of local builders, who were rarely given any attribution for the work. More recently, vernacular architecture has been examined by designers and the building industry in an effort to be more energy conscious with contemporary design and construction—part of a broader interest in sustainable design."
                                }
                            }
                        }
                        ScrollArea::Scrollbar {
                            class: SCROLL_AREA_FADE_SCROLLBAR_CLASS,
                            ScrollArea::Thumb {
                                class: SCROLL_AREA_THUMB_CLASS,
                            }
                        }
                    }
                }
            }
        },
    )
    .with_default_presentation(story_presentation())
    .with_state_inspector(|s| vec![(String::from("scroll_count"), s.scroll_count.to_string())])
    .with_runtime_reset(|s| {
        s.scroll_count = 0;
    })
    .erase()
}
