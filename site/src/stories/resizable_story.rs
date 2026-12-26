use dioxus::prelude::*;
use monoxus::Resizable;
use storybooxus::storycore::{StoryControls, StoryEntryMeta};
use storybooxus::{ErasedStory, TypedStory, story_rsx};

use super::shared::STORY_CATEGORY;
use super::{STAGE_CLASS, story_presentation};

const FRAME_CLASS: &str = "h-56 w-full max-w-lg overflow-hidden rounded-card-sm border border-border-card bg-background shadow-mini";
const GROUP_CLASS: &str = "h-full w-full";
const SIDEBAR_CLASS: &str = "flex flex-col items-center justify-center bg-muted/30 p-4 text-center";
const HEADER_CLASS: &str = "flex flex-col items-center justify-center bg-muted/20 p-4 text-center";
const CONTENT_CLASS: &str = "flex flex-col items-center justify-center bg-background p-4 text-center";
const LABEL_CLASS: &str = "text-xs font-semibold text-foreground";
const HINT_CLASS: &str = "mt-1 text-[11px] text-muted-foreground";
const HANDLE_HORIZONTAL_CLASS: &str = "group flex w-2 cursor-col-resize items-center justify-center bg-border-card/60 transition-colors hover:bg-border-input-hover data-[dragging]:bg-dark data-[disabled]:cursor-not-allowed data-[disabled]:opacity-40 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-foreground focus-visible:ring-inset";
const HANDLE_VERTICAL_CLASS: &str = "group flex h-2 cursor-row-resize items-center justify-center bg-border-card/60 transition-colors hover:bg-border-input-hover data-[dragging]:bg-dark data-[disabled]:cursor-not-allowed data-[disabled]:opacity-40 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-foreground focus-visible:ring-inset";
const GRIP_HORIZONTAL_CLASS: &str = "h-8 w-0.5 rounded-full bg-muted-foreground/50 group-data-[dragging]:bg-background";
const GRIP_VERTICAL_CLASS: &str = "h-0.5 w-8 rounded-full bg-muted-foreground/50 group-data-[dragging]:bg-background";

/// Returns all `Resizable` Storybooxus stories in catalog order.
pub fn stories() -> Vec<ErasedStory> {
    vec![resizable_story()]
}

fn format_layout(sizes: &[f64]) -> String {
    sizes
        .iter()
        .map(|s| format!("{s:.0}%"))
        .collect::<Vec<_>>()
        .join(" / ")
}

// ---------------------------------------------------------------------------
// 1. resizable (Default — Nested Horizontal + Vertical Split)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, StoryControls)]
pub struct ResizableStoryState {
    #[story(control(label = "Collapsible Sidebar", library_value = true, category = "Behavior"))]
    pub collapsible: bool,
    #[story(control(label = "Disabled", library_value = false, category = "State"))]
    pub disabled: bool,
    /// Current outer panel percentage split (State Inspector only).
    pub layout: String,
    /// Number of layout changes observed (State Inspector only).
    pub change_count: u32,
}

impl Default for ResizableStoryState {
    fn default() -> Self {
        Self {
            collapsible: true,
            disabled: false,
            layout: String::from("35% / 65%"),
            change_count: 0,
        }
    }
}

pub fn resizable_story() -> ErasedStory {
    TypedStory::from_view(
        StoryEntryMeta {
            slug: "resizable",
            title: "Default",
            category: STORY_CATEGORY,
            description: "Nested horizontal and vertical split-pane workspace with a collapsible sidebar, pointer drag handles, and WAI-ARIA splitter keyboard controls.",
            component_name: "Resizable",
            source_file: "ui/monoxus/site/src/stories/resizable_story.rs",
            source_line: line!(),
            substories: &[],
        },
        ResizableStoryState::default(),
        story_rsx! {
            state: |state: &ResizableStoryState, ctx|
            imports: [
                "use monoxus::Resizable;",
            ],
            stage_setup: {
                let ctx_layout = ctx.clone();
            },
            rsx: {
                #[story(unwrap)]
                div {
                    class: STAGE_CLASS,
                    div {
                        class: FRAME_CLASS,
                        Resizable {
                            #[story(default = false)]
                            disabled: state.disabled,
                            class: GROUP_CLASS,
                            #[story(stage)]
                            on_layout_change: move |next: Vec<f64>| {
                                let formatted = format_layout(&next);
                                ctx_layout.update_state(|s, log| {
                                    let before = s.layout.clone();
                                    s.layout = formatted.clone();
                                    s.change_count += 1;
                                    log.record_transition(
                                        0,
                                        "layout_change",
                                        before,
                                        formatted,
                                        None,
                                    );
                                });
                            },
                            Resizable::Panel {
                                default_size: Resizable::Size::Percent(35.0),
                                min_size: Resizable::Size::Percent(20.0),
                                #[story(default = false)]
                                collapsible: state.collapsible,
                                #[story(code = "Resizable::Size::Percent(0.0)")]
                                collapsed_size: Resizable::Size::Percent(0.0),
                                class: SIDEBAR_CLASS,
                                span { class: LABEL_CLASS, "Sidebar" }
                                span { class: HINT_CLASS, "Drag or press Enter" }
                            }
                            Resizable::Handle {
                                class: HANDLE_HORIZONTAL_CLASS,
                                div { class: GRIP_HORIZONTAL_CLASS }
                            }
                            Resizable::Panel {
                                default_size: Resizable::Size::Percent(65.0),
                                min_size: Resizable::Size::Percent(30.0),
                                class: GROUP_CLASS,
                                Resizable {
                                    orientation: Resizable::Orientation::Vertical,
                                    #[story(default = false)]
                                    disabled: state.disabled,
                                    class: GROUP_CLASS,
                                    Resizable::Panel {
                                        default_size: Resizable::Size::Percent(30.0),
                                        min_size: Resizable::Size::Percent(20.0),
                                        class: HEADER_CLASS,
                                        span { class: LABEL_CLASS, "Header" }
                                    }
                                    Resizable::Handle {
                                        class: HANDLE_VERTICAL_CLASS,
                                        div { class: GRIP_VERTICAL_CLASS }
                                    }
                                    Resizable::Panel {
                                        default_size: Resizable::Size::Percent(70.0),
                                        min_size: Resizable::Size::Percent(30.0),
                                        class: CONTENT_CLASS,
                                        span { class: LABEL_CLASS, "Content" }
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
            ("layout".into(), state.layout.clone()),
            ("change_count".into(), state.change_count.to_string()),
        ]
    })
    .with_runtime_reset(|state| {
        state.layout = String::from("35% / 65%");
        state.change_count = 0;
    })
    .with_default_presentation(story_presentation())
    .erase()
}
