use dioxus::prelude::*;
use iconoxus::lucide::{ChevronLeft, ChevronRight, Ellipsis};
use monoxus::Pagination;
use monoxus::foundation::shared::Orientation;
use storybooxus::storycore::{StoryChoice, StoryControls, StoryEntryMeta};
use storybooxus::{ErasedStory, TypedStory, story_rsx};

use super::shared::STORY_CATEGORY;
use super::{STAGE_CLASS, story_presentation};

const ROOT_HORIZONTAL_CLASS: &str = "flex items-center gap-1.5";
const ROOT_VERTICAL_CLASS: &str = "flex flex-col items-center gap-1.5";
const NAV_BTN_CLASS: &str = "inline-flex h-9 w-9 items-center justify-center rounded-button border border-border-input bg-background text-foreground shadow-mini transition-colors hover:bg-muted disabled:pointer-events-none disabled:opacity-40 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-foreground focus-visible:ring-offset-2 focus-visible:ring-offset-background";
const PAGE_BTN_CLASS: &str = "inline-flex h-9 w-9 items-center justify-center rounded-button border border-border-input bg-background text-xs font-medium text-foreground shadow-mini transition-colors hover:bg-muted data-[selected]:border-dark data-[selected]:bg-dark data-[selected]:text-background disabled:pointer-events-none disabled:opacity-40 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-foreground focus-visible:ring-offset-2 focus-visible:ring-offset-background";
const ELLIPSIS_CLASS: &str =
    "inline-flex h-9 w-7 items-center justify-center text-xs text-muted-foreground select-none";

const RENDER_CHILDREN_HEADLESS: &str = "move |snap: Pagination::Snapshot| rsx! {\n    Pagination::PrevButton { aria_label: \"Previous page\", ChevronLeft { \"aria-hidden\": \"true\" } }\n    for item in snap.pages {\n        match item {\n            Pagination::PageItem::Page { value, .. } => rsx! {\n                Pagination::Page { page: Pagination::PageData::new(value) }\n            },\n            Pagination::PageItem::Ellipsis { .. } => rsx! {\n                span { Ellipsis { \"aria-hidden\": \"true\" } }\n            },\n        }\n    }\n    Pagination::NextButton { aria_label: \"Next page\", ChevronRight { \"aria-hidden\": \"true\" } }\n}";

/// Returns all `Pagination` Storybooxus stories in catalog order.
pub fn stories() -> Vec<ErasedStory> {
    vec![pagination_story(), pagination_siblings_story()]
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, StoryChoice)]
pub enum PaginationOrientationChoice {
    #[default]
    Horizontal,
    Vertical,
}

impl PaginationOrientationChoice {
    pub const fn to_orientation(self) -> Orientation {
        match self {
            Self::Horizontal => Orientation::Horizontal,
            Self::Vertical => Orientation::Vertical,
        }
    }

    pub const fn rsx_expr(self) -> &'static str {
        match self {
            Self::Horizontal => "Pagination::Orientation::Horizontal",
            Self::Vertical => "Pagination::Orientation::Vertical",
        }
    }
}

// ---------------------------------------------------------------------------
// 1. pagination (Default — Hero)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, StoryControls)]
pub struct PaginationStoryState {
    #[story(control(label = "Loop Focus", library_value = false, category = "Behavior"))]
    pub loop_focus: bool,
    #[story(control(label = "Orientation", category = "Positioning"))]
    pub orientation: PaginationOrientationChoice,
    /// Live active 1-based page (State Inspector only).
    pub current_page: usize,
    /// Number of page transitions observed (State Inspector only).
    pub change_count: u32,
}

impl Default for PaginationStoryState {
    fn default() -> Self {
        Self {
            loop_focus: false,
            orientation: PaginationOrientationChoice::Horizontal,
            current_page: 3,
            change_count: 0,
        }
    }
}

