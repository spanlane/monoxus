use dioxus::prelude::*;
use iconoxus::lucide::X;
use monoxus::Drawer;
use monoxus::foundation::shared::use_stable_id;
use storybooxus::storycore::{StoryChoice, StoryControls, StoryEntryMeta};
use storybooxus::{ErasedStory, TypedStory, story_rsx};

use super::shared::STORY_CATEGORY;
use super::{STAGE_CLASS, story_presentation};

const TRIGGER_CLASS: &str = "inline-flex h-10 items-center justify-center rounded-button bg-dark px-4 text-sm font-medium text-background shadow-btn transition-colors hover:bg-dark/90 active:bg-dark/80 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-foreground focus-visible:ring-offset-2 focus-visible:ring-offset-background disabled:pointer-events-none disabled:opacity-50";
const SECONDARY_BTN_CLASS: &str = "inline-flex h-9 items-center justify-center rounded-button border border-border-input bg-background px-3.5 text-sm font-medium text-foreground shadow-mini transition-colors hover:bg-muted focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-foreground focus-visible:ring-offset-2 focus-visible:ring-offset-background disabled:pointer-events-none disabled:opacity-50";
const PRIMARY_BTN_CLASS: &str = "inline-flex h-9 items-center justify-center rounded-button bg-dark px-3.5 text-sm font-medium text-background shadow-btn transition-colors hover:bg-dark/90 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-foreground focus-visible:ring-offset-2 focus-visible:ring-offset-background disabled:pointer-events-none disabled:opacity-50";
const X_CLOSE_CLASS: &str = "absolute top-0 right-0 inline-flex h-7 w-7 items-center justify-center rounded-button text-sm text-muted-foreground transition-colors hover:bg-muted hover:text-foreground focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-foreground focus-visible:ring-offset-2 focus-visible:ring-offset-background disabled:pointer-events-none disabled:opacity-50";
const TITLE_CLASS: &str = "text-base font-semibold tracking-tight text-foreground";
const DESC_CLASS: &str = "text-sm text-muted-foreground";
const GRAB_BAR_CLASS: &str = "mx-auto mb-4 h-1.5 w-12 shrink-0 rounded-full bg-muted-foreground/30";
const HANDLE_CLASS: &str = "h-1.5 w-12 shrink-0 rounded-full bg-muted-foreground/30 transition-colors hover:bg-muted-foreground/50 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-foreground focus-visible:ring-offset-2 focus-visible:ring-offset-background";
const INPUT_CLASS: &str = "h-9 w-full rounded-input border border-border-input bg-background px-3 text-sm text-foreground placeholder:text-muted-foreground focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-foreground focus-visible:ring-offset-2 focus-visible:ring-offset-background";
const TEXTAREA_CLASS: &str = "min-h-24 w-full resize-y rounded-input border border-border-input bg-background px-3 py-2 text-sm text-foreground placeholder:text-muted-foreground focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-foreground focus-visible:ring-offset-2 focus-visible:ring-offset-background";

const BACKDROP_CLASS: &str = "fixed inset-0 z-50 bg-black [--backdrop-opacity:0.2] dark:[--backdrop-opacity:0.7] opacity-[calc(var(--backdrop-opacity)*(1-var(--drawer-swipe-progress)))] transition-opacity duration-[450ms] ease-[cubic-bezier(0.32,0.72,0,1)] data-[swiping]:transition-none data-[starting-style]:opacity-0 data-[ending-style]:opacity-0 data-[ending-style]:duration-[calc(var(--drawer-swipe-strength)*400ms)]";
const SCOPED_BACKDROP_CLASS: &str = "absolute inset-0 z-20 bg-black [--backdrop-opacity:0.2] dark:[--backdrop-opacity:0.7] opacity-[calc(var(--backdrop-opacity)*(1-var(--drawer-swipe-progress)))] transition-opacity duration-[450ms] ease-[cubic-bezier(0.32,0.72,0,1)] data-[swiping]:transition-none data-[starting-style]:opacity-0 data-[ending-style]:opacity-0 data-[ending-style]:duration-[calc(var(--drawer-swipe-strength)*400ms)]";

const BOTTOM_VIEWPORT: &str = "fixed inset-0 z-50 flex items-end justify-center";
const BOTTOM_POPUP: &str = "[--bleed:3rem] -mb-12 w-full max-h-[calc(80vh+var(--bleed))] rounded-t-card border-t border-border-card bg-background px-6 pt-4 pb-[calc(1.5rem+env(safe-area-inset-bottom,0px)+var(--bleed))] shadow-popover outline-none overflow-y-auto overscroll-contain touch-auto [transform:translateY(var(--drawer-swipe-movement-y))] transition-transform duration-[450ms] ease-[cubic-bezier(0.32,0.72,0,1)] data-[swiping]:select-none data-[swiping]:transition-none data-[starting-style]:[transform:translateY(calc(100%-var(--bleed)+2px))] data-[ending-style]:[transform:translateY(calc(100%-var(--bleed)+2px))] data-[ending-style]:duration-[calc(var(--drawer-swipe-strength)*400ms)]";

const TOP_VIEWPORT: &str = "fixed inset-0 z-50 flex items-start justify-center";
const TOP_POPUP: &str = "[--bleed:3rem] -mt-12 w-full max-h-[calc(80vh+var(--bleed))] rounded-b-card border-b border-border-card bg-background px-6 pb-6 pt-[calc(1.5rem+var(--bleed))] shadow-popover outline-none overflow-y-auto overscroll-contain touch-auto [transform:translateY(var(--drawer-swipe-movement-y))] transition-transform duration-[450ms] ease-[cubic-bezier(0.32,0.72,0,1)] data-[swiping]:select-none data-[swiping]:transition-none data-[starting-style]:[transform:translateY(calc(-100%+var(--bleed)-2px))] data-[ending-style]:[transform:translateY(calc(-100%+var(--bleed)-2px))] data-[ending-style]:duration-[calc(var(--drawer-swipe-strength)*400ms)]";

const LEFT_VIEWPORT: &str = "fixed inset-0 z-50 flex items-stretch justify-start";
const LEFT_POPUP: &str = "[--bleed:3rem] -ml-12 h-full w-[calc(20rem+var(--bleed))] max-w-[calc(90vw+var(--bleed))] rounded-r-card border-r border-border-card bg-background py-6 pr-6 pl-[calc(1.5rem+var(--bleed))] shadow-popover outline-none overflow-y-auto overscroll-contain touch-auto [transform:translateX(var(--drawer-swipe-movement-x))] transition-transform duration-[450ms] ease-[cubic-bezier(0.32,0.72,0,1)] data-[swiping]:select-none data-[swiping]:transition-none data-[starting-style]:[transform:translateX(calc(-100%+var(--bleed)-2px))] data-[ending-style]:[transform:translateX(calc(-100%+var(--bleed)-2px))] data-[ending-style]:duration-[calc(var(--drawer-swipe-strength)*400ms)]";

const RIGHT_VIEWPORT: &str = "fixed inset-0 z-50 flex items-stretch justify-end";
const RIGHT_POPUP: &str = "[--bleed:3rem] -mr-12 h-full w-[calc(20rem+var(--bleed))] max-w-[calc(90vw+var(--bleed))] rounded-l-card border-l border-border-card bg-background py-6 pl-6 pr-[calc(1.5rem+var(--bleed))] shadow-popover outline-none overflow-y-auto overscroll-contain touch-auto [transform:translateX(var(--drawer-swipe-movement-x))] transition-transform duration-[450ms] ease-[cubic-bezier(0.32,0.72,0,1)] data-[swiping]:select-none data-[swiping]:transition-none data-[starting-style]:[transform:translateX(calc(100%-var(--bleed)+2px))] data-[ending-style]:[transform:translateX(calc(100%-var(--bleed)+2px))] data-[ending-style]:duration-[calc(var(--drawer-swipe-strength)*400ms)]";

