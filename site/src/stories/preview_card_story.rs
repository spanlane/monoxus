use dioxus::prelude::*;
use monoxus::PreviewCard;
use storybooxus::storycore::{StoryControls, StoryEntryMeta};
use storybooxus::{ErasedStory, TypedStory, story_rsx};

use super::shared::{AlignChoice, DismissBehaviorChoice, STORY_CATEGORY, SideChoice};
use super::{STAGE_CLASS, story_presentation};

const PARAGRAPH_CLASS: &str = "text-base text-balance text-foreground";
const TRIGGER_LINK_CLASS: &str = "text-foreground underline decoration-foreground/50 decoration-1 underline-offset-2 outline-none transition-colors hover:decoration-foreground data-[popup-open]:decoration-foreground focus-visible:no-underline focus-visible:ring-2 focus-visible:ring-foreground focus-visible:ring-offset-2 focus-visible:ring-offset-background data-[disabled]:pointer-events-none data-[disabled]:opacity-50";
const ACTION_BUTTON_CLASS: &str = "inline-flex h-8 items-center justify-center gap-2 rounded-button border border-border-input bg-background px-3 text-sm font-medium whitespace-nowrap text-foreground shadow-mini select-none transition-colors hover:bg-muted active:bg-muted/80 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-foreground focus-visible:ring-offset-2 focus-visible:ring-offset-background disabled:pointer-events-none disabled:opacity-50";
const POSITIONER_CLASS: &str = "z-50 h-[var(--positioner-height)] w-[var(--positioner-width)] max-w-[var(--available-width)]";
const POPUP_CLASS: &str = "relative z-50 flex h-[var(--popup-height,auto)] w-[var(--popup-width,auto)] origin-[var(--transform-origin)] rounded-card border border-border-card bg-background text-foreground shadow-popover outline-none transition-[scale,opacity] duration-150 ease-out data-[starting-style]:scale-[0.98] data-[starting-style]:opacity-0 data-[ending-style]:scale-[0.98] data-[ending-style]:opacity-0";
const ARROW_CLASS: &str = "block h-1.5 w-3 overflow-clip data-[side=bottom]:top-[-6px] data-[side=left]:right-[-9px] data-[side=left]:rotate-90 data-[side=right]:left-[-9px] data-[side=right]:-rotate-90 data-[side=top]:bottom-[-6px] data-[side=top]:rotate-180 before:content-[''] before:absolute before:bottom-0 before:left-1/2 before:h-[calc(6px*sqrt(2))] before:w-[calc(6px*sqrt(2))] before:bg-background before:border before:border-border-card before:[transform:translate(-50%,50%)_rotate(45deg)]";
const ANIMATED_POSITIONER_CLASS: &str = "z-50 h-[var(--positioner-height)] w-[var(--positioner-width)] max-w-[var(--available-width)] transition-[top,left,right,bottom,transform] duration-[0.35s] ease-[cubic-bezier(0.22,1,0.36,1)] data-[instant]:transition-none";
const ANIMATED_POPUP_CLASS: &str = "relative flex h-[var(--popup-height,auto)] w-[var(--popup-width,auto)] origin-[var(--transform-origin)] rounded-card border border-border-card bg-background text-foreground shadow-popover outline-none transition-[width,height,opacity,scale] duration-[0.35s] ease-[cubic-bezier(0.22,1,0.36,1)] data-[starting-style]:scale-90 data-[starting-style]:opacity-0 data-[ending-style]:scale-90 data-[ending-style]:opacity-0 data-[instant]:transition-none";
const ANIMATED_ARROW_CLASS: &str = "block h-1.5 w-3 overflow-clip transition-[left] duration-[0.35s] ease-[cubic-bezier(0.22,1,0.36,1)] data-[side=bottom]:top-[-6px] data-[side=left]:right-[-9px] data-[side=left]:rotate-90 data-[side=right]:left-[-9px] data-[side=right]:-rotate-90 data-[side=top]:bottom-[-6px] data-[side=top]:rotate-180 before:content-[''] before:absolute before:bottom-0 before:left-1/2 before:h-[calc(6px*sqrt(2))] before:w-[calc(6px*sqrt(2))] before:bg-background before:border before:border-border-card before:[transform:translate(-50%,50%)_rotate(45deg)]";
const ANIMATED_VIEWPORT_CLASS: &str = "relative h-full w-full overflow-clip [&_[data-current]]:w-[var(--popup-width)] [&_[data-current]]:translate-x-0 [&_[data-current]]:opacity-100 [&_[data-current]]:transition-[translate,opacity] [&_[data-current]]:duration-[350ms,175ms] [&_[data-current]]:ease-[cubic-bezier(0.22,1,0.36,1)] data-[activation-direction~='left']:[&_[data-current][data-starting-style]]:-translate-x-[30%] data-[activation-direction~='left']:[&_[data-current][data-starting-style]]:opacity-0 data-[activation-direction~='right']:[&_[data-current][data-starting-style]]:translate-x-[30%] data-[activation-direction~='right']:[&_[data-current][data-starting-style]]:opacity-0 [&_[data-previous]]:w-[var(--popup-width)] [&_[data-previous]]:translate-x-0 [&_[data-previous]]:opacity-100 [&_[data-previous]]:transition-[translate,opacity] [&_[data-previous]]:duration-[350ms,175ms] [&_[data-previous]]:ease-[cubic-bezier(0.22,1,0.36,1)] data-[activation-direction~='left']:[&_[data-previous][data-ending-style]]:translate-x-[30%] data-[activation-direction~='left']:[&_[data-previous][data-ending-style]]:opacity-0 data-[activation-direction~='right']:[&_[data-previous][data-ending-style]]:-translate-x-[30%] data-[activation-direction~='right']:[&_[data-previous][data-ending-style]]:opacity-0";

