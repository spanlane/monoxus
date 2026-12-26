use dioxus::prelude::*;
use iconoxus::lucide::{Info, User, X};
use monoxus::Popover;
use storybooxus::storycore::{StoryChoice, StoryControls, StoryEntryMeta};
use storybooxus::{ErasedStory, TypedStory, story_rsx};

use super::shared::{AlignChoice, DismissBehaviorChoice, STORY_CATEGORY, SideChoice};
use super::{STAGE_CLASS, story_presentation};

const ICON_TRIGGER_CLASS: &str = "inline-flex size-9 items-center justify-center rounded-button border border-border-input bg-background text-foreground shadow-mini select-none transition-colors hover:bg-muted active:bg-muted/80 data-[pressed]:bg-muted focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-foreground focus-visible:ring-offset-2 focus-visible:ring-offset-background disabled:pointer-events-none disabled:opacity-50";
const TEXT_TRIGGER_CLASS: &str = "inline-flex h-9 items-center justify-center rounded-button border border-border-input bg-background px-3.5 text-sm font-medium whitespace-nowrap text-foreground shadow-mini select-none transition-colors hover:bg-muted active:bg-muted/80 data-[pressed]:bg-muted focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-foreground focus-visible:ring-offset-2 focus-visible:ring-offset-background disabled:pointer-events-none disabled:opacity-50";
const POPUP_CLASS: &str = "relative z-50 flex h-[var(--popup-height,auto)] w-[var(--popup-width,auto)] max-w-[320px] flex-col gap-1 origin-[var(--transform-origin)] rounded-card border border-border-card bg-background p-4 text-foreground shadow-popover outline-none transition-[scale,opacity] duration-150 ease-out data-[starting-style]:scale-[0.98] data-[starting-style]:opacity-0 data-[ending-style]:scale-[0.98] data-[ending-style]:opacity-0";
const ARROW_CLASS: &str = "block h-1.5 w-3 overflow-clip data-[side=bottom]:top-[-6px] data-[side=left]:right-[-9px] data-[side=left]:rotate-90 data-[side=right]:left-[-9px] data-[side=right]:-rotate-90 data-[side=top]:bottom-[-6px] data-[side=top]:rotate-180 before:content-[''] before:absolute before:bottom-0 before:left-1/2 before:h-[calc(6px*sqrt(2))] before:w-[calc(6px*sqrt(2))] before:bg-background before:border before:border-border-card before:[transform:translate(-50%,50%)_rotate(45deg)]";
const ANIMATED_POSITIONER_CLASS: &str = "z-50 h-[var(--positioner-height)] w-[var(--positioner-width)] max-w-[var(--available-width)] transition-[top,left,right,bottom,transform] duration-[0.35s] ease-[cubic-bezier(0.22,1,0.36,1)] data-[instant]:transition-none";
const ANIMATED_POPUP_CLASS: &str = "relative flex h-[var(--popup-height,auto)] w-[var(--popup-width,auto)] max-w-[31.25rem] flex-col gap-1 origin-[var(--transform-origin)] rounded-card border border-border-card bg-background text-foreground shadow-popover outline-none transition-[width,height,opacity,scale] duration-[0.35s] ease-[cubic-bezier(0.22,1,0.36,1)] data-[starting-style]:scale-90 data-[starting-style]:opacity-0 data-[ending-style]:scale-90 data-[ending-style]:opacity-0 data-[instant]:transition-none";
const ANIMATED_ARROW_CLASS: &str = "block h-1.5 w-3 overflow-clip transition-[left] duration-[0.35s] ease-[cubic-bezier(0.22,1,0.36,1)] data-[side=bottom]:top-[-6px] data-[side=left]:right-[-9px] data-[side=left]:rotate-90 data-[side=right]:left-[-9px] data-[side=right]:-rotate-90 data-[side=top]:bottom-[-6px] data-[side=top]:rotate-180 before:content-[''] before:absolute before:bottom-0 before:left-1/2 before:h-[calc(6px*sqrt(2))] before:w-[calc(6px*sqrt(2))] before:bg-background before:border before:border-border-card before:[transform:translate(-50%,50%)_rotate(45deg)]";
const ANIMATED_VIEWPORT_CLASS: &str = "relative h-full w-full overflow-clip p-4 [&_[data-current]]:w-[calc(var(--popup-width)-2rem)] [&_[data-current]]:translate-x-0 [&_[data-current]]:opacity-100 [&_[data-current]]:transition-[translate,opacity] [&_[data-current]]:duration-[350ms,175ms] [&_[data-current]]:ease-[cubic-bezier(0.22,1,0.36,1)] data-[activation-direction~='left']:[&_[data-current][data-starting-style]]:-translate-x-1/2 data-[activation-direction~='left']:[&_[data-current][data-starting-style]]:opacity-0 data-[activation-direction~='right']:[&_[data-current][data-starting-style]]:translate-x-1/2 data-[activation-direction~='right']:[&_[data-current][data-starting-style]]:opacity-0 [&_[data-previous]]:w-[calc(var(--popup-width)-2rem)] [&_[data-previous]]:translate-x-0 [&_[data-previous]]:opacity-100 [&_[data-previous]]:transition-[translate,opacity] [&_[data-previous]]:duration-[350ms,175ms] [&_[data-previous]]:ease-[cubic-bezier(0.22,1,0.36,1)] data-[activation-direction~='left']:[&_[data-previous][data-ending-style]]:translate-x-1/2 data-[activation-direction~='left']:[&_[data-previous][data-ending-style]]:opacity-0 data-[activation-direction~='right']:[&_[data-previous][data-ending-style]]:-translate-x-1/2 data-[activation-direction~='right']:[&_[data-previous][data-ending-style]]:opacity-0";
const TITLE_CLASS: &str = "mr-8 text-sm font-semibold tracking-tight text-foreground";
const DESC_CLASS: &str = "text-sm text-muted-foreground";
const LINK_CLASS: &str = "self-start text-sm text-foreground underline underline-offset-[0.16em] decoration-[1px] hover:no-underline focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-foreground focus-visible:ring-offset-2 focus-visible:ring-offset-background";
const CLOSE_CLASS: &str = "absolute top-2.5 right-2.5 inline-flex size-7 items-center justify-center rounded-button text-muted-foreground transition-colors hover:bg-muted hover:text-foreground focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-foreground focus-visible:ring-offset-2 focus-visible:ring-offset-background disabled:pointer-events-none disabled:opacity-50";

