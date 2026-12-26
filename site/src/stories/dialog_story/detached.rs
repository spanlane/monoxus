use dioxus::prelude::*;
use iconoxus::lucide::{ChevronDown, X};
use monoxus::{Dialog, Menu};
use storybooxus::storycore::{StoryControls, StoryEntryMeta};
use storybooxus::{ErasedStory, TypedStory, story_rsx};

use super::super::shared::STORY_CATEGORY;
use super::super::{STAGE_CLASS, story_presentation};

const TRIGGER_CLASS: &str = "inline-flex h-10 items-center justify-center gap-2 rounded-button border border-border-input bg-background px-4 text-sm font-medium text-foreground shadow-mini transition-colors hover:bg-muted active:bg-muted/80 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-foreground focus-visible:ring-offset-2 focus-visible:ring-offset-background disabled:pointer-events-none disabled:opacity-50";
const SECONDARY_BTN_CLASS: &str = "inline-flex h-9 items-center justify-center rounded-button border border-border-input bg-background px-3.5 text-sm font-medium text-foreground shadow-mini transition-colors hover:bg-muted active:bg-muted/80 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-foreground focus-visible:ring-offset-2 focus-visible:ring-offset-background disabled:pointer-events-none disabled:opacity-50";
const BACKDROP_CLASS: &str = "fixed inset-0 z-50 bg-black [--backdrop-opacity:0.2] dark:[--backdrop-opacity:0.7] opacity-[var(--backdrop-opacity)] transition-opacity duration-150 data-[starting-style]:opacity-0 data-[ending-style]:opacity-0";
const POPUP_CLASS: &str = "fixed top-1/2 left-1/2 z-50 -mt-8 flex w-96 max-w-[calc(100%-3rem)] -translate-x-1/2 -translate-y-1/2 flex-col gap-4 rounded-card-sm border border-border-card bg-background p-6 text-foreground shadow-popover outline-none transition-[scale,opacity] duration-150 ease-out data-[starting-style]:scale-95 data-[starting-style]:opacity-0 data-[ending-style]:scale-95 data-[ending-style]:opacity-0";
const TITLE_CLASS: &str = "text-base font-semibold tracking-tight text-foreground";
const DESC_CLASS: &str = "text-sm text-muted-foreground";

const UNCONTAINED_VIEWPORT_CLASS: &str = "fixed inset-0 z-50 grid place-items-center px-4 py-12 xl:py-6";
const UNCONTAINED_POPUP_CLASS: &str = "group/popup relative flex h-full w-full max-w-[70rem] xl:max-w-none justify-center pointer-events-none transition-opacity duration-150 data-[starting-style]:opacity-0 data-[ending-style]:opacity-0";
const UNCONTAINED_CLOSE_CLASS: &str = "pointer-events-auto absolute right-0 -top-10 xl:top-0 inline-flex h-8 w-8 items-center justify-center rounded-button border border-border-card bg-background text-foreground shadow-popover transition-colors hover:bg-muted active:bg-muted/80 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-foreground focus-visible:ring-offset-2 focus-visible:ring-offset-background";
const UNCONTAINED_PANEL_CLASS: &str = "pointer-events-auto flex h-full w-full max-w-[70rem] flex-col gap-2 rounded-card-sm border border-border-card bg-background p-6 text-foreground shadow-popover transition-[scale] duration-500 ease-[cubic-bezier(0.22,1,0.36,1)] group-data-[starting-style]/popup:scale-105";

const MENU_TRIGGER_CLASS: &str = "inline-flex h-10 items-center justify-center gap-2 rounded-button border border-border-input bg-background px-4 text-sm font-medium text-foreground shadow-mini transition-colors hover:bg-muted active:bg-muted/80 data-[state=open]:bg-muted focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-foreground focus-visible:ring-offset-2 focus-visible:ring-offset-background";
const MENU_CONTENT_CLASS: &str = "z-50 min-w-[160px] rounded-card-sm border border-border-card bg-background p-1 text-sm text-foreground shadow-popover outline-none origin-(--transform-origin) transition-[scale,opacity] duration-150 ease-out data-[starting-style]:scale-95 data-[starting-style]:opacity-0 data-[ending-style]:scale-95 data-[ending-style]:opacity-0";
const MENU_ITEM_CLASS: &str = "flex cursor-default select-none items-center rounded-button px-2.5 py-1.5 text-sm outline-none data-[highlighted]:bg-muted data-[disabled]:pointer-events-none data-[disabled]:opacity-40";