fn format_opt_inspector(v: &str) -> String {
    if v.is_empty() {
        String::from("none")
    } else {
        v.to_string()
    }
}

/// Deterministic inline SVG preview card panel for Typography, Design, and Art.
#[component]
pub fn PreviewCardTopicCard(topic: String) -> Element {
    if topic == "design" {
        rsx! {
            div {
                class: "flex w-min flex-col gap-2 p-2",
                svg {
                    width: "240",
                    height: "180",
                    view_box: "0 0 240 180",
                    class: "block aspect-[4/3] max-w-none rounded-sm border border-border-card bg-muted text-foreground",
                    role: "img",
                    "aria-label": "Minimalist geometric industrial clock study",
                    rect { x: "0", y: "0", width: "240", height: "180", fill: "currentColor", fill_opacity: "0.04" }
                    circle { cx: "120", cy: "90", r: "56", fill: "none", stroke: "currentColor", stroke_width: "2.5" }
                    circle { cx: "120", cy: "90", r: "4", fill: "currentColor" }
                    line { x1: "120", y1: "90", x2: "120", y2: "50", stroke: "currentColor", stroke_width: "3", stroke_linecap: "round" }
                    line { x1: "120", y1: "90", x2: "152", y2: "90", stroke: "currentColor", stroke_width: "2", stroke_linecap: "round" }
                    line { x1: "120", y1: "38", x2: "120", y2: "44", stroke: "currentColor", stroke_width: "2" }
                    line { x1: "120", y1: "136", x2: "120", y2: "142", stroke: "currentColor", stroke_width: "2" }
                    line { x1: "68", y1: "90", x2: "74", y2: "90", stroke: "currentColor", stroke_width: "2" }
                    line { x1: "166", y1: "90", x2: "172", y2: "90", stroke: "currentColor", stroke_width: "2" }
                }
                p {
                    class: "m-0 text-sm leading-5 text-foreground",
                    strong { "Design" }
                    " is the concept or proposal for an object, process, or system."
                }
            }
        }
    } else if topic == "art" {
        rsx! {
            div {
                class: "flex w-min flex-col gap-2 p-2",
                svg {
                    width: "240",
                    height: "200",
                    view_box: "0 0 240 200",
                    class: "block max-w-none rounded-sm border border-border-card bg-muted text-foreground",
                    role: "img",
                    "aria-label": "Framed abstract portrait composition",
                    rect { x: "0", y: "0", width: "240", height: "200", fill: "currentColor", fill_opacity: "0.04" }
                    rect { x: "24", y: "18", width: "192", height: "164", rx: "2", fill: "none", stroke: "currentColor", stroke_width: "1.5", stroke_opacity: "0.4" }
                    path { d: "M40 166 Q 92 108 136 132 T 200 120 L 200 166 Z", fill: "currentColor", fill_opacity: "0.14" }
                    circle { cx: "120", cy: "76", r: "26", fill: "currentColor", fill_opacity: "0.18", stroke: "currentColor", stroke_width: "1.5" }
                    path { d: "M76 166 C 84 124, 156 124, 164 166", fill: "currentColor", fill_opacity: "0.22", stroke: "currentColor", stroke_width: "1.5" }
                }
                p {
                    class: "m-0 text-sm leading-5 text-foreground",
                    strong { "Art" }
                    " is a diverse range of cultural activity centered around works utilizing creative or imaginative talents to evoke a worthwhile experience."
                }
            }
        }
    } else {
        rsx! {
            div {
                class: "flex w-min flex-col gap-2 p-2",
                svg {
                    width: "224",
                    height: "150",
                    view_box: "0 0 224 150",
                    class: "block aspect-[3/2] max-w-none rounded-sm border border-border-card bg-muted text-foreground",
                    role: "img",
                    "aria-label": "Typography specimen grid illustration",
                    rect { x: "0", y: "0", width: "224", height: "150", fill: "currentColor", fill_opacity: "0.04" }
                    line { x1: "16", y1: "42", x2: "208", y2: "42", stroke: "currentColor", stroke_opacity: "0.2", stroke_dasharray: "3 3" }
                    line { x1: "16", y1: "108", x2: "208", y2: "108", stroke: "currentColor", stroke_opacity: "0.35" }
                    line { x1: "16", y1: "126", x2: "208", y2: "126", stroke: "currentColor", stroke_opacity: "0.2", stroke_dasharray: "3 3" }
                    text {
                        x: "22",
                        y: "106",
                        font_size: "68",
                        font_weight: "700",
                        font_family: "ui-serif, Georgia, serif",
                        fill: "currentColor",
                        "Aa"
                    }
                    rect { x: "126", y: "48", width: "74", height: "8", rx: "2", fill: "currentColor", fill_opacity: "0.28" }
                    rect { x: "126", y: "66", width: "62", height: "6", rx: "2", fill: "currentColor", fill_opacity: "0.18" }
                    rect { x: "126", y: "80", width: "70", height: "6", rx: "2", fill: "currentColor", fill_opacity: "0.18" }
                    rect { x: "126", y: "94", width: "48", height: "6", rx: "2", fill: "currentColor", fill_opacity: "0.14" }
                }
                p {
                    class: "m-0 text-sm leading-5 text-foreground",
                    strong { "Typography" }
                    " is the art and science of arranging type to make written language clear, visually appealing, and effective in communication."
                }
            }
        }
    }
}

