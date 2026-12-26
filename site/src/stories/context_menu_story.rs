use dioxus::prelude::*;
use iconoxus::lucide::ChevronRight;
use monoxus::ContextMenu;
use storybooxus::storycore::{StoryControls, StoryEntryMeta};
use storybooxus::{ErasedStory, TypedStory, story_rsx};

use crate::stories::shared::{AlignChoice, STORY_CATEGORY, SideChoice};
use crate::stories::{STAGE_CLASS, story_presentation};

const TRIGGER_CLASS: &str = "flex aspect-[5/3] w-full max-w-64 items-center justify-center rounded-card-sm border border-border-card bg-background text-sm text-foreground select-none transition-colors data-[popup-open]:bg-muted/40 data-[disabled]:pointer-events-none data-[disabled]:opacity-50";
const POSITIONER_CLASS: &str = "z-50 outline-none";
const POPUP_CLASS: &str = "relative min-w-[10rem] origin-[var(--transform-origin)] rounded-card-sm border border-border-card bg-background p-1 text-foreground shadow-popover outline-none transition-[scale,opacity] duration-100 ease-out data-[starting-style]:scale-[0.98] data-[starting-style]:opacity-0 data-[ending-style]:scale-[0.98] data-[ending-style]:opacity-0";
const ITEM_CLASS: &str = "flex cursor-default items-center rounded-button px-3 py-1.5 text-sm leading-4 outline-none select-none data-[highlighted]:bg-muted data-[highlighted]:text-foreground data-[disabled]:pointer-events-none data-[disabled]:opacity-50";
const SUBMENU_TRIGGER_CLASS: &str = "flex cursor-default items-center justify-between gap-4 rounded-button px-3 py-1.5 text-sm leading-4 outline-none select-none data-[popup-open]:bg-muted/60 data-[highlighted]:bg-muted data-[highlighted]:text-foreground data-[disabled]:pointer-events-none data-[disabled]:opacity-50";
const SEPARATOR_CLASS: &str = "mx-1 my-1 h-px bg-border-card";

fn format_opt_inspector(v: &str) -> String {
    if v.is_empty() {
        String::from("none")
    } else {
        v.to_string()
    }
}

// ---------------------------------------------------------------------------
// 1. context-menu (Default — Hero)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, StoryControls)]
pub struct ContextMenuStoryState {
    #[story(control(label = "Modal", library_value = true, category = "Behavior"))]
    pub modal: bool,
    #[story(control(label = "Loop Focus", library_value = true, category = "Behavior"))]
    pub loop_focus: bool,
    #[story(control(
        label = "Highlight On Hover",
        library_value = true,
        category = "Behavior"
    ))]
    pub highlight_item_on_hover: bool,
    #[story(control(label = "Disabled", library_value = false, category = "State"))]
    pub disabled: bool,
    #[story(control(
        label = "Side",
        library_value = SideChoice::Bottom,
        category = "Positioning"
    ))]
    pub side: SideChoice,
    #[story(control(
        label = "Align",
        library_value = AlignChoice::Start,
        category = "Positioning"
    ))]
    pub align: AlignChoice,
    #[story(control(
        label = "Side Offset",
        min = 0.0,
        max = 32.0,
        step = 1.0,
        library_value = 0.0,
        category = "Positioning"
    ))]
    pub side_offset: f32,
    #[story(control(
        label = "Align Offset",
        min = -32.0,
        max = 32.0,
        step = 1.0,
        library_value = 0.0,
        category = "Positioning"
    ))]
    pub align_offset: f32,
    #[story(control(label = "Close On Click", library_value = true, category = "Behavior"))]
    pub close_on_click: bool,
    /// Live mirror of the uncontrolled ContextMenu open state (State Inspector only).
    pub live_open: bool,
    /// Last activated item label (State Inspector only).
    pub last_action: String,
    /// Currently highlighted item ID (State Inspector only).
    pub highlighted_item: String,
}

impl Default for ContextMenuStoryState {
    fn default() -> Self {
        Self {
            modal: true,
            loop_focus: true,
            highlight_item_on_hover: true,
            disabled: false,
            side: SideChoice::Bottom,
            align: AlignChoice::Start,
            side_offset: 0.0,
            align_offset: 0.0,
            close_on_click: true,
            live_open: false,
            last_action: String::new(),
            highlighted_item: String::new(),
        }
    }
}

