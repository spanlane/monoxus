use dioxus::prelude::*;
use iconoxus::lucide::{Check, ChevronsUpDown};
use monoxus::{Select, Toggle, ToggleGroup, Toolbar};
use storybooxus::storycore::{StoryChoice, StoryControls, StoryEntryMeta};
use storybooxus::{ErasedStory, TypedStory, story_rsx};

use super::shared::STORY_CATEGORY;
use super::{STAGE_CLASS, story_presentation};

const TOOLBAR_CLASS: &str = "flex w-full max-w-[37.5rem] items-center gap-0.5 rounded-card-sm border border-border-card bg-background p-1 text-foreground shadow-mini data-[orientation=vertical]:w-fit data-[orientation=vertical]:flex-col data-[orientation=vertical]:items-stretch data-[disabled]:opacity-60";
const GROUP_CLASS: &str = "flex items-center gap-0.5";
const TOGGLE_ITEM_CLASS: &str = "inline-flex h-8 min-w-8 items-center justify-center gap-2 rounded-button border-0 bg-transparent px-3 text-sm leading-none font-normal whitespace-nowrap text-foreground select-none transition-colors hover:bg-muted data-[state=on]:bg-dark data-[state=on]:text-background data-[state=on]:hover:bg-dark/90 data-[pressed]:bg-dark data-[pressed]:text-background data-[disabled]:pointer-events-none data-[disabled]:opacity-50 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-foreground focus-visible:ring-offset-1 focus-visible:ring-offset-background";
const BUTTON_CLASS: &str = "inline-flex h-8 min-w-8 items-center justify-center gap-2 rounded-button border-0 bg-transparent px-2 text-sm leading-none font-normal whitespace-nowrap text-foreground select-none transition-colors hover:bg-muted active:bg-muted/80 data-[pressed]:bg-muted data-[disabled]:opacity-50 data-[disabled]:data-[focusable]:cursor-not-allowed focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-foreground focus-visible:ring-offset-1 focus-visible:ring-offset-background";
const SEPARATOR_CLASS: &str = "m-1 h-4 w-px shrink-0 bg-border-card data-[orientation=horizontal]:h-px data-[orientation=horizontal]:w-full";
const SELECT_TRIGGER_CLASS: &str = "inline-flex h-8 min-w-32 cursor-default items-center justify-between gap-2 rounded-button border-0 bg-transparent px-2.5 text-sm leading-none font-normal whitespace-nowrap text-foreground select-none transition-colors hover:bg-muted data-[pressed]:bg-muted data-[disabled]:opacity-50 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-foreground focus-visible:ring-offset-1 focus-visible:ring-offset-background";
const SELECT_POSITIONER_CLASS: &str = "z-50 outline-none";
const SELECT_POPUP_CLASS: &str = "group max-h-[var(--available-height)] min-w-[var(--anchor-width)] origin-[var(--transform-origin)] overflow-hidden rounded-card-sm border border-border-card bg-background bg-clip-padding text-foreground shadow-popover outline-none transition-[scale,opacity] duration-100 ease-out data-[starting-style]:scale-[0.98] data-[starting-style]:opacity-0 data-[ending-style]:scale-[0.98] data-[ending-style]:opacity-0";
const SELECT_LIST_CLASS: &str = "relative max-h-[var(--available-height)] overflow-y-auto p-1";
const SELECT_ITEM_CLASS: &str = "grid cursor-default grid-cols-[1rem_1fr] items-center gap-2 rounded-button py-1.5 pr-4 pl-2.5 text-sm text-foreground outline-none select-none data-[highlighted]:bg-muted data-[highlighted]:text-foreground data-[disabled]:pointer-events-none data-[disabled]:opacity-50";
const LINK_CLASS: &str = "mr-2 ml-auto flex-none self-center rounded-button px-1.5 py-1 text-sm text-muted-foreground no-underline transition-colors hover:text-foreground focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-foreground focus-visible:ring-offset-1 focus-visible:ring-offset-background";

fn format_opt_inspector(v: &str) -> String {
    if v.is_empty() {
        String::from("none")
    } else {
        v.to_string()
    }
}

/// Toolbar layout and roving-focus orientation mapped to `Toolbar::Orientation`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, StoryChoice)]
pub enum ToolbarOrientationChoice {
    #[default]
    Horizontal,
    Vertical,
}

impl ToolbarOrientationChoice {
    pub const fn to_orientation(self) -> Toolbar::Orientation {
        match self {
            Self::Horizontal => Toolbar::Orientation::Horizontal,
            Self::Vertical => Toolbar::Orientation::Vertical,
        }
    }