/// Reactive payload panel rendered inside `PreviewCard::Viewport` for Demo 4.
#[component]
pub fn PreviewCardAnimatingPanel() -> Element {
    let topic = PreviewCard::use_payload::<String>().unwrap_or_else(|| String::from("typography"));
    rsx! {
        PreviewCardTopicCard { topic }
    }
}

/// Returns all 4 official Base UI `PreviewCard` Storybooxus stories in catalog order.
pub fn stories() -> Vec<ErasedStory> {
    vec![
        preview_card_story(),
        preview_card_detached_triggers_story(),
        preview_card_controlled_multiple_triggers_story(),
        preview_card_animating_story(),
    ]
}

// ---------------------------------------------------------------------------
// 1. preview-card (Default — Hero)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, StoryControls)]
pub struct PreviewCardStoryState {
    #[story(control(
        label = "Open Delay (ms)",
        min = 0,
        max = 1500,
        step = 50,
        library_value = 600,
        category = "Behavior"
    ))]
    pub open_delay: u64,
    #[story(control(
        label = "Close Delay (ms)",
        min = 0,
        max = 1000,
        step = 50,
        library_value = 300,
        category = "Behavior"
    ))]
    pub close_delay: u64,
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
        label = "Ignore Non-Keyboard Focus",
        library_value = true,
        category = "Behavior"
    ))]
    pub ignore_non_keyboard_focus: bool,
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
    /// Live mirror of the PreviewCard open state (State Inspector only).
    pub live_open: bool,
    /// Count of open transitions recorded on stage (State Inspector only).
    pub open_count: u32,
}

