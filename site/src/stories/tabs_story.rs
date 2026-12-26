use dioxus::prelude::*;
use monoxus::Tabs;
use storybooxus::storycore::{StoryChoice, StoryControls, StoryEntryMeta};
use storybooxus::{ErasedStory, TypedStory, story_rsx};

use super::shared::STORY_CATEGORY;
use super::{STAGE_CLASS, story_presentation};

const ROOT_CLASS: &str = "w-full max-w-xs data-[orientation=vertical]:flex data-[orientation=vertical]:max-w-md data-[orientation=vertical]:items-stretch";
const LIST_CLASS: &str = "relative z-[1] flex gap-1 data-[orientation=horizontal]:-mb-px data-[orientation=horizontal]:flex-row data-[orientation=vertical]:-mr-px data-[orientation=vertical]:flex-col";
const TAB_CLASS: &str = "flex h-[calc(2rem+1px)] items-center justify-center bg-transparent px-2.5 py-0 text-sm font-normal leading-5 break-keep whitespace-nowrap text-muted-foreground outline-none select-none transition-colors hover:text-foreground data-[active]:text-foreground data-[disabled]:pointer-events-none data-[disabled]:opacity-50 focus-visible:outline-2 focus-visible:outline-solid focus-visible:-outline-offset-1 focus-visible:outline-foreground";
const INDICATOR_CLASS: &str = "absolute top-0 left-0 -z-[1] border-border-card bg-background transition-[translate,width,height] duration-150 ease-in-out [&[hidden]]:hidden data-[orientation=horizontal]:h-full data-[orientation=horizontal]:w-[var(--active-tab-width)] data-[orientation=horizontal]:translate-x-[var(--active-tab-left)] data-[orientation=horizontal]:border-x data-[orientation=horizontal]:border-t data-[orientation=vertical]:h-[var(--active-tab-height)] data-[orientation=vertical]:w-full data-[orientation=vertical]:translate-y-[var(--active-tab-top)] data-[orientation=vertical]:border-y data-[orientation=vertical]:border-l";
const PANEL_SHELL_CLASS: &str = "grid min-h-32 w-full flex-1 grid-cols-1 border border-border-card bg-background";
const PANEL_CLASS: &str = "col-start-1 row-start-1 flex w-full items-center justify-center bg-background p-4 text-center text-sm text-foreground outline-none focus-visible:z-[1] focus-visible:outline-2 focus-visible:outline-solid focus-visible:-outline-offset-1 focus-visible:outline-foreground [&[hidden]]:hidden";

const ANIMATED_ROOT_CLASS: &str = "w-full max-w-xs";
const ANIMATED_LIST_CLASS: &str = "relative z-[1] -mb-px flex gap-1";
const ANIMATED_INDICATOR_CLASS: &str = "absolute top-0 left-0 -z-[1] h-full w-[var(--active-tab-width)] translate-x-[var(--active-tab-left)] border-x border-t border-border-card bg-background transition-[translate,width] duration-150 ease-in-out [&[hidden]]:hidden";
const ANIMATED_PANEL_SHELL_CLASS: &str = "relative grid min-h-32 w-full grid-cols-1 overflow-hidden border border-border-card bg-background";
const ANIMATED_PANEL_CLASS: &str = "col-start-1 row-start-1 flex w-full items-center justify-center p-4 text-center text-sm text-foreground outline-none focus-visible:z-[1] focus-visible:outline-2 focus-visible:outline-solid focus-visible:-outline-offset-1 focus-visible:outline-foreground [&[hidden]]:hidden [transition:opacity_175ms_ease,translate_350ms_cubic-bezier(0.22,1,0.36,1)] data-[starting-style]:opacity-0 data-[ending-style]:opacity-0 motion-safe:data-[starting-style]:data-[activation-direction=left]:translate-x-[-50%] motion-safe:data-[starting-style]:data-[activation-direction=right]:translate-x-[50%] motion-safe:data-[ending-style]:data-[activation-direction=left]:translate-x-[50%] motion-safe:data-[ending-style]:data-[activation-direction=right]:translate-x-[-50%]";

/// Tabs layout and keyboard navigation axis mapped to `Tabs::Orientation`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, StoryChoice)]
pub enum TabsOrientationChoice {
    #[default]
    Horizontal,
    Vertical,
}