pub fn pagination_story() -> ErasedStory {
    TypedStory::from_view(
        StoryEntryMeta {
            slug: "pagination",
            title: "Default",
            category: STORY_CATEGORY,
            description: "Multi-page navigation bar with automatic ellipsis calculation, boundary disabling, and roving arrow-key focus.",
            component_name: "Pagination",
            source_file: "ui/monoxus/site/src/stories/pagination_story.rs",
            source_line: line!(),
            substories: &[],
        },
        PaginationStoryState::default(),
        story_rsx! {
            state: |state: &PaginationStoryState, ctx|
            imports: [
                "use iconoxus::lucide::{ChevronLeft, ChevronRight, Ellipsis};",
                "use monoxus::Pagination;",
            ],
            setup: {
                let root_class = if state.orientation == PaginationOrientationChoice::Vertical {
                    ROOT_VERTICAL_CLASS
                } else {
                    ROOT_HORIZONTAL_CLASS
                };
            },
            stage_setup: {
                let ctx_change = ctx.clone();
            },
            rsx: {
                #[story(unwrap)]
                div {
                    class: STAGE_CLASS,
                    Pagination {
                        count: 100,
                        per_page: 10,
                        default_page: 3,
                        #[story(default = false)]
                        loop_focus: state.loop_focus,
                        #[story(default_if = state.orientation == PaginationOrientationChoice::Horizontal, code = state.orientation.rsx_expr())]
                        orientation: state.orientation.to_orientation(),
                        class: root_class,
                        #[story(stage)]
                        on_page_change: move |next: usize| {
                            ctx_change.update_state(|s, log| {
                                let before = s.current_page.to_string();
                                s.current_page = next;
                                s.change_count += 1;
                                log.record_transition(
                                    0,
                                    "page_change",
                                    before,
                                    next.to_string(),
                                    None,
                                );
                            });
                        },
                        #[story(code = RENDER_CHILDREN_HEADLESS)]
                        render_children: move |snap: Pagination::Snapshot| rsx! {
                            Pagination::PrevButton {
                                class: NAV_BTN_CLASS,
                                aria_label: "Previous page",
                                ChevronLeft { class: "h-4 w-4", "aria-hidden": "true" }
                            }
                            for item in snap.pages {
                                match item {
                                    Pagination::PageItem::Page { value, key } => rsx! {
                                        Pagination::Page {
                                            key: "{key}",
                                            page: Pagination::PageData::new(value),
                                            class: PAGE_BTN_CLASS,
                                        }
                                    },
                                    Pagination::PageItem::Ellipsis { key } => rsx! {
                                        span {
                                            key: "{key}",
                                            class: ELLIPSIS_CLASS,
                                            Ellipsis { class: "h-4 w-4", "aria-hidden": "true" }
                                        }
                                    },
                                }
                            }
                            Pagination::NextButton {
                                class: NAV_BTN_CLASS,
                                aria_label: "Next page",
                                ChevronRight { class: "h-4 w-4", "aria-hidden": "true" }
                            }
                        },
                    }
                }
            }
        },
    )
    .with_state_inspector(|state| {
        vec![
            ("current_page".into(), state.current_page.to_string()),
            ("change_count".into(), state.change_count.to_string()),
        ]
    })
    .with_runtime_reset(|state| {
        state.current_page = 3;
        state.change_count = 0;
    })
    .with_default_presentation(story_presentation())
    .erase()
}

// ---------------------------------------------------------------------------
// 2. pagination-siblings (Custom siblings)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, StoryControls)]
pub struct PaginationSiblingsStoryState {
    #[story(control(label = "Loop Focus", library_value = true, category = "Behavior"))]
    pub loop_focus: bool,
    /// Live active 1-based page (State Inspector only).
    pub current_page: usize,
    /// Number of page transitions observed (State Inspector only).
    pub change_count: u32,
}

impl Default for PaginationSiblingsStoryState {
    fn default() -> Self {
        Self {
            loop_focus: true,
            current_page: 7,
            change_count: 0,
        }
    }
}

pub fn pagination_siblings_story() -> ErasedStory {
    TypedStory::from_view(
        StoryEntryMeta {
            slug: "pagination-siblings",
            title: "Custom siblings",
            category: STORY_CATEGORY,
            description: "Expanded pagination window showing two sibling pages on each side of the active page with wrapping focus.",
            component_name: "Pagination",
            source_file: "ui/monoxus/site/src/stories/pagination_story.rs",
            source_line: line!(),
            substories: &[],
        },
        PaginationSiblingsStoryState::default(),
        story_rsx! {
            state: |state: &PaginationSiblingsStoryState, ctx|
            imports: [
                "use iconoxus::lucide::{ChevronLeft, ChevronRight, Ellipsis};",
                "use monoxus::Pagination;",
            ],
            stage_setup: {
                let ctx_change = ctx.clone();
            },
            rsx: {
                #[story(unwrap)]
                div {
                    class: STAGE_CLASS,
                    Pagination {
                        count: 150,
                        per_page: 10,
                        sibling_count: 2,
                        default_page: 7,
                        #[story(default = false)]
                        loop_focus: state.loop_focus,
                        class: ROOT_HORIZONTAL_CLASS,
                        #[story(stage)]
                        on_page_change: move |next: usize| {
                            ctx_change.update_state(|s, log| {
                                let before = s.current_page.to_string();
                                s.current_page = next;
                                s.change_count += 1;
                                log.record_transition(
                                    0,
                                    "page_change",
                                    before,
                                    next.to_string(),
                                    None,
                                );
                            });
                        },
                        #[story(code = RENDER_CHILDREN_HEADLESS)]
                        render_children: move |snap: Pagination::Snapshot| rsx! {
                            Pagination::PrevButton {
                                class: NAV_BTN_CLASS,
                                aria_label: "Previous page",
                                ChevronLeft { class: "h-4 w-4", "aria-hidden": "true" }
                            }
                            for item in snap.pages {
                                match item {
                                    Pagination::PageItem::Page { value, key } => rsx! {
                                        Pagination::Page {
                                            key: "{key}",
                                            page: Pagination::PageData::new(value),
                                            class: PAGE_BTN_CLASS,
                                        }
                                    },
                                    Pagination::PageItem::Ellipsis { key } => rsx! {
                                        span {
                                            key: "{key}",
                                            class: ELLIPSIS_CLASS,
                                            Ellipsis { class: "h-4 w-4", "aria-hidden": "true" }
                                        }
                                    },
                                }
                            }
                            Pagination::NextButton {
                                class: NAV_BTN_CLASS,
                                aria_label: "Next page",
                                ChevronRight { class: "h-4 w-4", "aria-hidden": "true" }
                            }
                        },
                    }
                }
            }
        },
    )
    .with_state_inspector(|state| {
        vec![
            ("current_page".into(), state.current_page.to_string()),
            ("change_count".into(), state.change_count.to_string()),
        ]
    })
    .with_runtime_reset(|state| {
        state.current_page = 7;
        state.change_count = 0;
    })
    .with_default_presentation(story_presentation())
    .erase()
}
