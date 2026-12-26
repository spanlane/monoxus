use dioxus::prelude::*;
use iconoxus::lucide::{Bold, Headphones, Italic, Timer, Trash, Underline};
use monoxus::Tooltip;
use storybooxus::storycore::{StoryChoice, StoryControls, StoryEntryMeta};
use storybooxus::{ErasedStory, TypedStory, story_rsx};

use super::shared::{AlignChoice, DismissBehaviorChoice, STORY_CATEGORY, SideChoice};
use super::{STAGE_CLASS, story_presentation};

const TOOLBAR_GROUP_CLASS: &str = "inline-flex items-center divide-x divide-border-input overflow-hidden rounded-button border border-border-input bg-background shadow-mini";
const TOOLBAR_ICON_BUTTON_CLASS: &str = "flex size-8 items-center justify-center bg-transparent text-foreground select-none transition-colors hover:bg-muted active:bg-muted/80 data-[popup-open]:bg-muted focus-visible:relative focus-visible:z-10 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-foreground focus-visible:ring-offset-2 focus-visible:ring-offset-background disabled:pointer-events-none disabled:opacity-50";
const SOLO_ICON_BUTTON_CLASS: &str = "flex size-8 items-center justify-center rounded-button border border-border-input bg-background text-foreground shadow-mini select-none transition-colors hover:bg-muted active:bg-muted/80 data-[popup-open]:bg-muted focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-foreground focus-visible:ring-offset-2 focus-visible:ring-offset-background disabled:pointer-events-none disabled:opacity-50";
const ACTION_BUTTON_CLASS: &str = "inline-flex h-8 items-center justify-center gap-2 rounded-button border border-border-input bg-background px-3 text-sm font-medium whitespace-nowrap text-foreground shadow-mini select-none transition-colors hover:bg-muted active:bg-muted/80 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-foreground focus-visible:ring-offset-2 focus-visible:ring-offset-background disabled:pointer-events-none disabled:opacity-50";
const POSITIONER_CLASS: &str = "z-50 h-[var(--positioner-height)] w-[var(--positioner-width)] max-w-[var(--available-width)]";
const POPUP_CLASS: &str = "relative z-50 flex flex-col origin-[var(--transform-origin)] rounded-button border border-border-card bg-background px-2.5 py-1 text-sm text-foreground shadow-popover outline-none transition-[scale,opacity] duration-100 ease-out data-[starting-style]:scale-[0.98] data-[starting-style]:opacity-0 data-[ending-style]:scale-[0.98] data-[ending-style]:opacity-0 data-[instant]:transition-none";
const ARROW_CLASS: &str = "block h-1.5 w-3 overflow-clip data-[side=bottom]:top-[-6px] data-[side=left]:right-[-9px] data-[side=left]:rotate-90 data-[side=right]:left-[-9px] data-[side=right]:-rotate-90 data-[side=top]:bottom-[-6px] data-[side=top]:rotate-180 before:content-[''] before:absolute before:bottom-0 before:left-1/2 before:h-[calc(6px*sqrt(2))] before:w-[calc(6px*sqrt(2))] before:bg-background before:border before:border-border-card before:[transform:translate(-50%,50%)_rotate(45deg)]";
const ANIMATED_POSITIONER_CLASS: &str = "z-50 h-[var(--positioner-height)] w-[var(--positioner-width)] max-w-[var(--available-width)] transition-[top,left,right,bottom,transform] duration-[0.35s] ease-[cubic-bezier(0.22,1,0.36,1)] data-[instant]:transition-none";
const ANIMATED_POPUP_CLASS: &str = "relative z-50 flex h-[var(--popup-height,auto)] w-[var(--popup-width,auto)] max-w-[500px] origin-[var(--transform-origin)] rounded-button border border-border-card bg-background text-sm text-foreground shadow-popover outline-none transition-[width,height,opacity,scale] duration-[0.35s] ease-[cubic-bezier(0.22,1,0.36,1)] data-[starting-style]:scale-90 data-[starting-style]:opacity-0 data-[ending-style]:scale-90 data-[ending-style]:opacity-0 data-[instant]:transition-none";
const ANIMATED_ARROW_CLASS: &str = "block h-1.5 w-3 overflow-clip transition-[left] duration-[0.35s] ease-[cubic-bezier(0.22,1,0.36,1)] data-[instant]:transition-none data-[side=bottom]:top-[-6px] data-[side=left]:right-[-9px] data-[side=left]:rotate-90 data-[side=right]:left-[-9px] data-[side=right]:-rotate-90 data-[side=top]:bottom-[-6px] data-[side=top]:rotate-180 before:content-[''] before:absolute before:bottom-0 before:left-1/2 before:h-[calc(6px*sqrt(2))] before:w-[calc(6px*sqrt(2))] before:bg-background before:border before:border-border-card before:[transform:translate(-50%,50%)_rotate(45deg)]";
const ANIMATED_VIEWPORT_CLASS: &str = "[--viewport-inline-padding:0.5rem] relative h-full w-full overflow-clip px-[var(--viewport-inline-padding)] py-1 [&_[data-previous]]:w-[calc(var(--popup-width)-2*var(--viewport-inline-padding))] [&_[data-previous]]:translate-x-0 [&_[data-previous]]:opacity-100 [&_[data-previous]]:transition-[translate,opacity] [&_[data-previous]]:duration-[350ms,175ms] [&_[data-previous]]:ease-[cubic-bezier(0.22,1,0.36,1)] [&_[data-current]]:w-[calc(var(--popup-width)-2*var(--viewport-inline-padding))] [&_[data-current]]:translate-x-0 [&_[data-current]]:opacity-100 [&_[data-current]]:transition-[translate,opacity] [&_[data-current]]:duration-[350ms,175ms] [&_[data-current]]:ease-[cubic-bezier(0.22,1,0.36,1)] data-[activation-direction~='left']:[&_[data-current][data-starting-style]]:-translate-x-1/2 data-[activation-direction~='left']:[&_[data-current][data-starting-style]]:opacity-0 data-[activation-direction~='right']:[&_[data-current][data-starting-style]]:translate-x-1/2 data-[activation-direction~='right']:[&_[data-current][data-starting-style]]:opacity-0 [[data-instant]_&_[data-previous]]:transition-none [[data-instant]_&_[data-current]]:transition-none data-[activation-direction~='left']:[&_[data-previous][data-ending-style]]:translate-x-1/2 data-[activation-direction~='left']:[&_[data-previous][data-ending-style]]:opacity-0 data-[activation-direction~='right']:[&_[data-previous][data-ending-style]]:-translate-x-1/2 data-[activation-direction~='right']:[&_[data-previous][data-ending-style]]:opacity-0";

