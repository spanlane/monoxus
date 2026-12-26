use dioxus::prelude::*;
use iconoxus::lucide::ChevronDown;
use monoxus::{AlertDialog, Menu};
use storybooxus::storycore::{StoryControls, StoryEntryMeta};
use storybooxus::{ErasedStory, TypedStory, story_rsx};

use super::shared::{DismissBehaviorChoice, STORY_CATEGORY};
use super::{STAGE_CLASS, story_presentation};

const BTN_CLASS: &str = "inline-flex h-9 items-center justify-center gap-1.5 rounded-button border border-border-input bg-background px-3.5 text-sm font-medium text-foreground shadow-mini select-none transition-colors hover:bg-muted active:bg-muted/80 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-foreground focus-visible:ring-offset-2 focus-visible:ring-offset-background disabled:pointer-events-none disabled:opacity-50";
const DANGER_BTN_CLASS: &str = "inline-flex h-9 items-center justify-center gap-1.5 rounded-button border border-destructive/40 bg-background px-3.5 text-sm font-medium text-destructive shadow-mini select-none transition-colors hover:bg-muted active:bg-muted/80 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-destructive focus-visible:ring-offset-2 focus-visible:ring-offset-background disabled:pointer-events-none disabled:opacity-50";
const BACKDROP_CLASS: &str = "fixed inset-0 z-50 bg-black [--backdrop-opacity:0.2] dark:[--backdrop-opacity:0.7] opacity-[var(--backdrop-opacity)] transition-opacity duration-150 data-[starting-style]:opacity-0 data-[ending-style]:opacity-0";
const VIEWPORT_CLASS: &str = "fixed inset-0 z-50";
const POPUP_CLASS: &str = "fixed top-1/2 left-1/2 z-50 -mt-8 flex w-96 max-w-[calc(100%-3rem)] -translate-x-1/2 -translate-y-1/2 flex-col gap-4 rounded-card border border-border-card bg-background p-6 text-foreground shadow-popover outline-none transition-[scale,opacity] duration-150 ease-out data-[starting-style]:scale-[0.98] data-[starting-style]:opacity-0 data-[ending-style]:scale-[0.98] data-[ending-style]:opacity-0";
const TITLE_CLASS: &str = "text-base font-semibold tracking-tight text-foreground";
const DESC_CLASS: &str = "text-sm text-muted-foreground";

const MENU_CONTENT_CLASS: &str = "z-50 min-w-[180px] rounded-card-sm border border-border-card bg-background p-1 text-sm text-foreground shadow-popover outline-none origin-(--transform-origin) transition-[scale,opacity] duration-150 ease-out data-[starting-style]:scale-[0.98] data-[starting-style]:opacity-0 data-[ending-style]:scale-[0.98] data-[ending-style]:opacity-0";
const MENU_ITEM_CLASS: &str = "flex cursor-default select-none items-center rounded-button px-3 py-1.5 text-sm text-foreground outline-none data-[highlighted]:bg-muted data-[disabled]:pointer-events-none data-[disabled]:opacity-50";
const MENU_DANGER_ITEM_CLASS: &str = "flex cursor-default select-none items-center rounded-button px-3 py-1.5 text-sm text-destructive outline-none data-[highlighted]:bg-muted data-[disabled]:pointer-events-none data-[disabled]:opacity-50";
const MENU_SEPARATOR_CLASS: &str = "my-1 h-px bg-border-card";

fn format_opt_inspector(v: &str) -> String {
    if v.is_empty() {
        String::from("none")
    } else {
        v.to_string()
    }
}

/// Returns all 4 Base UI `Alert Dialog` Storybooxus stories in catalog order.
pub fn stories() -> Vec<ErasedStory> {
    vec![
        alert_dialog_story(),
        alert_dialog_detached_triggers_story(),
        alert_dialog_controlled_multiple_triggers_story(),
        alert_dialog_open_from_menu_story(),
    ]
}