const SCOPED_BOTTOM_VIEWPORT: &str = "absolute inset-0 z-30 flex items-end justify-center";
const SCOPED_BOTTOM_POPUP: &str = "[--bleed:3rem] -mb-12 w-full max-h-[calc(85%+var(--bleed))] rounded-t-card border-t border-border-card bg-background px-6 pt-4 pb-[calc(1.5rem+var(--bleed))] shadow-popover outline-none overflow-y-auto overscroll-contain touch-auto [transform:translateY(var(--drawer-swipe-movement-y))] transition-transform duration-[450ms] ease-[cubic-bezier(0.32,0.72,0,1)] data-[swiping]:select-none data-[swiping]:transition-none data-[starting-style]:[transform:translateY(calc(100%-var(--bleed)+2px))] data-[ending-style]:[transform:translateY(calc(100%-var(--bleed)+2px))] data-[ending-style]:duration-[calc(var(--drawer-swipe-strength)*400ms)]";
const SCOPED_INDENT_POPUP: &str = "[--bleed:3rem] -mb-12 w-full max-h-[calc(55%+var(--bleed))] rounded-t-card border-t border-border-card bg-background px-6 pt-4 pb-[calc(1.5rem+var(--bleed))] shadow-popover outline-none overflow-y-auto overscroll-contain touch-auto [transform:translateY(var(--drawer-swipe-movement-y))] transition-transform duration-[450ms] ease-[cubic-bezier(0.32,0.72,0,1)] data-[swiping]:select-none data-[swiping]:transition-none data-[starting-style]:[transform:translateY(calc(100%-var(--bleed)+2px))] data-[ending-style]:[transform:translateY(calc(100%-var(--bleed)+2px))] data-[ending-style]:duration-[calc(var(--drawer-swipe-strength)*400ms)]";

const SCOPED_TOP_VIEWPORT: &str = "absolute inset-0 z-30 flex items-start justify-center";
const SCOPED_TOP_POPUP: &str = "[--bleed:3rem] -mt-12 w-full max-h-[calc(85%+var(--bleed))] rounded-b-card border-b border-border-card bg-background px-6 pb-6 pt-[calc(1.5rem+var(--bleed))] shadow-popover outline-none overflow-y-auto overscroll-contain touch-auto [transform:translateY(var(--drawer-swipe-movement-y))] transition-transform duration-[450ms] ease-[cubic-bezier(0.32,0.72,0,1)] data-[swiping]:select-none data-[swiping]:transition-none data-[starting-style]:[transform:translateY(calc(-100%+var(--bleed)-2px))] data-[ending-style]:[transform:translateY(calc(-100%+var(--bleed)-2px))] data-[ending-style]:duration-[calc(var(--drawer-swipe-strength)*400ms)]";

const SCOPED_LEFT_VIEWPORT: &str = "absolute inset-0 z-30 flex items-stretch justify-start";
const SCOPED_LEFT_POPUP: &str = "[--bleed:3rem] -ml-12 h-full w-[calc(16rem+var(--bleed))] max-w-[calc(85%+var(--bleed))] rounded-r-card border-r border-border-card bg-background py-5 pr-5 pl-[calc(1.25rem+var(--bleed))] shadow-popover outline-none overflow-y-auto overscroll-contain touch-auto [transform:translateX(var(--drawer-swipe-movement-x))] transition-transform duration-[450ms] ease-[cubic-bezier(0.32,0.72,0,1)] data-[swiping]:select-none data-[swiping]:transition-none data-[starting-style]:[transform:translateX(calc(-100%+var(--bleed)-2px))] data-[ending-style]:[transform:translateX(calc(-100%+var(--bleed)-2px))] data-[ending-style]:duration-[calc(var(--drawer-swipe-strength)*400ms)]";

const SCOPED_RIGHT_VIEWPORT: &str = "absolute inset-0 z-30 flex items-stretch justify-end";
const SCOPED_RIGHT_POPUP: &str = "[--bleed:3rem] -mr-12 h-full w-[calc(16rem+var(--bleed))] max-w-[calc(85%+var(--bleed))] rounded-l-card border-l border-border-card bg-background py-5 pl-5 pr-[calc(1.25rem+var(--bleed))] shadow-popover outline-none overflow-y-auto overscroll-contain touch-auto [transform:translateX(var(--drawer-swipe-movement-x))] transition-transform duration-[450ms] ease-[cubic-bezier(0.32,0.72,0,1)] data-[swiping]:select-none data-[swiping]:transition-none data-[starting-style]:[transform:translateX(calc(100%-var(--bleed)+2px))] data-[ending-style]:[transform:translateX(calc(100%-var(--bleed)+2px))] data-[ending-style]:duration-[calc(var(--drawer-swipe-strength)*400ms)]";

const INDENT_BG_CLASS: &str = "pointer-events-none absolute inset-0 bg-dark/90 opacity-0 transition-opacity duration-300 data-[active]:opacity-100";
const INDENT_CLASS: &str = "[--indent-radius:calc(0.75rem*(1-var(--drawer-swipe-progress)))] [--indent-transition:calc(1-clamp(0,calc(var(--drawer-swipe-progress)*100000),1))] relative flex min-h-[360px] w-full flex-col items-center justify-start gap-4 bg-background-alt px-6 pt-8 pb-6 origin-[center_top] will-change-transform [transform:scale(1)_translateY(0)] [transition:transform_400ms_cubic-bezier(0.32,0.72,0,1),border-radius_250ms_cubic-bezier(0.32,0.72,0,1)] [transition-duration:calc(400ms*var(--indent-transition)),calc(250ms*var(--indent-transition))] data-[active]:[transform:scale(calc(0.95+(0.05*var(--drawer-swipe-progress))))_translateY(calc(0.5rem*(1-var(--drawer-swipe-progress))))] data-[active]:rounded-t-(--indent-radius)";

const NESTED_POPUP_CLASS: &str = "[--bleed:3rem] [--peek:1rem] [--stack-progress:clamp(0,var(--drawer-swipe-progress),1)] [--stack-step:0.05] [--stack-peek-offset:max(0px,calc((var(--nested-drawers)-var(--stack-progress))*var(--peek)))] [--scale-base:calc(max(0,1-(var(--nested-drawers)*var(--stack-step))))] [--scale:clamp(0,calc(var(--scale-base)+(var(--stack-step)*var(--stack-progress))),1)] [--shrink:calc(1-var(--scale))] [--height:max(0px,calc(var(--drawer-frontmost-height,var(--drawer-height))-var(--bleed)))] group/popup relative -mb-12 w-full max-h-[calc(80vh+var(--bleed))] [height:var(--drawer-height,auto)] rounded-t-card border border-b-0 border-border-card bg-background px-6 pt-4 pb-[calc(1.5rem+env(safe-area-inset-bottom,0px)+var(--bleed))] text-foreground shadow-popover outline-none overflow-y-auto overscroll-contain touch-auto [transform-origin:50%_calc(100%-var(--bleed))] [transform:translateY(calc(var(--drawer-swipe-movement-y)-var(--stack-peek-offset)-(var(--shrink)*var(--height))))_scale(var(--scale))] [transition:transform_450ms_cubic-bezier(0.32,0.72,0,1),height_450ms_cubic-bezier(0.32,0.72,0,1),opacity_450ms_cubic-bezier(0.32,0.72,0,1)] after:pointer-events-none after:absolute after:inset-0 after:rounded-t-card after:bg-transparent after:content-[''] after:transition-[background-color] after:duration-300 data-[swiping]:select-none data-[swiping]:duration-0 data-[nested-drawer-swiping]:duration-0 data-[starting-style]:[transform:translateY(calc(100%-var(--bleed)+2px))] data-[ending-style]:[transform:translateY(calc(100%-var(--bleed)+2px))] data-[ending-style]:opacity-[0.9999] data-[ending-style]:data-[swiping]:duration-[calc(var(--drawer-swipe-strength)*400ms)] data-[ending-style]:data-[nested-drawer-swiping]:duration-[calc(var(--drawer-swipe-strength)*400ms)] data-[nested-drawer-open]:h-[calc(var(--height)+var(--bleed))] data-[nested-drawer-open]:overflow-hidden data-[nested-drawer-open]:after:bg-black/5";
const NESTED_CONTENT_CLASS: &str = "mx-auto w-full max-w-lg transition-opacity duration-300 ease-[cubic-bezier(0.45,1.005,0,1.005)] group-data-[nested-drawer-open]/popup:opacity-0 group-data-[nested-drawer-swiping]/popup:opacity-100";
const NESTED_HANDLE_CLASS: &str = "mx-auto mb-4 h-1.5 w-12 rounded-full bg-muted-foreground/30 transition-opacity duration-200 group-data-[nested-drawer-open]/popup:opacity-0 group-data-[nested-drawer-swiping]/popup:opacity-100";