fn format_opt_inspector(v: &str) -> String {
    if v.is_empty() {
        String::from("none")
    } else {
        v.to_string()
    }
}

/// Cursor tracking axis control choice mapped to `Tooltip::TrackCursorAxis`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, StoryChoice)]
pub enum TrackCursorAxisChoice {
    #[default]
    None,
    X,
    Y,
    Both,
}

impl TrackCursorAxisChoice {
    pub const fn to_track_cursor_axis(self) -> Tooltip::TrackCursorAxis {
        match self {
            Self::None => Tooltip::TrackCursorAxis::None,
            Self::X => Tooltip::TrackCursorAxis::X,
            Self::Y => Tooltip::TrackCursorAxis::Y,
            Self::Both => Tooltip::TrackCursorAxis::Both,
        }
    }

    pub fn rsx_expr(self) -> String {
        format!("Tooltip::TrackCursorAxis::{}", self.rsx_variant())
    }
}

/// Reactive payload label rendered inside `Tooltip::Viewport` for Demo 4.
#[component]
pub fn TooltipAnimatingPanel() -> Element {
    let label =
        Tooltip::use_payload::<String>().unwrap_or_else(|| String::from("Listen to audio preview"));
    rsx! {
        span {
            class: "block whitespace-nowrap",
            "{label}"
        }
    }
}

/// Returns all 4 official Base UI `Tooltip` Storybooxus stories in catalog order.
pub fn stories() -> Vec<ErasedStory> {
    vec![
        tooltip_story(),
        tooltip_detached_triggers_story(),
        tooltip_controlled_multiple_triggers_story(),
        tooltip_animating_story(),
    ]
}

