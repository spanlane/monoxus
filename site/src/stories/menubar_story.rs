use dioxus::prelude::*;
use iconoxus::lucide::ChevronRight;
use monoxus::{Menu, Menubar};
use storybooxus::storycore::{StoryChoice, StoryControls, StoryEntryMeta};
use storybooxus::{ErasedStory, TypedStory, story_rsx};

use crate::stories::shared::STORY_CATEGORY;
use crate::stories::{STAGE_CLASS, story_presentation};

const MENUBAR_CLASS: &str = "inline-flex items-center rounded-card-sm border border-border-card bg-background p-0.5 text-foreground shadow-mini data-[orientation=vertical]:flex-col data-[orientation=vertical]:items-stretch data-[disabled]:opacity-50";
const TRIGGER_CLASS: &str = "inline-flex h-8 items-center justify-center rounded-button border-0 bg-transparent px-3 text-sm font-normal text-foreground select-none transition-colors hover:bg-muted data-[pressed]:bg-muted data-[popup-open]:bg-muted data-[disabled]:pointer-events-none data-[disabled]:text-muted-foreground data-[disabled]:opacity-50 focus-visible:relative focus-visible:bg-muted focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-foreground focus-visible:ring-offset-1 focus-visible:ring-offset-background";
const POSITIONER_CLASS: &str = "z-50 outline-none";
const POPUP_CLASS: &str = "relative min-w-[10rem] origin-[var(--transform-origin)] rounded-card-sm border border-border-card bg-background p-1 text-foreground shadow-popover outline-none transition-[scale,opacity] duration-100 ease-out data-[starting-style]:scale-[0.98] data-[starting-style]:opacity-0 data-[ending-style]:scale-[0.98] data-[ending-style]:opacity-0 data-[instant]:transition-none";
const ITEM_CLASS: &str = "flex cursor-default items-center justify-between gap-4 rounded-button px-3 py-1.5 text-sm leading-4 font-normal outline-none select-none data-[highlighted]:bg-muted data-[highlighted]:text-foreground data-[disabled]:pointer-events-none data-[disabled]:opacity-50";
const SUBMENU_TRIGGER_CLASS: &str = "flex cursor-default items-center justify-between gap-4 rounded-button py-1.5 pr-2 pl-3 text-sm leading-4 font-normal outline-none select-none data-[popup-open]:bg-muted/60 data-[highlighted]:bg-muted data-[highlighted]:text-foreground data-[disabled]:pointer-events-none data-[disabled]:opacity-50";
const SEPARATOR_CLASS: &str = "mx-1 my-1 h-px bg-border-card";

fn format_opt_inspector(v: &str) -> String {
    if v.is_empty() {
        String::from("none")
    } else {
        v.to_string()
    }
}

/// Menubar layout and roving-focus orientation choice mapped to `Menubar::Orientation`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, StoryChoice)]
pub enum OrientationChoice {
    #[default]
    Horizontal,
    Vertical,
}

impl OrientationChoice {
    pub const fn to_orientation(self) -> Menubar::Orientation {
        match self {
            Self::Horizontal => Menubar::Orientation::Horizontal,
            Self::Vertical => Menubar::Orientation::Vertical,
        }
    }

    pub fn rsx_expr(self) -> String {
        format!("Menubar::Orientation::{}", self.rsx_variant())
    }
}

// ---------------------------------------------------------------------------
// 1. menubar (Default — Hero)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, StoryControls)]
pub struct MenubarStoryState {
    #[story(control(
        label = "Orientation",
        library_value = OrientationChoice::Horizontal,
        category = "Behavior"
    ))]
    pub orientation: OrientationChoice,
    #[story(control(label = "Loop Focus", library_value = true, category = "Behavior"))]
    pub loop_focus: bool,
    #[story(control(label = "Modal", library_value = true, category = "Behavior"))]
    pub modal: bool,
    #[story(control(label = "Disabled", library_value = false, category = "State"))]
    pub disabled: bool,
    #[story(control(label = "Disable Help", library_value = true, category = "State"))]
    pub help_disabled: bool,
    #[story(control(
        label = "Dismiss On Blur",
        library_value = false,
        category = "Dismissal"
    ))]
    pub dismiss_on_window_blur: bool,
    /// Active top-level menu value (State Inspector only).
    pub active_menu: String,
    /// Whether any menubar menu is currently open (State Inspector only).
    pub has_submenu_open: bool,
    /// Last activated item label (State Inspector only).
    pub last_action: String,
}