impl TabsOrientationChoice {
    pub const fn to_orientation(self) -> Tabs::Orientation {
        match self {
            Self::Horizontal => Tabs::Orientation::Horizontal,
            Self::Vertical => Tabs::Orientation::Vertical,
        }
    }

    pub fn rsx_expr(self) -> String {
        format!("Tabs::Orientation::{}", self.rsx_variant())
    }
}

/// Returns both `Tabs` Storybooxus stories in catalog order.
pub fn stories() -> Vec<ErasedStory> {
    vec![tabs_story(), tabs_animated_panels_story()]
}

// ---------------------------------------------------------------------------
// 1. tabs (Default — Hero)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, StoryControls)]
pub struct TabsStoryState {
    #[story(control(
        label = "Orientation",
        library_value = TabsOrientationChoice::Horizontal,
        category = "Positioning"
    ))]
    pub orientation: TabsOrientationChoice,
    #[story(control(label = "Disabled", library_value = false, category = "State"))]
    pub disabled: bool,
    #[story(control(
        label = "Activate On Focus",
        library_value = false,
        category = "Behavior"
    ))]
    pub activate_on_focus: bool,
    #[story(control(label = "Loop Focus", library_value = true, category = "Behavior"))]
    pub loop_focus: bool,
    #[story(control(
        label = "Disable Account Tab",
        library_value = false,
        category = "State"
    ))]
    pub third_tab_disabled: bool,
    #[story(control(label = "Keep Mounted", library_value = false, category = "Behavior"))]
    pub keep_mounted: bool,
    /// Active tab value (State Inspector only).
    pub value: String,
    /// Number of tab switches observed (State Inspector only).
    pub change_count: usize,
}

impl Default for TabsStoryState {
    fn default() -> Self {
        Self {
            orientation: TabsOrientationChoice::Horizontal,
            disabled: false,
            activate_on_focus: false,
            loop_focus: true,
            third_tab_disabled: false,
            keep_mounted: false,
            value: String::from("overview"),
            change_count: 0,
        }
    }
}

