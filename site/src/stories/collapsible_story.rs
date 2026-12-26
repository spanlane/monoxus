use dioxus::prelude::*;
use iconoxus::lucide::ChevronRight;
use monoxus::Collapsible;
use storybooxus::storycore::{StoryControls, StoryEntryMeta};
use storybooxus::{ErasedStory, TypedStory, story_rsx};

use super::shared::STORY_CATEGORY;
use super::{STAGE_CLASS, story_presentation};

pub const COLLAPSIBLE_ROOT_CLASS: &str =
    "flex min-h-36 w-56 flex-col justify-center text-foreground";
pub const COLLAPSIBLE_TRIGGER_CLASS: &str = "group flex h-9 items-center justify-between gap-2 rounded-button border border-border-input bg-background px-3 text-sm font-medium whitespace-nowrap text-foreground shadow-mini select-none transition-colors hover:bg-muted active:bg-muted/80 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-foreground focus-visible:ring-offset-2 focus-visible:ring-offset-background data-[disabled]:pointer-events-none data-[disabled]:opacity-50 disabled:pointer-events-none disabled:opacity-50";
pub const COLLAPSIBLE_PANEL_CLASS: &str = "flex h-[var(--collapsible-panel-height)] flex-col justify-end overflow-hidden text-sm text-foreground transition-[height] duration-150 ease-out [&[hidden]:not([hidden='until-found'])]:hidden data-[ending-style]:h-0 data-[starting-style]:h-0";
pub const COLLAPSIBLE_LIST_CLASS: &str = "mt-1 flex flex-col gap-1.5 rounded-card-sm border border-border-card bg-background-alt px-3.5 py-2.5 font-mono text-xs text-muted-foreground shadow-mini";

/// Returns all official Base UI `Collapsible` Storybooxus stories in catalog order.
pub fn stories() -> Vec<ErasedStory> {
    vec![collapsible_story()]
}

// ---------------------------------------------------------------------------
// 1. collapsible (Default — Hero)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, StoryControls)]
pub struct CollapsibleStoryState {
    #[story(control(
        label = "Trigger Label",
        binding = "children",
        library_value = "Recovery keys",
        category = "Content"
    ))]
    pub trigger_label: String,
    #[story(control(label = "Disabled", library_value = false, category = "State"))]
    pub disabled: bool,
    #[story(control(
        label = "Trigger Disabled",
        library_value = false,
        category = "State"
    ))]
    pub trigger_disabled: bool,
    #[story(control(
        label = "Keep Mounted",
        library_value = false,
        category = "Behavior"
    ))]
    pub keep_mounted: bool,
    #[story(control(
        label = "Hidden Until Found",
        library_value = false,
        category = "Behavior"
    ))]
    pub hidden_until_found: bool,
    /// Live mirror of the uncontrolled Collapsible open state (State Inspector only).
    pub live_open: bool,
    /// Count of open transitions recorded on stage (State Inspector only).
    pub open_count: u32,
}

impl Default for CollapsibleStoryState {
    fn default() -> Self {
        Self {
            trigger_label: String::from("Recovery keys"),
            disabled: false,
            trigger_disabled: false,
            keep_mounted: false,
            hidden_until_found: false,
            live_open: false,
            open_count: 0,
        }
    }
}

pub fn collapsible_story() -> ErasedStory {
    TypedStory::from_view(
        StoryEntryMeta {
            slug: "collapsible",
            title: "Default",
            category: STORY_CATEGORY,
            description: "A collapsible panel controlled by a button with smooth CSS height transitions and optional hidden-until-found browser searchability.",
            component_name: "Collapsible",
            source_file: "ui/monoxus/site/src/stories/collapsible_story.rs",
            source_line: line!(),
            substories: &[],
        },
        CollapsibleStoryState::default(),
        story_rsx! {
            state: |state: &CollapsibleStoryState, ctx|
            imports: [
                "use iconoxus::lucide::ChevronRight;",
                "use monoxus::Collapsible;",
            ],
            stage_setup: {
                let ctx_open = ctx.clone();
            },
            rsx: {
                #[story(unwrap)]
                div {
                    class: STAGE_CLASS,
                    Collapsible {
                        #[story(default = false)]
                        disabled: state.disabled,
                        class: COLLAPSIBLE_ROOT_CLASS,
                        #[story(stage)]
                        on_open_change: move |next_open: bool| {
                            ctx_open.update_state(|s, log| {
                                let before = s.live_open.to_string();
                                if next_open && !s.live_open {
                                    s.open_count += 1;
                                }
                                s.live_open = next_open;
                                log.record_transition(
                                    0,
                                    "open_change",
                                    before,
                                    next_open.to_string(),
                                    None,
                                );
                            });
                        },
                        Collapsible::Trigger {
                            #[story(default = false)]
                            disabled: state.trigger_disabled,
                            class: COLLAPSIBLE_TRIGGER_CLASS,
                            "{state.trigger_label}"
                            ChevronRight {
                                class: "size-4 shrink-0 transition-transform duration-150 ease-out group-data-[panel-open]:rotate-90",
                                "aria-hidden": "true",
                            }
                        }
                        Collapsible::Panel {
                            #[story(default = false)]
                            keep_mounted: state.keep_mounted,
                            #[story(default = false)]
                            hidden_until_found: state.hidden_until_found,
                            class: COLLAPSIBLE_PANEL_CLASS,
                            div {
                                class: COLLAPSIBLE_LIST_CLASS,
                                div { "alien-bean-pasta" }
                                div { "wild-irish-burrito" }
                                div { "horse-battery-staple" }
                            }
                        }
                    }
                }
            }
        },
    )
    .with_default_presentation(story_presentation())
    .with_state_inspector(|s| {
        vec![
            (String::from("open"), s.live_open.to_string()),
            (String::from("open_count"), s.open_count.to_string()),
        ]
    })
    .with_runtime_reset(|s| {
        s.live_open = false;
        s.open_count = 0;
    })
    .erase()
}
