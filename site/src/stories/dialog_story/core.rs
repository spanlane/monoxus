use dioxus::prelude::*;
use iconoxus::lucide::X;
use monoxus::Dialog;
use storybooxus::storycore::{StoryChoice, StoryControls, StoryEntryMeta};
use storybooxus::{ErasedStory, TypedStory, story_rsx};

use crate::stories::shared::{DismissBehaviorChoice, STORY_CATEGORY};
use crate::stories::{STAGE_CLASS, story_presentation};

const TRIGGER_CLASS: &str = "inline-flex h-10 items-center justify-center rounded-button bg-dark px-4 text-sm font-medium text-background shadow-btn transition-colors hover:bg-dark/90 active:bg-dark/80 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-foreground focus-visible:ring-offset-2 focus-visible:ring-offset-background disabled:pointer-events-none disabled:opacity-50";
const SECONDARY_BTN_CLASS: &str = "inline-flex h-9 items-center justify-center rounded-button border border-border-input bg-background px-3.5 text-sm font-medium text-foreground shadow-mini transition-colors hover:bg-muted active:bg-muted/80 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-foreground focus-visible:ring-offset-2 focus-visible:ring-offset-background disabled:pointer-events-none disabled:opacity-50";
const X_CLOSE_CLASS: &str = "absolute -top-1 -right-1 inline-flex h-8 w-8 items-center justify-center rounded-button text-muted-foreground transition-colors hover:bg-muted hover:text-foreground focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-foreground focus-visible:ring-offset-2 focus-visible:ring-offset-background disabled:pointer-events-none disabled:opacity-50";
const TITLE_CLASS: &str = "text-base font-semibold tracking-tight text-foreground";
const DESC_CLASS: &str = "text-sm text-muted-foreground";
const LABEL_CLASS: &str = "text-sm font-medium text-foreground";
const INPUT_CLASS: &str = "h-9 w-full rounded-input border border-border-input bg-background px-3 text-sm text-foreground placeholder:text-muted-foreground focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-foreground focus-visible:ring-offset-2 focus-visible:ring-offset-background";
const LINK_CLASS: &str = "text-foreground underline underline-offset-[0.16em] decoration-[1px] hover:no-underline focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-foreground focus-visible:ring-offset-2 focus-visible:ring-offset-background";

const BACKDROP_CLASS: &str = "fixed inset-0 z-50 bg-black [--backdrop-opacity:0.2] dark:[--backdrop-opacity:0.7] opacity-[var(--backdrop-opacity)] transition-opacity duration-150 data-[starting-style]:opacity-0 data-[ending-style]:opacity-0";
const VIEWPORT_CLASS: &str = "fixed inset-0 z-50";
const NON_MODAL_VIEWPORT_CLASS: &str = "fixed inset-0 z-50 pointer-events-none";

const POPUP_CLASS: &str = "fixed top-1/2 left-1/2 z-50 -mt-8 flex w-96 max-w-[calc(100%-3rem)] -translate-x-1/2 -translate-y-1/2 flex-col gap-4 rounded-card border border-border-card bg-background p-6 text-foreground shadow-popover outline-none transition-[scale,opacity] duration-150 ease-out data-[starting-style]:scale-95 data-[starting-style]:opacity-0 data-[ending-style]:scale-95 data-[ending-style]:opacity-0";
const NON_MODAL_POPUP_CLASS: &str = "fixed top-1/2 left-1/2 z-50 -mt-8 flex w-96 max-w-[calc(100%-3rem)] -translate-x-1/2 -translate-y-1/2 flex-col gap-4 rounded-card border border-border-card bg-background p-6 text-foreground shadow-popover outline-none pointer-events-auto transition-[scale,opacity] duration-150 ease-out data-[starting-style]:scale-95 data-[starting-style]:opacity-0 data-[ending-style]:scale-95 data-[ending-style]:opacity-0";