// ---------------------------------------------------------------------------
// 1. alert-dialog (Default — Hero)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, StoryControls)]
pub struct AlertDialogStoryState {
    #[story(control(
        label = "Trigger Label",
        binding = "children",
        library_value = "Discard draft",
        category = "Content"
    ))]
    pub trigger_label: String,
    #[story(control(
        label = "Title",
        binding = "children",
        library_value = "Discard draft?",
        category = "Content"
    ))]
    pub title: String,
    #[story(control(
        label = "Description",
        binding = "children",
        library_value = "You can't undo this action.",
        category = "Content"
    ))]
    pub description: String,
    #[story(control(
        label = "Cancel Label",
        binding = "children",
        library_value = "Cancel",
        category = "Content"
    ))]
    pub cancel_label: String,
    #[story(control(
        label = "Confirm Label",
        binding = "children",
        library_value = "Discard",
        category = "Content"
    ))]
    pub confirm_label: String,
    #[story(control(
        label = "Trigger Disabled",
        library_value = false,
        category = "State"
    ))]
    pub trigger_disabled: bool,
    #[story(control(
        label = "Close Disabled",
        library_value = false,
        category = "State"
    ))]
    pub close_disabled: bool,
    #[story(control(
        label = "Escape Key Behavior",
        library_value = DismissBehaviorChoice::Close,
        category = "Dismissal"
    ))]
    pub escape_key_down_behavior: DismissBehaviorChoice,
    /// Live mirror of the uncontrolled AlertDialog open state (State Inspector only).
    pub live_open: bool,
    /// Count of open transitions recorded on stage (State Inspector only).
    pub open_count: u32,
}

impl Default for AlertDialogStoryState {
    fn default() -> Self {
        Self {
            trigger_label: String::from("Discard draft"),
            title: String::from("Discard draft?"),
            description: String::from("You can't undo this action."),
            cancel_label: String::from("Cancel"),
            confirm_label: String::from("Discard"),
            trigger_disabled: false,
            close_disabled: false,
            escape_key_down_behavior: DismissBehaviorChoice::Close,
            live_open: false,
            open_count: 0,
        }
    }
}

