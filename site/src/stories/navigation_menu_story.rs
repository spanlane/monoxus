use dioxus::prelude::*;
use iconoxus::lucide::{ChevronDown, ChevronRight};
use monoxus::NavigationMenu;
use storybooxus::storycore::{StoryChoice, StoryControls, StoryEntryMeta};
use storybooxus::{ErasedStory, TypedStory, story_rsx};

use super::shared::{AlignChoice, STORY_CATEGORY, SideChoice};
use super::{STAGE_CLASS, story_presentation};

const ROOT_CLASS: &str = "min-w-max rounded-card-sm border border-border-card bg-background p-1 text-foreground shadow-mini";
const LIST_CLASS: &str = "relative m-0 flex list-none gap-0.5 p-0 data-[orientation=vertical]:flex-col data-[orientation=vertical]:items-stretch";
const TRIGGER_CLASS: &str = "inline-flex h-8 items-center justify-center gap-1.5 rounded-button border-0 bg-transparent px-2 text-sm font-normal text-foreground no-underline select-none transition-colors min-[501px]:px-3 hover:bg-muted data-[pressed]:bg-muted data-[popup-open]:bg-muted data-[active]:bg-muted data-[disabled]:pointer-events-none data-[disabled]:text-muted-foreground data-[disabled]:opacity-50 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-foreground focus-visible:ring-offset-1 focus-visible:ring-offset-background";
const ICON_CLASS: &str = "flex items-center justify-center transition-transform duration-200 ease-out data-[popup-open]:rotate-180";
const NESTED_ICON_CLASS: &str = "absolute top-1/2 right-2.5 flex -translate-y-1/2 items-center justify-center transition-transform duration-200 ease-out data-[popup-open]:rotate-180";
const BACKDROP_CLASS: &str = "pointer-events-none";
const POSITIONER_CLASS: &str = "z-50 h-[var(--positioner-height)] w-[var(--positioner-width)] max-w-[var(--available-width)] transition-[top,left,right,bottom] duration-[var(--duration)] ease-[var(--easing)] before:absolute before:content-[''] data-[instant]:transition-none data-[side=bottom]:before:top-[-10px] data-[side=bottom]:before:right-0 data-[side=bottom]:before:left-0 data-[side=bottom]:before:h-2.5 data-[side=left]:before:top-0 data-[side=left]:before:right-[-10px] data-[side=left]:before:bottom-0 data-[side=left]:before:w-2.5 data-[side=right]:before:top-0 data-[side=right]:before:bottom-0 data-[side=right]:before:left-[-10px] data-[side=right]:before:w-2.5 data-[side=top]:before:right-0 data-[side=top]:before:bottom-[-10px] data-[side=top]:before:left-0 data-[side=top]:before:h-2.5";
const POSITIONER_STYLE: &str = "--duration: 0.35s; --easing: cubic-bezier(0.22, 1, 0.36, 1);";
const POPUP_CLASS: &str = "relative h-[var(--popup-height)] w-[var(--popup-width)] origin-[var(--transform-origin)] rounded-card-sm border border-border-card bg-background text-foreground shadow-popover outline-none transition-[opacity,width,height,scale] duration-[var(--duration)] ease-[var(--easing)] data-[starting-style]:scale-90 data-[starting-style]:opacity-0 data-[ending-style]:scale-90 data-[ending-style]:opacity-0 data-[ending-style]:duration-150 data-[ending-style]:ease-out";
const INLINE_POPUP_CLASS: &str = "relative h-[var(--popup-height)] w-[var(--popup-width)] origin-[var(--transform-origin)] rounded-card-sm border border-border-card bg-background text-foreground shadow-popover outline-none transition-[opacity,width,height,scale] duration-[var(--duration)] ease-[var(--easing)] data-[starting-style]:scale-90 data-[starting-style]:opacity-0 data-[ending-style]:scale-90 data-[ending-style]:opacity-0 data-[ending-style]:duration-150 data-[ending-style]:ease-out data-[ending-style]:transition-[opacity,scale]";
const ARROW_CLASS: &str = "block h-1.5 w-3 overflow-clip transition-[left,right] duration-[var(--duration)] ease-[var(--easing)] data-[side=bottom]:top-[-6px] data-[side=left]:right-[-9px] data-[side=left]:rotate-90 data-[side=right]:left-[-9px] data-[side=right]:-rotate-90 data-[side=top]:bottom-[-6px] data-[side=top]:rotate-180 before:content-[''] before:absolute before:bottom-0 before:left-1/2 before:h-[calc(6px*sqrt(2))] before:w-[calc(6px*sqrt(2))] before:bg-background before:border before:border-border-card before:[transform:translate(-50%,50%)_rotate(45deg)]";
const VIEWPORT_CLASS: &str = "relative h-full w-full overflow-hidden";
const HERO_CONTENT_CLASS: &str = "h-full w-[calc(100vw-40px)] p-2 min-[500px]:w-max min-[500px]:max-w-[400px] transition-[opacity,translate] duration-[var(--duration)] ease-[var(--easing)] data-[starting-style]:opacity-0 data-[ending-style]:opacity-0 data-[starting-style]:data-[activation-direction=left]:translate-x-[-50%] data-[starting-style]:data-[activation-direction=right]:translate-x-[50%] data-[ending-style]:data-[activation-direction=left]:translate-x-[50%] data-[ending-style]:data-[activation-direction=right]:translate-x-[-50%]";
const NESTED_CONTENT_CLASS: &str = "h-full w-[calc(100vw-40px)] p-2 min-[500px]:w-max min-[500px]:min-w-[400px] transition-[opacity,translate] duration-[var(--duration)] ease-[var(--easing)] data-[starting-style]:opacity-0 data-[ending-style]:opacity-0 data-[starting-style]:data-[activation-direction=left]:translate-x-[-50%] data-[starting-style]:data-[activation-direction=right]:translate-x-[50%] data-[ending-style]:data-[activation-direction=left]:translate-x-[50%] data-[ending-style]:data-[activation-direction=right]:translate-x-[-50%]";
const PRODUCT_CONTENT_CLASS: &str = "h-full w-[calc(100vw-40px)] p-0 min-[700px]:[width:min(675px,calc(100vw-40px))] transition-[opacity,translate] duration-[calc(var(--duration)*0.5),var(--duration)] ease-[ease,cubic-bezier(0.4,0,0.2,1)] data-[starting-style]:data-[activation-direction=left]:opacity-0 data-[starting-style]:data-[activation-direction=right]:opacity-0 data-[ending-style]:opacity-0 data-[ending-style]:duration-[calc(var(--duration)*0.5)] data-[ending-style]:ease-out data-[starting-style]:data-[activation-direction=left]:translate-x-[-2rem] data-[starting-style]:data-[activation-direction=right]:translate-x-[2rem] data-[ending-style]:data-[activation-direction=left]:translate-x-[2rem] data-[ending-style]:data-[activation-direction=right]:translate-x-[-2rem]";
const LEARN_CONTENT_CLASS: &str = "h-full w-[calc(100vw-40px)] p-0 min-[700px]:[width:min(500px,calc(100vw-40px))] transition-[opacity,translate] duration-[calc(var(--duration)*0.5),var(--duration)] ease-[ease,cubic-bezier(0.4,0,0.2,1)] data-[starting-style]:data-[activation-direction=left]:opacity-0 data-[starting-style]:data-[activation-direction=right]:opacity-0 data-[ending-style]:opacity-0 data-[ending-style]:duration-[calc(var(--duration)*0.5)] data-[ending-style]:ease-out data-[starting-style]:data-[activation-direction=left]:translate-x-[-2rem] data-[starting-style]:data-[activation-direction=right]:translate-x-[2rem] data-[ending-style]:data-[activation-direction=left]:translate-x-[2rem] data-[ending-style]:data-[activation-direction=right]:translate-x-[-2rem]";
const INLINE_LIST_CLASS: &str = "m-0 flex list-none flex-row gap-1 overflow-x-auto p-2 min-[700px]:h-[var(--popup-height)] min-[700px]:flex-col min-[700px]:gap-0.5 min-[700px]:overflow-x-visible min-[700px]:overflow-y-clip min-[700px]:border-r min-[700px]:border-border-card min-[700px]:transition-[height] min-[700px]:duration-[var(--duration)] min-[700px]:ease-[var(--easing)]";
const INLINE_TRIGGER_CLASS: &str = "m-0 flex w-full min-w-[10rem] flex-col items-start gap-1 rounded-button border-0 bg-transparent p-2 text-left text-inherit transition-colors hover:bg-muted data-[pressed]:bg-muted data-[popup-open]:bg-muted focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-foreground focus-visible:ring-offset-1 focus-visible:ring-offset-background";
const INLINE_CONTENT_CLASS: &str = "flex h-full translate-x-0 flex-col gap-4 p-4 min-[700px]:blur-0 transition-[opacity,translate,filter] duration-[var(--duration)] ease-[var(--easing)] min-[700px]:duration-[calc(var(--duration)*1.35)] min-[700px]:ease-[cubic-bezier(0.16,1,0.3,1)] data-[starting-style]:data-[activation-direction=left]:opacity-0 data-[starting-style]:data-[activation-direction=right]:opacity-0 data-[starting-style]:data-[activation-direction=left]:translate-x-[-50%] data-[starting-style]:data-[activation-direction=right]:translate-x-[50%] data-[ending-style]:opacity-0 data-[ending-style]:data-[activation-direction=left]:translate-x-[50%] data-[ending-style]:data-[activation-direction=right]:translate-x-[-50%] min-[700px]:data-[starting-style]:data-[activation-direction=up]:opacity-0 min-[700px]:data-[starting-style]:data-[activation-direction=down]:opacity-0 min-[700px]:data-[starting-style]:data-[activation-direction=up]:translate-y-[-72px] min-[700px]:data-[starting-style]:data-[activation-direction=down]:translate-y-[72px] min-[700px]:data-[starting-style]:blur-[2px] min-[700px]:data-[ending-style]:data-[activation-direction=up]:translate-y-[72px] min-[700px]:data-[ending-style]:data-[activation-direction=down]:translate-y-[-72px] min-[700px]:data-[ending-style]:blur-[2px]";
const LINK_CARD_CLASS: &str = "relative block h-full w-full rounded-button border-0 bg-transparent p-2 text-left text-inherit no-underline transition-colors hover:bg-muted data-[pressed]:bg-muted data-[active]:bg-muted focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-foreground focus-visible:ring-offset-1 focus-visible:ring-offset-background";