const SNAP_VIEWPORT_CLASS: &str = "fixed inset-0 z-50 flex items-end justify-center touch-none [--bleed:3rem] after:pointer-events-none after:fixed after:inset-x-0 after:bottom-0 after:h-[var(--bleed)] after:bg-background after:content-[''] data-[closed]:after:opacity-0";
const SNAP_POPUP_CLASS: &str = "[--bleed:3rem] [--top-margin:1rem] relative z-1 flex w-full max-h-[calc(100%-var(--top-margin))] min-h-0 flex-col overflow-visible rounded-t-card border-t border-border-card bg-background text-foreground shadow-popover outline-none touch-none [padding-bottom:max(0px,calc(var(--drawer-snap-point-offset)+var(--drawer-swipe-movement-y)))] [transform:translateY(calc(var(--drawer-snap-point-offset)+var(--drawer-swipe-movement-y)))] transition-[transform,box-shadow] duration-[450ms] ease-[cubic-bezier(0.32,0.72,0,1)] after:pointer-events-none after:absolute after:inset-x-0 after:top-full after:h-[var(--bleed)] after:bg-[inherit] after:content-[''] data-[swiping]:select-none data-[swiping]:transition-none data-[starting-style]:[transform:translateY(calc(100%+2px))] data-[ending-style]:[transform:translateY(calc(100%+2px))] data-[starting-style]:[padding-bottom:0] data-[ending-style]:[padding-bottom:0] data-[ending-style]:duration-[calc(var(--drawer-swipe-strength)*400ms)]";

const VKB_VIEWPORT_CLASS: &str = "fixed inset-0 z-50 flex items-end justify-center touch-none [--bleed:3rem] after:pointer-events-none after:fixed after:inset-x-0 after:bottom-0 after:h-[var(--bleed)] after:bg-background after:content-[''] data-[closed]:after:opacity-0 has-[[data-swiping]]:after:opacity-0";
const VKB_POPUP_CLASS: &str = "[--bleed:3rem] [--footer-reserved-height:calc(5.25rem+var(--bleed))] relative z-1 -mb-[var(--bleed)] flex h-[calc(100%-1rem+var(--bleed))] max-h-[calc(100%-1rem+var(--bleed))] w-full flex-col overflow-visible rounded-t-card border-t border-border-card bg-background text-foreground shadow-popover outline-none touch-none [transform:translateY(var(--drawer-swipe-movement-y))] transition-[transform,box-shadow] duration-[450ms] ease-[cubic-bezier(0.32,0.72,0,1)] will-change-transform data-[swiping]:select-none data-[swiping]:transition-none data-[starting-style]:[transform:translateY(calc(100%-var(--bleed)+2px))] data-[ending-style]:[transform:translateY(calc(100%-var(--bleed)+2px))] data-[ending-style]:duration-[calc(var(--drawer-swipe-strength)*400ms)]";
const VKB_FOOTER_WRAPPER_CLASS: &str = "relative min-h-[var(--footer-reserved-height)] shrink-0 transition-[min-height] duration-[260ms] ease-[cubic-bezier(0.32,0.72,0,1)] focus-within:min-h-[calc(var(--footer-reserved-height)+var(--drawer-keyboard-inset,0px))] motion-reduce:transition-none";
const VKB_FOOTER_INNER_CLASS: &str = "absolute right-0 bottom-0 left-0 z-1 border-t border-border-card bg-background px-6 pt-2.5 pb-[calc(0.75rem+env(safe-area-inset-bottom,0px)+var(--bleed))] transition-[bottom,padding-bottom] duration-[260ms] ease-[cubic-bezier(0.32,0.72,0,1)] will-change-[bottom,padding-bottom] focus-within:fixed focus-within:z-3 focus-within:bottom-0 focus-within:pb-[calc(0.75rem+env(safe-area-inset-bottom,0px)+var(--bleed)+var(--drawer-keyboard-inset,0px))] focus-within:[transform:translate3d(0,0,0)] motion-reduce:transition-none";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, StoryChoice)]
pub enum DrawerDirChoice {
    #[default]
    Bottom,
    Top,
    Left,
    Right,
}

impl DrawerDirChoice {
    pub const fn to_drawer_direction(self) -> Drawer::Direction {
        match self {
            Self::Bottom => Drawer::Direction::Bottom,
            Self::Top => Drawer::Direction::Top,
            Self::Left => Drawer::Direction::Left,
            Self::Right => Drawer::Direction::Right,
        }
    }

    pub const fn is_vertical(self) -> bool {
        matches!(self, Self::Bottom | Self::Top)
    }

    /// `(viewport, popup)` Tailwind classes for this edge.
    pub const fn edge_classes(self) -> (&'static str, &'static str) {
        match self {
            Self::Bottom => (BOTTOM_VIEWPORT, BOTTOM_POPUP),
            Self::Top => (TOP_VIEWPORT, TOP_POPUP),
            Self::Left => (LEFT_VIEWPORT, LEFT_POPUP),
            Self::Right => (RIGHT_VIEWPORT, RIGHT_POPUP),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, StoryChoice)]
pub enum DrawerModeChoice {
    #[default]
    Modal,
    NonModal,
    TrapFocus,
}

impl DrawerModeChoice {
    pub const fn to_drawer_mode(self) -> Drawer::Mode {
        match self {
            Self::Modal => Drawer::Mode::Modal,
            Self::NonModal => Drawer::Mode::NonModal,
            Self::TrapFocus => Drawer::Mode::TrapFocus,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, StoryChoice)]
pub enum DrawerSwipeDirChoice {
    Down,
    Up,
    Left,
    #[default]
    Right,
}

impl DrawerSwipeDirChoice {
    pub const fn to_swipe_direction(self) -> Drawer::SwipeDirection {
        match self {
            Self::Down => Drawer::SwipeDirection::Down,
            Self::Up => Drawer::SwipeDirection::Up,
            Self::Left => Drawer::SwipeDirection::Left,
            Self::Right => Drawer::SwipeDirection::Right,
        }
    }

    pub const fn opposite(self) -> Self {
        match self {
            Self::Down => Self::Up,
            Self::Up => Self::Down,
            Self::Left => Self::Right,
            Self::Right => Self::Left,
        }
    }

    pub const fn scoped_edge_classes(self) -> (&'static str, &'static str) {
        match self {
            Self::Down => (SCOPED_BOTTOM_VIEWPORT, SCOPED_BOTTOM_POPUP),
            Self::Up => (SCOPED_TOP_VIEWPORT, SCOPED_TOP_POPUP),
            Self::Left => (SCOPED_LEFT_VIEWPORT, SCOPED_LEFT_POPUP),
            Self::Right => (SCOPED_RIGHT_VIEWPORT, SCOPED_RIGHT_POPUP),
        }
    }

    pub const fn swipe_zone_class(self) -> &'static str {
        match self {
            Self::Down => "absolute inset-x-0 bottom-0 z-10 flex h-12 cursor-ns-resize items-center justify-center border-t-2 border-dashed border-foreground/50 bg-muted/80 select-none",
            Self::Up => "absolute inset-x-0 top-0 z-10 flex h-12 cursor-ns-resize items-center justify-center border-b-2 border-dashed border-foreground/50 bg-muted/80 select-none",
            Self::Left => "absolute inset-y-0 left-0 z-10 flex w-12 cursor-ew-resize items-center justify-center border-r-2 border-dashed border-foreground/50 bg-muted/80 select-none",
            Self::Right => "absolute inset-y-0 right-0 z-10 flex w-12 cursor-ew-resize items-center justify-center border-l-2 border-dashed border-foreground/50 bg-muted/80 select-none",
        }
    }