pub fn context_menu_story() -> ErasedStory {
    TypedStory::from_view(
        StoryEntryMeta {
            slug: "context-menu",
            title: "Default",
            category: STORY_CATEGORY,
            description: "Right-click or long-press song actions context menu with virtual pointer positioning, roving focus, separators, and configurable dismissal controls.",
            component_name: "Context Menu",
            source_file: "ui/monoxus/site/src/stories/context_menu_story.rs",
            source_line: line!(),
            substories: &[],
        },
        ContextMenuStoryState::default(),
        story_rsx! {
            state: |state: &ContextMenuStoryState, ctx|
            imports: [
                "use monoxus::ContextMenu;",
            ],
            stage_setup: {
                let ctx_open = ctx.clone();
                let ctx_hl = ctx.clone();
                let ctx_lib = ctx.clone();
                let ctx_pl = ctx.clone();
                let ctx_next = ctx.clone();
                let ctx_last = ctx.clone();
                let ctx_fav = ctx.clone();
                let ctx_share = ctx.clone();
            },
            rsx: {
                #[story(unwrap)]
                div {
                    class: STAGE_CLASS,
                    ContextMenu {
                        #[story(default = true)]
                        modal: state.modal,
                        #[story(default = true)]
                        loop_focus: state.loop_focus,
                        #[story(default = true)]
                        highlight_item_on_hover: state.highlight_item_on_hover,
                        #[story(default = false)]
                        disabled: state.disabled,
                        #[story(stage)]
                        on_open_change: move |next_open: bool| {
                            ctx_open.update_state(|s, log| {
                                let before = s.live_open.to_string();
                                s.live_open = next_open;
                                if !next_open {
                                    s.highlighted_item.clear();
                                }
                                log.record_transition(
                                    0,
                                    "open_change",
                                    before,
                                    next_open.to_string(),
                                    None,
                                );
                            });
                        },
                        #[story(stage)]
                        on_item_highlighted: move |item_id: Option<String>| {
                            ctx_hl.update_state(|s, log| {
                                let before = format_opt_inspector(&s.highlighted_item);
                                s.highlighted_item = item_id.unwrap_or_default();
                                log.record_transition(
                                    0,
                                    "highlight",
                                    before,
                                    format_opt_inspector(&s.highlighted_item),
                                    None,
                                );
                            });
                        },
                        ContextMenu::Trigger {
                            class: TRIGGER_CLASS,
                            "Right click here"
                        }
                        ContextMenu::Portal {
                            ContextMenu::Backdrop {}
                            ContextMenu::Positioner {
                                #[story(
                                    default_if = state.side == SideChoice::Bottom,
                                    code = state.side.rsx_expr("ContextMenu::Side")
                                )]
                                side: state.side.to_placement_side(),
                                #[story(
                                    default_if = state.align == AlignChoice::Start,
                                    code = state.align.rsx_expr("ContextMenu::Align")
                                )]
                                align: state.align.to_placement_align(),
                                #[story(default = 0.0_f32)]
                                side_offset: state.side_offset,
                                #[story(default = 0.0_f32)]
                                align_offset: state.align_offset,
                                class: POSITIONER_CLASS,
                                ContextMenu::Popup {
                                    class: POPUP_CLASS,
                                    ContextMenu::Item {
                                        #[story(default = true)]
                                        close_on_click: state.close_on_click,
                                        #[story(stage)]
                                        on_select: move |_| {
                                            ctx_lib.update_state(|s, log| {
                                                let before = format_opt_inspector(&s.last_action);
                                                s.last_action = String::from("Add to Library");
                                                log.record_transition(0, "select", before, s.last_action.clone(), None);
                                            });
                                        },
                                        class: ITEM_CLASS,
                                        "Add to Library"
                                    }
                                    ContextMenu::Item {
                                        #[story(default = true)]
                                        close_on_click: state.close_on_click,
                                        #[story(stage)]
                                        on_select: move |_| {
                                            ctx_pl.update_state(|s, log| {
                                                let before = format_opt_inspector(&s.last_action);
                                                s.last_action = String::from("Add to Playlist");
                                                log.record_transition(0, "select", before, s.last_action.clone(), None);
                                            });
                                        },
                                        class: ITEM_CLASS,
                                        "Add to Playlist"
                                    }
                                    ContextMenu::Separator { class: SEPARATOR_CLASS }
                                    ContextMenu::Item {
                                        #[story(default = true)]
                                        close_on_click: state.close_on_click,
                                        #[story(stage)]
                                        on_select: move |_| {
                                            ctx_next.update_state(|s, log| {
                                                let before = format_opt_inspector(&s.last_action);
                                                s.last_action = String::from("Play Next");
                                                log.record_transition(0, "select", before, s.last_action.clone(), None);
                                            });
                                        },
                                        class: ITEM_CLASS,
                                        "Play Next"
                                    }
                                    ContextMenu::Item {
                                        #[story(default = true)]
                                        close_on_click: state.close_on_click,
                                        #[story(stage)]
                                        on_select: move |_| {
                                            ctx_last.update_state(|s, log| {
                                                let before = format_opt_inspector(&s.last_action);
                                                s.last_action = String::from("Play Last");
                                                log.record_transition(0, "select", before, s.last_action.clone(), None);
                                            });
                                        },
                                        class: ITEM_CLASS,
                                        "Play Last"
                                    }
                                    ContextMenu::Separator { class: SEPARATOR_CLASS }
                                    ContextMenu::Item {
                                        #[story(default = true)]
                                        close_on_click: state.close_on_click,
                                        #[story(stage)]
                                        on_select: move |_| {
                                            ctx_fav.update_state(|s, log| {
                                                let before = format_opt_inspector(&s.last_action);
                                                s.last_action = String::from("Favorite");
                                                log.record_transition(0, "select", before, s.last_action.clone(), None);
                                            });
                                        },
                                        class: ITEM_CLASS,
                                        "Favorite"
                                    }
                                    ContextMenu::Item {
                                        #[story(default = true)]
                                        close_on_click: state.close_on_click,
                                        #[story(stage)]
                                        on_select: move |_| {
                                            ctx_share.update_state(|s, log| {
                                                let before = format_opt_inspector(&s.last_action);
                                                s.last_action = String::from("Share");
                                                log.record_transition(0, "select", before, s.last_action.clone(), None);
                                            });
                                        },
                                        class: ITEM_CLASS,
                                        "Share"
                                    }
                                }
                            }
                        }
                    }
                }
            }
        },
    )
    .with_default_presentation(story_presentation())
    .with_runtime_reset(|s| {
        s.live_open = false;
        s.last_action = String::new();
        s.highlighted_item = String::new();
    })
    .with_state_inspector(|s| {
        vec![
            (String::from("open"), s.live_open.to_string()),
            (String::from("last_action"), format_opt_inspector(&s.last_action)),
            (
                String::from("highlighted_item"),
                format_opt_inspector(&s.highlighted_item),
            ),
        ]
    })
    .erase()
}