// ---------------------------------------------------------------------------
// 1. dialog-uncontained (Placing elements outside the popup)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Default, StoryControls)]
pub struct DialogUncontainedStoryState {
    /// Live mirror of the uncontrolled Dialog open state (State Inspector only).
    pub live_open: bool,
}

pub fn dialog_uncontained_story() -> ErasedStory {
    TypedStory::from_view(
        StoryEntryMeta {
            slug: "dialog-uncontained",
            title: "Placing elements outside the popup",
            category: STORY_CATEGORY,
            description: "Uses a pointer-events-none Dialog::Popup wrapper inside Dialog::Viewport so a Dialog::Close button can float outside the visible panel while remaining inside the dialog focus scope.",
            component_name: "Dialog",
            source_file: "ui/monoxus/site/src/stories/dialog_story/detached.rs",
            source_line: line!(),
            substories: &[],
        },
        DialogUncontainedStoryState::default(),
        story_rsx! {
            state: |_state: &DialogUncontainedStoryState, ctx|
            imports: [
                "use monoxus::Dialog;",
                "use iconoxus::lucide::X;",
            ],
            stage_setup: {
                let ctx_open = ctx.clone();
            },
            rsx: {
                #[story(unwrap)]
                div {
                    class: STAGE_CLASS,
                    Dialog {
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
                        Dialog::Trigger { class: TRIGGER_CLASS, "Open dialog" }
                        Dialog::Portal {
                            Dialog::Backdrop { class: BACKDROP_CLASS }
                            Dialog::Viewport {
                                class: UNCONTAINED_VIEWPORT_CLASS,
                                Dialog::Popup {
                                    class: UNCONTAINED_POPUP_CLASS,
                                    Dialog::Close {
                                        "aria-label": "Close",
                                        class: UNCONTAINED_CLOSE_CLASS,
                                        X { class: "h-4 w-4", "aria-hidden": "true" }
                                    }
                                    div {
                                        class: UNCONTAINED_PANEL_CLASS,
                                        Dialog::Title { class: TITLE_CLASS, "Uncontained dialog" }
                                        Dialog::Description {
                                            class: DESC_CLASS,
                                            "The close button sits outside the visible panel while staying inside Dialog::Popup's focus scope and dismissal boundary."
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
    .with_runtime_reset(|s| s.live_open = false)
    .with_state_inspector(|s| vec![(String::from("open"), s.live_open.to_string())])
    .erase()
}

// ---------------------------------------------------------------------------
// 2. dialog-detached-triggers (Detached triggers)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Default, StoryControls)]
pub struct DialogDetachedTriggersStoryState {
    /// Live mirror of the uncontrolled Dialog open state (State Inspector only).
    pub live_open: bool,
}

pub fn dialog_detached_triggers_story() -> ErasedStory {
    TypedStory::from_view(
        StoryEntryMeta {
            slug: "dialog-detached-triggers",
            title: "Detached triggers",
            category: STORY_CATEGORY,
            description: "Connects an external Dialog::Trigger outside Dialog's subtree via Dialog::use_handle::<()>().",
            component_name: "Dialog",
            source_file: "ui/monoxus/site/src/stories/dialog_story/detached.rs",
            source_line: line!(),
            substories: &[],
        },
        DialogDetachedTriggersStoryState::default(),
        story_rsx! {
            state: |_state: &DialogDetachedTriggersStoryState, ctx|
            imports: [
                "use monoxus::Dialog;",
            ],
            preamble: {
                let handle = Dialog::use_handle::<()>();
            },
            stage_setup: {
                let ctx_open = ctx.clone();
            },
            rsx: {
                #[story(unwrap)]
                div {
                    class: STAGE_CLASS,
                    Dialog::Trigger {
                        handle: handle.clone(),
                        class: TRIGGER_CLASS,
                        "View notifications"
                    }
                    Dialog {
                        handle,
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
                        Dialog::Portal {
                            Dialog::Backdrop { class: BACKDROP_CLASS }
                            Dialog::Popup {
                                class: POPUP_CLASS,
                                #[story(unwrap)]
                                div {
                                    class: "flex flex-col gap-1",
                                    Dialog::Title { class: TITLE_CLASS, "Notifications" }
                                    Dialog::Description {
                                        class: DESC_CLASS,
                                        "You are all caught up. Good job!"
                                    }
                                }
                                #[story(unwrap)]
                                div {
                                    class: "flex justify-end gap-3",
                                    Dialog::Close { class: SECONDARY_BTN_CLASS, "Close" }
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
// 3. dialog-controlled-multiple-triggers (Controlled mode with multiple triggers)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Default, StoryControls)]
pub struct DialogControlledMultipleTriggersStoryState {
    /// Live mirror of the controlled Dialog open state (State Inspector only).
    pub live_open: bool,
    /// Live mirror of the active detached trigger ID (State Inspector only).
    pub live_trigger_id: String,
    /// Live mirror of the active detached trigger payload (State Inspector only).
    pub live_payload: String,
}

pub fn dialog_controlled_multiple_triggers_story() -> ErasedStory {
    TypedStory::from_view(
        StoryEntryMeta {
            slug: "dialog-controlled-multiple-triggers",
            title: "Controlled mode with multiple triggers",
            category: STORY_CATEGORY,
            description: "Multiple detached Dialog::Trigger elements with typed OverlayPayload values and programmatic trigger_id activation.",
            component_name: "Dialog",
            source_file: "ui/monoxus/site/src/stories/dialog_story/detached.rs",
            source_line: line!(),
            substories: &[],
        },
        DialogControlledMultipleTriggersStoryState::default(),
        story_rsx! {
            state: |_state: &DialogControlledMultipleTriggersStoryState, ctx|
            imports: [
                "use monoxus::Dialog;",
            ],
            preamble: {
                let handle = Dialog::use_handle::<u32>();
                let mut open = use_signal(|| false);
                let mut trigger_id = use_signal(|| None::<String>);
                let active_title = handle
                    .payload()
                    .map(|payload| format!("Dialog {payload}"))
                    .unwrap_or_else(|| String::from("Dialog"));
            },
            stage_setup: {
                let handle_cb = handle.clone();
                let handle_fx = handle.clone();
                let ctx_fx = ctx.clone();
                let mut last_snapshot = use_signal(|| (false, String::new(), String::new()));
                use_effect(move || {
                    let next_open = open();
                    let next_tid = if next_open {
                        trigger_id()
                            .or_else(|| handle_fx.active_trigger_id())
                            .unwrap_or_default()
                    } else {
                        String::new()
                    };
                    let next_payload = if next_open {
                        handle_fx
                            .payload()
                            .map(|p| p.to_string())
                            .unwrap_or_default()
                    } else {
                        String::new()
                    };
                    let snapshot = (next_open, next_tid.clone(), next_payload.clone());
                    if *last_snapshot.peek() != snapshot {
                        last_snapshot.set(snapshot);
                        ctx_fx.update_state(|s, log| {
                            if s.live_open != next_open {
                                let before = s.live_open.to_string();
                                s.live_open = next_open;
                                log.record_transition(
                                    0,
                                    "open_change",
                                    before,
                                    next_open.to_string(),
                                    None,
                                );
                            }
                            s.live_trigger_id = next_tid.clone();
                            s.live_payload = next_payload.clone();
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
                        Dialog::Trigger {
                            id: "dialog-trigger-1",
                            handle: handle.clone(),
                            payload: Dialog::Payload::new_eq(1u32),
                            class: TRIGGER_CLASS,
                            "Open 1"
                        }
                        Dialog::Trigger {
                            id: "dialog-trigger-2",
                            handle: handle.clone(),
                            payload: Dialog::Payload::new_eq(2u32),
                            class: TRIGGER_CLASS,
                            "Open 2"
                        }
                        Dialog::Trigger {
                            id: "dialog-trigger-3",
                            handle: handle.clone(),
                            payload: Dialog::Payload::new_eq(3u32),
                            class: TRIGGER_CLASS,
                            "Open 3"
                        }
                        button {
                            r#type: "button",
                            class: TRIGGER_CLASS,
                            onclick: move |_| {
                                trigger_id.set(Some(String::from("dialog-trigger-2")));
                                open.set(true);
                            },
                            "Open programmatically"
                        }
                    }
                    Dialog {
                        handle: handle.clone(),
                        open: open(),
                        trigger_id: trigger_id(),
                        #[story(code = "move |next_open| { open.set(next_open); trigger_id.set(if next_open { handle.active_trigger_id() } else { None }); }")]
                        on_open_change: move |next_open: bool| {
                            open.set(next_open);
                            trigger_id.set(if next_open {
                                handle_cb.active_trigger_id()
                            } else {
                                None
                            });
                        },
                        Dialog::Portal {
                            Dialog::Backdrop { class: BACKDROP_CLASS }
                            Dialog::Popup {
                                class: POPUP_CLASS,
                                Dialog::Title { class: TITLE_CLASS, "{active_title}" }
                                #[story(unwrap)]
                                div {
                                    class: "flex justify-end gap-3",
                                    Dialog::Close { class: SECONDARY_BTN_CLASS, "Close" }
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
                if s.live_trigger_id.is_empty() {
                    String::from("none")
                } else {
                    s.live_trigger_id.clone()
                },
            ),
            (
                String::from("active_payload"),
                if s.live_payload.is_empty() {
                    String::from("none")
                } else {
                    s.live_payload.clone()
                },
            ),
        ]
    })
    .erase()
}

// ---------------------------------------------------------------------------
// 4. dialog-open-from-menu (Open from a menu)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Default, StoryControls)]
pub struct DialogOpenFromMenuStoryState {
    /// Live mirror of the controlled Dialog open state (State Inspector only).
    pub live_open: bool,
}

pub fn dialog_open_from_menu_story() -> ErasedStory {
    TypedStory::from_view(
        StoryEntryMeta {
            slug: "dialog-open-from-menu",
            title: "Open from a menu",
            category: STORY_CATEGORY,
            description: "Opens a controlled Dialog from a Menu::Item on_select handler without menu close focus restoration stealing focus from the dialog.",
            component_name: "Dialog",
            source_file: "ui/monoxus/site/src/stories/dialog_story/detached.rs",
            source_line: line!(),
            substories: &[],
        },
        DialogOpenFromMenuStoryState::default(),
        story_rsx! {
            state: |_state: &DialogOpenFromMenuStoryState, ctx|
            imports: [
                "use monoxus::{Dialog, Menu};",
                "use iconoxus::lucide::ChevronDown;",
            ],
            preamble: {
                let mut open = use_signal(|| false);
            },
            stage_setup: {
                let ctx_open = ctx.clone();
                let mut last_open = use_signal(|| false);
                use_effect(move || {
                    let next_open = open();
                    if *last_open.peek() != next_open {
                        last_open.set(next_open);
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
                    }
                });
            },
            rsx: {
                #[story(unwrap)]
                div {
                    class: STAGE_CLASS,
                    Menu {
                        Menu::Trigger {
                            class: MENU_TRIGGER_CLASS,
                            span { "Playlist" }
                            ChevronDown { class: "h-4 w-4 text-muted-foreground", "aria-hidden": "true" }
                        }
                        Menu::Portal {
                            Menu::Positioner {
                                side_offset: 8.0,
                                align: Menu::Align::Start,
                                Menu::Popup {
                                    class: MENU_CONTENT_CLASS,
                                    Menu::Item { class: MENU_ITEM_CLASS, "Play" }
                                    Menu::Item { class: MENU_ITEM_CLASS, "Share" }
                                    Menu::Separator { class: "my-1 h-px bg-border" }
                                    Menu::Item {
                                        class: MENU_ITEM_CLASS,
                                        on_select: move |_| open.set(true),
                                        "Details…"
                                    }
                                }
                            }
                        }
                    }
                    Dialog {
                        open: open(),
                        on_open_change: move |next_open| open.set(next_open),
                        Dialog::Portal {
                            Dialog::Backdrop { class: BACKDROP_CLASS }
                            Dialog::Popup {
                                class: POPUP_CLASS,
                                #[story(unwrap)]
                                div {
                                    class: "flex flex-col gap-1",
                                    Dialog::Title { class: TITLE_CLASS, "Playlist details" }
                                    Dialog::Description {
                                        class: DESC_CLASS,
                                        "This playlist contains 24 songs and was last updated today."
                                    }
                                }
                                #[story(unwrap)]
                                div {
                                    class: "flex justify-end gap-3",
                                    Dialog::Close { class: SECONDARY_BTN_CLASS, "Close" }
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

pub(super) fn detached_stories() -> Vec<ErasedStory> {
    vec![
        dialog_uncontained_story(),
        dialog_detached_triggers_story(),
        dialog_controlled_multiple_triggers_story(),
        dialog_open_from_menu_story(),
    ]
}