fn format_opt_inspector(v: &str) -> String {
    if v.is_empty() {
        String::from("none")
    } else {
        v.to_string()
    }
}

/// Layout and keyboard navigation orientation mapped to `NavigationMenu::Orientation`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, StoryChoice)]
pub enum OrientationChoice {
    #[default]
    Horizontal,
    Vertical,
}

impl OrientationChoice {
    pub const fn to_orientation(self) -> NavigationMenu::Orientation {
        match self {
            Self::Horizontal => NavigationMenu::Orientation::Horizontal,
            Self::Vertical => NavigationMenu::Orientation::Vertical,
        }
    }

    pub fn rsx_expr(self) -> String {
        format!("NavigationMenu::Orientation::{}", self.rsx_variant())
    }
}

/// Hover/click activation mode mapped to `NavigationMenu::ActivationMode`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, StoryChoice)]
pub enum ActivationModeChoice {
    #[default]
    Automatic,
    Manual,
}

impl ActivationModeChoice {
    pub const fn to_activation_mode(self) -> NavigationMenu::ActivationMode {
        match self {
            Self::Automatic => NavigationMenu::ActivationMode::Automatic,
            Self::Manual => NavigationMenu::ActivationMode::Manual,
        }
    }

    pub fn rsx_expr(self) -> String {
        format!("NavigationMenu::ActivationMode::{}", self.rsx_variant())
    }
}

