use dioxus::prelude::*;
use iconoxus::lucide::Search;
use monoxus::{Button, Command};
use storybooxus::storycore::{StoryControls, StoryEntryMeta};
use storybooxus::{ErasedStory, TypedStory, story_rsx};

use super::shared::STORY_CATEGORY;
use super::{STAGE_CLASS, story_presentation};

const COMMAND_ROOT_CLASS: &str = "w-full max-w-md overflow-hidden rounded-card-sm border border-border-card bg-background shadow-popover outline-none";
const DIALOG_COMMAND_CLASS: &str = "w-full overflow-hidden rounded-card-sm border border-border-card bg-background shadow-popover outline-none";
const INPUT_ROW_CLASS: &str = "flex items-center gap-2 border-b border-border-card px-3 py-2.5";
const INPUT_CLASS: &str = "w-full bg-transparent text-sm text-foreground outline-none placeholder:text-muted-foreground disabled:cursor-not-allowed disabled:opacity-50";
const LIST_CLASS: &str = "no-scrollbar max-h-64 overflow-y-auto p-1.5";
const EMPTY_CLASS: &str = "py-6 text-center text-xs text-muted-foreground";
const GROUP_CLASS: &str = "space-y-0.5";
const GROUP_HEADING_CLASS: &str = "px-2.5 py-1.5 text-xs font-medium text-muted-foreground";
const ITEM_CLASS: &str = "flex cursor-pointer select-none items-center justify-between rounded-button px-2.5 py-2 text-sm text-foreground transition-colors data-[selected]:bg-muted data-[disabled]:cursor-not-allowed data-[disabled]:opacity-40";
const SHORTCUT_CLASS: &str = "text-xs text-muted-foreground";
const SEPARATOR_CLASS: &str = "my-1.5 h-px bg-border-card";
const TRIGGER_CLASS: &str = "inline-flex h-10 items-center justify-center gap-2 rounded-button border border-border-input bg-background px-4 text-sm font-medium text-foreground shadow-mini transition-colors hover:bg-muted focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-foreground focus-visible:ring-offset-2 focus-visible:ring-offset-background";
const OVERLAY_CLASS: &str = "fixed inset-0 z-50 bg-black/40 backdrop-blur-[1px]";
const DIALOG_CONTENT_CLASS: &str = "pointer-events-auto w-full max-w-md px-4 outline-none";

/// Returns all `Command` Storybooxus stories in catalog order.
pub fn stories() -> Vec<ErasedStory> {
    vec![command_story(), command_dialog_story()]
}

fn format_inspector(value: &str) -> String {
    if value.is_empty() {
        String::from("none")
    } else {
        value.to_string()
    }
}

// ---------------------------------------------------------------------------
// 1. command (Default — Inline Command Palette)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, StoryControls)]
pub struct CommandStoryState {
    #[story(control(label = "Loop Focus", library_value = true, category = "Behavior"))]
    pub loop_focus: bool,
    #[story(control(label = "Vim Bindings", library_value = true, category = "Behavior"))]
    pub vim_bindings: bool,
    #[story(control(label = "Should Filter", library_value = true, category = "Behavior"))]
    pub should_filter: bool,
    #[story(control(
        label = "Disable Pointer Selection",
        library_value = false,
        category = "Behavior"
    ))]
    pub disable_pointer_selection: bool,
    #[story(control(label = "Input Disabled", library_value = false, category = "State"))]
    pub input_disabled: bool,
    /// Currently highlighted value (State Inspector only).
    pub active_value: String,
    /// Last activated command item (State Inspector only).
    pub last_selected: String,
    /// Number of item selections observed (State Inspector only).
    pub select_count: u32,
}

impl Default for CommandStoryState {
    fn default() -> Self {
        Self {
            loop_focus: true,
            vim_bindings: true,
            should_filter: true,
            disable_pointer_selection: false,
            input_disabled: false,
            active_value: String::new(),
            last_selected: String::new(),
            select_count: 0,
        }
    }
}