const NESTED_POPUP_CLASS: &str = "fixed top-[calc(50%+1.25rem*var(--nested-dialogs))] left-1/2 z-50 -mt-8 flex w-96 max-w-[calc(100%-3rem)] -translate-x-1/2 -translate-y-1/2 flex-col gap-4 scale-[calc(1-0.1*var(--nested-dialogs))] rounded-card border border-border-card bg-background p-6 text-foreground shadow-popover outline-none transition-[top,scale,opacity] duration-150 ease-out after:pointer-events-none after:absolute after:inset-0 after:rounded-card after:bg-black/5 after:opacity-0 after:transition-opacity after:duration-150 after:ease-out after:content-[''] data-[nested-dialog-open]:after:opacity-100 data-[starting-style]:top-[calc(50%+0.25rem+1.25rem*var(--nested-dialogs))] data-[starting-style]:scale-[0.96] data-[starting-style]:opacity-0 data-[ending-style]:top-[calc(50%+0.25rem+1.25rem*var(--nested-dialogs))] data-[ending-style]:scale-[0.96] data-[ending-style]:opacity-0";

const OUTSIDE_SCROLL_BACKDROP_CLASS: &str = "fixed inset-0 z-50 bg-black [--backdrop-opacity:0.2] dark:[--backdrop-opacity:0.7] opacity-[var(--backdrop-opacity)] transition-opacity duration-[600ms] ease-[cubic-bezier(0.23,1,0.32,1)] data-[starting-style]:opacity-0 data-[ending-style]:opacity-0 data-[ending-style]:duration-[350ms] data-[ending-style]:ease-[cubic-bezier(0.375,0.015,0.545,0.455)]";
const OUTSIDE_SCROLL_VIEWPORT_CLASS: &str = "fixed inset-0 z-50 overflow-y-auto overscroll-contain";
const OUTSIDE_SCROLL_POPUP_CLASS: &str = "relative mx-auto my-16 flex w-[min(40rem,calc(100vw-2rem))] flex-col gap-4 rounded-card border border-border-card bg-background p-6 text-foreground shadow-popover outline-none transition-[translate] duration-[700ms] ease-[cubic-bezier(0.45,1.005,0,1.005)] data-[starting-style]:translate-y-[100dvh] data-[ending-style]:translate-y-[100dvh] data-[ending-style]:duration-[350ms] data-[ending-style]:ease-[cubic-bezier(0.375,0.015,0.545,0.455)] motion-reduce:transition-none";

const INSIDE_SCROLL_VIEWPORT_CLASS: &str = "fixed inset-0 z-50 flex items-center justify-center overflow-hidden p-4";
const INSIDE_SCROLL_POPUP_CLASS: &str = "relative flex w-[min(40rem,calc(100%-2rem))] max-h-full max-w-full min-h-0 flex-col rounded-card border border-border-card bg-background text-foreground shadow-popover outline-none transition-[scale,opacity] duration-150 ease-out data-[starting-style]:scale-95 data-[starting-style]:opacity-0 data-[ending-style]:scale-95 data-[ending-style]:opacity-0";

/// Modality choice for `DialogRoot::modal`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, StoryChoice)]
pub enum DialogModalChoice {
    #[default]
    Modal,
    NonModal,
    TrapFocus,
}

impl DialogModalChoice {
    pub const fn to_dialog_mode(self) -> Dialog::Mode {
        match self {
            Self::Modal => Dialog::Mode::Modal,
            Self::NonModal => Dialog::Mode::NonModal,
            Self::TrapFocus => Dialog::Mode::TrapFocus,
        }
    }

    pub fn rsx_expr(self) -> String {
        format!("Dialog::Mode::{}", self.rsx_variant())
    }
}