    pub fn rsx_expr(self) -> String {
        format!("Toolbar::Orientation::{}", self.rsx_variant())
    }
}

/// Returns the `Toolbar` Storybooxus story.
pub fn stories() -> Vec<ErasedStory> {
    vec![toolbar_story()]
}

// ---------------------------------------------------------------------------
// 1. toolbar (Default — Hero)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, StoryControls)]
pub struct ToolbarStoryState {
    #[story(control(
        label = "Orientation",
        library_value = ToolbarOrientationChoice::Horizontal,
        category = "Behavior"
    ))]
    pub orientation: ToolbarOrientationChoice,
    #[story(control(label = "Loop Focus", library_value = true, category = "Behavior"))]
    pub loop_focus: bool,
    #[story(control(label = "Disabled", library_value = false, category = "State"))]
    pub disabled: bool,
    #[story(control(
        label = "Disable Currency Button",
        library_value = false,
        category = "State"
    ))]
    pub button_disabled: bool,
    #[story(control(
        label = "Focusable When Disabled",
        library_value = true,
        category = "Behavior"
    ))]
    pub focusable_when_disabled: bool,
    #[story(control(
        label = "Disable Format Group",
        library_value = false,
        category = "State"
    ))]
    pub group_disabled: bool,
    /// Active alignment toggle value (State Inspector only).
    pub alignment: String,
    /// Active font selection value (State Inspector only).
    pub font: String,
    /// Last toolbar action invoked (State Inspector only).
    pub last_action: String,
}

impl Default for ToolbarStoryState {
    fn default() -> Self {
        Self {
            orientation: ToolbarOrientationChoice::Horizontal,
            loop_focus: true,
            disabled: false,
            button_disabled: false,
            focusable_when_disabled: true,
            group_disabled: false,
            alignment: String::new(),
            font: String::from("Helvetica"),
            last_action: String::new(),
        }
    }
}