pub fn alert_dialog_story() -> ErasedStory {
    TypedStory::from_view(
        StoryEntryMeta {
            slug: "alert-dialog",
            title: "Default",
            category: STORY_CATEGORY,
            description: "Modal confirmation dialog requiring an explicit user decision, with outside-pointer dismissal disabled by default and configurable Escape key behavior.",
            component_name: "Alert Dialog",
            source_file: "ui/monoxus/site/src/stories/alert_dialog_story.rs",
            source_line: line!(),
            substories: &[],
        },
        AlertDialogStoryState::default(),
        story_rsx! {
            state: |state: &AlertDialogStoryState, ctx|
            imports: [
                "use monoxus::AlertDialog;",
            ],
            stage_setup: {
                let ctx_open = ctx.clone();
            },
            rsx: {
                #[story(unwrap)]
                div {
                    class: STAGE_CLASS,
                    AlertDialog {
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

                        AlertDialog::Trigger {
                            #[story(default = false)]
                            disabled: state.trigger_disabled,
                            class: DANGER_BTN_CLASS,
                            "{state.trigger_label}"
                        }

                        AlertDialog::Portal {
                            AlertDialog::Backdrop { class: BACKDROP_CLASS }
                            AlertDialog::Viewport {
                                class: VIEWPORT_CLASS,
                                AlertDialog::Popup {
                                    #[story(
                                        default_if = state.escape_key_down_behavior == DismissBehaviorChoice::Close,
                                        code = state.escape_key_down_behavior.rsx_expr("AlertDialog::DismissBehavior")
                                    )]
                                    escape_key_down_behavior: state.escape_key_down_behavior.to_dismiss_behavior(),
                                    class: POPUP_CLASS,
                                    #[story(unwrap)]
                                    div {
                                        class: "flex flex-col gap-1",
                                        AlertDialog::Title { class: TITLE_CLASS, "{state.title}" }
                                        AlertDialog::Description { class: DESC_CLASS, "{state.description}" }
                                    }
                                    #[story(unwrap)]
                                    div {
                                        class: "flex justify-end gap-3",
                                        AlertDialog::Close {
                                            #[story(default = false)]
                                            disabled: state.close_disabled,
                                            class: BTN_CLASS,
                                            "{state.cancel_label}"
                                        }
                                        AlertDialog::Close {
                                            #[story(default = false)]
                                            disabled: state.close_disabled,
                                            class: DANGER_BTN_CLASS,
                                            "{state.confirm_label}"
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
    .with_default_presentation(story_presentation())
    .with_runtime_reset(|s| {
        s.live_open = false;
        s.open_count = 0;
    })
    .with_state_inspector(|s| {
        vec![
            (String::from("open"), s.live_open.to_string()),
            (String::from("open_count"), s.open_count.to_string()),
        ]
    })
    .erase()
}

// ---------------------------------------------------------------------------
// 2. alert-dialog-detached-triggers (Detached triggers)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Default, StoryControls)]
pub struct AlertDialogDetachedStoryState {
    /// Live mirror of the AlertDialog open state (State Inspector only).
    pub live_open: bool,
}

pub fn alert_dialog_detached_triggers_story() -> ErasedStory {
    TypedStory::from_view(
        StoryEntryMeta {
            slug: "alert-dialog-detached-triggers",
            title: "Detached triggers",
            category: STORY_CATEGORY,
            description: "External AlertDialog::Trigger connected to an AlertDialog outside its subtree via AlertDialog::use_handle::<()>().",
            component_name: "Alert Dialog",
            source_file: "ui/monoxus/site/src/stories/alert_dialog_story.rs",
            source_line: line!(),
            substories: &[],
        },
        AlertDialogDetachedStoryState::default(),
        story_rsx! {
            state: |_state: &AlertDialogDetachedStoryState, ctx|
            imports: [
                "use monoxus::AlertDialog;",
            ],
            preamble: {
                let handle = AlertDialog::use_handle::<()>();
            },
            stage_setup: {
                let ctx_open = ctx.clone();
            },
            rsx: {
                #[story(unwrap)]
                div {
                    class: STAGE_CLASS,
                    AlertDialog::Trigger {
                        handle: handle.clone(),
                        class: DANGER_BTN_CLASS,
                        "Discard draft"
                    }
                    AlertDialog {
                        handle: handle.clone(),
                        #[story(stage)]
                        on_open_change: move |next_open: bool| {
                            ctx_open.update_state(|s, log| {
                                let before = s.live_open.to_string();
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
                        AlertDialog::Portal {
                            AlertDialog::Backdrop { class: BACKDROP_CLASS }
                            AlertDialog::Viewport {
                                class: VIEWPORT_CLASS,
                                AlertDialog::Popup {
                                    class: POPUP_CLASS,
                                    #[story(unwrap)]
                                    div {
                                        class: "flex flex-col gap-1",
                                        AlertDialog::Title { class: TITLE_CLASS, "Discard draft?" }
                                        AlertDialog::Description {
                                            class: DESC_CLASS,
                                            "This action cannot be undone."
                                        }
                                    }
                                    #[story(unwrap)]
                                    div {
                                        class: "flex justify-end gap-3",
                                        AlertDialog::Close { class: BTN_CLASS, "Cancel" }
                                        AlertDialog::Close { class: DANGER_BTN_CLASS, "Discard" }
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
    .with_runtime_reset(|s| s.live_open = false)
    .with_state_inspector(|s| vec![(String::from("open"), s.live_open.to_string())])
    .erase()
}

// ---------------------------------------------------------------------------
// 3. alert-dialog-controlled-multiple-triggers (Controlled mode with multiple triggers)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Default, StoryControls)]
pub struct AlertDialogControlledMultiStoryState {
    /// Live mirror of the controlled AlertDialog open state (State Inspector only).
    pub live_open: bool,
    /// Live mirror of the active trigger ID (State Inspector only).
    pub live_trigger_id: String,
    /// Live mirror of the active typed trigger payload (State Inspector only).
    pub live_payload: String,
}

pub fn alert_dialog_controlled_multiple_triggers_story() -> ErasedStory {
    TypedStory::from_view(
        StoryEntryMeta {
            slug: "alert-dialog-controlled-multiple-triggers",
            title: "Controlled mode with multiple triggers",
            category: STORY_CATEGORY,
            description: "Controlled AlertDialog coordinating multiple detached triggers with typed OverlayPayload messages and programmatic opening by trigger_id.",
            component_name: "Alert Dialog",
            source_file: "ui/monoxus/site/src/stories/alert_dialog_story.rs",
            source_line: line!(),
            substories: &[],
        },
        AlertDialogControlledMultiStoryState::default(),
        story_rsx! {
            state: |_state: &AlertDialogControlledMultiStoryState, ctx|
            imports: [
                "use monoxus::AlertDialog;",
            ],
            preamble: {
                let handle = AlertDialog::use_handle::<String>();
                let mut open = use_signal(|| false);
                let mut trigger_id = use_signal(|| Option::<String>::None);
                let active_message = handle
                    .payload()
                    .unwrap_or_else(|| String::from("Are you sure?"));
            },
            stage_setup: {
                let handle_on_change = handle.clone();
                let handle_fx = handle.clone();
                let ctx_open = ctx.clone();
                let ctx_fx = ctx.clone();
                let mut last_reported = use_signal(|| (false, String::new(), String::new()));
                use_effect(move || {
                    let is_open = open();
                    let tid = if is_open {
                        trigger_id()
                            .or_else(|| handle_fx.active_trigger_id())
                            .unwrap_or_default()
                    } else {
                        String::new()
                    };
                    let payload = if is_open {
                        handle_fx.payload().unwrap_or_default()
                    } else {
                        String::new()
                    };
                    let snapshot = (is_open, tid.clone(), payload.clone());
                    if *last_reported.peek() != snapshot {
                        last_reported.set(snapshot);
                        ctx_fx.update_state(|s, log| {
                            if s.live_open == is_open
                                && s.live_trigger_id == tid
                                && s.live_payload == payload
                            {
                                return;
                            }
                            let before = format!(
                                "open={}, trigger={}, payload={}",
                                s.live_open,
                                format_opt_inspector(&s.live_trigger_id),
                                format_opt_inspector(&s.live_payload),
                            );
                            s.live_open = is_open;
                            s.live_trigger_id = tid.clone();
                            s.live_payload = payload.clone();
                            let after = format!(
                                "open={}, trigger={}, payload={}",
                                is_open,
                                format_opt_inspector(&tid),
                                format_opt_inspector(&payload),
                            );
                            log.record_transition(0, "handle_sync", before, after, None);
                        });
                    }
                });
            },
            rsx: {
                #[story(unwrap)]
                div {
                    class: STAGE_CLASS,
                    div {
                        class: "flex flex-wrap items-center justify-center gap-2",
                        AlertDialog::Trigger {
                            id: "alert-trigger-1",
                            handle: handle.clone(),
                            payload: AlertDialog::Payload::new_eq(String::from("Discard draft?")),
                            class: DANGER_BTN_CLASS,
                            "Discard"
                        }
                        AlertDialog::Trigger {
                            id: "alert-trigger-2",
                            handle: handle.clone(),
                            payload: AlertDialog::Payload::new_eq(String::from("Delete project?")),
                            class: DANGER_BTN_CLASS,
                            "Delete"
                        }
                        AlertDialog::Trigger {
                            id: "alert-trigger-3",
                            handle: handle.clone(),
                            payload: AlertDialog::Payload::new_eq(String::from("Sign out?")),
                            class: BTN_CLASS,
                            "Sign out"
                        }
                        button {
                            r#type: "button",
                            class: BTN_CLASS,
                            onclick: move |_| {
                                trigger_id.set(Some(String::from("alert-trigger-2")));
                                open.set(true);
                            },
                            "Open programmatically"
                        }
                    }

                    AlertDialog {
                        handle: handle.clone(),
                        open: open(),
                        trigger_id: trigger_id(),
                        #[story(code = "move |next_open: bool| { open.set(next_open); trigger_id.set(if next_open { handle.active_trigger_id() } else { None }); }")]
                        on_open_change: move |next_open: bool| {
                            let next_tid = if next_open {
                                handle_on_change.active_trigger_id()
                            } else {
                                None
                            };
                            open.set(next_open);
                            trigger_id.set(next_tid.clone());
                            ctx_open.update_state(|s, log| {
                                let before = s.live_open.to_string();
                                s.live_open = next_open;
                                s.live_trigger_id = next_tid.clone().unwrap_or_default();
                                log.record_transition(
                                    0,
                                    "open_change",
                                    before,
                                    next_open.to_string(),
                                    None,
                                );
                            });
                        },
                        AlertDialog::Portal {
                            AlertDialog::Backdrop { class: BACKDROP_CLASS }
                            AlertDialog::Viewport {
                                class: VIEWPORT_CLASS,
                                AlertDialog::Popup {
                                    class: POPUP_CLASS,
                                    #[story(unwrap)]
                                    div {
                                        class: "flex flex-col gap-1",
                                        AlertDialog::Title { class: TITLE_CLASS, "{active_message}" }
                                        AlertDialog::Description {
                                            class: DESC_CLASS,
                                            "This action cannot be undone."
                                        }
                                    }
                                    #[story(unwrap)]
                                    div {
                                        class: "flex justify-end gap-3",
                                        AlertDialog::Close { class: BTN_CLASS, "Cancel" }
                                        AlertDialog::Close { class: DANGER_BTN_CLASS, "Confirm" }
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
        s.live_trigger_id = String::new();
        s.live_payload = String::new();
    })
    .with_state_inspector(|s| {
        vec![
            (String::from("open"), s.live_open.to_string()),
            (
                String::from("active_trigger_id"),
                format_opt_inspector(&s.live_trigger_id),
            ),
            (
                String::from("active_payload"),
                format_opt_inspector(&s.live_payload),
            ),
        ]
    })
    .erase()
}

// ---------------------------------------------------------------------------
// 4. alert-dialog-open-from-menu (Open from a menu)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Default, StoryControls)]
pub struct AlertDialogOpenFromMenuStoryState {
    /// Live mirror of the controlled AlertDialog open state (State Inspector only).
    pub live_open: bool,
}

pub fn alert_dialog_open_from_menu_story() -> ErasedStory {
    TypedStory::from_view(
        StoryEntryMeta {
            slug: "alert-dialog-open-from-menu",
            title: "Open from a menu",
            category: STORY_CATEGORY,
            description: "Controlled AlertDialog opened from a Menu::Item on_select callback without closing focus restoration stealing focus from the confirmation modal.",
            component_name: "Alert Dialog",
            source_file: "ui/monoxus/site/src/stories/alert_dialog_story.rs",
            source_line: line!(),
            substories: &[],
        },
        AlertDialogOpenFromMenuStoryState::default(),
        story_rsx! {
            state: |_state: &AlertDialogOpenFromMenuStoryState, ctx|
            imports: [
                "use monoxus::{AlertDialog, Menu};",
                "use iconoxus::lucide::ChevronDown;",
            ],
            preamble: {
                let mut open = use_signal(|| false);
            },
            stage_setup: {
                let ctx_open = ctx.clone();
                let ctx_select = ctx.clone();
            },
            rsx: {
                #[story(unwrap)]
                div {
                    class: STAGE_CLASS,
                    Menu {
                        Menu::Trigger {
                            class: BTN_CLASS,
                            "Playlist"
                            ChevronDown { class: "h-3.5 w-3.5 text-muted-foreground", "aria-hidden": "true" }
                        }
                        Menu::Portal {
                            Menu::Positioner {
                                side_offset: 8.0,
                                align: Menu::Align::Start,
                                Menu::Popup {
                                    class: MENU_CONTENT_CLASS,
                                    Menu::Item { class: MENU_ITEM_CLASS, "Play" }
                                    Menu::Item { class: MENU_ITEM_CLASS, "Share" }
                                    Menu::Separator { class: MENU_SEPARATOR_CLASS }
                                    Menu::Item {
                                        class: MENU_DANGER_ITEM_CLASS,
                                        #[story(code = "move |_| open.set(true)")]
                                        on_select: move |_| {
                                            open.set(true);
                                            ctx_select.update_state(|s, log| {
                                                let before = s.live_open.to_string();
                                                s.live_open = true;
                                                log.record_transition(
                                                    0,
                                                    "menu_select_open",
                                                    before,
                                                    String::from("true"),
                                                    None,
                                                );
                                            });
                                        },
                                        "Delete…"
                                    }
                                }
                            }
                        }
                    }

                    AlertDialog {
                        open: open(),
                        #[story(code = "move |next_open: bool| open.set(next_open)")]
                        on_open_change: move |next_open: bool| {
                            open.set(next_open);
                            ctx_open.update_state(|s, log| {
                                let before = s.live_open.to_string();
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
                        AlertDialog::Portal {
                            AlertDialog::Backdrop { class: BACKDROP_CLASS }
                            AlertDialog::Viewport {
                                class: VIEWPORT_CLASS,
                                AlertDialog::Popup {
                                    class: POPUP_CLASS,
                                    #[story(unwrap)]
                                    div {
                                        class: "flex flex-col gap-1",
                                        AlertDialog::Title { class: TITLE_CLASS, "Delete playlist?" }
                                        AlertDialog::Description {
                                            class: DESC_CLASS,
                                            "You can't undo this action."
                                        }
                                    }
                                    #[story(unwrap)]
                                    div {
                                        class: "flex justify-end gap-3",
                                        AlertDialog::Close { class: BTN_CLASS, "Cancel" }
                                        AlertDialog::Close { class: DANGER_BTN_CLASS, "Delete" }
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
    .with_runtime_reset(|s| s.live_open = false)
    .with_state_inspector(|s| vec![(String::from("open"), s.live_open.to_string())])
    .erase()
}