// ---------------------------------------------------------------------------
// 2. context-menu-submenu (Nested menu)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, StoryControls)]
pub struct ContextMenuSubmenuStoryState {
    #[story(control(label = "Submenu Hover", library_value = true, category = "Behavior"))]
    pub open_on_hover: bool,
    #[story(control(
        label = "Delay (ms)",
        min = 0.0,
        max = 1000.0,
        step = 50.0,
        library_value = 100_u64,
        category = "Behavior"
    ))]
    pub delay: u64,
    #[story(control(
        label = "Close Delay (ms)",
        min = 0.0,
        max = 1000.0,
        step = 50.0,
        library_value = 0_u64,
        category = "Behavior"
    ))]
    pub close_delay: u64,
    /// Live mirror of root ContextMenu open state (State Inspector only).
    pub live_open: bool,
    /// Live mirror of nested Submenu open state (State Inspector only).
    pub live_submenu_open: bool,
    /// Last activated item label (State Inspector only).
    pub last_action: String,
}

impl Default for ContextMenuSubmenuStoryState {
    fn default() -> Self {
        Self {
            open_on_hover: true,
            delay: 100,
            close_delay: 0,
            live_open: false,
            live_submenu_open: false,
            last_action: String::new(),
        }
    }
}

pub fn context_menu_submenu_story() -> ErasedStory {
    TypedStory::from_view(
        StoryEntryMeta {
            slug: "context-menu-submenu",
            title: "Nested menu",
            category: STORY_CATEGORY,
            description: "Nested submenu inside a context menu composed with `ContextMenu::SubmenuRoot`, `ContextMenu::SubmenuTrigger`, and nested `ContextMenu::Portal`/`ContextMenu::Positioner`/`ContextMenu::Popup`.",
            component_name: "Context Menu",
            source_file: "ui/monoxus/site/src/stories/context_menu_story.rs",
            source_line: line!(),
            substories: &[],
        },
        ContextMenuSubmenuStoryState::default(),
        story_rsx! {
            state: |state: &ContextMenuSubmenuStoryState, ctx|
            imports: [
                "use iconoxus::lucide::ChevronRight;",
                "use monoxus::ContextMenu;",
            ],
            stage_setup: {
                let ctx_open = ctx.clone();
                let ctx_sub = ctx.clone();
                let ctx_lib = ctx.clone();
                let ctx_get_up = ctx.clone();
                let ctx_inside_out = ctx.clone();
                let ctx_night_beats = ctx.clone();
                let ctx_new_pl = ctx.clone();
                let ctx_next = ctx.clone();
                let ctx_last = ctx.clone();
                let ctx_fav = ctx.clone();
                let ctx_share = ctx.clone();
            },
            rsx: {
                #[story(unwrap)]
                div {
                    class: STAGE_CLASS,
                    ContextMenu {
                        #[story(stage)]
                        on_open_change: move |next_open: bool| {
                            ctx_open.update_state(|s, log| {
                                let before = s.live_open.to_string();
                                s.live_open = next_open;
                                log.record_transition(0, "open_change", before, next_open.to_string(), None);
                            });
                        },
                        ContextMenu::Trigger {
                            class: TRIGGER_CLASS,
                            "Right click here"
                        }
                        ContextMenu::Portal {
                            ContextMenu::Positioner {
                                class: POSITIONER_CLASS,
                                ContextMenu::Popup {
                                    class: POPUP_CLASS,
                                    ContextMenu::Item {
                                        #[story(stage)]
                                        on_select: move |_| {
                                            ctx_lib.update_state(|s, log| {
                                                let before = format_opt_inspector(&s.last_action);
                                                s.last_action = String::from("Add to Library");
                                                log.record_transition(0, "select", before, s.last_action.clone(), None);
                                            });
                                        },
                                        class: ITEM_CLASS,
                                        "Add to Library"
                                    }
                                    ContextMenu::SubmenuRoot {
                                        #[story(stage)]
                                        on_open_change: move |next_open: bool| {
                                            ctx_sub.update_state(|s, log| {
                                                let before = s.live_submenu_open.to_string();
                                                s.live_submenu_open = next_open;
                                                log.record_transition(0, "submenu_open", before, next_open.to_string(), None);
                                            });
                                        },
                                        ContextMenu::SubmenuTrigger {
                                            #[story(default = true)]
                                            open_on_hover: state.open_on_hover,
                                            #[story(default = 100)]
                                            delay: state.delay,
                                            #[story(default = 0)]
                                            close_delay: state.close_delay,
                                            class: SUBMENU_TRIGGER_CLASS,
                                            "Add to Playlist"
                                            ChevronRight { class: "size-4", "aria-hidden": "true" }
                                        }
                                        ContextMenu::Portal {
                                            ContextMenu::Positioner {
                                                align_offset: -4.0,
                                                side_offset: -4.0,
                                                class: POSITIONER_CLASS,
                                                ContextMenu::Popup {
                                                    class: POPUP_CLASS,
                                                    ContextMenu::Item {
                                                        #[story(stage)]
                                                        on_select: move |_| {
                                                            ctx_get_up.update_state(|s, log| {
                                                                let before = format_opt_inspector(&s.last_action);
                                                                s.last_action = String::from("Get Up!");
                                                                log.record_transition(0, "select", before, s.last_action.clone(), None);
                                                            });
                                                        },
                                                        class: ITEM_CLASS,
                                                        "Get Up!"
                                                    }
                                                    ContextMenu::Item {
                                                        #[story(stage)]
                                                        on_select: move |_| {
                                                            ctx_inside_out.update_state(|s, log| {
                                                                let before = format_opt_inspector(&s.last_action);
                                                                s.last_action = String::from("Inside Out");
                                                                log.record_transition(0, "select", before, s.last_action.clone(), None);
                                                            });
                                                        },
                                                        class: ITEM_CLASS,
                                                        "Inside Out"
                                                    }
                                                    ContextMenu::Item {
                                                        #[story(stage)]
                                                        on_select: move |_| {
                                                            ctx_night_beats.update_state(|s, log| {
                                                                let before = format_opt_inspector(&s.last_action);
                                                                s.last_action = String::from("Night Beats");
                                                                log.record_transition(0, "select", before, s.last_action.clone(), None);
                                                            });
                                                        },
                                                        class: ITEM_CLASS,
                                                        "Night Beats"
                                                    }
                                                    ContextMenu::Separator { class: SEPARATOR_CLASS }
                                                    ContextMenu::Item {
                                                        #[story(stage)]
                                                        on_select: move |_| {
                                                            ctx_new_pl.update_state(|s, log| {
                                                                let before = format_opt_inspector(&s.last_action);
                                                                s.last_action = String::from("New playlist…");
                                                                log.record_transition(0, "select", before, s.last_action.clone(), None);
                                                            });
                                                        },
                                                        class: ITEM_CLASS,
                                                        "New playlist…"
                                                    }
                                                }
                                            }
                                        }
                                    }
                                    ContextMenu::Separator { class: SEPARATOR_CLASS }
                                    ContextMenu::Item {
                                        #[story(stage)]
                                        on_select: move |_| {
                                            ctx_next.update_state(|s, log| {
                                                let before = format_opt_inspector(&s.last_action);
                                                s.last_action = String::from("Play Next");
                                                log.record_transition(0, "select", before, s.last_action.clone(), None);
                                            });
                                        },
                                        class: ITEM_CLASS,
                                        "Play Next"
                                    }
                                    ContextMenu::Item {
                                        #[story(stage)]
                                        on_select: move |_| {
                                            ctx_last.update_state(|s, log| {
                                                let before = format_opt_inspector(&s.last_action);
                                                s.last_action = String::from("Play Last");
                                                log.record_transition(0, "select", before, s.last_action.clone(), None);
                                            });
                                        },
                                        class: ITEM_CLASS,
                                        "Play Last"
                                    }
                                    ContextMenu::Separator { class: SEPARATOR_CLASS }
                                    ContextMenu::Item {
                                        #[story(stage)]
                                        on_select: move |_| {
                                            ctx_fav.update_state(|s, log| {
                                                let before = format_opt_inspector(&s.last_action);
                                                s.last_action = String::from("Favorite");
                                                log.record_transition(0, "select", before, s.last_action.clone(), None);
                                            });
                                        },
                                        class: ITEM_CLASS,
                                        "Favorite"
                                    }
                                    ContextMenu::Item {
                                        #[story(stage)]
                                        on_select: move |_| {
                                            ctx_share.update_state(|s, log| {
                                                let before = format_opt_inspector(&s.last_action);
                                                s.last_action = String::from("Share");
                                                log.record_transition(0, "select", before, s.last_action.clone(), None);
                                            });
                                        },
                                        class: ITEM_CLASS,
                                        "Share"
                                    }
                                }
                            }
                        }
                    }
                }
            }
        },
    )
    .with_default_presentation(story_presentation())
    .with_runtime_reset(|s| {
        s.live_open = false;
        s.live_submenu_open = false;
        s.last_action = String::new();
    })
    .with_state_inspector(|s| {
        vec![
            (String::from("open"), s.live_open.to_string()),
            (String::from("submenu_open"), s.live_submenu_open.to_string()),
            (String::from("last_action"), format_opt_inspector(&s.last_action)),
        ]
    })
    .erase()
}

/// Returns both official Base UI `ContextMenu` Storybooxus stories in `page.mdx` order.
pub fn stories() -> Vec<ErasedStory> {
    vec![context_menu_story(), context_menu_submenu_story()]
}