fn format_opt_inspector(v: &str) -> String {
    if v.is_empty() {
        String::from("none")
    } else {
        v.to_string()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, StoryChoice)]
pub enum PopoverModalChoice {
    #[default]
    False,
    True,
    TrapFocus,
}

impl PopoverModalChoice {
    pub const fn to_modal_mode(self) -> Popover::ModalMode {
        match self {
            Self::False => Popover::ModalMode::False,
            Self::True => Popover::ModalMode::True,
            Self::TrapFocus => Popover::ModalMode::TrapFocus,
        }
    }

    pub fn rsx_expr(self) -> String {
        format!("Popover::ModalMode::{}", self.rsx_variant())
    }
}

/// Returns all 5 official Base UI `Popover` Storybooxus stories in catalog order.
pub fn stories() -> Vec<ErasedStory> {
    vec![
        popover_story(),
        popover_open_on_hover_story(),
        popover_detached_triggers_story(),
        popover_controlled_multiple_triggers_story(),
        popover_animating_story(),
    ]
}

// ---------------------------------------------------------------------------
// 1. popover (Default — Hero)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, StoryControls)]
pub struct PopoverStoryState {
    #[story(control(
        label = "Title",
        binding = "children",
        library_value = "Free shipping",
        category = "Content"
    ))]
    pub title: String,
    #[story(control(
        label = "Description",
        binding = "children",
        library_value = "Orders over $50 arrive in 3–5 business days at no extra cost.",
        category = "Content"
    ))]
    pub description: String,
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
        library_value = PopoverModalChoice::False,
        category = "Behavior"
    ))]
    pub modal: PopoverModalChoice,
    #[story(control(
        label = "Side",
        library_value = SideChoice::Bottom,
        category = "Positioning"
    ))]
    pub side: SideChoice,
    #[story(control(
        label = "Align",
        library_value = AlignChoice::Center,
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
    /// Live mirror of the uncontrolled Popover open state (State Inspector only).
    pub live_open: bool,
    /// Count of open transitions recorded on stage (State Inspector only).
    pub open_count: u32,
}