// ---------------------------------------------------------------------------
// 1. dialog (Default — Hero)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, StoryControls)]
pub struct DialogStoryState {
    #[story(control(
        label = "Trigger Label",
        binding = "children",
        library_value = "View notifications",
        category = "Content"
    ))]
    pub trigger_label: String,
    #[story(control(
        label = "Title",
        binding = "children",
        library_value = "Notifications",
        category = "Content"
    ))]
    pub title: String,
    #[story(control(
        label = "Description",
        binding = "children",
        library_value = "You are all caught up. Good job!",
        category = "Content"
    ))]
    pub description: String,
    #[story(control(
        label = "Close Label",
        binding = "children",
        library_value = "Close",
        category = "Content"
    ))]
    pub close_label: String,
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
        label = "Modal",
        library_value = DialogModalChoice::Modal,
        category = "Behavior"
    ))]
    pub modal: DialogModalChoice,
    #[story(control(
        label = "Disable Pointer Dismissal",
        library_value = false,
        category = "Dismissal"
    ))]
    pub disable_pointer_dismissal: bool,
    #[story(control(
        label = "Escape Key Behavior",
        library_value = DismissBehaviorChoice::Close,
        category = "Dismissal"
    ))]
    pub escape_key_down_behavior: DismissBehaviorChoice,
    #[story(control(
        label = "Interact Outside Behavior",
        library_value = DismissBehaviorChoice::Close,
        category = "Dismissal"
    ))]
    pub interact_outside_behavior: DismissBehaviorChoice,
    /// Live mirror of the uncontrolled Dialog open state (State Inspector only).
    pub live_open: bool,
    /// Cumulative number of open transitions (State Inspector only).
    pub live_open_count: usize,
}

impl Default for DialogStoryState {
    fn default() -> Self {
        Self {
            trigger_label: String::from("View notifications"),
            title: String::from("Notifications"),
            description: String::from("You are all caught up. Good job!"),
            close_label: String::from("Close"),
            trigger_disabled: false,
            close_disabled: false,
            modal: DialogModalChoice::Modal,
            disable_pointer_dismissal: false,
            escape_key_down_behavior: DismissBehaviorChoice::Close,
            interact_outside_behavior: DismissBehaviorChoice::Close,
            live_open: false,
            live_open_count: 0,
        }
    }
}