    pub const fn swipe_label_class(self) -> &'static str {
        match self {
            Self::Down | Self::Up => "pointer-events-none whitespace-nowrap text-[10px] font-semibold tracking-[0.2em] text-foreground/80",
            Self::Left => "pointer-events-none whitespace-nowrap -rotate-90 text-[10px] font-semibold tracking-[0.2em] text-foreground/80",
            Self::Right => "pointer-events-none whitespace-nowrap rotate-90 text-[10px] font-semibold tracking-[0.2em] text-foreground/80",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, StoryChoice)]
pub enum DrawerModalAboveChoice {
    #[default]
    None,
    Peek,
    Full,
}

impl DrawerModalAboveChoice {
    pub const fn to_modal_above(self) -> Option<Drawer::SnapPoint> {
        match self {
            Self::None => None,
            Self::Peek => Some(Drawer::SnapPoint::Rem(SNAP_PEEK_REM)),
            Self::Full => Some(Drawer::SnapPoint::Fraction(1.0)),
        }
    }

    pub const fn rsx_expr(self) -> &'static str {
        match self {
            Self::None => "None",
            Self::Peek => "Drawer::SnapPoint::Rem(31.0)",
            Self::Full => "Drawer::SnapPoint::Fraction(1.0)",
        }
    }
}

// ---------------------------------------------------------------------------
// 1. drawer (Default — Hero + Position)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, StoryControls)]
pub struct DrawerStoryState {
    #[story(control(
        label = "Title",
        binding = "children",
        library_value = "Notifications",
        category = "Content"
    ))]
    pub title: String,
    #[story(control(
        label = "Direction",
        library_value = DrawerDirChoice::Bottom,
        category = "Positioning"
    ))]
    pub direction: DrawerDirChoice,
    #[story(control(
        label = "Modal",
        library_value = DrawerModeChoice::Modal,
        category = "Behavior"
    ))]
    pub modal: DrawerModeChoice,
    #[story(control(label = "Dismissible", library_value = true, category = "Dismissal"))]
    pub dismissible: bool,
    #[story(control(
        label = "Disable Pointer Dismissal",
        library_value = false,
        category = "Dismissal"
    ))]
    pub disable_pointer_dismissal: bool,
    /// Live mirror of the uncontrolled Drawer open state (State Inspector only).
    pub live_open: bool,
}

impl Default for DrawerStoryState {
    fn default() -> Self {
        Self {
            title: String::from("Notifications"),
            direction: DrawerDirChoice::Bottom,
            modal: DrawerModeChoice::Modal,
            dismissible: true,
            disable_pointer_dismissal: false,
            live_open: false,
        }
    }
}