pub fn tabs_story() -> ErasedStory {
    TypedStory::from_view(
        StoryEntryMeta {
            slug: "tabs",
            title: "Default",
            category: STORY_CATEGORY,
            description: "Tabbed interface with Overview, Projects, and Account panels, a sliding Tabs::Indicator supporting horizontal and vertical orientations, and roving keyboard navigation.",
            component_name: "Tabs",
            source_file: "ui/monoxus/site/src/stories/tabs_story.rs",
            source_line: line!(),
            substories: &[],
        },
        TabsStoryState::default(),
        story_rsx! {
            state: |state: &TabsStoryState, ctx|
            imports: [
                "use monoxus::Tabs;",
            ],
            stage_setup: {
                let ctx_val = ctx.clone();
            },
            rsx: {
                #[story(unwrap)]
                div {
                    class: STAGE_CLASS,
                    Tabs {
                        default_value: "overview",
                        #[story(
                            default_if = state.orientation == TabsOrientationChoice::Horizontal,
                            code = state.orientation.rsx_expr()
                        )]
                        orientation: state.orientation.to_orientation(),
                        #[story(default = false)]
                        disabled: state.disabled,
                        class: ROOT_CLASS,
                        #[story(stage)]
                        on_value_change: move |next_val: String| {
                            ctx_val.update_state(|s, log| {
                                let before = s.value.clone();
                                s.value = next_val.clone();
                                s.change_count += 1;
                                log.record_transition(0, "value_change", before, next_val, None);
                            });
                        },
                        Tabs::List {
                            #[story(default = false)]
                            activate_on_focus: state.activate_on_focus,
                            #[story(default = true)]
                            loop_focus: state.loop_focus,
                            class: LIST_CLASS,
                            Tabs::Tab {
                                value: "overview",
                                class: TAB_CLASS,
                                "Overview"
                            }
                            Tabs::Tab {
                                value: "projects",
                                class: TAB_CLASS,
                                "Projects"
                            }
                            Tabs::Tab {
                                value: "account",
                                #[story(default = false)]
                                disabled: state.third_tab_disabled,
                                class: TAB_CLASS,
                                "Account"
                            }
                            Tabs::Indicator {
                                class: INDICATOR_CLASS,
                            }
                        }
                        div {
                            class: PANEL_SHELL_CLASS,
                            Tabs::Panel {
                                value: "overview",
                                #[story(default = false)]
                                keep_mounted: state.keep_mounted,
                                class: PANEL_CLASS,
                                p { "Workspace stats and activity." }
                            }
                            Tabs::Panel {
                                value: "projects",
                                #[story(default = false)]
                                keep_mounted: state.keep_mounted,
                                class: PANEL_CLASS,
                                p { "Milestones and deadlines." }
                            }
                            Tabs::Panel {
                                value: "account",
                                #[story(default = false)]
                                keep_mounted: state.keep_mounted,
                                class: PANEL_CLASS,
                                p { "Profile and preferences." }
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
            (String::from("value"), s.value.clone()),
            (String::from("change_count"), s.change_count.to_string()),
        ]
    })
    .with_runtime_reset(|s| {
        s.value = String::from("overview");
        s.change_count = 0;
    })
    .erase()
}

// ---------------------------------------------------------------------------
// 2. tabs-animated-panels (Animated panels)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, StoryControls)]
pub struct TabsAnimatedPanelsStoryState {
    /// Active tab value (State Inspector only).
    pub value: String,
    /// Number of tab switches observed (State Inspector only).
    pub change_count: usize,
}

impl Default for TabsAnimatedPanelsStoryState {
    fn default() -> Self {
        Self {
            value: String::from("overview"),
            change_count: 0,
        }
    }
}

pub fn tabs_animated_panels_story() -> ErasedStory {
    TypedStory::from_view(
        StoryEntryMeta {
            slug: "tabs-animated-panels",
            title: "Animated panels",
            category: STORY_CATEGORY,
            description: "Direction-aware cross-sliding tab panels driven by data-starting-style, data-ending-style, and data-activation-direction alongside a sliding Tabs::Indicator.",
            component_name: "Tabs",
            source_file: "ui/monoxus/site/src/stories/tabs_story.rs",
            source_line: line!(),
            substories: &[],
        },
        TabsAnimatedPanelsStoryState::default(),
        story_rsx! {
            state: |_state: &TabsAnimatedPanelsStoryState, ctx|
            imports: [
                "use monoxus::Tabs;",
            ],
            stage_setup: {
                let ctx_val = ctx.clone();
            },
            rsx: {
                #[story(unwrap)]
                div {
                    class: STAGE_CLASS,
                    Tabs {
                        default_value: "overview",
                        class: ANIMATED_ROOT_CLASS,
                        #[story(stage)]
                        on_value_change: move |next_val: String| {
                            ctx_val.update_state(|s, log| {
                                let before = s.value.clone();
                                s.value = next_val.clone();
                                s.change_count += 1;
                                log.record_transition(0, "value_change", before, next_val, None);
                            });
                        },
                        Tabs::List {
                            class: ANIMATED_LIST_CLASS,
                            Tabs::Tab {
                                value: "overview",
                                class: TAB_CLASS,
                                "Overview"
                            }
                            Tabs::Tab {
                                value: "projects",
                                class: TAB_CLASS,
                                "Projects"
                            }
                            Tabs::Tab {
                                value: "account",
                                class: TAB_CLASS,
                                "Account"
                            }
                            Tabs::Indicator {
                                class: ANIMATED_INDICATOR_CLASS,
                            }
                        }
                        div {
                            class: ANIMATED_PANEL_SHELL_CLASS,
                            Tabs::Panel {
                                value: "overview",
                                class: ANIMATED_PANEL_CLASS,
                                p { "Workspace stats and activity." }
                            }
                            Tabs::Panel {
                                value: "projects",
                                class: ANIMATED_PANEL_CLASS,
                                p { "Milestones and deadlines." }
                            }
                            Tabs::Panel {
                                value: "account",
                                class: ANIMATED_PANEL_CLASS,
                                p { "Profile and preferences." }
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
            (String::from("value"), s.value.clone()),
            (String::from("change_count"), s.change_count.to_string()),
        ]
    })
    .with_runtime_reset(|s| {
        s.value = String::from("overview");
        s.change_count = 0;
    })
    .erase()
}