impl Default for PopoverStoryState {
    fn default() -> Self {
        Self {
            title: String::from("Free shipping"),
            description: String::from(
                "Orders over $50 arrive in 3–5 business days at no extra cost.",
            ),
            trigger_disabled: false,
            close_disabled: false,
            modal: PopoverModalChoice::False,
            side: SideChoice::Bottom,
            align: AlignChoice::Center,
            side_offset: 8.0,
            align_offset: 0.0,
            escape_key_down_behavior: DismissBehaviorChoice::Close,
            interact_outside_behavior: DismissBehaviorChoice::Close,
            live_open: false,
            open_count: 0,
        }
    }
}

pub fn popover_story() -> ErasedStory {
    TypedStory::from_view(
        StoryEntryMeta {
            slug: "popover",
            title: "Default",
            category: STORY_CATEGORY,
            description: "Accessible floating popup anchored to an icon button with arrow, title, description, close button, and configurable positioning, modality, and dismissal policies.",
            component_name: "Popover",
            source_file: "ui/monoxus/site/src/stories/popover_story.rs",
            source_line: line!(),
            substories: &[],
        },
        PopoverStoryState::default(),
        story_rsx! {
            state: |state: &PopoverStoryState, ctx|
            imports: [
                "use iconoxus::lucide::{Info, X};",
                "use monoxus::Popover;",
            ],
            stage_setup: {
                let ctx_open = ctx.clone();
            },
            rsx: {
                #[story(unwrap)]
                div {
                    class: STAGE_CLASS,
                    Popover {
                        #[story(
                            default_if = state.modal == PopoverModalChoice::False,
                            code = state.modal.rsx_expr()
                        )]
                        modal: state.modal.to_modal_mode(),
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
                        Popover::Trigger {
                            #[story(default = false)]
                            disabled: state.trigger_disabled,
                            "aria-label": "Shipping information",
                            class: ICON_TRIGGER_CLASS,
                            Info { class: "size-4", "aria-hidden": "true" }
                        }
                        Popover::Portal {
                            Popover::Backdrop {}
                            Popover::Positioner {
                                #[story(
                                    default_if = state.side == SideChoice::Bottom,
                                    code = state.side.rsx_expr("Popover::Side")
                                )]
                                side: state.side.to_placement_side(),
                                #[story(
                                    default_if = state.align == AlignChoice::Center,
                                    code = state.align.rsx_expr("Popover::Align")
                                )]
                                align: state.align.to_placement_align(),
                                #[story(default = 0.0_f32)]
                                side_offset: state.side_offset,
                                #[story(default = 0.0_f32)]
                                align_offset: state.align_offset,
                                Popover::Popup {
                                    #[story(
                                        default_if = state.escape_key_down_behavior == DismissBehaviorChoice::Close,
                                        code = state.escape_key_down_behavior.rsx_expr("Popover::DismissBehavior")
                                    )]
                                    escape_key_down_behavior: state.escape_key_down_behavior.to_dismiss_behavior(),
                                    #[story(
                                        default_if = state.interact_outside_behavior == DismissBehaviorChoice::Close,
                                        code = state.interact_outside_behavior.rsx_expr("Popover::DismissBehavior")
                                    )]
                                    interact_outside_behavior: state.interact_outside_behavior.to_dismiss_behavior(),
                                    class: POPUP_CLASS,
                                    Popover::Arrow { class: ARROW_CLASS }
                                    Popover::Title { class: TITLE_CLASS, "{state.title}" }
                                    Popover::Description { class: DESC_CLASS, "{state.description}" }
                                    a {
                                        href: "#shipping-policy",
                                        class: LINK_CLASS,
                                        "View shipping policy"
                                    }
                                    Popover::Close {
                                        #[story(default = false)]
                                        disabled: state.close_disabled,
                                        "aria-label": "Close",
                                        class: CLOSE_CLASS,
                                        X { class: "size-4", "aria-hidden": "true" }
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
// 2. popover-open-on-hover (Opening on hover)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, StoryControls)]
pub struct PopoverOpenOnHoverStoryState {
    #[story(control(
        label = "Open Delay (ms)",
        min = 0,
        max = 1000,
        step = 50,
        library_value = 300,
        category = "Behavior"
    ))]
    pub delay: u64,
    #[story(control(
        label = "Close Delay (ms)",
        min = 0,
        max = 1000,
        step = 50,
        library_value = 0,
        category = "Behavior"
    ))]
    pub close_delay: u64,
    /// Live mirror of the Popover open state (State Inspector only).
    pub live_open: bool,
}