// ---------------------------------------------------------------------------
// 1. tooltip (Default — Hero)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, StoryControls)]
pub struct TooltipStoryState {
    #[story(control(
        label = "Tooltip Text",
        binding = "children",
        library_value = "Bold",
        category = "Content"
    ))]
    pub tooltip_text: String,
    #[story(control(
        label = "Disabled",
        library_value = false,
        category = "State"
    ))]
    pub disabled: bool,
    #[story(control(
        label = "Trigger Disabled",
        library_value = false,
        category = "State"
    ))]
    pub trigger_disabled: bool,
    #[story(control(
        label = "Delay (ms)",
        min = 0,
        max = 1500,
        step = 50,
        library_value = 600,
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
    #[story(control(
        label = "Timeout (ms)",
        min = 0,
        max = 1000,
        step = 50,
        library_value = 400,
        category = "Behavior"
    ))]
    pub timeout: u64,
    #[story(control(
        label = "Disable Hoverable Popup",
        library_value = false,
        category = "Behavior"
    ))]
    pub disable_hoverable_popup: bool,
    #[story(control(
        label = "Close On Trigger Click",
        library_value = true,
        category = "Behavior"
    ))]
    pub close_on_trigger_click: bool,
    #[story(control(
        label = "Track Cursor Axis",
        library_value = TrackCursorAxisChoice::None,
        category = "Behavior"
    ))]
    pub track_cursor_axis: TrackCursorAxisChoice,
    #[story(control(
        label = "Side",
        library_value = SideChoice::Top,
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
    /// Live mirror of the Tooltip open state (State Inspector only).
    pub live_open: bool,
}

impl Default for TooltipStoryState {
    fn default() -> Self {
        Self {
            tooltip_text: String::from("Bold"),
            disabled: false,
            trigger_disabled: false,
            delay: 600,
            close_delay: 0,
            timeout: 400,
            disable_hoverable_popup: false,
            close_on_trigger_click: true,
            track_cursor_axis: TrackCursorAxisChoice::None,
            side: SideChoice::Top,
            align: AlignChoice::Center,
            side_offset: 11.0,
            align_offset: 0.0,
            escape_key_down_behavior: DismissBehaviorChoice::Close,
            interact_outside_behavior: DismissBehaviorChoice::Close,
            live_open: false,
        }
    }
}