/// Outside-interaction dismissal policy mapped to `NavigationMenu::OutsideBehavior`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, StoryChoice)]
pub enum OutsideBehaviorChoice {
    #[default]
    Close,
    Ignore,
}

impl OutsideBehaviorChoice {
    pub const fn to_outside_behavior(self) -> NavigationMenu::OutsideBehavior {
        match self {
            Self::Close => NavigationMenu::OutsideBehavior::Close,
            Self::Ignore => NavigationMenu::OutsideBehavior::Ignore,
        }
    }

    pub fn rsx_expr(self) -> String {
        format!("NavigationMenu::OutsideBehavior::{}", self.rsx_variant())
    }
}

/// Returns all 3 `NavigationMenu` Storybooxus stories in catalog order.
pub fn stories() -> Vec<ErasedStory> {
    vec![
        navigation_menu_story(),
        navigation_menu_nested_story(),
        navigation_menu_nested_inline_story(),
    ]
}

// ---------------------------------------------------------------------------
// 1. navigation-menu (Default — Hero)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, StoryControls)]
pub struct NavigationMenuStoryState {
    #[story(control(
        label = "Orientation",
        library_value = OrientationChoice::Horizontal,
        category = "Behavior"
    ))]
    pub orientation: OrientationChoice,
    #[story(control(
        label = "Activation Mode",
        library_value = ActivationModeChoice::Automatic,
        category = "Behavior"
    ))]
    pub activation_mode: ActivationModeChoice,
    #[story(control(
        label = "Open Delay (ms)",
        min = 0,
        max = 500,
        step = 50,
        library_value = 50,
        category = "Behavior"
    ))]
    pub delay: u64,
    #[story(control(
        label = "Close Delay (ms)",
        min = 0,
        max = 500,
        step = 50,
        library_value = 50,
        category = "Behavior"
    ))]
    pub close_delay: u64,
    #[story(control(
        label = "Close On Click",
        library_value = false,
        category = "Behavior"
    ))]
    pub close_on_click: bool,
    #[story(control(
        label = "Disable Handbook Trigger",
        library_value = false,
        category = "State"
    ))]
    pub trigger_disabled: bool,
    #[story(control(
        label = "Mark GitHub Active",
        library_value = false,
        category = "State"
    ))]
    pub link_active: bool,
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
        label = "Side Offset (px)",
        min = 0.0,
        max = 32.0,
        step = 2.0,
        library_value = 0.0,
        category = "Positioning"
    ))]
    pub side_offset: f32,
    #[story(control(
        label = "Align Offset (px)",
        min = -32.0,
        max = 32.0,
        step = 2.0,
        library_value = 0.0,
        category = "Positioning"
    ))]
    pub align_offset: f32,
    #[story(control(
        label = "Escape Keydown Behavior",
        library_value = OutsideBehaviorChoice::Close,
        category = "Dismissal"
    ))]
    pub escape_keydown_behavior: OutsideBehaviorChoice,
    #[story(control(
        label = "Interact Outside Behavior",
        library_value = OutsideBehaviorChoice::Close,
        category = "Dismissal"
    ))]
    pub interact_outside_behavior: OutsideBehaviorChoice,
    /// Active item value (State Inspector only).
    pub active_value: String,
    /// Whether any navigation menu panel is open (State Inspector only).
    pub open: bool,
}

impl Default for NavigationMenuStoryState {
    fn default() -> Self {
        Self {
            orientation: OrientationChoice::Horizontal,
            activation_mode: ActivationModeChoice::Automatic,
            delay: 50,
            close_delay: 50,
            close_on_click: false,
            trigger_disabled: false,
            link_active: false,
            side: SideChoice::Bottom,
            align: AlignChoice::Center,
            side_offset: 10.0,
            align_offset: 0.0,
            escape_keydown_behavior: OutsideBehaviorChoice::Close,
            interact_outside_behavior: OutsideBehaviorChoice::Close,
            active_value: String::new(),
            open: false,
        }
    }
}

