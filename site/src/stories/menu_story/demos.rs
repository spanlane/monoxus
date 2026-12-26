use dioxus::prelude::*;
use iconoxus::lucide::{ChevronDown, ChevronRight, Ellipsis};
use monoxus::Menu;
use storybooxus::storycore::{StoryControls, StoryEntryMeta};
use storybooxus::{ErasedStory, TypedStory, story_rsx};

use super::{
    ANIMATED_POPUP_CLASS, ANIMATED_POSITIONER_CLASS, ANIMATED_VIEWPORT_CLASS, ARROW_CLASS,
    DESTRUCTIVE_ITEM_CLASS, GROUP_LABEL_CLASS, ICON_TRIGGER_CLASS, ITEM_CLASS, POPUP_CLASS,
    POSITIONER_CLASS, SEPARATOR_CLASS, SUBMENU_TRIGGER_CLASS, TRIGGER_CLASS, format_opt_inspector,
};
use crate::stories::shared::STORY_CATEGORY;
use crate::stories::{STAGE_CLASS, story_presentation};

// ---------------------------------------------------------------------------
// 6. menu-nested (Nested menu)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, StoryControls)]
pub struct MenuNestedStoryState {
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
    #[story(control(
        label = "Close Parent On Esc",
        library_value = false,
        category = "Dismissal"
    ))]
    pub close_parent_on_esc: bool,
    /// Live mirror of root Menu open state (State Inspector only).
    pub live_open: bool,
    /// Live mirror of nested Submenu open state (State Inspector only).
    pub live_submenu_open: bool,
}

impl Default for MenuNestedStoryState {
    fn default() -> Self {
        Self {
            open_on_hover: true,
            delay: 100,
            close_delay: 0,
            close_parent_on_esc: false,
            live_open: false,
            live_submenu_open: false,
        }
    }
}