impl Default for PreviewCardStoryState {
    fn default() -> Self {
        Self {
            open_delay: 600,
            close_delay: 300,
            disabled: false,
            trigger_disabled: false,
            ignore_non_keyboard_focus: true,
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

pub fn preview_card_story() -> ErasedStory {
    TypedStory::from_view(
        StoryEntryMeta {
            slug: "preview-card",
            title: "Default",
            category: STORY_CATEGORY,
            description: "Hover- and focus-triggered link preview popup with arrow, configurable open/close delays, positioning, and dismissal policies.",
            component_name: "Preview Card",
            source_file: "ui/monoxus/site/src/stories/preview_card_story.rs",
            source_line: line!(),
            substories: &[],
        },
        PreviewCardStoryState::default(),
        story_rsx! {
            state: |state: &PreviewCardStoryState, ctx|
            imports: [
                "use monoxus::PreviewCard;",
            ],
            stage_setup: {
                let ctx_open = ctx.clone();
            },
            rsx: {
                #[story(unwrap)]
                div {
                    class: STAGE_CLASS,
                    PreviewCard {
                        #[story(default = 600_u64)]
                        open_delay: state.open_delay,
                        #[story(default = 300_u64)]
                        close_delay: state.close_delay,
                        #[story(default = false)]
                        disabled: state.disabled,
                        #[story(default = true)]
                        ignore_non_keyboard_focus: state.ignore_non_keyboard_focus,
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
                        p {
                            class: PARAGRAPH_CLASS,
                            "The principles of good "
                            PreviewCard::Trigger {
                                #[story(default = false)]
                                disabled: state.trigger_disabled,
                                href: "https://en.wikipedia.org/wiki/Typography",
                                target: "_blank",
                                rel: "noopener noreferrer",
                                class: TRIGGER_LINK_CLASS,
                                "typography"
                            }
                            " remain in the digital age."
                        }
                        PreviewCard::Portal {
                            PreviewCard::Backdrop {}
                            PreviewCard::Positioner {
                                #[story(
                                    default_if = state.side == SideChoice::Bottom,
                                    code = state.side.rsx_expr("PreviewCard::Side")
                                )]
                                side: state.side.to_placement_side(),
                                #[story(
                                    default_if = state.align == AlignChoice::Center,
                                    code = state.align.rsx_expr("PreviewCard::Align")
                                )]
                                align: state.align.to_placement_align(),
                                #[story(default = 0.0_f32)]
                                side_offset: state.side_offset,
                                #[story(default = 0.0_f32)]
                                align_offset: state.align_offset,
                                class: POSITIONER_CLASS,
                                PreviewCard::Popup {
                                    #[story(
                                        default_if = state.escape_key_down_behavior == DismissBehaviorChoice::Close,
                                        code = state.escape_key_down_behavior.rsx_expr("PreviewCard::DismissBehavior")
                                    )]
                                    escape_key_down_behavior: state.escape_key_down_behavior.to_dismiss_behavior(),
                                    #[story(
                                        default_if = state.interact_outside_behavior == DismissBehaviorChoice::Close,
                                        code = state.interact_outside_behavior.rsx_expr("PreviewCard::DismissBehavior")
                                    )]
                                    interact_outside_behavior: state.interact_outside_behavior.to_dismiss_behavior(),
                                    class: POPUP_CLASS,
                                    PreviewCard::Arrow { class: ARROW_CLASS }
                                    PreviewCardTopicCard { topic: String::from("typography") }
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
// 2. preview-card-detached-triggers (Detached triggers)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Default, StoryControls)]
pub struct PreviewCardDetachedTriggersStoryState {
    /// Live mirror of the PreviewCard open state (State Inspector only).
    pub live_open: bool,
}

pub fn preview_card_detached_triggers_story() -> ErasedStory {
    TypedStory::from_view(
        StoryEntryMeta {
            slug: "preview-card-detached-triggers",
            title: "Detached triggers",
            category: STORY_CATEGORY,
            description: "External PreviewCard::Trigger placed outside PreviewCard and connected via a shared handle from `PreviewCard::use_handle::<()>()`. ",
            component_name: "Preview Card",
            source_file: "ui/monoxus/site/src/stories/preview_card_story.rs",
            source_line: line!(),
            substories: &[],
        },
        PreviewCardDetachedTriggersStoryState::default(),
        story_rsx! {
            state: |_state: &PreviewCardDetachedTriggersStoryState, ctx|
            imports: [
                "use monoxus::PreviewCard;",
            ],
            preamble: {
                let handle = PreviewCard::use_handle::<()>();
            },
            stage_setup: {
                let ctx_open = ctx.clone();
            },
            rsx: {
                #[story(unwrap)]
                div {
                    class: STAGE_CLASS,
                    p {
                        class: PARAGRAPH_CLASS,
                        "The principles of good "
                        PreviewCard::Trigger {
                            handle: handle.clone(),
                            href: "https://en.wikipedia.org/wiki/Typography",
                            target: "_blank",
                            rel: "noopener noreferrer",
                            class: TRIGGER_LINK_CLASS,
                            "typography"
                        }
                        " remain in the digital age."
                    }
                    PreviewCard {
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
                        PreviewCard::Portal {
                            PreviewCard::Positioner {
                                side_offset: 8.0,
                                class: POSITIONER_CLASS,
                                PreviewCard::Popup {
                                    class: POPUP_CLASS,
                                    PreviewCard::Arrow { class: ARROW_CLASS }
                                    PreviewCardTopicCard { topic: String::from("typography") }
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
// 3. preview-card-controlled-multiple-triggers (Controlled mode with multiple triggers)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Default, StoryControls)]
pub struct PreviewCardControlledMultiStoryState {
    /// Live mirror of the controlled PreviewCard open state (State Inspector only).
    pub live_open: bool,
    /// Live mirror of the active trigger ID (State Inspector only).
    pub live_trigger_id: String,
    /// Live mirror of the active typed trigger payload (State Inspector only).
    pub live_payload: String,
}

pub fn preview_card_controlled_multiple_triggers_story() -> ErasedStory {
    TypedStory::from_view(
        StoryEntryMeta {
            slug: "preview-card-controlled-multiple-triggers",
            title: "Controlled mode with multiple triggers",
            category: STORY_CATEGORY,
            description: "Controlled PreviewCard coordinating multiple detached triggers via `open`, `trigger_id`, typed `OverlayPayload`, and an external programmatic trigger button.",
            component_name: "Preview Card",
            source_file: "ui/monoxus/site/src/stories/preview_card_story.rs",
            source_line: line!(),
            substories: &[],
        },
        PreviewCardControlledMultiStoryState::default(),
        story_rsx! {
            state: |_state: &PreviewCardControlledMultiStoryState, ctx|
            imports: [
                "use monoxus::PreviewCard;",
            ],
            preamble: {
                let handle = PreviewCard::use_handle::<String>();
                let mut open = use_signal(|| false);
                let mut trigger_id = use_signal(|| Option::<String>::None);
                let active_topic = handle
                    .payload()
                    .unwrap_or_else(|| String::from("typography"));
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
                        class: "flex flex-wrap items-baseline justify-center gap-3",
                        p {
                            class: PARAGRAPH_CLASS,
                            "Discover "
                            PreviewCard::Trigger {
                                id: "trigger-1",
                                handle: handle.clone(),
                                href: "https://en.wikipedia.org/wiki/Typography",
                                target: "_blank",
                                rel: "noopener noreferrer",
                                payload: PreviewCard::Payload::new_eq(String::from("typography")),
                                class: TRIGGER_LINK_CLASS,
                                "typography"
                            }
                            ", "
                            PreviewCard::Trigger {
                                id: "trigger-2",
                                handle: handle.clone(),
                                href: "https://en.wikipedia.org/wiki/Industrial_design",
                                target: "_blank",
                                rel: "noopener noreferrer",
                                payload: PreviewCard::Payload::new_eq(String::from("design")),
                                class: TRIGGER_LINK_CLASS,
                                "design"
                            }
                            ", or "
                            PreviewCard::Trigger {
                                id: "trigger-3",
                                handle: handle.clone(),
                                href: "https://en.wikipedia.org/wiki/Art",
                                target: "_blank",
                                rel: "noopener noreferrer",
                                payload: PreviewCard::Payload::new_eq(String::from("art")),
                                class: TRIGGER_LINK_CLASS,
                                "art"
                            }
                            "."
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

                    PreviewCard {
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
                        PreviewCard::Portal {
                            PreviewCard::Positioner {
                                side_offset: 8.0,
                                class: POSITIONER_CLASS,
                                PreviewCard::Popup {
                                    class: POPUP_CLASS,
                                    PreviewCard::Arrow { class: ARROW_CLASS }
                                    PreviewCardTopicCard { topic: active_topic }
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
// 4. preview-card-animating (Animating the Preview Card)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Default, StoryControls)]
pub struct PreviewCardAnimatingStoryState {
    /// Live mirror of the PreviewCard open state (State Inspector only).
    pub live_open: bool,
    /// Live mirror of the active topic key (State Inspector only).
    pub live_topic: String,
}

pub fn preview_card_animating_story() -> ErasedStory {
    TypedStory::from_view(
        StoryEntryMeta {
            slug: "preview-card-animating",
            title: "Animating the Preview Card",
            category: STORY_CATEGORY,
            description: "Multi-trigger PreviewCard using `PreviewCard::Viewport` to morph position, size, and directional content across Typography, Design, and Art links.",
            component_name: "Preview Card",
            source_file: "ui/monoxus/site/src/stories/preview_card_story.rs",
            source_line: line!(),
            substories: &[],
        },
        PreviewCardAnimatingStoryState::default(),
        story_rsx! {
            state: |_state: &PreviewCardAnimatingStoryState, ctx|
            imports: [
                "use monoxus::PreviewCard;",
            ],
            preamble: {
                let handle = PreviewCard::use_handle::<String>();
            },
            stage_setup: {
                let handle_fx = handle.clone();
                let ctx_open = ctx.clone();
                let ctx_fx = ctx.clone();
                let mut last_topic = use_signal(String::new);
                use_effect(move || {
                    let topic = handle_fx.payload().unwrap_or_default();
                    if *last_topic.peek() != topic {
                        last_topic.set(topic.clone());
                        ctx_fx.update_state(|s, log| {
                            if s.live_topic == topic {
                                return;
                            }
                            let before = format_opt_inspector(&s.live_topic);
                            s.live_topic = topic.clone();
                            log.record_transition(
                                0,
                                "topic_change",
                                before,
                                format_opt_inspector(&topic),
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
                    p {
                        class: PARAGRAPH_CLASS,
                        "Discover "
                        PreviewCard::Trigger {
                            handle: handle.clone(),
                            href: "https://en.wikipedia.org/wiki/Typography",
                            target: "_blank",
                            rel: "noopener noreferrer",
                            payload: PreviewCard::Payload::new_eq(String::from("typography")),
                            class: TRIGGER_LINK_CLASS,
                            "typography"
                        }
                        ", "
                        PreviewCard::Trigger {
                            handle: handle.clone(),
                            href: "https://en.wikipedia.org/wiki/Design",
                            target: "_blank",
                            rel: "noopener noreferrer",
                            payload: PreviewCard::Payload::new_eq(String::from("design")),
                            class: TRIGGER_LINK_CLASS,
                            "design"
                        }
                        ", or "
                        PreviewCard::Trigger {
                            handle: handle.clone(),
                            href: "https://en.wikipedia.org/wiki/Art",
                            target: "_blank",
                            rel: "noopener noreferrer",
                            payload: PreviewCard::Payload::new_eq(String::from("art")),
                            class: TRIGGER_LINK_CLASS,
                            "art"
                        }
                        "."
                    }

                    PreviewCard {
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
                        PreviewCard::Portal {
                            PreviewCard::Positioner {
                                side_offset: 8.0,
                                class: ANIMATED_POSITIONER_CLASS,
                                PreviewCard::Popup {
                                    class: ANIMATED_POPUP_CLASS,
                                    PreviewCard::Arrow { class: ANIMATED_ARROW_CLASS }
                                    PreviewCard::Viewport {
                                        class: ANIMATED_VIEWPORT_CLASS,
                                        PreviewCardAnimatingPanel {}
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
        s.live_topic = String::new();
    })
    .with_state_inspector(|s| {
        vec![
            (String::from("open"), s.live_open.to_string()),
            (
                String::from("active_topic"),
                format_opt_inspector(&s.live_topic),
            ),
        ]
    })
    .erase()
}