impl Default for PopoverOpenOnHoverStoryState {
    fn default() -> Self {
        Self {
            delay: 300,
            close_delay: 0,
            live_open: false,
        }
    }
}

pub fn popover_open_on_hover_story() -> ErasedStory {
    TypedStory::from_view(
        StoryEntryMeta {
            slug: "popover-open-on-hover",
            title: "Opening on hover",
            category: STORY_CATEGORY,
            description: "Popover configured with `open_on_hover: true`, hover-bridge continuity into the popup, and configurable open/close delays.",
            component_name: "Popover",
            source_file: "ui/monoxus/site/src/stories/popover_story.rs",
            source_line: line!(),
            substories: &[],
        },
        PopoverOpenOnHoverStoryState::default(),
        story_rsx! {
            state: |state: &PopoverOpenOnHoverStoryState, ctx|
            imports: [
                "use iconoxus::lucide::{Info, X};",
                "use monoxus::Popover;",
            ],
            stage_setup: {
                let ctx_open = ctx.clone();
            },
            rsx: {
                #[story(unwrap)]
                div {
                    class: STAGE_CLASS,
                    Popover {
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
                        Popover::Trigger {
                            open_on_hover: true,
                            #[story(default = 300)]
                            delay: state.delay,
                            #[story(default = 0)]
                            close_delay: state.close_delay,
                            "aria-label": "Shipping information",
                            class: ICON_TRIGGER_CLASS,
                            Info { class: "size-4", "aria-hidden": "true" }
                        }
                        Popover::Portal {
                            Popover::Positioner {
                                side_offset: 8.0,
                                Popover::Popup {
                                    class: POPUP_CLASS,
                                    Popover::Arrow { class: ARROW_CLASS }
                                    Popover::Title { class: TITLE_CLASS, "Free shipping" }
                                    Popover::Description {
                                        class: DESC_CLASS,
                                        "Orders over $50 arrive in 3–5 business days at no extra cost."
                                    }
                                    a {
                                        href: "#shipping-policy",
                                        class: LINK_CLASS,
                                        "View shipping policy"
                                    }
                                    Popover::Close {
                                        "aria-label": "Close",
                                        class: CLOSE_CLASS,
                                        X { class: "size-4", "aria-hidden": "true" }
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
// 3. popover-detached-triggers (Detached triggers)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Default, StoryControls)]
pub struct PopoverDetachedTriggersStoryState {
    /// Live mirror of the Popover open state (State Inspector only).
    pub live_open: bool,
}

pub fn popover_detached_triggers_story() -> ErasedStory {
    TypedStory::from_view(
        StoryEntryMeta {
            slug: "popover-detached-triggers",
            title: "Detached triggers",
            category: STORY_CATEGORY,
            description: "External Popover::Trigger placed outside Popover and connected via a shared handle from `Popover::use_handle::<()>()`. ",
            component_name: "Popover",
            source_file: "ui/monoxus/site/src/stories/popover_story.rs",
            source_line: line!(),
            substories: &[],
        },
        PopoverDetachedTriggersStoryState::default(),
        story_rsx! {
            state: |_state: &PopoverDetachedTriggersStoryState, ctx|
            imports: [
                "use iconoxus::lucide::{Info, X};",
                "use monoxus::Popover;",
            ],
            preamble: {
                let handle = Popover::use_handle::<()>();
            },
            stage_setup: {
                let ctx_open = ctx.clone();
            },
            rsx: {
                #[story(unwrap)]
                div {
                    class: STAGE_CLASS,
                    Popover::Trigger {
                        handle: handle.clone(),
                        "aria-label": "Shipping information",
                        class: ICON_TRIGGER_CLASS,
                        Info { class: "size-4", "aria-hidden": "true" }
                    }
                    Popover {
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
                        Popover::Portal {
                            Popover::Positioner {
                                side_offset: 8.0,
                                Popover::Popup {
                                    class: POPUP_CLASS,
                                    Popover::Arrow { class: ARROW_CLASS }
                                    Popover::Title { class: TITLE_CLASS, "Free shipping" }
                                    Popover::Description {
                                        class: DESC_CLASS,
                                        "Orders over $50 arrive in 3–5 business days at no extra cost."
                                    }
                                    a {
                                        href: "#shipping-policy",
                                        class: LINK_CLASS,
                                        "View shipping policy"
                                    }
                                    Popover::Close {
                                        "aria-label": "Close",
                                        class: CLOSE_CLASS,
                                        X { class: "size-4", "aria-hidden": "true" }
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
// 4. popover-controlled-multiple-triggers (Controlled mode with multiple triggers)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Default, StoryControls)]
pub struct PopoverControlledMultiStoryState {
    /// Live mirror of the controlled Popover open state (State Inspector only).
    pub live_open: bool,
    /// Live mirror of the active trigger ID (State Inspector only).
    pub live_trigger_id: String,
    /// Live mirror of the active typed trigger payload (State Inspector only).
    pub live_payload: String,
}

pub fn popover_controlled_multiple_triggers_story() -> ErasedStory {
    TypedStory::from_view(
        StoryEntryMeta {
            slug: "popover-controlled-multiple-triggers",
            title: "Controlled mode with multiple triggers",
            category: STORY_CATEGORY,
            description: "Controlled Popover coordinating multiple detached triggers via `open`, `trigger_id`, typed `OverlayPayload`, and an external programmatic trigger button.",
            component_name: "Popover",
            source_file: "ui/monoxus/site/src/stories/popover_story.rs",
            source_line: line!(),
            substories: &[],
        },
        PopoverControlledMultiStoryState::default(),
        story_rsx! {
            state: |_state: &PopoverControlledMultiStoryState, ctx|
            imports: [
                "use iconoxus::lucide::X;",
                "use monoxus::Popover;",
            ],
            preamble: {
                let handle = Popover::use_handle::<String>();
                let mut open = use_signal(|| false);
                let mut trigger_id = use_signal(|| Option::<String>::None);
                let active_source = handle
                    .payload()
                    .unwrap_or_else(|| String::from("Orders over $50 arrive in 3–5 business days at no extra cost."));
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
                        Popover::Trigger {
                            id: "popover-trigger-1",
                            handle: handle.clone(),
                            payload: Popover::Payload::new_eq(String::from("Orders over $50 arrive in 3–5 business days at no extra cost.")),
                            class: TEXT_TRIGGER_CLASS,
                            "Trigger 1"
                        }
                        Popover::Trigger {
                            id: "popover-trigger-2",
                            handle: handle.clone(),
                            payload: Popover::Payload::new_eq(String::from("Express 2-day delivery is available at checkout.")),
                            class: TEXT_TRIGGER_CLASS,
                            "Trigger 2"
                        }
                        Popover::Trigger {
                            id: "popover-trigger-3",
                            handle: handle.clone(),
                            payload: Popover::Payload::new_eq(String::from("International shipping available to 40+ countries.")),
                            class: TEXT_TRIGGER_CLASS,
                            "Trigger 3"
                        }
                        button {
                            r#type: "button",
                            class: TEXT_TRIGGER_CLASS,
                            onclick: move |_| {
                                trigger_id.set(Some(String::from("popover-trigger-2")));
                                open.set(true);
                            },
                            "Open programmatically"
                        }
                    }

                    Popover {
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
                        Popover::Portal {
                            Popover::Positioner {
                                side_offset: 8.0,
                                class: "z-50 h-[var(--positioner-height)] w-[var(--positioner-width)] max-w-[var(--available-width)]",
                                Popover::Popup {
                                    class: POPUP_CLASS,
                                    Popover::Arrow { class: ARROW_CLASS }
                                    Popover::Title { class: TITLE_CLASS, "Free shipping" }
                                    Popover::Description { class: DESC_CLASS, "{active_source}" }
                                    a {
                                        href: "#shipping-policy",
                                        class: LINK_CLASS,
                                        "View shipping policy"
                                    }
                                    Popover::Close {
                                        "aria-label": "Close",
                                        class: CLOSE_CLASS,
                                        X { class: "size-4", "aria-hidden": "true" }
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
// 5. popover-animating (Animating the Popover)
// ---------------------------------------------------------------------------

#[component]
pub fn PopoverAnimatingPanel() -> Element {
    let active_panel = Popover::use_payload::<String>().unwrap_or_else(|| String::from("shipping"));
    if active_panel == "returns" {
        rsx! {
            div {
                class: "flex flex-col gap-1",
                Popover::Title { class: TITLE_CLASS, "Free returns" }
                Popover::Description {
                    class: DESC_CLASS,
                    "Return any item within 30 days for a full refund."
                }
            }
        }
    } else if active_panel == "profile" {
        rsx! {
            div {
                class: "grid w-max grid-cols-[auto_auto] gap-x-3",
                div {
                    class: "col-start-1 col-end-2 row-start-1 row-end-3 flex size-12 items-center justify-center rounded-full bg-muted text-foreground",
                    "aria-hidden": "true",
                    User { class: "size-5", "aria-hidden": "true" }
                }
                Popover::Title {
                    class: "col-start-2 col-end-3 row-start-1 row-end-2 mr-8 text-sm font-semibold tracking-tight text-foreground",
                    "Jason Eventon"
                }
                span {
                    class: "col-start-2 col-end-3 row-start-2 row-end-3 text-sm text-muted-foreground",
                    "Pro plan"
                }
                div {
                    class: "col-start-1 col-end-3 row-start-3 row-end-4 flex flex-col gap-2 pt-3 text-sm",
                    a {
                        href: "#profile-settings",
                        class: LINK_CLASS,
                        "Profile settings"
                    }
                    a {
                        href: "#log-out",
                        class: LINK_CLASS,
                        "Log out"
                    }
                }
            }
        }
    } else {
        rsx! {
            div {
                class: "flex flex-col gap-1",
                Popover::Title { class: TITLE_CLASS, "Free shipping" }
                Popover::Description {
                    class: DESC_CLASS,
                    "Orders over $50 arrive in 3–5 business days at no extra cost."
                }
            }
        }
    }
}

#[derive(Debug, Clone, PartialEq, Default, StoryControls)]
pub struct PopoverAnimatingStoryState {
    /// Live mirror of the Popover open state (State Inspector only).
    pub live_open: bool,
    /// Live mirror of the active panel key (State Inspector only).
    pub live_panel: String,
}

pub fn popover_animating_story() -> ErasedStory {
    TypedStory::from_view(
        StoryEntryMeta {
            slug: "popover-animating",
            title: "Animating the Popover",
            category: STORY_CATEGORY,
            description: "Multi-trigger Popover using `Popover::Viewport` to morph position, size, and directional content between Shipping, Returns, and Profile panels.",
            component_name: "Popover",
            source_file: "ui/monoxus/site/src/stories/popover_story.rs",
            source_line: line!(),
            substories: &[],
        },
        PopoverAnimatingStoryState::default(),
        story_rsx! {
            state: |_state: &PopoverAnimatingStoryState, ctx|
            imports: [
                "use iconoxus::lucide::X;",
                "use monoxus::Popover;",
            ],
            preamble: {
                let handle = Popover::use_handle::<String>();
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
                        Popover::Trigger {
                            handle: handle.clone(),
                            payload: Popover::Payload::new_eq(String::from("shipping")),
                            class: TEXT_TRIGGER_CLASS,
                            "Shipping"
                        }
                        Popover::Trigger {
                            handle: handle.clone(),
                            payload: Popover::Payload::new_eq(String::from("returns")),
                            class: TEXT_TRIGGER_CLASS,
                            "Returns"
                        }
                        Popover::Trigger {
                            handle: handle.clone(),
                            payload: Popover::Payload::new_eq(String::from("profile")),
                            class: TEXT_TRIGGER_CLASS,
                            "Profile"
                        }
                    }

                    Popover {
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
                        Popover::Portal {
                            Popover::Positioner {
                                side_offset: 8.0,
                                class: ANIMATED_POSITIONER_CLASS,
                                Popover::Popup {
                                    class: ANIMATED_POPUP_CLASS,
                                    Popover::Arrow { class: ANIMATED_ARROW_CLASS }
                                    Popover::Viewport {
                                        class: ANIMATED_VIEWPORT_CLASS,
                                        PopoverAnimatingPanel {}
                                    }
                                    Popover::Close {
                                        "aria-label": "Close",
                                        class: CLOSE_CLASS,
                                        X { class: "size-4", "aria-hidden": "true" }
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