pub fn navigation_menu_story() -> ErasedStory {
    TypedStory::from_view(
        StoryEntryMeta {
            slug: "navigation-menu",
            title: "Default",
            category: STORY_CATEGORY,
            description: "Site navigation landmark with Overview and Handbook dropdown panels, a direct GitHub link, animated floating Popup sizing, Arrow indicator, and directional Content transitions.",
            component_name: "Navigation Menu",
            source_file: "ui/monoxus/site/src/stories/navigation_menu_story.rs",
            source_line: line!(),
            substories: &[],
        },
        NavigationMenuStoryState::default(),
        story_rsx! {
            state: |state: &NavigationMenuStoryState, ctx|
            imports: [
                "use iconoxus::lucide::ChevronDown;",
                "use monoxus::NavigationMenu;",
            ],
            preamble: {
                const OVERVIEW_LINKS: [(&str, &str); 4] = [
                    ("Quick Start", "Install and assemble your first component."),
                    ("Accessibility", "Learn how accessible primitives handle focus and semantics."),
                    ("Releases", "See what is new in the latest Monoxus versions."),
                    ("About", "Learn more about Monoxus and its headless architecture."),
                ];
                const HANDBOOK_LINKS: [(&str, &str); 3] = [
                    ("Styling", "Style components with plain CSS, Tailwind CSS, or custom tokens."),
                    ("Animation", "Animate panels with CSS transitions, keyframes, or spring physics."),
                    ("Composition", "Replace and compose parts with your own existing components."),
                ];
            },
            stage_setup: {
                let ctx_val = ctx.clone();
            },
            rsx: {
                #[story(unwrap)]
                div {
                    class: STAGE_CLASS,
                    NavigationMenu {
                        #[story(
                            default_if = state.orientation == OrientationChoice::Horizontal,
                            code = state.orientation.rsx_expr()
                        )]
                        orientation: state.orientation.to_orientation(),
                        #[story(
                            default_if = state.activation_mode == ActivationModeChoice::Automatic,
                            code = state.activation_mode.rsx_expr()
                        )]
                        activation_mode: state.activation_mode.to_activation_mode(),
                        #[story(default = 50)]
                        delay: state.delay,
                        #[story(default = 50)]
                        close_delay: state.close_delay,
                        class: ROOT_CLASS,
                        #[story(stage)]
                        on_value_change: move |next_val: String| {
                            ctx_val.update_state(|s, log| {
                                let before = format_opt_inspector(&s.active_value);
                                s.active_value = next_val.clone();
                                s.open = !next_val.is_empty();
                                log.record_transition(
                                    0,
                                    "value_change",
                                    before,
                                    format_opt_inspector(&next_val),
                                    None,
                                );
                            });
                        },
                        NavigationMenu::List {
                            class: LIST_CLASS,
                            NavigationMenu::Item {
                                value: "overview",
                                NavigationMenu::Trigger {
                                    class: TRIGGER_CLASS,
                                    "Overview"
                                    NavigationMenu::Icon {
                                        class: ICON_CLASS,
                                        ChevronDown { size: 14 }
                                    }
                                }
                                NavigationMenu::Content {
                                    #[story(
                                        default_if = state.escape_keydown_behavior == OutsideBehaviorChoice::Close,
                                        code = state.escape_keydown_behavior.rsx_expr()
                                    )]
                                    escape_keydown_behavior: state.escape_keydown_behavior.to_outside_behavior(),
                                    #[story(
                                        default_if = state.interact_outside_behavior == OutsideBehaviorChoice::Close,
                                        code = state.interact_outside_behavior.rsx_expr()
                                    )]
                                    interact_outside_behavior: state.interact_outside_behavior.to_outside_behavior(),
                                    class: HERO_CONTENT_CLASS,
                                    ul {
                                        class: "m-0 grid list-none grid-cols-2 p-0 max-[500px]:grid-cols-1",
                                        for (title, description) in OVERVIEW_LINKS {
                                            li {
                                                key: "{title}",
                                                NavigationMenu::Link {
                                                    href: "#",
                                                    #[story(default = false)]
                                                    close_on_click: state.close_on_click,
                                                    #[story(stage)]
                                                    on_click: move |evt: MouseEvent| evt.prevent_default(),
                                                    class: LINK_CARD_CLASS,
                                                    h3 {
                                                        class: "m-0 mb-1 text-sm leading-4 font-medium text-foreground",
                                                        "{title}"
                                                    }
                                                    p {
                                                        class: "m-0 text-sm text-muted-foreground",
                                                        "{description}"
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                            NavigationMenu::Item {
                                value: "handbook",
                                NavigationMenu::Trigger {
                                    #[story(default = false)]
                                    disabled: state.trigger_disabled,
                                    class: TRIGGER_CLASS,
                                    "Handbook"
                                    NavigationMenu::Icon {
                                        class: ICON_CLASS,
                                        ChevronDown { size: 14 }
                                    }
                                }
                                NavigationMenu::Content {
                                    #[story(
                                        default_if = state.escape_keydown_behavior == OutsideBehaviorChoice::Close,
                                        code = state.escape_keydown_behavior.rsx_expr()
                                    )]
                                    escape_keydown_behavior: state.escape_keydown_behavior.to_outside_behavior(),
                                    #[story(
                                        default_if = state.interact_outside_behavior == OutsideBehaviorChoice::Close,
                                        code = state.interact_outside_behavior.rsx_expr()
                                    )]
                                    interact_outside_behavior: state.interact_outside_behavior.to_outside_behavior(),
                                    class: HERO_CONTENT_CLASS,
                                    ul {
                                        class: "m-0 flex max-w-[400px] list-none flex-col justify-center p-0",
                                        for (title, description) in HANDBOOK_LINKS {
                                            li {
                                                key: "{title}",
                                                NavigationMenu::Link {
                                                    href: "#",
                                                    #[story(default = false)]
                                                    close_on_click: state.close_on_click,
                                                    #[story(stage)]
                                                    on_click: move |evt: MouseEvent| evt.prevent_default(),
                                                    class: LINK_CARD_CLASS,
                                                    h3 {
                                                        class: "m-0 mb-1 text-sm leading-4 font-medium text-foreground",
                                                        "{title}"
                                                    }
                                                    p {
                                                        class: "m-0 text-sm text-muted-foreground",
                                                        "{description}"
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                            NavigationMenu::Item {
                                value: "github",
                                NavigationMenu::Link {
                                    href: "#",
                                    #[story(default = false)]
                                    active: state.link_active,
                                    #[story(default = false)]
                                    close_on_click: state.close_on_click,
                                    #[story(stage)]
                                    on_click: move |evt: MouseEvent| evt.prevent_default(),
                                    class: TRIGGER_CLASS,
                                    "GitHub"
                                }
                            }
                        }
                        NavigationMenu::Portal {
                            NavigationMenu::Backdrop {
                                class: BACKDROP_CLASS,
                            }
                            NavigationMenu::Positioner {
                                #[story(
                                    default_if = state.side == SideChoice::Bottom,
                                    code = state.side.rsx_expr("NavigationMenu::Side")
                                )]
                                side: state.side.to_placement_side(),
                                #[story(
                                    default_if = state.align == AlignChoice::Center,
                                    code = state.align.rsx_expr("NavigationMenu::Align")
                                )]
                                align: state.align.to_placement_align(),
                                #[story(default = 0.0)]
                                side_offset: state.side_offset,
                                #[story(default = 0.0)]
                                align_offset: state.align_offset,
                                #[story(code = "NavigationMenu::CollisionAvoidance::new(NavigationMenu::CollisionAvoidanceMode::None, NavigationMenu::CollisionAvoidanceMode::Flip, NavigationMenu::FallbackAxisSide::None)")]
                                collision_avoidance: NavigationMenu::CollisionAvoidance::new(
                                    NavigationMenu::CollisionAvoidanceMode::None,
                                    NavigationMenu::CollisionAvoidanceMode::Flip,
                                    NavigationMenu::FallbackAxisSide::None,
                                ),
                                class: POSITIONER_CLASS,
                                style: POSITIONER_STYLE,
                                NavigationMenu::Popup {
                                    class: POPUP_CLASS,
                                    NavigationMenu::Arrow {
                                        class: ARROW_CLASS,
                                    }
                                    NavigationMenu::Viewport {
                                        class: VIEWPORT_CLASS,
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
    .with_state_inspector(|s| {
        vec![
            (
                String::from("active_value"),
                format_opt_inspector(&s.active_value),
            ),
            (String::from("open"), s.open.to_string()),
        ]
    })
    .with_runtime_reset(|s| {
        s.active_value.clear();
        s.open = false;
    })
    .erase()
}

// ---------------------------------------------------------------------------
// 2. navigation-menu-nested (Nested submenus)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Default, PartialEq, StoryControls)]
pub struct NavigationMenuNestedStoryState {
    /// Active outer item value (State Inspector only).
    pub active_value: String,
    /// Active nested item value (State Inspector only).
    pub nested_value: String,
}

pub fn navigation_menu_nested_story() -> ErasedStory {
    TypedStory::from_view(
        StoryEntryMeta {
            slug: "navigation-menu-nested",
            title: "Nested submenus",
            category: STORY_CATEGORY,
            description: "Multi-level navigation menu nesting a vertical NavigationMenu inside an Overview content panel with its own right-anchored Portal and Positioner.",
            component_name: "Navigation Menu",
            source_file: "ui/monoxus/site/src/stories/navigation_menu_story.rs",
            source_line: line!(),
            substories: &[],
        },
        NavigationMenuNestedStoryState::default(),
        story_rsx! {
            state: |_state: &NavigationMenuNestedStoryState, ctx|
            imports: [
                "use iconoxus::lucide::{ChevronDown, ChevronRight};",
                "use monoxus::NavigationMenu;",
            ],
            preamble: {
                const OVERVIEW_LINKS: [(&str, &str); 3] = [
                    ("Quick Start", "Install and assemble your first component."),
                    ("Accessibility", "Learn how accessible primitives handle focus and semantics."),
                    ("Releases", "See what is new in the latest Monoxus versions."),
                ];
                const HANDBOOK_LINKS: [(&str, &str); 3] = [
                    ("Styling", "Style components with plain CSS, Tailwind CSS, or custom tokens."),
                    ("Animation", "Animate panels with CSS transitions, keyframes, or spring physics."),
                    ("Composition", "Replace and compose parts with your own existing components."),
                ];
            },
            stage_setup: {
                let ctx_outer = ctx.clone();
                let ctx_nested = ctx.clone();
            },
            rsx: {
                #[story(unwrap)]
                div {
                    class: STAGE_CLASS,
                    NavigationMenu {
                        class: ROOT_CLASS,
                        #[story(stage)]
                        on_value_change: move |next_val: String| {
                            ctx_outer.update_state(|s, log| {
                                let before = format_opt_inspector(&s.active_value);
                                s.active_value = next_val.clone();
                                if next_val.is_empty() {
                                    s.nested_value.clear();
                                }
                                log.record_transition(
                                    0,
                                    "outer_value_change",
                                    before,
                                    format_opt_inspector(&next_val),
                                    None,
                                );
                            });
                        },
                        NavigationMenu::List {
                            class: LIST_CLASS,
                            NavigationMenu::Item {
                                value: "overview",
                                NavigationMenu::Trigger {
                                    class: TRIGGER_CLASS,
                                    "Overview"
                                    NavigationMenu::Icon {
                                        class: ICON_CLASS,
                                        ChevronDown { size: 14 }
                                    }
                                }
                                NavigationMenu::Content {
                                    class: NESTED_CONTENT_CLASS,
                                    ul {
                                        class: "m-0 grid list-none grid-cols-2 p-0 min-[640px]:grid-cols-[12rem_12rem]",
                                        for (title, description) in OVERVIEW_LINKS {
                                            li {
                                                key: "{title}",
                                                NavigationMenu::Link {
                                                    href: "#",
                                                    #[story(stage)]
                                                    on_click: move |evt: MouseEvent| evt.prevent_default(),
                                                    class: LINK_CARD_CLASS,
                                                    h3 {
                                                        class: "m-0 mb-1 text-sm leading-4 font-medium text-foreground",
                                                        "{title}"
                                                    }
                                                    p {
                                                        class: "m-0 text-sm text-muted-foreground",
                                                        "{description}"
                                                    }
                                                }
                                            }
                                        }
                                        li {
                                            NavigationMenu {
                                                orientation: NavigationMenu::Orientation::Vertical,
                                                #[story(stage)]
                                                on_value_change: move |next_val: String| {
                                                    ctx_nested.update_state(|s, log| {
                                                        let before = format_opt_inspector(&s.nested_value);
                                                        s.nested_value = next_val.clone();
                                                        log.record_transition(
                                                            0,
                                                            "nested_value_change",
                                                            before,
                                                            format_opt_inspector(&next_val),
                                                            None,
                                                        );
                                                    });
                                                },
                                                NavigationMenu::List {
                                                    class: "m-0 list-none p-0",
                                                    NavigationMenu::Item {
                                                        value: "handbook",
                                                        NavigationMenu::Trigger {
                                                            class: LINK_CARD_CLASS,
                                                            span {
                                                                class: "mb-1 block text-sm leading-4 font-medium text-foreground",
                                                                "Handbook"
                                                            }
                                                            p {
                                                                class: "m-0 pr-5 text-sm text-muted-foreground",
                                                                "How to use Monoxus effectively."
                                                            }
                                                            NavigationMenu::Icon {
                                                                class: NESTED_ICON_CLASS,
                                                                ChevronRight { size: 14 }
                                                            }
                                                        }
                                                        NavigationMenu::Content {
                                                            class: NESTED_CONTENT_CLASS,
                                                            ul {
                                                                class: "m-0 flex max-w-[400px] list-none flex-col justify-center p-0",
                                                                for (title, description) in HANDBOOK_LINKS {
                                                                    li {
                                                                        key: "{title}",
                                                                        NavigationMenu::Link {
                                                                            href: "#",
                                                                            #[story(stage)]
                                                                            on_click: move |evt: MouseEvent| evt.prevent_default(),
                                                                            class: LINK_CARD_CLASS,
                                                                            h3 {
                                                                                class: "m-0 mb-1 text-sm leading-4 font-medium text-foreground",
                                                                                "{title}"
                                                                            }
                                                                            p {
                                                                                class: "m-0 text-sm text-muted-foreground",
                                                                                "{description}"
                                                                            }
                                                                        }
                                                                    }
                                                                }
                                                            }
                                                        }
                                                    }
                                                }
                                                NavigationMenu::Portal {
                                                    NavigationMenu::Positioner {
                                                        side: NavigationMenu::Side::Right,
                                                        align: NavigationMenu::Align::End,
                                                        side_offset: 8.0,
                                                        align_offset: -8.0,
                                                        class: POSITIONER_CLASS,
                                                        style: POSITIONER_STYLE,
                                                        NavigationMenu::Popup {
                                                            class: POPUP_CLASS,
                                                            NavigationMenu::Viewport {
                                                                class: VIEWPORT_CLASS,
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
                        NavigationMenu::Portal {
                            NavigationMenu::Positioner {
                                side_offset: 10.0,
                                class: POSITIONER_CLASS,
                                style: POSITIONER_STYLE,
                                NavigationMenu::Popup {
                                    class: POPUP_CLASS,
                                    NavigationMenu::Arrow {
                                        class: ARROW_CLASS,
                                    }
                                    NavigationMenu::Viewport {
                                        class: VIEWPORT_CLASS,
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
    .with_state_inspector(|s| {
        vec![
            (
                String::from("active_value"),
                format_opt_inspector(&s.active_value),
            ),
            (
                String::from("nested_value"),
                format_opt_inspector(&s.nested_value),
            ),
        ]
    })
    .with_runtime_reset(|s| {
        s.active_value.clear();
        s.nested_value.clear();
    })
    .erase()
}

// ---------------------------------------------------------------------------
// 3. navigation-menu-nested-inline (Nested inline submenus)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, StoryControls)]
pub struct NavigationMenuNestedInlineStoryState {
    /// Active outer item value (State Inspector only).
    pub active_value: String,
    /// Active inline audience value (State Inspector only).
    pub audience_value: String,
}

impl Default for NavigationMenuNestedInlineStoryState {
    fn default() -> Self {
        Self {
            active_value: String::new(),
            audience_value: String::from("developers"),
        }
    }
}

#[allow(clippy::type_complexity)]
pub fn navigation_menu_nested_inline_story() -> ErasedStory {
    TypedStory::from_view(
        StoryEntryMeta {
            slug: "navigation-menu-nested-inline",
            title: "Nested inline submenus",
            category: STORY_CATEGORY,
            description: "Second-level inline NavigationMenu omitting Portal and Positioner to pair a vertical List with an inline Viewport that dynamically resizes the enclosing Popup.",
            component_name: "Navigation Menu",
            source_file: "ui/monoxus/site/src/stories/navigation_menu_story.rs",
            source_line: line!(),
            substories: &[],
        },
        NavigationMenuNestedInlineStoryState::default(),
        story_rsx! {
            state: |_state: &NavigationMenuNestedInlineStoryState, ctx|
            imports: [
                "use iconoxus::lucide::ChevronDown;",
                "use monoxus::NavigationMenu;",
            ],
            preamble: {
                const AUDIENCE_MENUS: [(&str, &str, &str, &str, &str, &[(&str, &str)]); 4] = [
                    (
                        "developers",
                        "Developers",
                        "Go from idea to UI faster.",
                        "Build product UI without giving up control",
                        "Start with accessible parts and shape them to your app instead of working around a preset design system.",
                        &[
                            ("Quick start", "Install Monoxus and get your first interactive primitive on screen fast."),
                            ("Composition", "Wrap and combine parts to match your product structure without hacks."),
                        ],
                    ),
                    (
                        "systems",
                        "Design Systems",
                        "Keep patterns aligned across teams.",
                        "Turn shared standards into working components",
                        "Connect tokens, states, and accessibility rules once, then give every product team the same solid starting point.",
                        &[
                            ("Styling", "Map tokens and component states to your own CSS or utility setup."),
                            ("Accessibility", "Review keyboard support and semantic defaults before anything ships."),
                            ("Tooltip", "Set one clear pattern for lightweight help, hints, and field guidance."),
                            ("Popover", "Handle richer anchored panels like menus, inspectors, and onboarding."),
                        ],
                    ),
                    (
                        "managers",
                        "Engineering Leads",
                        "Roll out shared UI without drag.",
                        "Give squads clear defaults and room to move",
                        "Use the docs to align on quality bars, upgrades, and extension points while still leaving teams space to customize.",
                        &[
                            ("Releases", "Track version changes and migration notes before upgrades surprise teams."),
                            ("Type safety", "See how the primitives type custom wrappers and shared abstractions."),
                            ("Forms", "Standardize validation and field patterns teams reach for constantly."),
                        ],
                    ),
                    (
                        "startups",
                        "Startups",
                        "Ship polished basics while things change.",
                        "Get sturdy UI foundations in place early",
                        "Cover the hard interaction details now so your team can spend more time on the product ideas that actually differentiate you.",
                        &[
                            ("Quick start", "Get the crate installed and your first component working in minutes."),
                            ("Menu", "Add action menus with keyboard support and focus handling already done."),
                            ("Dialog", "Launch settings or upgrade flows without rebuilding focus management."),
                        ],
                    ),
                ];
                const GUIDE_LINKS: [(&str, &str); 3] = [
                    ("Accessibility handbook", "Take a practical pass over focus order, semantics, and keyboard support."),
                    ("Composition handbook", "Learn when to wrap parts, share behavior, and expose flexible APIs."),
                    ("Styling handbook", "Apply tokens and state styles without fighting the underlying markup."),
                ];
            },
            stage_setup: {
                let ctx_outer = ctx.clone();
                let ctx_inline = ctx.clone();
            },
            rsx: {
                #[story(unwrap)]
                div {
                    class: STAGE_CLASS,
                    NavigationMenu {
                        class: ROOT_CLASS,
                        #[story(stage)]
                        on_value_change: move |next_val: String| {
                            ctx_outer.update_state(|s, log| {
                                let before = format_opt_inspector(&s.active_value);
                                s.active_value = next_val.clone();
                                log.record_transition(
                                    0,
                                    "outer_value_change",
                                    before,
                                    format_opt_inspector(&next_val),
                                    None,
                                );
                            });
                        },
                        NavigationMenu::List {
                            class: LIST_CLASS,
                            NavigationMenu::Item {
                                value: "product",
                                NavigationMenu::Trigger {
                                    class: TRIGGER_CLASS,
                                    "Product"
                                    NavigationMenu::Icon {
                                        class: ICON_CLASS,
                                        ChevronDown { size: 14 }
                                    }
                                }
                                NavigationMenu::Content {
                                    class: PRODUCT_CONTENT_CLASS,
                                    NavigationMenu {
                                        orientation: NavigationMenu::Orientation::Vertical,
                                        default_value: "developers",
                                        class: "overflow-hidden text-foreground",
                                        #[story(stage)]
                                        on_value_change: move |next_val: String| {
                                            ctx_inline.update_state(|s, log| {
                                                let before = format_opt_inspector(&s.audience_value);
                                                s.audience_value = next_val.clone();
                                                log.record_transition(
                                                    0,
                                                    "audience_change",
                                                    before,
                                                    format_opt_inspector(&next_val),
                                                    None,
                                                );
                                            });
                                        },
                                        div {
                                            class: "grid grid-cols-1 overflow-hidden min-[700px]:grid-cols-[13rem_minmax(0,1fr)]",
                                            NavigationMenu::List {
                                                class: INLINE_LIST_CLASS,
                                                for (value, label, hint, title, description, links) in AUDIENCE_MENUS {
                                                    NavigationMenu::Item {
                                                        key: "{value}",
                                                        value: value,
                                                        NavigationMenu::Trigger {
                                                            class: INLINE_TRIGGER_CLASS,
                                                            span {
                                                                class: "text-sm leading-4 font-medium text-foreground",
                                                                "{label}"
                                                            }
                                                            span {
                                                                class: "text-sm text-muted-foreground",
                                                                "{hint}"
                                                            }
                                                        }
                                                        NavigationMenu::Content {
                                                            class: INLINE_CONTENT_CLASS,
                                                            div {
                                                                h4 {
                                                                    class: "m-0 text-base leading-5 font-medium text-foreground",
                                                                    "{title}"
                                                                }
                                                                p {
                                                                    class: "m-0 mt-1 text-sm text-muted-foreground",
                                                                    "{description}"
                                                                }
                                                            }
                                                            ul {
                                                                class: "-mx-2 m-0 flex list-none flex-col gap-0 p-0",
                                                                for (link_title, link_description) in links.iter().copied() {
                                                                    li {
                                                                        key: "{link_title}",
                                                                        NavigationMenu::Link {
                                                                            href: "#",
                                                                            #[story(stage)]
                                                                            on_click: move |evt: MouseEvent| evt.prevent_default(),
                                                                            class: LINK_CARD_CLASS,
                                                                            h5 {
                                                                                class: "m-0 text-sm leading-4 font-medium text-foreground",
                                                                                "{link_title}"
                                                                            }
                                                                            p {
                                                                                class: "m-0 text-sm text-muted-foreground",
                                                                                "{link_description}"
                                                                            }
                                                                        }
                                                                    }
                                                                }
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                            NavigationMenu::Viewport {
                                                class: "relative min-h-[16.5rem] overflow-hidden border-t border-border-card min-[700px]:border-t-0",
                                            }
                                        }
                                    }
                                }
                            }
                            NavigationMenu::Item {
                                value: "learn",
                                NavigationMenu::Trigger {
                                    class: TRIGGER_CLASS,
                                    "Learn"
                                    NavigationMenu::Icon {
                                        class: ICON_CLASS,
                                        ChevronDown { size: 14 }
                                    }
                                }
                                NavigationMenu::Content {
                                    class: LEARN_CONTENT_CLASS,
                                    div {
                                        class: "flex flex-col gap-4 p-4 text-foreground",
                                        div {
                                            h4 {
                                                class: "m-0 text-base leading-5 font-medium text-foreground",
                                                "Where teams usually start"
                                            }
                                            p {
                                                class: "m-0 mt-1 text-sm text-muted-foreground",
                                                "These are the docs people reach for first when they are turning a prototype into shared UI."
                                            }
                                        }
                                        ul {
                                            class: "-mx-2 m-0 flex list-none flex-col gap-0 p-0",
                                            for (title, description) in GUIDE_LINKS {
                                                li {
                                                    key: "{title}",
                                                    NavigationMenu::Link {
                                                        href: "#",
                                                        #[story(stage)]
                                                        on_click: move |evt: MouseEvent| evt.prevent_default(),
                                                        class: LINK_CARD_CLASS,
                                                        h5 {
                                                            class: "m-0 text-sm leading-4 font-medium text-foreground",
                                                            "{title}"
                                                        }
                                                        p {
                                                            class: "m-0 text-sm text-muted-foreground",
                                                            "{description}"
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                            NavigationMenu::Item {
                                value: "releases",
                                NavigationMenu::Link {
                                    href: "#",
                                    #[story(stage)]
                                    on_click: move |evt: MouseEvent| evt.prevent_default(),
                                    class: TRIGGER_CLASS,
                                    "Releases"
                                }
                            }
                            NavigationMenu::Item {
                                value: "github",
                                NavigationMenu::Link {
                                    href: "#",
                                    #[story(stage)]
                                    on_click: move |evt: MouseEvent| evt.prevent_default(),
                                    class: TRIGGER_CLASS,
                                    "GitHub"
                                }
                            }
                        }
                        NavigationMenu::Portal {
                            NavigationMenu::Positioner {
                                side_offset: 10.0,
                                #[story(code = "NavigationMenu::CollisionAvoidance::new(NavigationMenu::CollisionAvoidanceMode::None, NavigationMenu::CollisionAvoidanceMode::Flip, NavigationMenu::FallbackAxisSide::None)")]
                                collision_avoidance: NavigationMenu::CollisionAvoidance::new(
                                    NavigationMenu::CollisionAvoidanceMode::None,
                                    NavigationMenu::CollisionAvoidanceMode::Flip,
                                    NavigationMenu::FallbackAxisSide::None,
                                ),
                                class: POSITIONER_CLASS,
                                style: POSITIONER_STYLE,
                                NavigationMenu::Popup {
                                    class: INLINE_POPUP_CLASS,
                                    NavigationMenu::Arrow {
                                        class: ARROW_CLASS,
                                    }
                                    NavigationMenu::Viewport {
                                        class: VIEWPORT_CLASS,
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
    .with_state_inspector(|s| {
        vec![
            (
                String::from("active_value"),
                format_opt_inspector(&s.active_value),
            ),
            (
                String::from("audience_value"),
                format_opt_inspector(&s.audience_value),
            ),
        ]
    })
    .with_runtime_reset(|s| {
        s.active_value.clear();
        s.audience_value = String::from("developers");
    })
    .erase()
}