pub fn toolbar_story() -> ErasedStory {
    TypedStory::from_view(
        StoryEntryMeta {
            slug: "toolbar",
            title: "Default",
            category: STORY_CATEGORY,
            description: "Formatting toolbar combining ToggleGroup alignment toggles, Toolbar::Group numeric buttons, a Toolbar::Button-composed Select font picker, and a Toolbar::Link under a single roving tab stop.",
            component_name: "Toolbar",
            source_file: "ui/monoxus/site/src/stories/toolbar_story.rs",
            source_line: line!(),
            substories: &[],
        },
        ToolbarStoryState::default(),
        story_rsx! {
            state: |state: &ToolbarStoryState, ctx|
            imports: [
                "use iconoxus::lucide::{Check, ChevronsUpDown};",
                "use monoxus::{Select, Toggle, ToggleGroup, Toolbar};",
            ],
            stage_setup: {
                let font_items = vec![
                    Select::ItemData::new("Helvetica", "Helvetica", false),
                    Select::ItemData::new("Arial", "Arial", false),
                ];
                let ctx_align = ctx.clone();
                let ctx_curr = ctx.clone();
                let ctx_pct = ctx.clone();
                let ctx_font = ctx.clone();
                let ctx_link = ctx.clone();
            },
            rsx: {
                #[story(unwrap)]
                div {
                    class: STAGE_CLASS,
                    Toolbar {
                        #[story(
                            default_if = state.orientation == ToolbarOrientationChoice::Horizontal,
                            code = state.orientation.rsx_expr()
                        )]
                        orientation: state.orientation.to_orientation(),
                        #[story(default = true)]
                        loop_focus: state.loop_focus,
                        #[story(default = false)]
                        disabled: state.disabled,
                        class: TOOLBAR_CLASS,
                        ToggleGroup {
                            "aria-label": "Alignment",
                            class: GROUP_CLASS,
                            #[story(stage)]
                            on_value_change: move |next_val: String| {
                                ctx_align.update_state(|s, log| {
                                    let before = format_opt_inspector(&s.alignment);
                                    s.alignment = next_val.clone();
                                    log.record_transition(
                                        0,
                                        "alignment",
                                        before,
                                        format_opt_inspector(&next_val),
                                        None,
                                    );
                                });
                            },
                            Toggle {
                                value: "align-left",
                                "aria-label": "Align left",
                                class: TOGGLE_ITEM_CLASS,
                                "Align Left"
                            }
                            Toggle {
                                value: "align-right",
                                "aria-label": "Align right",
                                class: TOGGLE_ITEM_CLASS,
                                "Align Right"
                            }
                        }
                        Toolbar::Separator {
                            class: SEPARATOR_CLASS,
                        }
                        Toolbar::Group {
                            #[story(default = false)]
                            disabled: state.group_disabled,
                            "aria-label": "Numerical format",
                            class: GROUP_CLASS,
                            Toolbar::Button {
                                #[story(default = false)]
                                disabled: state.button_disabled,
                                #[story(default = true)]
                                focusable_when_disabled: state.focusable_when_disabled,
                                "aria-label": "Format as currency",
                                class: BUTTON_CLASS,
                                #[story(stage)]
                                on_click: move |_| {
                                    ctx_curr.update_state(|s, log| {
                                        let before = format_opt_inspector(&s.last_action);
                                        s.last_action = String::from("currency");
                                        log.record_transition(0, "action", before, s.last_action.clone(), None);
                                    });
                                },
                                "$"
                            }
                            Toolbar::Button {
                                "aria-label": "Format as percent",
                                class: BUTTON_CLASS,
                                #[story(stage)]
                                on_click: move |_| {
                                    ctx_pct.update_state(|s, log| {
                                        let before = format_opt_inspector(&s.last_action);
                                        s.last_action = String::from("percent");
                                        log.record_transition(0, "action", before, s.last_action.clone(), None);
                                    });
                                },
                                "%"
                            }
                        }
                        Toolbar::Separator {
                            class: SEPARATOR_CLASS,
                        }
                        Select {
                            default_value: "Helvetica",
                            #[story(stage)]
                            items: font_items,
                            #[story(stage)]
                            on_value_change: move |next: Option<String>| {
                                let next_font = next.unwrap_or_default();
                                ctx_font.update_state(|s, log| {
                                    let before = format_opt_inspector(&s.font);
                                    s.font = next_font.clone();
                                    log.record_transition(
                                        0,
                                        "font",
                                        before,
                                        format_opt_inspector(&next_font),
                                        None,
                                    );
                                });
                            },
                            Toolbar::Button {
                                #[story(code = "move |tb_attrs: Vec<Attribute>| rsx! { Select::Trigger { attributes: tb_attrs, Select::Value {} Select::Icon { ChevronsUpDown { size: 14 } } } }")]
                                child: move |tb_attrs: Vec<Attribute>| rsx! {
                                    Select::Trigger {
                                        class: SELECT_TRIGGER_CLASS,
                                        attributes: tb_attrs,
                                        Select::Value {}
                                        Select::Icon {
                                            class: "flex text-muted-foreground",
                                            ChevronsUpDown { size: 14 }
                                        }
                                    }
                                },
                            }
                            Select::Portal {
                                Select::Positioner {
                                    side_offset: 4.0,
                                    class: SELECT_POSITIONER_CLASS,
                                    Select::Popup {
                                        class: SELECT_POPUP_CLASS,
                                        Select::List {
                                            class: SELECT_LIST_CLASS,
                                            Select::Item {
                                                value: "Helvetica",
                                                class: SELECT_ITEM_CLASS,
                                                Select::ItemIndicator {
                                                    class: "col-start-1 flex items-center justify-center",
                                                    Check { size: 14 }
                                                }
                                                Select::ItemText {
                                                    class: "col-start-2",
                                                    "Helvetica"
                                                }
                                            }
                                            Select::Item {
                                                value: "Arial",
                                                class: SELECT_ITEM_CLASS,
                                                Select::ItemIndicator {
                                                    class: "col-start-1 flex items-center justify-center",
                                                    Check { size: 14 }
                                                }
                                                Select::ItemText {
                                                    class: "col-start-2",
                                                    "Arial"
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                        Toolbar::Separator {
                            class: SEPARATOR_CLASS,
                        }
                        Toolbar::Link {
                            href: "#",
                            class: LINK_CLASS,
                            #[story(stage)]
                            on_click: move |evt: MouseEvent| {
                                evt.prevent_default();
                                ctx_link.update_state(|s, log| {
                                    let before = format_opt_inspector(&s.last_action);
                                    s.last_action = String::from("history");
                                    log.record_transition(0, "link", before, s.last_action.clone(), None);
                                });
                            },
                            "Edited 51m ago"
                        }
                    }
                }
            }
        },
    )
    .with_default_presentation(story_presentation())
    .with_state_inspector(|s| {
        vec![
            (String::from("alignment"), format_opt_inspector(&s.alignment)),
            (String::from("font"), format_opt_inspector(&s.font)),
            (
                String::from("last_action"),
                format_opt_inspector(&s.last_action),
            ),
        ]
    })
    .with_runtime_reset(|s| {
        s.alignment.clear();
        s.font = String::from("Helvetica");
        s.last_action.clear();
    })
    .erase()
}