pub fn tooltip_story() -> ErasedStory {
    TypedStory::from_view(
        StoryEntryMeta {
            slug: "tooltip",
            title: "Default",
            category: STORY_CATEGORY,
            description: "Hover- and focus-triggered icon toolbar tooltips coordinated by Tooltip::Provider with shared delay group timers, positioning, cursor tracking, and dismissal policies.",
            component_name: "Tooltip",
            source_file: "ui/monoxus/site/src/stories/tooltip_story.rs",
            source_line: line!(),
            substories: &[],
        },
        TooltipStoryState::default(),
        story_rsx! {
            state: |state: &TooltipStoryState, ctx|
            imports: [
                "use iconoxus::lucide::{Bold, Italic, Underline};",
                "use monoxus::Tooltip;",
            ],
            stage_setup: {
                let ctx_open = ctx.clone();
            },
            rsx: {
                #[story(unwrap)]
                div {
                    class: STAGE_CLASS,
                    Tooltip::Provider {
                        #[story(default = 600)]
                        delay: state.delay,
                        #[story(default = 0)]
                        close_delay: state.close_delay,
                        #[story(default = 400)]
                        timeout: state.timeout,
                        #[story(default = true)]
                        close_on_trigger_click: state.close_on_trigger_click,
                        div {
                            class: TOOLBAR_GROUP_CLASS,
                            Tooltip {
                                #[story(default = false)]
                                disabled: state.disabled,
                                #[story(default = false)]
                                disable_hoverable_popup: state.disable_hoverable_popup,
                                #[story(
                                    default_if = state.track_cursor_axis == TrackCursorAxisChoice::None,
                                    code = state.track_cursor_axis.rsx_expr()
                                )]
                                track_cursor_axis: state.track_cursor_axis.to_track_cursor_axis(),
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
                                Tooltip::Trigger {
                                    #[story(default = false)]
                                    disabled: state.trigger_disabled,
                                    aria_label: "Bold",
                                    class: TOOLBAR_ICON_BUTTON_CLASS,
                                    Bold { size: "16", "aria-hidden": "true" }
                                }
                                Tooltip::Portal {
                                    Tooltip::Positioner {
                                        #[story(
                                            default_if = state.side == SideChoice::Top,
                                            code = state.side.rsx_expr("Tooltip::Side")
                                        )]
                                        side: state.side.to_placement_side(),
                                        #[story(
                                            default_if = state.align == AlignChoice::Center,
                                            code = state.align.rsx_expr("Tooltip::Align")
                                        )]
                                        align: state.align.to_placement_align(),
                                        #[story(default = 0.0_f32)]
                                        side_offset: state.side_offset,
                                        #[story(default = 0.0_f32)]
                                        align_offset: state.align_offset,
                                        class: POSITIONER_CLASS,
                                        Tooltip::Popup {
                                            #[story(
                                                default_if = state.escape_key_down_behavior == DismissBehaviorChoice::Close,
                                                code = state.escape_key_down_behavior.rsx_expr("Tooltip::DismissBehavior")
                                            )]
                                            escape_key_down_behavior: state.escape_key_down_behavior.to_dismiss_behavior(),
                                            #[story(
                                                default_if = state.interact_outside_behavior == DismissBehaviorChoice::Close,
                                                code = state.interact_outside_behavior.rsx_expr("Tooltip::DismissBehavior")
                                            )]
                                            interact_outside_behavior: state.interact_outside_behavior.to_dismiss_behavior(),
                                            class: POPUP_CLASS,
                                            Tooltip::Arrow { class: ARROW_CLASS }
                                            "{state.tooltip_text}"
                                        }
                                    }
                                }
                            }

                            Tooltip {
                                Tooltip::Trigger {
                                    aria_label: "Italic",
                                    class: TOOLBAR_ICON_BUTTON_CLASS,
                                    Italic { size: "16", "aria-hidden": "true" }
                                }
                                Tooltip::Portal {
                                    Tooltip::Positioner {
                                        side_offset: 11.0,
                                        class: POSITIONER_CLASS,
                                        Tooltip::Popup {
                                            class: POPUP_CLASS,
                                            Tooltip::Arrow { class: ARROW_CLASS }
                                            "Italic"
                                        }
                                    }
                                }
                            }

                            Tooltip {
                                Tooltip::Trigger {
                                    aria_label: "Underline",
                                    class: TOOLBAR_ICON_BUTTON_CLASS,
                                    Underline { size: "16", "aria-hidden": "true" }
                                }
                                Tooltip::Portal {
                                    Tooltip::Positioner {
                                        side_offset: 11.0,
                                        class: POSITIONER_CLASS,
                                        Tooltip::Popup {
                                            class: POPUP_CLASS,
                                            Tooltip::Arrow { class: ARROW_CLASS }
                                            "Underline"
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
// 2. tooltip-detached-triggers (Detached triggers)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Default, StoryControls)]
pub struct TooltipDetachedTriggersStoryState {
    /// Live mirror of the Tooltip open state (State Inspector only).
    pub live_open: bool,
}

pub fn tooltip_detached_triggers_story() -> ErasedStory {
    TypedStory::from_view(
        StoryEntryMeta {
            slug: "tooltip-detached-triggers",
            title: "Detached triggers",
            category: STORY_CATEGORY,
            description: "External Tooltip::Trigger placed outside Tooltip and connected via a shared handle from `Tooltip::use_handle::<()>()`. ",
            component_name: "Tooltip",
            source_file: "ui/monoxus/site/src/stories/tooltip_story.rs",
            source_line: line!(),
            substories: &[],
        },
        TooltipDetachedTriggersStoryState::default(),
        story_rsx! {
            state: |_state: &TooltipDetachedTriggersStoryState, ctx|
            imports: [
                "use iconoxus::lucide::Trash;",
                "use monoxus::Tooltip;",
            ],
            preamble: {
                let handle = Tooltip::use_handle::<()>();
            },
            stage_setup: {
                let ctx_open = ctx.clone();
            },
            rsx: {
                #[story(unwrap)]
                div {
                    class: STAGE_CLASS,
                    Tooltip::Provider {
                        Tooltip::Trigger {
                            handle: handle.clone(),
                            aria_label: "Delete",
                            class: SOLO_ICON_BUTTON_CLASS,
                            Trash { size: "16", "aria-hidden": "true" }
                        }

                        Tooltip {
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
                            Tooltip::Portal {
                                Tooltip::Positioner {
                                    side_offset: 11.0,
                                    class: POSITIONER_CLASS,
                                    Tooltip::Popup {
                                        class: POPUP_CLASS,
                                        Tooltip::Arrow { class: ARROW_CLASS }
                                        "Delete"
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
// 3. tooltip-controlled-multiple-triggers (Controlled mode with multiple triggers)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Default, StoryControls)]
pub struct TooltipControlledMultiStoryState {
    /// Live mirror of the controlled Tooltip open state (State Inspector only).
    pub live_open: bool,
    /// Live mirror of the active trigger ID (State Inspector only).
    pub live_trigger_id: String,
    /// Live mirror of the active typed trigger payload (State Inspector only).
    pub live_payload: String,
}

pub fn tooltip_controlled_multiple_triggers_story() -> ErasedStory {
    TypedStory::from_view(
        StoryEntryMeta {
            slug: "tooltip-controlled-multiple-triggers",
            title: "Controlled mode with multiple triggers",
            category: STORY_CATEGORY,
            description: "Controlled Tooltip coordinating multiple detached triggers via `open`, `trigger_id`, typed `OverlayPayload`, and an external programmatic trigger button.",
            component_name: "Tooltip",
            source_file: "ui/monoxus/site/src/stories/tooltip_story.rs",
            source_line: line!(),
            substories: &[],
        },
        TooltipControlledMultiStoryState::default(),
        story_rsx! {
            state: |_state: &TooltipControlledMultiStoryState, ctx|
            imports: [
                "use iconoxus::lucide::{Bold, Italic, Underline};",
                "use monoxus::Tooltip;",
            ],
            preamble: {
                let handle = Tooltip::use_handle::<String>();
                let mut open = use_signal(|| false);
                let mut trigger_id = use_signal(|| Option::<String>::None);
                let active_label = handle.payload().unwrap_or_else(|| String::from("Bold"));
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
                    Tooltip::Provider {
                        div {
                            class: "flex flex-wrap items-center justify-center gap-2",
                            div {
                                class: TOOLBAR_GROUP_CLASS,
                                Tooltip::Trigger {
                                    id: "trigger-1",
                                    handle: handle.clone(),
                                    payload: Tooltip::Payload::new_eq(String::from("Bold")),
                                    aria_label: "Bold",
                                    class: TOOLBAR_ICON_BUTTON_CLASS,
                                    Bold { size: "16", "aria-hidden": "true" }
                                }
                                Tooltip::Trigger {
                                    id: "trigger-2",
                                    handle: handle.clone(),
                                    payload: Tooltip::Payload::new_eq(String::from("Italic")),
                                    aria_label: "Italic",
                                    class: TOOLBAR_ICON_BUTTON_CLASS,
                                    Italic { size: "16", "aria-hidden": "true" }
                                }
                                Tooltip::Trigger {
                                    id: "trigger-3",
                                    handle: handle.clone(),
                                    payload: Tooltip::Payload::new_eq(String::from("Underline")),
                                    aria_label: "Underline",
                                    class: TOOLBAR_ICON_BUTTON_CLASS,
                                    Underline { size: "16", "aria-hidden": "true" }
                                }
                            }
                            button {
                                r#type: "button",
                                class: ACTION_BUTTON_CLASS,
                                onclick: move |_| {
                                    trigger_id.set(Some(String::from("trigger-2")));
                                    open.set(true);
                                },
                                "Open programmatically"
                            }
                        }

                        Tooltip {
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
                            Tooltip::Portal {
                                Tooltip::Positioner {
                                    side_offset: 11.0,
                                    class: POSITIONER_CLASS,
                                    Tooltip::Popup {
                                        class: POPUP_CLASS,
                                        Tooltip::Arrow { class: ARROW_CLASS }
                                        "{active_label}"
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
// 4. tooltip-animating (Animating the Tooltip)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Default, StoryControls)]
pub struct TooltipAnimatingStoryState {
    /// Live mirror of the Tooltip open state (State Inspector only).
    pub live_open: bool,
    /// Live mirror of the active payload label (State Inspector only).
    pub live_payload: String,
}

pub fn tooltip_animating_story() -> ErasedStory {
    TypedStory::from_view(
        StoryEntryMeta {
            slug: "tooltip-animating",
            title: "Animating the Tooltip",
            category: STORY_CATEGORY,
            description: "Multi-trigger Tooltip using `Tooltip::Viewport` to morph position, size, and directional content across detached icon triggers.",
            component_name: "Tooltip",
            source_file: "ui/monoxus/site/src/stories/tooltip_story.rs",
            source_line: line!(),
            substories: &[],
        },
        TooltipAnimatingStoryState::default(),
        story_rsx! {
            state: |_state: &TooltipAnimatingStoryState, ctx|
            imports: [
                "use iconoxus::lucide::{Headphones, Timer, Trash};",
                "use monoxus::Tooltip;",
            ],
            preamble: {
                let handle = Tooltip::use_handle::<String>();
            },
            stage_setup: {
                let handle_fx = handle.clone();
                let ctx_open = ctx.clone();
                let ctx_fx = ctx.clone();
                let mut last_payload = use_signal(String::new);
                use_effect(move || {
                    let payload = handle_fx.payload().unwrap_or_default();
                    if *last_payload.peek() != payload {
                        last_payload.set(payload.clone());
                        ctx_fx.update_state(|s, log| {
                            if s.live_payload == payload {
                                return;
                            }
                            let before = format_opt_inspector(&s.live_payload);
                            s.live_payload = payload.clone();
                            log.record_transition(
                                0,
                                "payload_change",
                                before,
                                format_opt_inspector(&payload),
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
                    Tooltip::Provider {
                        div {
                            class: TOOLBAR_GROUP_CLASS,
                            Tooltip::Trigger {
                                handle: handle.clone(),
                                payload: Tooltip::Payload::new_eq(String::from(
                                    "Listen to audio preview",
                                )),
                                aria_label: "Listen to audio preview",
                                class: TOOLBAR_ICON_BUTTON_CLASS,
                                Headphones { size: "16", "aria-hidden": "true" }
                            }
                            Tooltip::Trigger {
                                handle: handle.clone(),
                                payload: Tooltip::Payload::new_eq(String::from("Set a timer")),
                                aria_label: "Set a timer",
                                class: TOOLBAR_ICON_BUTTON_CLASS,
                                Timer { size: "16", "aria-hidden": "true" }
                            }
                            Tooltip::Trigger {
                                handle: handle.clone(),
                                payload: Tooltip::Payload::new_eq(String::from(
                                    "Delete: This action cannot be undone",
                                )),
                                aria_label: "Delete: This action cannot be undone",
                                class: TOOLBAR_ICON_BUTTON_CLASS,
                                Trash { size: "16", "aria-hidden": "true" }
                            }
                        }

                        Tooltip {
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
                            Tooltip::Portal {
                                Tooltip::Positioner {
                                    side_offset: 11.0,
                                    class: ANIMATED_POSITIONER_CLASS,
                                    Tooltip::Popup {
                                        class: ANIMATED_POPUP_CLASS,
                                        Tooltip::Arrow { class: ANIMATED_ARROW_CLASS }
                                        Tooltip::Viewport {
                                            class: ANIMATED_VIEWPORT_CLASS,
                                            TooltipAnimatingPanel {}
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
        s.live_payload = String::new();
    })
    .with_state_inspector(|s| {
        vec![
            (String::from("open"), s.live_open.to_string()),
            (
                String::from("active_payload"),
                format_opt_inspector(&s.live_payload),
            ),
        ]
    })
    .erase()
}