pub fn command_story() -> ErasedStory {
    TypedStory::from_view(
        StoryEntryMeta {
            slug: "command",
            title: "Default",
            category: STORY_CATEGORY,
            description: "Inline command palette with fuzzy filtering, grouped sections, keyboard navigation, and empty-state feedback.",
            component_name: "Command",
            source_file: "ui/monoxus/site/src/stories/command_story.rs",
            source_line: line!(),
            substories: &[],
        },
        CommandStoryState::default(),
        story_rsx! {
            state: |state: &CommandStoryState, ctx|
            imports: [
                "use iconoxus::lucide::Search;",
                "use monoxus::Command;",
            ],
            preamble: {
                const SUGGESTIONS: [(&str, &[&str], &str); 3] = [
                    ("Calendar", &["schedule", "date", "events"], "G C"),
                    ("Search Emoji", &["icons", "symbols", "faces"], "G E"),
                    ("Calculator", &["math", "compute", "numbers"], "G M"),
                ];
                const SETTINGS: [(&str, &[&str], &str); 3] = [
                    ("Profile", &["account", "user", "avatar"], "⌘ P"),
                    ("Billing", &["plan", "invoice", "payment"], "⌘ B"),
                    ("Settings", &["preferences", "config", "theme"], "⌘ S"),
                ];
            },
            stage_setup: {
                let ctx_value = ctx.clone();
                let ctx_select = ctx.clone();
                let on_item_select = use_callback(move |chosen: String| {
                    ctx_select.update_state(|s, log| {
                        let before = format_inspector(&s.last_selected);
                        s.last_selected = chosen.clone();
                        s.select_count += 1;
                        log.record_transition(0, "item_select", before, chosen, None);
                    });
                });
            },
            rsx: {
                #[story(unwrap)]
                div {
                    class: STAGE_CLASS,
                    Command {
                        label: "Command Menu",
                        #[story(default = false)]
                        loop_focus: state.loop_focus,
                        #[story(default = true)]
                        vim_bindings: state.vim_bindings,
                        #[story(default = true)]
                        should_filter: state.should_filter,
                        #[story(default = false)]
                        disable_pointer_selection: state.disable_pointer_selection,
                        class: COMMAND_ROOT_CLASS,
                        #[story(stage)]
                        on_value_change: move |next: String| {
                            ctx_value.update_state(|s, log| {
                                let before = format_inspector(&s.active_value);
                                s.active_value = next.clone();
                                log.record_transition(
                                    0,
                                    "value_change",
                                    before,
                                    format_inspector(&next),
                                    None,
                                );
                            });
                        },
                        div {
                            class: INPUT_ROW_CLASS,
                            Search { class: "h-4 w-4 shrink-0 text-muted-foreground", "aria-hidden": "true" }
                            Command::Input {
                                placeholder: "Type a command or search...",
                                #[story(default = false)]
                                disabled: state.input_disabled,
                                class: INPUT_CLASS,
                            }
                        }
                        Command::List {
                            class: LIST_CLASS,
                            Command::Viewport {
                                Command::Empty {
                                    class: EMPTY_CLASS,
                                    "No results found."
                                }
                                Command::Group {
                                    value: "suggestions",
                                    class: GROUP_CLASS,
                                    Command::GroupHeading {
                                        class: GROUP_HEADING_CLASS,
                                        "Suggestions"
                                    }
                                    Command::GroupItems {
                                        class: GROUP_CLASS,
                                        for (label, keywords, shortcut) in SUGGESTIONS {
                                            Command::Item {
                                                key: "{label}",
                                                value: label,
                                                keywords: keywords.iter().map(|s| (*s).to_string()).collect::<Vec<_>>(),
                                                class: ITEM_CLASS,
                                                #[story(stage)]
                                                on_select: move |_| on_item_select.call(label.to_string()),
                                                span { "{label}" }
                                                span { class: SHORTCUT_CLASS, "{shortcut}" }
                                            }
                                        }
                                    }
                                }
                                Command::Separator { class: SEPARATOR_CLASS }
                                Command::Group {
                                    value: "settings",
                                    class: GROUP_CLASS,
                                    Command::GroupHeading {
                                        class: GROUP_HEADING_CLASS,
                                        "Settings"
                                    }
                                    Command::GroupItems {
                                        class: GROUP_CLASS,
                                        for (label, keywords, shortcut) in SETTINGS {
                                            Command::Item {
                                                key: "{label}",
                                                value: label,
                                                keywords: keywords.iter().map(|s| (*s).to_string()).collect::<Vec<_>>(),
                                                class: ITEM_CLASS,
                                                #[story(stage)]
                                                on_select: move |_| on_item_select.call(label.to_string()),
                                                span { "{label}" }
                                                span { class: SHORTCUT_CLASS, "{shortcut}" }
                                            }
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
    .with_state_inspector(|state| {
        vec![
            ("active_value".into(), format_inspector(&state.active_value)),
            ("last_selected".into(), format_inspector(&state.last_selected)),
            ("select_count".into(), state.select_count.to_string()),
        ]
    })
    .with_runtime_reset(|state| {
        state.active_value.clear();
        state.last_selected.clear();
        state.select_count = 0;
    })
    .with_default_presentation(story_presentation())
    .erase()
}

// ---------------------------------------------------------------------------
// 2. command-dialog (Dialog)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, StoryControls)]
pub struct CommandDialogStoryState {
    #[story(control(
        label = "Trigger Label",
        binding = "children",
        library_value = "Open Command Menu",
        category = "Content"
    ))]
    pub trigger_label: String,
    #[story(control(label = "Auto Focus Input", library_value = true, category = "Behavior"))]
    pub auto_focus_input: bool,
    #[story(control(label = "Loop Focus", library_value = true, category = "Behavior"))]
    pub loop_focus: bool,
    /// Live dialog open state (State Inspector only).
    pub open: bool,
    /// Last activated command item (State Inspector only).
    pub last_selected: String,
    /// Number of item selections observed (State Inspector only).
    pub select_count: u32,
}

impl Default for CommandDialogStoryState {
    fn default() -> Self {
        Self {
            trigger_label: String::from("Open Command Menu"),
            auto_focus_input: true,
            loop_focus: true,
            open: false,
            last_selected: String::new(),
            select_count: 0,
        }
    }
}

pub fn command_dialog_story() -> ErasedStory {
    TypedStory::from_view(
        StoryEntryMeta {
            slug: "command-dialog",
            title: "Dialog",
            category: STORY_CATEGORY,
            description: "Modal command palette opened from a trigger button with automatic input focus and Escape/outside dismissal.",
            component_name: "Command",
            source_file: "ui/monoxus/site/src/stories/command_story.rs",
            source_line: line!(),
            substories: &[],
        },
        CommandDialogStoryState::default(),
        story_rsx! {
            state: |state: &CommandDialogStoryState, ctx|
            imports: [
                "use iconoxus::lucide::Search;",
                "use monoxus::{Button, Command};",
            ],
            preamble: {
                let mut open = use_signal(|| false);
                const DIALOG_ITEMS: [(&str, &str); 4] = [
                    ("Calendar", "G C"),
                    ("Search Emoji", "G E"),
                    ("Profile", "⌘ P"),
                    ("Settings", "⌘ S"),
                ];
            },
            stage_setup: {
                let ctx_open_trigger = ctx.clone();
                let ctx_open_dialog = ctx.clone();
                let ctx_select = ctx.clone();
                let on_dialog_select = use_callback(move |chosen: String| {
                    ctx_select.update_state(|s, log| {
                        let before = format_inspector(&s.last_selected);
                        s.open = false;
                        s.last_selected = chosen.clone();
                        s.select_count += 1;
                        log.record_transition(0, "item_select", before, chosen, None);
                    });
                });
            },
            rsx: {
                #[story(unwrap)]
                div {
                    class: STAGE_CLASS,
                    Button {
                        class: TRIGGER_CLASS,
                        #[story(code = "move |_| open.set(true)")]
                        on_click: move |_| {
                            open.set(true);
                            ctx_open_trigger.update_state(|s, log| {
                                let before = s.open.to_string();
                                s.open = true;
                                log.record_transition(0, "open_change", before, "true", None);
                            });
                        },
                        "{state.trigger_label}"
                    }
                    Command::Dialog {
                        open: open(),
                        #[story(code = "move |next| open.set(next)")]
                        on_open_change: move |next: bool| {
                            open.set(next);
                            ctx_open_dialog.update_state(|s, log| {
                                let before = s.open.to_string();
                                s.open = next;
                                log.record_transition(
                                    0,
                                    "open_change",
                                    before,
                                    next.to_string(),
                                    None,
                                );
                            });
                        },
                        #[story(default = true)]
                        auto_focus_input: state.auto_focus_input,
                        #[story(default = false)]
                        loop_focus: state.loop_focus,
                        #[story(stage)]
                        overlay_class: OVERLAY_CLASS,
                        #[story(stage)]
                        content_class: DIALOG_CONTENT_CLASS,
                        class: DIALOG_COMMAND_CLASS,
                        div {
                            class: INPUT_ROW_CLASS,
                            Search { class: "h-4 w-4 shrink-0 text-muted-foreground", "aria-hidden": "true" }
                            Command::Input {
                                placeholder: "Type a command or search...",
                                class: INPUT_CLASS,
                            }
                        }
                        Command::List {
                            class: LIST_CLASS,
                            Command::Viewport {
                                Command::Empty {
                                    class: EMPTY_CLASS,
                                    "No results found."
                                }
                                Command::Group {
                                    value: "commands",
                                    class: GROUP_CLASS,
                                    Command::GroupHeading {
                                        class: GROUP_HEADING_CLASS,
                                        "Commands"
                                    }
                                    Command::GroupItems {
                                        class: GROUP_CLASS,
                                        for (label, shortcut) in DIALOG_ITEMS {
                                            Command::Item {
                                                key: "{label}",
                                                value: label,
                                                class: ITEM_CLASS,
                                                #[story(code = "move |_| open.set(false)")]
                                                on_select: move |_| {
                                                    open.set(false);
                                                    on_dialog_select.call(label.to_string());
                                                },
                                                span { "{label}" }
                                                span { class: SHORTCUT_CLASS, "{shortcut}" }
                                            }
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
    .with_state_inspector(|state| {
        vec![
            ("open".into(), state.open.to_string()),
            ("last_selected".into(), format_inspector(&state.last_selected)),
            ("select_count".into(), state.select_count.to_string()),
        ]
    })
    .with_runtime_reset(|state| {
        state.open = false;
        state.last_selected.clear();
        state.select_count = 0;
    })
    .with_default_presentation(story_presentation())
    .erase()
}