pub fn menu_nested_story() -> ErasedStory {
    TypedStory::from_view(
        StoryEntryMeta {
            slug: "menu-nested",
            title: "Nested menu",
            category: STORY_CATEGORY,
            description: "Nested submenu composed with `Menu::SubmenuRoot`, `Menu::SubmenuTrigger`, and nested `Menu::Portal`/`Menu::Positioner`/`Menu::Popup`.",
            component_name: "Menu",
            source_file: "ui/monoxus/site/src/stories/menu_story/demos.rs",
            source_line: line!(),
            substories: &[],
        },
        MenuNestedStoryState::default(),
        story_rsx! {
            state: |state: &MenuNestedStoryState, ctx|
            imports: [
                "use iconoxus::lucide::{ChevronDown, ChevronRight};",
                "use monoxus::Menu;",
            ],
            stage_setup: {
                let ctx_open = ctx.clone();
                let ctx_sub = ctx.clone();
            },
            rsx: {
                #[story(unwrap)]
                div {
                    class: STAGE_CLASS,
                    Menu {
                        #[story(default = false)]
                        close_parent_on_esc: state.close_parent_on_esc,
                        #[story(stage)]
                        on_open_change: move |next_open: bool| {
                            ctx_open.update_state(|s, log| {
                                let before = s.live_open.to_string();
                                s.live_open = next_open;
                                log.record_transition(0, "open_change", before, next_open.to_string(), None);
                            });
                        },
                        Menu::Trigger {
                            class: TRIGGER_CLASS,
                            "Song"
                            ChevronDown { class: "size-4", "aria-hidden": "true" }
                        }
                        Menu::Portal {
                            Menu::Positioner {
                                side_offset: 8.0,
                                align: Menu::Align::Start,
                                class: POSITIONER_CLASS,
                                Menu::Popup {
                                    class: POPUP_CLASS,
                                    Menu::Item { class: ITEM_CLASS, "Add to Library" }
                                    Menu::SubmenuRoot {
                                        #[story(stage)]
                                        on_open_change: move |next_open: bool| {
                                            ctx_sub.update_state(|s, log| {
                                                let before = s.live_submenu_open.to_string();
                                                s.live_submenu_open = next_open;
                                                log.record_transition(0, "submenu_open", before, next_open.to_string(), None);
                                            });
                                        },
                                        Menu::SubmenuTrigger {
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
                                        Menu::Portal {
                                            Menu::Positioner {
                                                side_offset: -4.0,
                                                align_offset: -4.0,
                                                class: POSITIONER_CLASS,
                                                Menu::Popup {
                                                    class: POPUP_CLASS,
                                                    Menu::Item { class: ITEM_CLASS, "Get Up!" }
                                                    Menu::Item { class: ITEM_CLASS, "Inside Out" }
                                                    Menu::Item { class: ITEM_CLASS, "Night Beats" }
                                                    Menu::Separator { class: SEPARATOR_CLASS }
                                                    Menu::Item { class: ITEM_CLASS, "New playlist…" }
                                                }
                                            }
                                        }
                                    }
                                    Menu::Separator { class: SEPARATOR_CLASS }
                                    Menu::Item { class: ITEM_CLASS, "Play Next" }
                                    Menu::Item { class: ITEM_CLASS, "Play Last" }
                                    Menu::Separator { class: SEPARATOR_CLASS }
                                    Menu::Item { class: ITEM_CLASS, "Favorite" }
                                    Menu::Item { class: ITEM_CLASS, "Share" }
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
    })
    .with_state_inspector(|s| {
        vec![
            (String::from("open"), s.live_open.to_string()),
            (String::from("submenu_open"), s.live_submenu_open.to_string()),
        ]
    })
    .erase()
}

// ---------------------------------------------------------------------------
// 7. menu-detached-triggers (Detached triggers)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Default, StoryControls)]
pub struct MenuDetachedTriggersStoryState {
    /// Live mirror of the Menu open state (State Inspector only).
    pub live_open: bool,
}

pub fn menu_detached_triggers_story() -> ErasedStory {
    TypedStory::from_view(
        StoryEntryMeta {
            slug: "menu-detached-triggers",
            title: "Detached triggers",
            category: STORY_CATEGORY,
            description: "External `Menu::Trigger` connected to a separate `Menu` root via `Menu::use_handle::<()>()`.",
            component_name: "Menu",
            source_file: "ui/monoxus/site/src/stories/menu_story/demos.rs",
            source_line: line!(),
            substories: &[],
        },
        MenuDetachedTriggersStoryState::default(),
        story_rsx! {
            state: |_state: &MenuDetachedTriggersStoryState, ctx|
            imports: [
                "use iconoxus::lucide::Ellipsis;",
                "use monoxus::Menu;",
            ],
            preamble: {
                let handle = Menu::use_handle::<()>();
            },
            stage_setup: {
                let ctx_open = ctx.clone();
            },
            rsx: {
                #[story(unwrap)]
                div {
                    class: STAGE_CLASS,
                    Menu::Trigger {
                        handle: handle.clone(),
                        "aria-label": "Project actions",
                        class: ICON_TRIGGER_CLASS,
                        Ellipsis { class: "size-4", "aria-hidden": "true" }
                    }
                    Menu {
                        handle: handle.clone(),
                        #[story(stage)]
                        on_open_change: move |next_open: bool| {
                            ctx_open.update_state(|s, log| {
                                let before = s.live_open.to_string();
                                s.live_open = next_open;
                                log.record_transition(0, "open_change", before, next_open.to_string(), None);
                            });
                        },
                        Menu::Portal {
                            Menu::Positioner {
                                side_offset: 8.0,
                                align: Menu::Align::Start,
                                class: POSITIONER_CLASS,
                                Menu::Popup {
                                    class: POPUP_CLASS,
                                    Menu::Item { class: ITEM_CLASS, "Rename" }
                                    Menu::Item { class: ITEM_CLASS, "Duplicate" }
                                    Menu::Item { class: ITEM_CLASS, "Move to folder" }
                                    Menu::Separator { class: SEPARATOR_CLASS }
                                    Menu::Item { class: ITEM_CLASS, "Archive" }
                                    Menu::Item { class: DESTRUCTIVE_ITEM_CLASS, "Delete" }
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
    })
    .with_state_inspector(|s| vec![(String::from("open"), s.live_open.to_string())])
    .erase()
}

// ---------------------------------------------------------------------------
// 8. menu-controlled-multiple-triggers (Controlled mode with multiple triggers)
// ---------------------------------------------------------------------------

#[component]
pub fn MenuControlledMultiItems() -> Element {
    let active_key = Menu::use_payload::<String>().unwrap_or_else(|| String::from("library"));
    if active_key == "playback" {
        rsx! {
            Menu::Item { class: ITEM_CLASS, "Play" }
            Menu::Item { class: ITEM_CLASS, "Add to queue" }
        }
    } else if active_key == "share" {
        rsx! {
            Menu::Item { class: ITEM_CLASS, "Share" }
            Menu::Item { class: ITEM_CLASS, "Copy link" }
        }
    } else {
        rsx! {
            Menu::Item { class: ITEM_CLASS, "Add to library" }
            Menu::Item { class: ITEM_CLASS, "Add to favorites" }
        }
    }
}

#[derive(Debug, Clone, PartialEq, Default, StoryControls)]
pub struct MenuControlledMultiStoryState {
    /// Live mirror of the controlled open state (State Inspector only).
    pub live_open: bool,
    /// Live mirror of the active trigger ID (State Inspector only).
    pub live_trigger_id: String,
    /// Live mirror of the active payload key (State Inspector only).
    pub live_payload: String,
}

pub fn menu_controlled_multiple_triggers_story() -> ErasedStory {
    TypedStory::from_view(
        StoryEntryMeta {
            slug: "menu-controlled-multiple-triggers",
            title: "Controlled mode with multiple triggers",
            category: STORY_CATEGORY,
            description: "Controlled `open` and `trigger_id` with three detached `Menu::Trigger` buttons, typed payloads, and an external programmatic trigger button.",
            component_name: "Menu",
            source_file: "ui/monoxus/site/src/stories/menu_story/demos.rs",
            source_line: line!(),
            substories: &[],
        },
        MenuControlledMultiStoryState::default(),
        story_rsx! {
            state: |_state: &MenuControlledMultiStoryState, ctx|
            imports: [
                "use monoxus::Menu;",
            ],
            preamble: {
                let handle = Menu::use_handle::<String>();
                let mut open = use_signal(|| false);
                let mut trigger_id = use_signal(|| Option::<String>::None);
            },
            stage_setup: {
                let handle_on_change = handle.clone();
                let handle_fx = handle.clone();
                let ctx_open = ctx.clone();
                let ctx_fx = ctx.clone();
                let mut last_sync = use_signal(|| (false, String::new(), String::new()));
                use_effect(move || {
                    let is_open = handle_fx.is_open();
                    let tid = handle_fx.active_trigger_id().unwrap_or_default();
                    let payload = handle_fx.payload().unwrap_or_default();
                    let next = (is_open, tid.clone(), payload.clone());
                    if *last_sync.peek() != next {
                        last_sync.set(next);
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
                        Menu::Trigger {
                            id: "menu-trigger-1",
                            handle: handle.clone(),
                            payload: Menu::Payload::new_eq(String::from("library")),
                            class: TRIGGER_CLASS,
                            "Library"
                        }
                        Menu::Trigger {
                            id: "menu-trigger-2",
                            handle: handle.clone(),
                            payload: Menu::Payload::new_eq(String::from("playback")),
                            class: TRIGGER_CLASS,
                            "Playback"
                        }
                        Menu::Trigger {
                            id: "menu-trigger-3",
                            handle: handle.clone(),
                            payload: Menu::Payload::new_eq(String::from("share")),
                            class: TRIGGER_CLASS,
                            "Share"
                        }
                        button {
                            r#type: "button",
                            class: TRIGGER_CLASS,
                            onclick: move |_| {
                                trigger_id.set(Some(String::from("menu-trigger-2")));
                                open.set(true);
                            },
                            "Open playback (controlled)"
                        }
                    }
                    Menu {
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
                                log.record_transition(0, "open_change", before, next_open.to_string(), None);
                            });
                        },
                        Menu::Portal {
                            Menu::Positioner {
                                side_offset: 8.0,
                                align: Menu::Align::Start,
                                class: POSITIONER_CLASS,
                                Menu::Popup {
                                    class: POPUP_CLASS,
                                    MenuControlledMultiItems {}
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
// 9. menu-arrow (Arrow)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, StoryControls)]
pub struct MenuArrowStoryState {
    #[story(control(
        label = "Arrow Width",
        min = 6.0,
        max = 24.0,
        step = 1.0,
        library_value = 10.0,
        category = "Positioning"
    ))]
    pub width: f32,
    #[story(control(
        label = "Arrow Height",
        min = 3.0,
        max = 16.0,
        step = 1.0,
        library_value = 5.0,
        category = "Positioning"
    ))]
    pub height: f32,
    /// Live mirror of the Menu open state (State Inspector only).
    pub live_open: bool,
}

impl Default for MenuArrowStoryState {
    fn default() -> Self {
        Self {
            width: 10.0,
            height: 5.0,
            live_open: false,
        }
    }
}

pub fn menu_arrow_story() -> ErasedStory {
    TypedStory::from_view(
        StoryEntryMeta {
            slug: "menu-arrow",
            title: "Arrow",
            category: STORY_CATEGORY,
            description: "Floating menu with `Menu::Arrow` inside `Menu::Popup`, side-aware arrow rotation, and configurable arrow dimensions.",
            component_name: "Menu",
            source_file: "ui/monoxus/site/src/stories/menu_story/demos.rs",
            source_line: line!(),
            substories: &[],
        },
        MenuArrowStoryState::default(),
        story_rsx! {
            state: |state: &MenuArrowStoryState, ctx|
            imports: [
                "use iconoxus::lucide::ChevronDown;",
                "use monoxus::Menu;",
            ],
            stage_setup: {
                let ctx_open = ctx.clone();
            },
            rsx: {
                #[story(unwrap)]
                div {
                    class: STAGE_CLASS,
                    Menu {
                        #[story(stage)]
                        on_open_change: move |next_open: bool| {
                            ctx_open.update_state(|s, log| {
                                let before = s.live_open.to_string();
                                s.live_open = next_open;
                                log.record_transition(0, "open_change", before, next_open.to_string(), None);
                            });
                        },
                        Menu::Trigger {
                            class: TRIGGER_CLASS,
                            "Song"
                            ChevronDown { class: "size-4", "aria-hidden": "true" }
                        }
                        Menu::Portal {
                            Menu::Positioner {
                                side_offset: 8.0,
                                class: POSITIONER_CLASS,
                                Menu::Popup {
                                    class: POPUP_CLASS,
                                    Menu::Arrow {
                                        #[story(default = 10.0_f32)]
                                        width: state.width,
                                        #[story(default = 5.0_f32)]
                                        height: state.height,
                                        class: ARROW_CLASS,
                                    }
                                    Menu::Item { class: ITEM_CLASS, "Add to Library" }
                                    Menu::Item { class: ITEM_CLASS, "Add to Playlist" }
                                    Menu::Separator { class: SEPARATOR_CLASS }
                                    Menu::Item { class: ITEM_CLASS, "Play Next" }
                                    Menu::Item { class: ITEM_CLASS, "Play Last" }
                                    Menu::Separator { class: SEPARATOR_CLASS }
                                    Menu::Item { class: ITEM_CLASS, "Favorite" }
                                    Menu::Item { class: ITEM_CLASS, "Share" }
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
    })
    .with_state_inspector(|s| vec![(String::from("open"), s.live_open.to_string())])
    .erase()
}

// ---------------------------------------------------------------------------
// 10. menu-animating (Animating the Menu)
// ---------------------------------------------------------------------------

#[component]
pub fn MenuAnimatingPanel() -> Element {
    let active_panel = Menu::use_payload::<String>().unwrap_or_else(|| String::from("library"));
    if active_panel == "playback" {
        rsx! {
            Menu::Group {
                Menu::GroupLabel { class: GROUP_LABEL_CLASS, "Playback" }
                Menu::Item { class: ITEM_CLASS, "Play now" }
                Menu::Item { class: ITEM_CLASS, "Add to queue" }
            }
            Menu::Separator { class: SEPARATOR_CLASS }
            Menu::Group {
                Menu::Item { class: ITEM_CLASS, "Play next" }
                Menu::Item { class: ITEM_CLASS, "Play last" }
                Menu::Item { class: ITEM_CLASS, "Sleep timer" }
            }
        }
    } else if active_panel == "share" {
        rsx! {
            Menu::Group {
                Menu::GroupLabel { class: GROUP_LABEL_CLASS, "Share" }
                Menu::Item { class: ITEM_CLASS, "Copy link" }
                Menu::Item { class: ITEM_CLASS, "Copy embed code" }
            }
            Menu::Separator { class: SEPARATOR_CLASS }
            Menu::Group {
                Menu::Item { class: ITEM_CLASS, "Share to contacts" }
                Menu::Item { class: ITEM_CLASS, "Share to social" }
            }
        }
    } else {
        rsx! {
            Menu::Group {
                Menu::GroupLabel { class: GROUP_LABEL_CLASS, "Library" }
                Menu::Item { class: ITEM_CLASS, "Add to library" }
                Menu::Item { class: ITEM_CLASS, "Add to favorites" }
            }
            Menu::Separator { class: SEPARATOR_CLASS }
            Menu::Group {
                Menu::Item { class: ITEM_CLASS, "Create playlist" }
                Menu::Item { class: ITEM_CLASS, "Create station" }
            }
        }
    }
}

#[derive(Debug, Clone, PartialEq, Default, StoryControls)]
pub struct MenuAnimatingStoryState {
    /// Live mirror of the Menu open state (State Inspector only).
    pub live_open: bool,
    /// Live mirror of the active panel key (State Inspector only).
    pub live_panel: String,
}

pub fn menu_animating_story() -> ErasedStory {
    TypedStory::from_view(
        StoryEntryMeta {
            slug: "menu-animating",
            title: "Animating the Menu",
            category: STORY_CATEGORY,
            description: "Multi-trigger non-modal Menu using `Menu::Positioner`, `Menu::Popup`, and `Menu::Viewport` to morph position, size, and directional content between Library, Playback, and Share menus.",
            component_name: "Menu",
            source_file: "ui/monoxus/site/src/stories/menu_story/demos.rs",
            source_line: line!(),
            substories: &[],
        },
        MenuAnimatingStoryState::default(),
        story_rsx! {
            state: |_state: &MenuAnimatingStoryState, ctx|
            imports: [
                "use monoxus::Menu;",
            ],
            preamble: {
                let handle = Menu::use_handle::<String>();
            },
            stage_setup: {
                let handle_fx = handle.clone();
                let ctx_open = ctx.clone();
                let ctx_fx = ctx.clone();
                let mut last_panel = use_signal(String::new);
                use_effect(move || {
                    let panel = handle_fx.payload().unwrap_or_default();
                    if *last_panel.peek() != panel {
                        last_panel.set(panel.clone());
                        ctx_fx.update_state(|s, log| {
                            if s.live_panel == panel {
                                return;
                            }
                            let before = format_opt_inspector(&s.live_panel);
                            s.live_panel = panel.clone();
                            log.record_transition(
                                0,
                                "panel_change",
                                before,
                                format_opt_inspector(&panel),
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
                    div {
                        class: "flex flex-wrap items-center justify-center gap-2",
                        Menu::Trigger {
                            handle: handle.clone(),
                            payload: Menu::Payload::new_eq(String::from("library")),
                            class: TRIGGER_CLASS,
                            "Library"
                        }
                        Menu::Trigger {
                            handle: handle.clone(),
                            payload: Menu::Payload::new_eq(String::from("playback")),
                            class: TRIGGER_CLASS,
                            "Playback"
                        }
                        Menu::Trigger {
                            handle: handle.clone(),
                            payload: Menu::Payload::new_eq(String::from("share")),
                            class: TRIGGER_CLASS,
                            "Share"
                        }
                    }
                    Menu {
                        handle: handle.clone(),
                        modal: false,
                        #[story(stage)]
                        on_open_change: move |next_open: bool| {
                            ctx_open.update_state(|s, log| {
                                let before = s.live_open.to_string();
                                s.live_open = next_open;
                                log.record_transition(0, "open_change", before, next_open.to_string(), None);
                            });
                        },
                        Menu::Portal {
                            Menu::Positioner {
                                side_offset: 8.0,
                                align: Menu::Align::Start,
                                class: ANIMATED_POSITIONER_CLASS,
                                Menu::Popup {
                                    class: ANIMATED_POPUP_CLASS,
                                    Menu::Viewport {
                                        class: ANIMATED_VIEWPORT_CLASS,
                                        MenuAnimatingPanel {}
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
        s.live_panel = String::new();
    })
    .with_state_inspector(|s| {
        vec![
            (String::from("open"), s.live_open.to_string()),
            (
                String::from("active_panel"),
                format_opt_inspector(&s.live_panel),
            ),
        ]
    })
    .erase()
}