impl Default for MenubarStoryState {
    fn default() -> Self {
        Self {
            orientation: OrientationChoice::Horizontal,
            loop_focus: true,
            modal: true,
            disabled: false,
            help_disabled: true,
            dismiss_on_window_blur: false,
            active_menu: String::new(),
            has_submenu_open: false,
            last_action: String::new(),
        }
    }
}

pub fn menubar_story() -> ErasedStory {
    TypedStory::from_view(
        StoryEntryMeta {
            slug: "menubar",
            title: "Default",
            category: STORY_CATEGORY,
            description: "Application menu bar composing File, Edit, View, and disabled Help menus with nested Export and Layout submenus, roving focus, and instant sibling hover-swap.",
            component_name: "Menubar",
            source_file: "ui/monoxus/site/src/stories/menubar_story.rs",
            source_line: line!(),
            substories: &[],
        },
        MenubarStoryState::default(),
        story_rsx! {
            state: |state: &MenubarStoryState, ctx|
            imports: [
                "use iconoxus::lucide::ChevronRight;",
                "use monoxus::{Menu, Menubar};",
            ],
            stage_setup: {
                let ctx_val = ctx.clone();
                let ctx_new = ctx.clone();
                let ctx_open = ctx.clone();
                let ctx_save = ctx.clone();
                let ctx_pdf = ctx.clone();
                let ctx_png = ctx.clone();
                let ctx_svg = ctx.clone();
                let ctx_print = ctx.clone();
                let ctx_cut = ctx.clone();
                let ctx_copy = ctx.clone();
                let ctx_paste = ctx.clone();
                let ctx_zoom_in = ctx.clone();
                let ctx_zoom_out = ctx.clone();
                let ctx_single = ctx.clone();
                let ctx_two = ctx.clone();
                let ctx_cont = ctx.clone();
                let ctx_fullscreen = ctx.clone();
            },
            rsx: {
                #[story(unwrap)]
                div {
                    class: STAGE_CLASS,
                    Menubar {
                        #[story(
                            default_if = state.orientation == OrientationChoice::Horizontal,
                            code = state.orientation.rsx_expr()
                        )]
                        orientation: state.orientation.to_orientation(),
                        #[story(default = true)]
                        loop_focus: state.loop_focus,
                        #[story(default = true)]
                        modal: state.modal,
                        #[story(default = false)]
                        disabled: state.disabled,
                        #[story(default = false)]
                        dismiss_on_window_blur: state.dismiss_on_window_blur,
                        class: MENUBAR_CLASS,
                        #[story(stage)]
                        on_value_change: move |next_val: String| {
                            ctx_val.update_state(|s, log| {
                                let before = format_opt_inspector(&s.active_menu);
                                s.active_menu = next_val.clone();
                                s.has_submenu_open = !next_val.is_empty();
                                log.record_transition(
                                    0,
                                    "value_change",
                                    before,
                                    format_opt_inspector(&next_val),
                                    None,
                                );
                            });
                        },
                        Menu {
                            Menu::Trigger {
                                class: TRIGGER_CLASS,
                                "File"
                            }
                            Menu::Portal {
                                Menu::Positioner {
                                    side_offset: 4.0,
                                    class: POSITIONER_CLASS,
                                    Menu::Popup {
                                        class: POPUP_CLASS,
                                        Menu::Item {
                                            #[story(stage)]
                                            on_select: move |_| {
                                                ctx_new.update_state(|s, log| {
                                                    let before = format_opt_inspector(&s.last_action);
                                                    s.last_action = String::from("New");
                                                    log.record_transition(0, "select", before, s.last_action.clone(), None);
                                                });
                                            },
                                            class: ITEM_CLASS,
                                            "New"
                                        }
                                        Menu::Item {
                                            #[story(stage)]
                                            on_select: move |_| {
                                                ctx_open.update_state(|s, log| {
                                                    let before = format_opt_inspector(&s.last_action);
                                                    s.last_action = String::from("Open");
                                                    log.record_transition(0, "select", before, s.last_action.clone(), None);
                                                });
                                            },
                                            class: ITEM_CLASS,
                                            "Open"
                                        }
                                        Menu::Item {
                                            #[story(stage)]
                                            on_select: move |_| {
                                                ctx_save.update_state(|s, log| {
                                                    let before = format_opt_inspector(&s.last_action);
                                                    s.last_action = String::from("Save");
                                                    log.record_transition(0, "select", before, s.last_action.clone(), None);
                                                });
                                            },
                                            class: ITEM_CLASS,
                                            "Save"
                                        }
                                        Menu::SubmenuRoot {
                                            Menu::SubmenuTrigger {
                                                class: SUBMENU_TRIGGER_CLASS,
                                                "Export"
                                                ChevronRight { class: "size-4", "aria-hidden": "true" }
                                            }
                                            Menu::Portal {
                                                Menu::Positioner {
                                                    side_offset: -4.0,
                                                    align_offset: -4.0,
                                                    class: POSITIONER_CLASS,
                                                    Menu::Popup {
                                                        class: POPUP_CLASS,
                                                        Menu::Item {
                                                            #[story(stage)]
                                                            on_select: move |_| {
                                                                ctx_pdf.update_state(|s, log| {
                                                                    let before = format_opt_inspector(&s.last_action);
                                                                    s.last_action = String::from("PDF");
                                                                    log.record_transition(0, "select", before, s.last_action.clone(), None);
                                                                });
                                                            },
                                                            class: ITEM_CLASS,
                                                            "PDF"
                                                        }
                                                        Menu::Item {
                                                            #[story(stage)]
                                                            on_select: move |_| {
                                                                ctx_png.update_state(|s, log| {
                                                                    let before = format_opt_inspector(&s.last_action);
                                                                    s.last_action = String::from("PNG");
                                                                    log.record_transition(0, "select", before, s.last_action.clone(), None);
                                                                });
                                                            },
                                                            class: ITEM_CLASS,
                                                            "PNG"
                                                        }
                                                        Menu::Item {
                                                            #[story(stage)]
                                                            on_select: move |_| {
                                                                ctx_svg.update_state(|s, log| {
                                                                    let before = format_opt_inspector(&s.last_action);
                                                                    s.last_action = String::from("SVG");
                                                                    log.record_transition(0, "select", before, s.last_action.clone(), None);
                                                                });
                                                            },
                                                            class: ITEM_CLASS,
                                                            "SVG"
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                        Menu::Separator { class: SEPARATOR_CLASS }
                                        Menu::Item {
                                            #[story(stage)]
                                            on_select: move |_| {
                                                ctx_print.update_state(|s, log| {
                                                    let before = format_opt_inspector(&s.last_action);
                                                    s.last_action = String::from("Print");
                                                    log.record_transition(0, "select", before, s.last_action.clone(), None);
                                                });
                                            },
                                            class: ITEM_CLASS,
                                            "Print"
                                        }
                                    }
                                }
                            }
                        }
                        Menu {
                            Menu::Trigger {
                                class: TRIGGER_CLASS,
                                "Edit"
                            }
                            Menu::Portal {
                                Menu::Positioner {
                                    side_offset: 4.0,
                                    class: POSITIONER_CLASS,
                                    Menu::Popup {
                                        class: POPUP_CLASS,
                                        Menu::Item {
                                            #[story(stage)]
                                            on_select: move |_| {
                                                ctx_cut.update_state(|s, log| {
                                                    let before = format_opt_inspector(&s.last_action);
                                                    s.last_action = String::from("Cut");
                                                    log.record_transition(0, "select", before, s.last_action.clone(), None);
                                                });
                                            },
                                            class: ITEM_CLASS,
                                            "Cut"
                                        }
                                        Menu::Item {
                                            #[story(stage)]
                                            on_select: move |_| {
                                                ctx_copy.update_state(|s, log| {
                                                    let before = format_opt_inspector(&s.last_action);
                                                    s.last_action = String::from("Copy");
                                                    log.record_transition(0, "select", before, s.last_action.clone(), None);
                                                });
                                            },
                                            class: ITEM_CLASS,
                                            "Copy"
                                        }
                                        Menu::Item {
                                            #[story(stage)]
                                            on_select: move |_| {
                                                ctx_paste.update_state(|s, log| {
                                                    let before = format_opt_inspector(&s.last_action);
                                                    s.last_action = String::from("Paste");
                                                    log.record_transition(0, "select", before, s.last_action.clone(), None);
                                                });
                                            },
                                            class: ITEM_CLASS,
                                            "Paste"
                                        }
                                    }
                                }
                            }
                        }
                        Menu {
                            Menu::Trigger {
                                class: TRIGGER_CLASS,
                                "View"
                            }
                            Menu::Portal {
                                Menu::Positioner {
                                    side_offset: 4.0,
                                    class: POSITIONER_CLASS,
                                    Menu::Popup {
                                        class: POPUP_CLASS,
                                        Menu::Item {
                                            #[story(stage)]
                                            on_select: move |_| {
                                                ctx_zoom_in.update_state(|s, log| {
                                                    let before = format_opt_inspector(&s.last_action);
                                                    s.last_action = String::from("Zoom In");
                                                    log.record_transition(0, "select", before, s.last_action.clone(), None);
                                                });
                                            },
                                            class: ITEM_CLASS,
                                            "Zoom In"
                                        }
                                        Menu::Item {
                                            #[story(stage)]
                                            on_select: move |_| {
                                                ctx_zoom_out.update_state(|s, log| {
                                                    let before = format_opt_inspector(&s.last_action);
                                                    s.last_action = String::from("Zoom Out");
                                                    log.record_transition(0, "select", before, s.last_action.clone(), None);
                                                });
                                            },
                                            class: ITEM_CLASS,
                                            "Zoom Out"
                                        }
                                        Menu::SubmenuRoot {
                                            Menu::SubmenuTrigger {
                                                class: SUBMENU_TRIGGER_CLASS,
                                                "Layout"
                                                ChevronRight { class: "size-4", "aria-hidden": "true" }
                                            }
                                            Menu::Portal {
                                                Menu::Positioner {
                                                    side_offset: -4.0,
                                                    align_offset: -4.0,
                                                    class: POSITIONER_CLASS,
                                                    Menu::Popup {
                                                        class: POPUP_CLASS,
                                                        Menu::Item {
                                                            #[story(stage)]
                                                            on_select: move |_| {
                                                                ctx_single.update_state(|s, log| {
                                                                    let before = format_opt_inspector(&s.last_action);
                                                                    s.last_action = String::from("Single Page");
                                                                    log.record_transition(0, "select", before, s.last_action.clone(), None);
                                                                });
                                                            },
                                                            class: ITEM_CLASS,
                                                            "Single Page"
                                                        }
                                                        Menu::Item {
                                                            #[story(stage)]
                                                            on_select: move |_| {
                                                                ctx_two.update_state(|s, log| {
                                                                    let before = format_opt_inspector(&s.last_action);
                                                                    s.last_action = String::from("Two Pages");
                                                                    log.record_transition(0, "select", before, s.last_action.clone(), None);
                                                                });
                                                            },
                                                            class: ITEM_CLASS,
                                                            "Two Pages"
                                                        }
                                                        Menu::Item {
                                                            #[story(stage)]
                                                            on_select: move |_| {
                                                                ctx_cont.update_state(|s, log| {
                                                                    let before = format_opt_inspector(&s.last_action);
                                                                    s.last_action = String::from("Continuous");
                                                                    log.record_transition(0, "select", before, s.last_action.clone(), None);
                                                                });
                                                            },
                                                            class: ITEM_CLASS,
                                                            "Continuous"
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                        Menu::Separator { class: SEPARATOR_CLASS }
                                        Menu::Item {
                                            #[story(stage)]
                                            on_select: move |_| {
                                                ctx_fullscreen.update_state(|s, log| {
                                                    let before = format_opt_inspector(&s.last_action);
                                                    s.last_action = String::from("Full Screen");
                                                    log.record_transition(0, "select", before, s.last_action.clone(), None);
                                                });
                                            },
                                            class: ITEM_CLASS,
                                            "Full Screen"
                                        }
                                    }
                                }
                            }
                        }
                        Menu {
                            #[story(default = false)]
                            disabled: state.help_disabled,
                            Menu::Trigger {
                                class: TRIGGER_CLASS,
                                "Help"
                            }
                        }
                    }
                }
            }
        },
    )
    .with_default_presentation(story_presentation())
    .with_runtime_reset(|s| {
        s.active_menu.clear();
        s.has_submenu_open = false;
        s.last_action.clear();
    })
    .with_state_inspector(|s| {
        vec![
            (
                String::from("active_menu"),
                format_opt_inspector(&s.active_menu),
            ),
            (
                String::from("has_submenu_open"),
                s.has_submenu_open.to_string(),
            ),
            (
                String::from("last_action"),
                format_opt_inspector(&s.last_action),
            ),
        ]
    })
    .erase()
}

/// Returns the official Base UI `Menubar` Storybooxus story.
pub fn stories() -> Vec<ErasedStory> {
    vec![menubar_story()]
}