pub fn dialog_story() -> ErasedStory {
    TypedStory::from_view(
        StoryEntryMeta {
            slug: "dialog",
            title: "Default",
            category: STORY_CATEGORY,
            description: "Modal and non-modal dialog overlay with Backdrop, Viewport, and Popup parts, focus trapping, and configurable dismissal policies.",
            component_name: "Dialog",
            source_file: "ui/monoxus/site/src/stories/dialog_story/core.rs",
            source_line: line!(),
            substories: &[],
        },
        DialogStoryState::default(),
        story_rsx! {
            state: |state: &DialogStoryState, ctx|
            imports: [
                "use monoxus::Dialog;",
            ],
            setup: {
                let non_modal = state.modal == DialogModalChoice::NonModal;
                let viewport_class = if non_modal {
                    NON_MODAL_VIEWPORT_CLASS
                } else {
                    VIEWPORT_CLASS
                };
                let popup_class = if non_modal {
                    NON_MODAL_POPUP_CLASS
                } else {
                    POPUP_CLASS
                };
            },
            stage_setup: {
                let ctx_open = ctx.clone();
            },
            rsx: {
                #[story(unwrap)]
                div {
                    class: STAGE_CLASS,
                    Dialog {
                        #[story(
                            default_if = state.modal == DialogModalChoice::Modal,
                            code = state.modal.rsx_expr()
                        )]
                        modal: state.modal.to_dialog_mode(),
                        #[story(default = false)]
                        disable_pointer_dismissal: state.disable_pointer_dismissal,
                        #[story(stage)]
                        on_open_change: move |next_open: bool| {
                            ctx_open.update_state(|s, log| {
                                let before = s.live_open.to_string();
                                s.live_open = next_open;
                                if next_open {
                                    s.live_open_count += 1;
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

                        Dialog::Trigger {
                            #[story(default = false)]
                            disabled: state.trigger_disabled,
                            class: TRIGGER_CLASS,
                            "{state.trigger_label}"
                        }

                        Dialog::Portal {
                            Dialog::Backdrop { class: BACKDROP_CLASS }
                            Dialog::Viewport {
                                class: viewport_class,
                                Dialog::Popup {
                                    #[story(
                                        default_if = state.escape_key_down_behavior == DismissBehaviorChoice::Close,
                                        code = state.escape_key_down_behavior.rsx_expr("Dialog::DismissBehavior")
                                    )]
                                    escape_key_down_behavior: state.escape_key_down_behavior.to_dismiss_behavior(),
                                    #[story(
                                        default_if = state.interact_outside_behavior == DismissBehaviorChoice::Close,
                                        code = state.interact_outside_behavior.rsx_expr("Dialog::DismissBehavior")
                                    )]
                                    interact_outside_behavior: state.interact_outside_behavior.to_dismiss_behavior(),
                                    class: popup_class,
                                    #[story(unwrap)]
                                    div {
                                        class: "flex flex-col gap-1",
                                        Dialog::Title { class: TITLE_CLASS, "{state.title}" }
                                        Dialog::Description { class: DESC_CLASS, "{state.description}" }
                                    }
                                    #[story(unwrap)]
                                    div {
                                        class: "flex justify-end gap-3",
                                        Dialog::Close {
                                            #[story(default = false)]
                                            disabled: state.close_disabled,
                                            class: SECONDARY_BTN_CLASS,
                                            "{state.close_label}"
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
        s.live_open_count = 0;
    })
    .with_state_inspector(|s| {
        vec![
            (String::from("open"), s.live_open.to_string()),
            (String::from("open_count"), s.live_open_count.to_string()),
        ]
    })
    .erase()
}

// ---------------------------------------------------------------------------
// 2. dialog-nested (Nested dialogs)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Default, StoryControls)]
pub struct DialogNestedStoryState {
    /// Live mirror of the parent Dialog open state (State Inspector only).
    pub live_open: bool,
    /// Live mirror of the nested Dialog open state (State Inspector only).
    pub live_nested_open: bool,
}

pub fn dialog_nested_story() -> ErasedStory {
    TypedStory::from_view(
        StoryEntryMeta {
            slug: "dialog-nested",
            title: "Nested dialogs",
            category: STORY_CATEGORY,
            description: "Stacked nested dialogs driven by the --nested-dialogs CSS variable and data-nested-dialog-open attribute.",
            component_name: "Dialog",
            source_file: "ui/monoxus/site/src/stories/dialog_story/core.rs",
            source_line: line!(),
            substories: &[],
        },
        DialogNestedStoryState::default(),
        story_rsx! {
            state: |_state: &DialogNestedStoryState, ctx|
            imports: [
                "use monoxus::Dialog;",
            ],
            stage_setup: {
                let ctx_open = ctx.clone();
                let ctx_nested = ctx.clone();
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

                        Dialog::Trigger { class: TRIGGER_CLASS, "View notifications" }

                        Dialog::Portal {
                            Dialog::Backdrop { class: BACKDROP_CLASS }
                            Dialog::Viewport {
                                class: VIEWPORT_CLASS,
                                Dialog::Popup {
                                    class: NESTED_POPUP_CLASS,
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
                                        class: "flex items-center gap-3",
                                        Dialog {
                                            #[story(stage)]
                                            on_open_change: move |next_open: bool| {
                                                ctx_nested.update_state(|s, log| {
                                                    let before = s.live_nested_open.to_string();
                                                    s.live_nested_open = next_open;
                                                    log.record_transition(
                                                        0,
                                                        "nested_open_change",
                                                        before,
                                                        next_open.to_string(),
                                                        None,
                                                    );
                                                });
                                            },

                                            Dialog::Trigger { class: SECONDARY_BTN_CLASS, "Customize" }

                                            Dialog::Portal {
                                                Dialog::Viewport {
                                                    class: VIEWPORT_CLASS,
                                                    Dialog::Popup {
                                                        class: NESTED_POPUP_CLASS,
                                                        #[story(unwrap)]
                                                        div {
                                                            class: "flex flex-col gap-1",
                                                            Dialog::Title {
                                                                class: TITLE_CLASS,
                                                                "Customize notifications"
                                                            }
                                                            Dialog::Description {
                                                                class: DESC_CLASS,
                                                                "Review your settings here."
                                                            }
                                                        }
                                                        #[story(unwrap)]
                                                        div {
                                                            class: "flex items-center justify-end gap-3",
                                                            Dialog::Close {
                                                                class: SECONDARY_BTN_CLASS,
                                                                "Close"
                                                            }
                                                        }
                                                    }
                                                }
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
    .with_default_presentation(story_presentation())
    .with_runtime_reset(|s| {
        s.live_open = false;
        s.live_nested_open = false;
    })
    .with_state_inspector(|s| {
        vec![
            (String::from("open"), s.live_open.to_string()),
            (String::from("nested_open"), s.live_nested_open.to_string()),
        ]
    })
    .erase()
}

// ---------------------------------------------------------------------------
// 3. dialog-focus-management (Custom focus management)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Default, StoryControls)]
pub struct DialogFocusManagementStoryState {
    /// Live mirror of the uncontrolled Dialog open state (State Inspector only).
    pub live_open: bool,
}

pub fn dialog_focus_management_story() -> ErasedStory {
    TypedStory::from_view(
        StoryEntryMeta {
            slug: "dialog-focus-management",
            title: "Custom focus management",
            category: STORY_CATEGORY,
            description: "Directs initial open focus to a specific input and restores final close focus to an external button via initial_focus and final_focus.",
            component_name: "Dialog",
            source_file: "ui/monoxus/site/src/stories/dialog_story/core.rs",
            source_line: line!(),
            substories: &[],
        },
        DialogFocusManagementStoryState::default(),
        story_rsx! {
            state: |_state: &DialogFocusManagementStoryState, ctx|
            imports: [
                "use monoxus::Dialog;",
            ],
            stage_setup: {
                let ctx_open = ctx.clone();
            },
            rsx: {
                #[story(unwrap)]
                div {
                    class: STAGE_CLASS,
                    div {
                        class: "flex flex-wrap items-center justify-center gap-3",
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

                            Dialog::Trigger { class: TRIGGER_CLASS, "Open feedback" }

                            Dialog::Portal {
                                Dialog::Backdrop { class: BACKDROP_CLASS }
                                Dialog::Viewport {
                                    class: VIEWPORT_CLASS,
                                    Dialog::Popup {
                                        initial_focus: Dialog::OpenFocusPolicy::Target(String::from("dialog-focus-feedback")),
                                        final_focus: Dialog::CloseFocusPolicy::Target(String::from("dialog-focus-return")),
                                        class: POPUP_CLASS,
                                        #[story(unwrap)]
                                        div {
                                            class: "flex flex-col gap-1",
                                            Dialog::Title { class: TITLE_CLASS, "Feedback form" }
                                            Dialog::Description {
                                                class: DESC_CLASS,
                                                "Your feedback means a lot to us."
                                            }
                                        }
                                        div {
                                            class: "flex flex-col gap-3",
                                            div {
                                                class: "flex flex-col items-start gap-1",
                                                label {
                                                    r#for: "dialog-focus-name",
                                                    class: LABEL_CLASS,
                                                    "Full name"
                                                }
                                                input {
                                                    id: "dialog-focus-name",
                                                    placeholder: "Enter your name",
                                                    class: INPUT_CLASS,
                                                }
                                            }
                                            div {
                                                class: "flex flex-col items-start gap-1",
                                                label {
                                                    r#for: "dialog-focus-feedback",
                                                    class: LABEL_CLASS,
                                                    "Feedback"
                                                }
                                                input {
                                                    id: "dialog-focus-feedback",
                                                    required: true,
                                                    placeholder: "Enter your feedback",
                                                    class: INPUT_CLASS,
                                                }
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

                        button {
                            id: "dialog-focus-return",
                            r#type: "button",
                            class: SECONDARY_BTN_CLASS,
                            "Final focus"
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
// 4. dialog-outside-scroll (Outside scroll dialog)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Default, StoryControls)]
pub struct DialogOutsideScrollStoryState {
    /// Live mirror of the uncontrolled Dialog open state (State Inspector only).
    pub live_open: bool,
}

pub fn dialog_outside_scroll_story() -> ErasedStory {
    TypedStory::from_view(
        StoryEntryMeta {
            slug: "dialog-outside-scroll",
            title: "Outside scroll dialog",
            category: STORY_CATEGORY,
            description: "Scrollable outer Dialog::Viewport allowing long dialog content to overflow and scroll smoothly with popup-level initial focus.",
            component_name: "Dialog",
            source_file: "ui/monoxus/site/src/stories/dialog_story/core.rs",
            source_line: line!(),
            substories: &[],
        },
        DialogOutsideScrollStoryState::default(),
        story_rsx! {
            state: |_state: &DialogOutsideScrollStoryState, ctx|
            imports: [
                "use monoxus::Dialog;",
                "use iconoxus::lucide::X;",
            ],
            preamble: {
                const SECTIONS: [(&str, &str); 8] = [
                    (
                        "What a dialog is for",
                        "Use a dialog when you need the user to complete a focused task or read something important without navigating away. It opens on top of the page and returns focus back where it started when closed.",
                    ),
                    (
                        "Anatomy at a glance",
                        "Root, Trigger, Portal, Backdrop, Viewport, Popup, Title, Description, Close. Keep the title short and the first paragraph specific so screen readers announce something meaningful.",
                    ),
                    (
                        "Opening and closing",
                        "Control it using external state via the `open` and `on_open_change` props, or let it manage state for you internally.",
                    ),
                    (
                        "Keyboard and focus behavior",
                        "Focus moves inside the dialog when it opens. Tab and Shift+Tab loop within, and Esc requests close.",
                    ),
                    (
                        "Backdrop and page scrolling",
                        "The backdrop visually separates layers while background content is inert. Keep copy clear and buttons obvious so actions are easy to choose.",
                    ),
                    (
                        "Portals and stacking",
                        "Dialogs render in a portal so they sit above isolated app content and avoid local z-index wars.",
                    ),
                    (
                        "Viewport overflow",
                        "Let long content overflow the bottom edge and reveal as you scroll the page container. Keep generous padding at the top and bottom so the dialog does not feel jammed against the edges.",
                    ),
                    (
                        "Close affordances",
                        "Always offer a visible close button in the corner. Do not rely only on Esc or the backdrop for pointer outside presses so touch and screen reader users have a clear control.",
                    ),
                ];
            },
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
                            Dialog::Backdrop { class: OUTSIDE_SCROLL_BACKDROP_CLASS }
                            Dialog::Viewport {
                                class: OUTSIDE_SCROLL_VIEWPORT_CLASS,
                                div {
                                    class: "flex min-h-full items-center overflow-clip",
                                    Dialog::Popup {
                                        initial_focus: Dialog::OpenFocusPolicy::Popup,
                                        class: OUTSIDE_SCROLL_POPUP_CLASS,
                                        div {
                                            class: "relative flex flex-col gap-1 pr-8",
                                            Dialog::Title { class: TITLE_CLASS, "Dialog" }
                                            Dialog::Description {
                                                class: DESC_CLASS,
                                                "This layout keeps an outer container scrollable while the dialog can extend past the bottom edge."
                                            }
                                            Dialog::Close {
                                                "aria-label": "Close",
                                                class: X_CLOSE_CLASS,
                                                X { class: "h-4 w-4", "aria-hidden": "true" }
                                            }
                                        }
                                        div {
                                            class: "flex flex-col gap-4",
                                            for (title, body) in SECTIONS {
                                                section {
                                                    key: "{title}",
                                                    class: "flex flex-col gap-1",
                                                    h3 { class: "text-sm font-semibold text-foreground", "{title}" }
                                                    p { class: "text-sm text-muted-foreground", "{body}" }
                                                }
                                            }
                                        }
                                        p {
                                            class: "text-sm text-muted-foreground",
                                            "Related docs: "
                                            a {
                                                class: LINK_CLASS,
                                                href: "/docs/components/scroll-area",
                                                "Scroll Area"
                                            }
                                            ", "
                                            a {
                                                class: LINK_CLASS,
                                                href: "/docs/components/drawer",
                                                "Drawer"
                                            }
                                            ", "
                                            a {
                                                class: LINK_CLASS,
                                                href: "/docs/components/popover",
                                                "Popover"
                                            }
                                            "."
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
// 5. dialog-inside-scroll (Inside scroll dialog)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Default, StoryControls)]
pub struct DialogInsideScrollStoryState {
    /// Live mirror of the uncontrolled Dialog open state (State Inspector only).
    pub live_open: bool,
}

pub fn dialog_inside_scroll_story() -> ErasedStory {
    TypedStory::from_view(
        StoryEntryMeta {
            slug: "dialog-inside-scroll",
            title: "Inside scroll dialog",
            category: STORY_CATEGORY,
            description: "Viewport-constrained Dialog::Popup with fixed header and footer framing an internally scrollable body.",
            component_name: "Dialog",
            source_file: "ui/monoxus/site/src/stories/dialog_story/core.rs",
            source_line: line!(),
            substories: &[],
        },
        DialogInsideScrollStoryState::default(),
        story_rsx! {
            state: |_state: &DialogInsideScrollStoryState, ctx|
            imports: [
                "use monoxus::Dialog;",
            ],
            preamble: {
                const SECTIONS: [(&str, &str); 8] = [
                    (
                        "What a dialog is for",
                        "Use a dialog when you need the user to complete a focused task or read something important without navigating away. It opens on top of the page and returns focus back where it started when closed.",
                    ),
                    (
                        "Anatomy at a glance",
                        "Root, Trigger, Portal, Backdrop, Viewport, Popup, Title, Description, Close. Keep the title short and the first paragraph specific so screen readers announce something meaningful.",
                    ),
                    (
                        "Opening and closing",
                        "Control it using external state via the `open` and `on_open_change` props, or let it manage state for you internally.",
                    ),
                    (
                        "Keyboard and focus behavior",
                        "Focus moves inside the dialog when it opens. Tab and Shift+Tab loop within, and Esc requests close.",
                    ),
                    (
                        "Backdrop and page scrolling",
                        "The backdrop visually separates layers while background content is inert. Keep copy clear and buttons obvious so actions are easy to choose.",
                    ),
                    (
                        "Portals and stacking",
                        "Dialogs render in a portal so they sit above isolated app content and avoid local z-index wars.",
                    ),
                    (
                        "Viewport overflow",
                        "Let long content overflow the bottom edge and reveal as you scroll the page container. Keep generous padding at the top and bottom so the dialog does not feel jammed against the edges.",
                    ),
                    (
                        "Close affordances",
                        "Always offer a visible close button in the corner. Do not rely only on Esc or the backdrop for pointer outside presses so touch and screen reader users have a clear control.",
                    ),
                ];
            },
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
                                class: INSIDE_SCROLL_VIEWPORT_CLASS,
                                Dialog::Popup {
                                    class: INSIDE_SCROLL_POPUP_CLASS,
                                    div {
                                        class: "flex flex-col gap-1 border-b border-border-card p-6",
                                        Dialog::Title { class: TITLE_CLASS, "Dialog" }
                                        Dialog::Description {
                                            class: DESC_CLASS,
                                            "This layout keeps the popup fully on screen while allowing its content to scroll."
                                        }
                                    }
                                    div {
                                        class: "flex-auto space-y-4 overflow-y-auto overscroll-contain p-6 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-foreground focus-visible:ring-inset",
                                        for (title, body) in SECTIONS {
                                            section {
                                                key: "{title}",
                                                class: "flex flex-col gap-1",
                                                h3 { class: "text-sm font-semibold text-foreground", "{title}" }
                                                p { class: "text-sm text-muted-foreground", "{body}" }
                                            }
                                        }
                                    }
                                    div {
                                        class: "flex justify-end gap-3 border-t border-border-card p-4",
                                        Dialog::Close { class: SECONDARY_BTN_CLASS, "Close" }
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

pub(super) fn core_stories() -> Vec<ErasedStory> {
    vec![
        dialog_story(),
        dialog_nested_story(),
        dialog_focus_management_story(),
        dialog_outside_scroll_story(),
        dialog_inside_scroll_story(),
    ]
}