pub fn drawer_story() -> ErasedStory {
    TypedStory::from_view(
        StoryEntryMeta {
            slug: "drawer",
            title: "Default",
            category: STORY_CATEGORY,
            description: "Edge-attached sheet with live swipe movement and backdrop progress CSS variables, configurable edge direction, modality, and dismissal policies.",
            component_name: "Drawer",
            source_file: "ui/monoxus/site/src/stories/drawer_story.rs",
            source_line: line!(),
            substories: &[],
        },
        DrawerStoryState::default(),
        story_rsx! {
            state: |state: &DrawerStoryState, ctx|
            imports: [
                "use monoxus::Drawer;",
                "use iconoxus::lucide::X;",
            ],
            setup: {
                let show_backdrop = state.modal == DrawerModeChoice::Modal;
                let show_grab_bar = state.direction.is_vertical();
                let (viewport_base, popup_base) = state.direction.edge_classes();
                let non_modal = state.modal == DrawerModeChoice::NonModal;
                let viewport_class = if non_modal {
                    format!("{viewport_base} pointer-events-none")
                } else {
                    viewport_base.to_string()
                };
                let popup_class = if non_modal {
                    format!("{popup_base} pointer-events-auto")
                } else {
                    popup_base.to_string()
                };
            },
            stage_setup: {
                let ctx_open = ctx.clone();
            },
            rsx: {
                #[story(unwrap)]
                div {
                    class: STAGE_CLASS,
                    Drawer {
                        #[story(
                            default_if = state.direction == DrawerDirChoice::Bottom,
                            code = format!("Drawer::Direction::{}", state.direction.rsx_variant())
                        )]
                        direction: state.direction.to_drawer_direction(),
                        #[story(
                            default_if = state.modal == DrawerModeChoice::Modal,
                            code = format!("Drawer::Mode::{}", state.modal.rsx_variant())
                        )]
                        modal: state.modal.to_drawer_mode(),
                        #[story(default = true)]
                        dismissible: state.dismissible,
                        #[story(default = false)]
                        disable_pointer_dismissal: state.disable_pointer_dismissal,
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

                        Drawer::Trigger { class: TRIGGER_CLASS, "Open Drawer" }

                        Drawer::Portal {
                            if show_backdrop {
                                Drawer::Backdrop { class: BACKDROP_CLASS }
                            }
                            Drawer::Viewport {
                                class: viewport_class,
                                Drawer::Popup {
                                    class: popup_class,
                                    if show_grab_bar {
                                        #[story(stage)]
                                        Drawer::SwipeHandle { class: GRAB_BAR_CLASS }
                                    }
                                    Drawer::Content {
                                        class: "relative mx-auto w-full max-w-lg",
                                        #[story(unwrap)]
                                        div {
                                            class: "space-y-1 pr-8",
                                            Drawer::Title { class: TITLE_CLASS, "{state.title}" }
                                            Drawer::Description {
                                                class: DESC_CLASS,
                                                "You are all caught up. Swipe along the drawer edge or press Escape to dismiss."
                                            }
                                        }
                                        #[story(unwrap)]
                                        div {
                                            class: "mt-6 flex items-center justify-end gap-2",
                                            Drawer::Close { class: SECONDARY_BTN_CLASS, "Close" }
                                        }
                                        Drawer::Close {
                                            "aria-label": "Close",
                                            class: X_CLOSE_CLASS,
                                            X { class: "h-4 w-4", "aria-hidden": "true" }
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
// 2. drawer-detached (Detached Triggers)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Default, StoryControls)]
pub struct DrawerDetachedStoryState {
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
    /// Live mirror of the uncontrolled Drawer open state (State Inspector only).
    pub live_open: bool,
    /// Live mirror of the active detached trigger payload (State Inspector only).
    pub live_payload: String,
}

pub fn drawer_detached_story() -> ErasedStory {
    TypedStory::from_view(
        StoryEntryMeta {
            slug: "drawer-detached",
            title: "Detached triggers",
            category: STORY_CATEGORY,
            description: "External Drawer::Trigger buttons bound via Drawer::use_handle::<String>() with typed OverlayPayload switching.",
            component_name: "Drawer",
            source_file: "ui/monoxus/site/src/stories/drawer_story.rs",
            source_line: line!(),
            substories: &[],
        },
        DrawerDetachedStoryState::default(),
        story_rsx! {
            state: |state: &DrawerDetachedStoryState, ctx|
            imports: [
                "use monoxus::Drawer;",
                "use iconoxus::lucide::X;",
            ],
            preamble: {
                let handle = Drawer::use_handle::<String>();
                let active_payload = handle.payload().unwrap_or_else(|| String::from("Details"));
            },
            stage_setup: {
                let ctx_open = ctx.clone();
                let ctx_payload = ctx.clone();
                let handle_fx = handle.clone();
                let mut last_reported = use_signal(String::new);
                use_effect(move || {
                    let next_payload = if handle_fx.is_open() {
                        handle_fx.payload().unwrap_or_default()
                    } else {
                        String::new()
                    };
                    if *last_reported.peek() != next_payload {
                        last_reported.set(next_payload.clone());
                        ctx_payload.update_state(|s, log| {
                            if s.live_payload == next_payload {
                                return;
                            }
                            let before = s.live_payload.clone();
                            s.live_payload = next_payload.clone();
                            log.record_transition(
                                0,
                                "payload_change",
                                before,
                                next_payload,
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
                        class: "flex flex-wrap items-center justify-center gap-3",
                        Drawer::Trigger {
                            handle: handle.clone(),
                            payload: Drawer::Payload::new_eq(String::from("Invite teammates")),
                            #[story(default = false)]
                            disabled: state.trigger_disabled,
                            class: TRIGGER_CLASS,
                            "Invite teammates"
                        }
                        Drawer::Trigger {
                            handle: handle.clone(),
                            payload: Drawer::Payload::new_eq(String::from("Billing summary")),
                            #[story(default = false)]
                            disabled: state.trigger_disabled,
                            class: SECONDARY_BTN_CLASS,
                            "Billing summary"
                        }
                        Drawer {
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
                            Drawer::Portal {
                                Drawer::Backdrop { class: BACKDROP_CLASS }
                                Drawer::Viewport {
                                    class: BOTTOM_VIEWPORT,
                                    Drawer::Popup {
                                        class: BOTTOM_POPUP,
                                        #[story(stage)]
                                        Drawer::SwipeHandle { class: GRAB_BAR_CLASS }
                                        Drawer::Content {
                                            class: "relative mx-auto w-full max-w-lg",
                                            #[story(unwrap)]
                                            div {
                                                class: "space-y-1 pr-8",
                                                Drawer::Title { class: TITLE_CLASS, "{active_payload}" }
                                                Drawer::Description {
                                                    class: DESC_CLASS,
                                                    "Opened via a detached Drawer::Trigger carrying a typed OverlayPayload."
                                                }
                                            }
                                            #[story(unwrap)]
                                            div {
                                                class: "mt-6 flex items-center justify-end gap-2",
                                                Drawer::Close {
                                                    #[story(default = false)]
                                                    disabled: state.close_disabled,
                                                    class: PRIMARY_BTN_CLASS,
                                                    "Done"
                                                }
                                            }
                                            Drawer::Close {
                                                #[story(default = false)]
                                                disabled: state.close_disabled,
                                                "aria-label": "Close",
                                                class: X_CLOSE_CLASS,
                                                X { class: "h-4 w-4", "aria-hidden": "true" }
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
        s.live_payload = String::new();
    })
    .with_state_inspector(|s| {
        vec![
            (String::from("open"), s.live_open.to_string()),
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
// 3. drawer-indent (Indent Provider)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, StoryControls)]
pub struct DrawerIndentStoryState {
    #[story(control(
        label = "Title",
        binding = "children",
        library_value = "Notifications",
        category = "Content"
    ))]
    pub title: String,
    /// Live mirror of the uncontrolled Drawer open state (State Inspector only).
    pub live_open: bool,
}

impl Default for DrawerIndentStoryState {
    fn default() -> Self {
        Self {
            title: String::from("Notifications"),
            live_open: false,
        }
    }
}

pub fn drawer_indent_story() -> ErasedStory {
    TypedStory::from_view(
        StoryEntryMeta {
            slug: "drawer-indent",
            title: "Indent effect",
            category: STORY_CATEGORY,
            description: "Drawer::Provider coordinating Drawer::IndentBackground and Drawer::Indent scale/radius transitions driven by --drawer-swipe-progress inside a scoped container.",
            component_name: "Drawer",
            source_file: "ui/monoxus/site/src/stories/drawer_story.rs",
            source_line: line!(),
            substories: &[],
        },
        DrawerIndentStoryState::default(),
        story_rsx! {
            state: |state: &DrawerIndentStoryState, ctx|
            imports: [
                "use monoxus::Drawer;",
            ],
            stage_setup: {
                let stage_id = use_stable_id(None);
                let ctx_open = ctx.clone();
            },
            rsx: {
                #[story(unwrap)]
                div {
                    class: STAGE_CLASS,
                    Drawer::Provider {
                        div {
                            #[story(code = "\"drawer-indent-stage\"")]
                            id: "{stage_id}",
                            class: "[--bleed:3rem] relative w-full overflow-hidden rounded-card border border-border-card bg-background shadow-mini",
                            Drawer::IndentBackground { class: INDENT_BG_CLASS }
                            Drawer::Indent {
                                class: INDENT_CLASS,
                                #[story(stage)]
                                div {
                                    class: "flex w-full max-w-md items-center justify-between border-b border-border-card pb-3",
                                    span { class: "text-sm font-semibold text-foreground", "Inbox" }
                                    span { class: "rounded-full bg-muted px-2.5 py-0.5 text-xs font-medium text-muted-foreground", "3 unread" }
                                }
                                Drawer {
                                    modal: Drawer::Mode::NonModal,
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
                                    Drawer::Trigger { class: TRIGGER_CLASS, "Open Drawer" }
                                    Drawer::Portal {
                                        #[story(code = "Drawer::PortalHost::named(\"drawer-indent-stage\")")]
                                        container: Drawer::PortalHost::named(stage_id.to_string()),
                                        Drawer::Backdrop { class: SCOPED_BACKDROP_CLASS }
                                        Drawer::Viewport {
                                            class: SCOPED_BOTTOM_VIEWPORT,
                                            Drawer::Popup {
                                                class: SCOPED_INDENT_POPUP,
                                                #[story(stage)]
                                                Drawer::SwipeHandle { class: GRAB_BAR_CLASS }
                                                Drawer::Content {
                                                    class: "mx-auto w-full max-w-sm text-center",
                                                    Drawer::Title { class: TITLE_CLASS, "{state.title}" }
                                                    Drawer::Description {
                                                        class: "mt-1 mb-5 text-sm text-muted-foreground",
                                                        "The background surface scales and rounds continuously with --drawer-swipe-progress."
                                                    }
                                                    #[story(unwrap)]
                                                    div {
                                                        class: "flex justify-center gap-2",
                                                        Drawer::Close { class: SECONDARY_BTN_CLASS, "Close" }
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
    .with_runtime_reset(|s| s.live_open = false)
    .with_state_inspector(|s| vec![(String::from("open"), s.live_open.to_string())])
    .erase()
}

// ---------------------------------------------------------------------------
// 4. drawer-nested (Nested — 3-level variable-height stack)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, StoryControls)]
pub struct DrawerNestedStoryState {
    #[story(control(
        label = "Title",
        binding = "children",
        library_value = "Account",
        category = "Content"
    ))]
    pub title: String,
    /// Live mirror of the parent Drawer open state (State Inspector only).
    pub live_open: bool,
    /// Live mirror of the nested Drawer open state (State Inspector only).
    pub live_nested_open: bool,
}

impl Default for DrawerNestedStoryState {
    fn default() -> Self {
        Self {
            title: String::from("Account"),
            live_open: false,
            live_nested_open: false,
        }
    }
}

pub fn drawer_nested_story() -> ErasedStory {
    TypedStory::from_view(
        StoryEntryMeta {
            slug: "drawer-nested",
            title: "Nested drawers",
            category: STORY_CATEGORY,
            description: "Three-level variable-height nested drawer stack (Account -> Security -> Advanced) with --nested-drawers, --drawer-height, and --drawer-frontmost-height peek/scale physics.",
            component_name: "Drawer",
            source_file: "ui/monoxus/site/src/stories/drawer_story.rs",
            source_line: line!(),
            substories: &[],
        },
        DrawerNestedStoryState::default(),
        story_rsx! {
            state: |state: &DrawerNestedStoryState, ctx|
            imports: [
                "use monoxus::Drawer;",
            ],
            stage_setup: {
                let ctx_open = ctx.clone();
                let ctx_nested = ctx.clone();
            },
            rsx: {
                #[story(unwrap)]
                div {
                    class: STAGE_CLASS,
                    Drawer {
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

                        Drawer::Trigger { class: TRIGGER_CLASS, "Open drawer stack" }

                        Drawer::Portal {
                            Drawer::Backdrop { class: BACKDROP_CLASS }
                            Drawer::Viewport {
                                class: BOTTOM_VIEWPORT,
                                Drawer::Popup {
                                    class: NESTED_POPUP_CLASS,
                                    #[story(stage)]
                                    Drawer::SwipeHandle { class: NESTED_HANDLE_CLASS }
                                    Drawer::Content {
                                        class: NESTED_CONTENT_CLASS,
                                        Drawer::Title {
                                            class: "mb-1 text-center text-base font-semibold tracking-tight text-foreground",
                                            "{state.title}"
                                        }
                                        Drawer::Description {
                                            class: "mb-6 text-center text-sm text-muted-foreground",
                                            "Nested drawers stack with variable heights while each drawer remains independently focus managed."
                                        }
                                        #[story(unwrap)]
                                        div {
                                            class: "flex items-center justify-between gap-3",
                                            Drawer {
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
                                                Drawer::Trigger {
                                                    class: SECONDARY_BTN_CLASS,
                                                    "Security settings"
                                                }
                                                Drawer::Portal {
                                                    Drawer::Viewport {
                                                        class: BOTTOM_VIEWPORT,
                                                        Drawer::Popup {
                                                            class: NESTED_POPUP_CLASS,
                                                            #[story(stage)]
                                                            Drawer::SwipeHandle { class: NESTED_HANDLE_CLASS }
                                                            Drawer::Content {
                                                                class: NESTED_CONTENT_CLASS,
                                                                Drawer::Title {
                                                                    class: "mb-1 text-center text-base font-semibold tracking-tight text-foreground",
                                                                    "Security"
                                                                }
                                                                Drawer::Description {
                                                                    class: "mb-5 text-center text-sm text-muted-foreground",
                                                                    "Review sign-in activity and update your security preferences."
                                                                }
                                                                ul {
                                                                    class: "mb-6 list-disc space-y-1 pl-5 text-sm text-foreground-alt",
                                                                    li { "Passkeys enabled" }
                                                                    li { "2FA via authenticator app" }
                                                                    li { "3 signed-in devices" }
                                                                }
                                                                #[story(unwrap)]
                                                                div {
                                                                    class: "flex items-center justify-between gap-3",
                                                                    Drawer {
                                                                        Drawer::Trigger {
                                                                            class: SECONDARY_BTN_CLASS,
                                                                            "Advanced options"
                                                                        }
                                                                        Drawer::Portal {
                                                                            Drawer::Viewport {
                                                                                class: BOTTOM_VIEWPORT,
                                                                                Drawer::Popup {
                                                                                    class: NESTED_POPUP_CLASS,
                                                                                    #[story(stage)]
                                                                                    Drawer::SwipeHandle { class: NESTED_HANDLE_CLASS }
                                                                                    Drawer::Content {
                                                                                        class: NESTED_CONTENT_CLASS,
                                                                                        Drawer::Title {
                                                                                            class: "mb-1 text-center text-base font-semibold tracking-tight text-foreground",
                                                                                            "Advanced"
                                                                                        }
                                                                                        Drawer::Description {
                                                                                            class: "mb-5 text-center text-sm text-muted-foreground",
                                                                                            "This drawer is taller to demonstrate variable-height stacking."
                                                                                        }
                                                                                        div {
                                                                                            class: "mb-4 grid gap-1.5",
                                                                                            label {
                                                                                                r#for: "drawer-nested-device-name",
                                                                                                class: "text-sm font-medium text-foreground",
                                                                                                "Device name"
                                                                                            }
                                                                                            input {
                                                                                                id: "drawer-nested-device-name",
                                                                                                class: INPUT_CLASS,
                                                                                                initial_value: "Personal laptop",
                                                                                            }
                                                                                        }
                                                                                        div {
                                                                                            class: "mb-5 grid gap-1.5",
                                                                                            label {
                                                                                                r#for: "drawer-nested-notes",
                                                                                                class: "text-sm font-medium text-foreground",
                                                                                                "Notes"
                                                                                            }
                                                                                            textarea {
                                                                                                id: "drawer-nested-notes",
                                                                                                class: TEXTAREA_CLASS,
                                                                                                rows: 3,
                                                                                                initial_value: "Rotate recovery codes and revoke older sessions.",
                                                                                            }
                                                                                        }
                                                                                        #[story(unwrap)]
                                                                                        div {
                                                                                            class: "flex justify-end",
                                                                                            Drawer::Close { class: PRIMARY_BTN_CLASS, "Done" }
                                                                                        }
                                                                                    }
                                                                                }
                                                                            }
                                                                        }
                                                                    }
                                                                    Drawer::Close { class: SECONDARY_BTN_CLASS, "Close" }
                                                                }
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                            Drawer::Close { class: SECONDARY_BTN_CLASS, "Close" }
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
// 5. drawer-non-modal (Non-Modal)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, StoryControls)]
pub struct DrawerNonModalStoryState {
    #[story(control(
        label = "Title",
        binding = "children",
        library_value = "Non-modal drawer",
        category = "Content"
    ))]
    pub title: String,
    /// Live mirror of the uncontrolled Drawer open state (State Inspector only).
    pub live_open: bool,
    /// Counter proving background controls remain clickable while the drawer is open.
    pub background_clicks: u32,
}

impl Default for DrawerNonModalStoryState {
    fn default() -> Self {
        Self {
            title: String::from("Non-modal drawer"),
            live_open: false,
            background_clicks: 0,
        }
    }
}

pub fn drawer_non_modal_story() -> ErasedStory {
    TypedStory::from_view(
        StoryEntryMeta {
            slug: "drawer-non-modal",
            title: "Non-modal",
            category: STORY_CATEGORY,
            description: "Right-edge non-modal drawer with pointer dismissal disabled so background page controls remain interactive while the sheet is open.",
            component_name: "Drawer",
            source_file: "ui/monoxus/site/src/stories/drawer_story.rs",
            source_line: line!(),
            substories: &[],
        },
        DrawerNonModalStoryState::default(),
        story_rsx! {
            state: |state: &DrawerNonModalStoryState, ctx|
            imports: [
                "use monoxus::Drawer;",
            ],
            setup: {
                let viewport_class = format!("{RIGHT_VIEWPORT} pointer-events-none");
                let popup_class = format!("{RIGHT_POPUP} pointer-events-auto");
            },
            stage_setup: {
                let ctx_open = ctx.clone();
                let ctx_bg = ctx.clone();
            },
            rsx: {
                #[story(unwrap)]
                div {
                    class: STAGE_CLASS,
                    #[story(unwrap)]
                    div {
                        class: "flex flex-wrap items-center justify-center gap-3",
                        #[story(stage)]
                        button {
                            r#type: "button",
                            class: SECONDARY_BTN_CLASS,
                            onclick: move |_| {
                                ctx_bg.update_state(|s, log| {
                                    let before = s.background_clicks.to_string();
                                    s.background_clicks = s.background_clicks.saturating_add(1);
                                    log.record_transition(
                                        0,
                                        "background_click",
                                        before,
                                        s.background_clicks.to_string(),
                                        None,
                                    );
                                });
                            },
                            "Background clicks: {state.background_clicks}"
                        }
                        Drawer {
                            swipe_direction: Drawer::SwipeDirection::Right,
                            modal: Drawer::Mode::NonModal,
                            disable_pointer_dismissal: true,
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
                            Drawer::Trigger { class: TRIGGER_CLASS, "Open non-modal drawer" }
                            Drawer::Portal {
                                Drawer::Viewport {
                                    class: viewport_class,
                                    Drawer::Popup {
                                        class: popup_class,
                                        Drawer::Content {
                                            class: "mx-auto w-full max-w-md",
                                            Drawer::Title { class: TITLE_CLASS, "{state.title}" }
                                            Drawer::Description {
                                                class: "mt-1 mb-6 text-sm text-muted-foreground",
                                                "This drawer does not trap focus and ignores outside clicks. Use the close button or swipe right to dismiss."
                                            }
                                            #[story(unwrap)]
                                            div {
                                                class: "flex justify-end gap-2",
                                                Drawer::Close { class: SECONDARY_BTN_CLASS, "Close" }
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
        s.background_clicks = 0;
    })
    .with_state_inspector(|s| {
        vec![
            (String::from("open"), s.live_open.to_string()),
            (
                String::from("background_clicks"),
                s.background_clicks.to_string(),
            ),
        ]
    })
    .erase()
}

// ---------------------------------------------------------------------------
// 6. drawer-snap-points (Snap points)
// ---------------------------------------------------------------------------

const SNAP_PEEK_REM: f64 = 31.0;

#[derive(Debug, Clone, PartialEq, StoryControls)]
pub struct DrawerSnapStoryState {
    #[story(control(
        label = "Title",
        binding = "children",
        library_value = "Snap points",
        category = "Content"
    ))]
    pub title: String,
    #[story(control(
        label = "Handle Interactive",
        library_value = false,
        category = "Behavior"
    ))]
    pub handle_interactive: bool,
    #[story(control(
        label = "Snap Sequential",
        library_value = false,
        category = "Behavior"
    ))]
    pub snap_to_sequential_points: bool,
    #[story(control(
        label = "Modal Above",
        library_value = DrawerModalAboveChoice::None,
        category = "Behavior"
    ))]
    pub modal_above: DrawerModalAboveChoice,
    /// Active snap point mirrored from `on_snap_point_change` (State Inspector + readout).
    pub live_snap: Drawer::SnapPoint,
    /// Live mirror of the uncontrolled Drawer open state (State Inspector only).
    pub live_open: bool,
}

impl Default for DrawerSnapStoryState {
    fn default() -> Self {
        Self {
            title: String::from("Snap points"),
            handle_interactive: true,
            snap_to_sequential_points: false,
            modal_above: DrawerModalAboveChoice::None,
            live_snap: Drawer::SnapPoint::Rem(SNAP_PEEK_REM),
            live_open: false,
        }
    }
}

pub fn drawer_snap_points_story() -> ErasedStory {
    TypedStory::from_view(
        StoryEntryMeta {
            slug: "drawer-snap-points",
            title: "Snap points",
            category: STORY_CATEGORY,
            description: "Bottom sheet snapping between a 31rem peek detent and near full-height via --drawer-snap-point-offset + --drawer-swipe-movement-y with scrollable content and an interactive SwipeHandle.",
            component_name: "Drawer",
            source_file: "ui/monoxus/site/src/stories/drawer_story.rs",
            source_line: line!(),
            substories: &[],
        },
        DrawerSnapStoryState::default(),
        story_rsx! {
            state: |state: &DrawerSnapStoryState, ctx|
            imports: [
                "use monoxus::Drawer;",
            ],
            stage_setup: {
                let snap_label = state.live_snap.id();
                let ctx_open = ctx.clone();
                let ctx_snap = ctx.clone();
            },
            rsx: {
                #[story(unwrap)]
                div {
                    class: STAGE_CLASS,
                    Drawer {
                        snap_points: vec![Drawer::SnapPoint::Rem(31.0), Drawer::SnapPoint::Fraction(1.0)],
                        #[story(stage)]
                        snap_point: state.live_snap,
                        #[story(default = false)]
                        snap_to_sequential_points: state.snap_to_sequential_points,
                        #[story(
                            default_if = state.modal_above == DrawerModalAboveChoice::None,
                            code = state.modal_above.rsx_expr()
                        )]
                        modal_above: state.modal_above.to_modal_above(),
                        #[story(stage)]
                        on_snap_point_change: move |next: Option<Drawer::SnapPoint>| {
                            if let Some(point) = next {
                                ctx_snap.update_state(|s, log| {
                                    let before = s.live_snap.id();
                                    let after = point.id();
                                    s.live_snap = point;
                                    log.record_transition(
                                        0,
                                        "snap_change",
                                        before,
                                        after,
                                        None,
                                    );
                                });
                            }
                        },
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

                        Drawer::Trigger { class: TRIGGER_CLASS, "Open snap drawer" }

                        Drawer::Portal {
                            Drawer::Backdrop { class: BACKDROP_CLASS }
                            Drawer::Viewport {
                                class: SNAP_VIEWPORT_CLASS,
                                Drawer::Popup {
                                    class: SNAP_POPUP_CLASS,
                                    div {
                                        class: "shrink-0 border-b border-border-card px-6 pt-3.5 pb-4 touch-none select-none",
                                        #[story(unwrap)]
                                        div {
                                            class: "mb-3 flex justify-center",
                                            Drawer::SwipeHandle {
                                                #[story(default = false)]
                                                interactive: state.handle_interactive,
                                                "aria-label": "Cycle drawer snap point",
                                                class: HANDLE_CLASS,
                                            }
                                        }
                                        Drawer::Title {
                                            class: "text-center text-base font-semibold tracking-tight text-foreground",
                                            "{state.title}"
                                        }
                                    }
                                    Drawer::Content {
                                        class: "min-h-0 flex-1 overflow-y-auto overscroll-contain touch-auto px-6 pt-4 pb-[calc(1.5rem+env(safe-area-inset-bottom,0px))]",
                                        div {
                                            class: "relative mx-auto w-full max-w-lg",
                                            Drawer::Description {
                                                class: "mb-4 text-center text-sm text-muted-foreground",
                                                "Drag the sheet to snap between a compact peek and a near full-height view."
                                            }
                                            #[story(stage)]
                                            div {
                                                class: "mb-4 flex items-center justify-between rounded-card-sm border border-border-card bg-muted/40 px-4 py-2.5 text-xs",
                                                span { class: "font-medium text-foreground-alt", "Active snap point" }
                                                span { class: "font-mono font-semibold text-foreground", "{snap_label}" }
                                            }
                                            #[story(stage)]
                                            div {
                                                class: "mb-6 grid gap-2.5",
                                                "aria-hidden": "true",
                                                for idx in 0..20 {
                                                    div {
                                                        key: "{idx}",
                                                        class: "h-12 rounded-card-sm bg-muted/70",
                                                    }
                                                }
                                            }
                                            #[story(unwrap)]
                                            div {
                                                class: "flex items-center justify-end gap-2",
                                                Drawer::Close { class: SECONDARY_BTN_CLASS, "Close" }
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
        s.live_snap = Drawer::SnapPoint::Rem(SNAP_PEEK_REM);
        s.live_open = false;
    })
    .with_state_inspector(|s| {
        vec![
            (String::from("open"), s.live_open.to_string()),
            (String::from("snap_point"), s.live_snap.id()),
        ]
    })
    .erase()
}

// ---------------------------------------------------------------------------
// 7. drawer-swipe-area (Swipe Area)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, StoryControls)]
pub struct DrawerSwipeAreaStoryState {
    #[story(control(
        label = "Title",
        binding = "children",
        library_value = "Library",
        category = "Content"
    ))]
    pub title: String,
    #[story(control(
        label = "Swipe Direction",
        library_value = DrawerSwipeDirChoice::Down,
        category = "Positioning"
    ))]
    pub swipe_direction: DrawerSwipeDirChoice,
    #[story(control(
        label = "Swipe Disabled",
        library_value = false,
        category = "State"
    ))]
    pub swipe_disabled: bool,
    /// Live mirror of the uncontrolled Drawer open state (State Inspector only).
    pub live_open: bool,
}

impl Default for DrawerSwipeAreaStoryState {
    fn default() -> Self {
        Self {
            title: String::from("Library"),
            swipe_direction: DrawerSwipeDirChoice::Right,
            swipe_disabled: false,
            live_open: false,
        }
    }
}

pub fn drawer_swipe_area_story() -> ErasedStory {
    TypedStory::from_view(
        StoryEntryMeta {
            slug: "drawer-swipe-area",
            title: "Swipe to open",
            category: STORY_CATEGORY,
            description: "Scoped container with a Drawer::SwipeArea edge gesture zone that drags the sheet open with live movement and backdrop progress.",
            component_name: "Drawer",
            source_file: "ui/monoxus/site/src/stories/drawer_story.rs",
            source_line: line!(),
            substories: &[],
        },
        DrawerSwipeAreaStoryState::default(),
        story_rsx! {
            state: |state: &DrawerSwipeAreaStoryState, ctx|
            imports: [
                "use monoxus::Drawer;",
            ],
            setup: {
                let open_dir = state.swipe_direction.opposite();
                let (viewport_class, popup_class) = state.swipe_direction.scoped_edge_classes();
                let zone_class = state.swipe_direction.swipe_zone_class();
                let label_class = state.swipe_direction.swipe_label_class();
            },
            stage_setup: {
                let stage_id = use_stable_id(None);
                let ctx_open = ctx.clone();
            },
            rsx: {
                #[story(unwrap)]
                div {
                    class: STAGE_CLASS,
                    div {
                        #[story(code = "\"drawer-swipe-area-stage\"")]
                        id: "{stage_id}",
                        class: "relative flex min-h-80 w-full flex-col items-center justify-center gap-3 overflow-hidden rounded-card border border-border-card bg-background-alt p-6 text-center shadow-mini",
                        #[story(stage)]
                        p {
                            class: "max-w-xs text-xs text-muted-foreground",
                            "Drag inward from the dashed SWIPE HERE edge zone to pull the drawer open."
                        }
                        Drawer {
                            #[story(
                                default_if = state.swipe_direction == DrawerSwipeDirChoice::Down,
                                code = format!("Drawer::SwipeDirection::{}", state.swipe_direction.rsx_variant())
                            )]
                            swipe_direction: state.swipe_direction.to_swipe_direction(),
                            modal: Drawer::Mode::NonModal,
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

                            Drawer::SwipeArea {
                                #[story(
                                    default_if = state.swipe_direction == DrawerSwipeDirChoice::Down,
                                    code = format!("Drawer::SwipeDirection::{}", open_dir.rsx_variant())
                                )]
                                swipe_direction: open_dir.to_swipe_direction(),
                                #[story(default = false)]
                                disabled: state.swipe_disabled,
                                class: zone_class,
                                #[story(stage)]
                                span {
                                    class: label_class,
                                    "SWIPE HERE"
                                }
                            }

                            Drawer::Portal {
                                #[story(code = "Drawer::PortalHost::named(\"drawer-swipe-area-stage\")")]
                                container: Drawer::PortalHost::named(stage_id.to_string()),
                                Drawer::Backdrop { class: SCOPED_BACKDROP_CLASS }
                                Drawer::Viewport {
                                    class: viewport_class,
                                    Drawer::Popup {
                                        class: popup_class,
                                        Drawer::Content {
                                            class: "mx-auto w-full max-w-sm text-left",
                                            Drawer::Title { class: TITLE_CLASS, "{state.title}" }
                                            Drawer::Description {
                                                class: "mt-1 mb-5 text-sm text-muted-foreground",
                                                "Swipe from the edge zone to pull this drawer open, or swipe back to dismiss."
                                            }
                                            #[story(unwrap)]
                                            div {
                                                class: "flex justify-end gap-2",
                                                Drawer::Close { class: SECONDARY_BTN_CLASS, "Close" }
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
    .with_runtime_reset(|s| s.live_open = false)
    .with_state_inspector(|s| vec![(String::from("open"), s.live_open.to_string())])
    .erase()
}

// ---------------------------------------------------------------------------
// 8. drawer-virtual-keyboard (Virtual Keyboard Aware)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, StoryControls)]
pub struct DrawerVirtualKeyboardStoryState {
    #[story(control(
        label = "Title",
        binding = "children",
        library_value = "Delivery details",
        category = "Content"
    ))]
    pub title: String,
    /// Live mirror of the uncontrolled Drawer open state (State Inspector only).
    pub live_open: bool,
}

impl Default for DrawerVirtualKeyboardStoryState {
    fn default() -> Self {
        Self {
            title: String::from("Delivery details"),
            live_open: false,
        }
    }
}

pub fn drawer_virtual_keyboard_story() -> ErasedStory {
    TypedStory::from_view(
        StoryEntryMeta {
            slug: "drawer-virtual-keyboard",
            title: "Virtual keyboard aware",
            category: STORY_CATEGORY,
            description: "Drawer::VirtualKeyboardProvider tracking software keyboard overlap via --drawer-keyboard-inset so scrollable form inputs and sticky footer controls stay visible.",
            component_name: "Drawer",
            source_file: "ui/monoxus/site/src/stories/drawer_story.rs",
            source_line: line!(),
            substories: &[],
        },
        DrawerVirtualKeyboardStoryState::default(),
        story_rsx! {
            state: |state: &DrawerVirtualKeyboardStoryState, ctx|
            imports: [
                "use monoxus::Drawer;",
            ],
            preamble: {
                const FIELDS: [(&str, &str, &str); 8] = [
                    ("Name", "text", "Ada Lovelace"),
                    ("Phone", "tel", "+1 (555) 014-8921"),
                    ("Street address", "text", "123 Market St"),
                    ("Apartment", "text", "Apt 4B"),
                    ("City", "text", "San Francisco"),
                    ("Postal code", "text", "94103"),
                    ("Delivery window", "text", "5:00 PM - 7:00 PM"),
                    ("Backup contact", "text", "Grace Hopper"),
                ];
            },
            stage_setup: {
                let ctx_open = ctx.clone();
            },
            rsx: {
                #[story(unwrap)]
                div {
                    class: STAGE_CLASS,
                    Drawer {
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
                        Drawer::Trigger { class: TRIGGER_CLASS, "Open keyboard-aware drawer" }
                        Drawer::VirtualKeyboardProvider {
                            Drawer::Portal {
                                Drawer::Backdrop { class: BACKDROP_CLASS }
                                Drawer::Viewport {
                                    class: VKB_VIEWPORT_CLASS,
                                    Drawer::Popup {
                                        class: VKB_POPUP_CLASS,
                                        div {
                                            class: "relative shrink-0 border-b border-border-card px-6 py-4 touch-none select-none",
                                            #[story(unwrap)]
                                            div {
                                                class: "mb-3 flex justify-center",
                                                Drawer::SwipeHandle {
                                                    class: HANDLE_CLASS,
                                                }
                                            }
                                            div {
                                                class: "grid grid-cols-[minmax(0,1fr)_auto_minmax(0,1fr)] items-center gap-3",
                                                Drawer::Close {
                                                    class: "inline-flex h-8 min-w-0 justify-self-start items-center justify-center rounded-button border border-border-input bg-background px-3 text-xs font-medium text-foreground transition-colors hover:bg-muted",
                                                    "Cancel"
                                                }
                                                Drawer::Title {
                                                    class: "text-center text-base font-semibold tracking-tight text-foreground",
                                                    "{state.title}"
                                                }
                                                Drawer::Close {
                                                    class: "inline-flex h-8 min-w-0 justify-self-end items-center justify-center rounded-button bg-dark px-3 text-xs font-medium text-background transition-colors hover:bg-dark/90",
                                                    "Save"
                                                }
                                            }
                                        }
                                        Drawer::Content {
                                            class: "min-h-0 flex-1 overflow-y-auto overscroll-contain touch-auto px-6 pt-4 pb-6",
                                            div {
                                                class: "mx-auto grid w-full max-w-md gap-3",
                                                Drawer::Description {
                                                    class: "text-sm text-muted-foreground",
                                                    "Focus any field to lift the sticky footer above --drawer-keyboard-inset on touch viewports."
                                                }
                                                for (label_text, input_type, placeholder) in FIELDS {
                                                    label {
                                                        key: "{label_text}",
                                                        class: "flex w-full flex-col items-start gap-1",
                                                        span { class: "text-sm font-medium text-foreground", "{label_text}" }
                                                        input {
                                                            class: INPUT_CLASS,
                                                            r#type: input_type,
                                                            placeholder: placeholder,
                                                        }
                                                    }
                                                }
                                                label {
                                                    class: "flex w-full flex-col items-start gap-1",
                                                    span { class: "text-sm font-medium text-foreground", "Instructions" }
                                                    textarea {
                                                        class: TEXTAREA_CLASS,
                                                        placeholder: "Gate code, drop-off spot, or anything else the driver should know",
                                                    }
                                                }
                                            }
                                        }
                                        div {
                                            class: VKB_FOOTER_WRAPPER_CLASS,
                                            div {
                                                class: VKB_FOOTER_INNER_CLASS,
                                                label {
                                                    class: "mx-auto flex w-full max-w-md flex-col gap-1",
                                                    span { class: "text-sm font-medium text-foreground", "Delivery note" }
                                                    input {
                                                        class: INPUT_CLASS,
                                                        r#type: "text",
                                                        placeholder: "Add a note for the driver",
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
    .with_runtime_reset(|s| s.live_open = false)
    .with_state_inspector(|s| vec![(String::from("open"), s.live_open.to_string())])
    .erase()
}
