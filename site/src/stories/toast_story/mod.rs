mod core;
mod demos;

use monoxus::Toast;
use storybooxus::ErasedStory;
use storybooxus::storycore::StoryChoice;

pub use self::core::{
    ToastAnchoredCopyButton, ToastAnchoredList, ToastAnchoredStoryState, ToastCustomPositionList,
    ToastCustomPositionStoryState, ToastCustomPositionTrigger, ToastHeroList, ToastHeroTrigger,
    ToastStoryState, ToastUndoList, ToastUndoStoryState, ToastUndoTrigger, toast_anchored_story,
    toast_custom_position_story, toast_story, toast_undo_story,
};
pub use self::demos::{
    CustomToastData, ToastCustomList, ToastCustomStoryState, ToastCustomTrigger,
    ToastDeduplicateList, ToastDeduplicateStoryState, ToastDeduplicateTrigger, ToastPromiseList,
    ToastPromiseStoryState, ToastPromiseTrigger, ToastVaryingHeightsList,
    ToastVaryingHeightsStoryState, ToastVaryingHeightsTrigger, toast_custom_story,
    toast_deduplicate_story, toast_promise_story, toast_varying_heights_story,
};

pub(super) const TRIGGER_BUTTON_CLASS: &str = "inline-flex h-8 items-center justify-center gap-2 rounded-button border border-border-input bg-background px-3 text-sm leading-none font-medium whitespace-nowrap text-foreground shadow-mini select-none transition-colors hover:bg-muted active:bg-muted/80 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-foreground focus-visible:ring-offset-2 focus-visible:ring-offset-background disabled:pointer-events-none disabled:opacity-50";

pub(super) const ICON_BUTTON_CLASS: &str = "flex size-8 items-center justify-center rounded-button border border-border-input bg-background text-foreground shadow-mini select-none transition-colors hover:not-data-[disabled]:bg-muted active:not-data-[disabled]:bg-muted/80 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-foreground focus-visible:ring-offset-2 focus-visible:ring-offset-background data-[disabled]:border-border-card data-[disabled]:text-muted-foreground disabled:border-border-card disabled:text-muted-foreground";

pub(super) const CLOSE_BUTTON_CLASS: &str = "inline-flex h-8 shrink-0 items-center justify-center gap-2 rounded-button border border-border-input bg-background px-3 text-sm leading-none font-medium whitespace-nowrap text-foreground shadow-mini select-none transition-colors hover:bg-muted active:bg-muted/80 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-foreground focus-visible:ring-offset-2 focus-visible:ring-offset-background disabled:pointer-events-none disabled:opacity-50";

pub(super) const ACTION_BUTTON_CLASS: &str = "inline-flex h-7 shrink-0 items-center justify-center rounded-button border border-border-input bg-background-alt px-2.5 text-xs leading-none font-medium whitespace-nowrap text-foreground shadow-mini select-none transition-colors hover:bg-muted active:bg-muted/80 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-foreground focus-visible:ring-offset-2 focus-visible:ring-offset-background";

pub(super) const VIEWPORT_BOTTOM_RIGHT_CLASS: &str = "fixed top-auto right-[1rem] bottom-[1rem] left-auto z-50 mx-auto w-[calc(100vw-2rem)] sm:right-[2rem] sm:bottom-[2rem] sm:w-[22.5rem]";

pub(super) const TOAST_CARD_BOTTOM_CLASS: &str = "[--gap:0.75rem] [--peek:0.75rem] [--scale:calc(max(0,1-(var(--toast-index)*0.1)))] [--shrink:calc(1-var(--scale))] [--height:var(--toast-frontmost-height,var(--toast-height))] [--offset-y:calc(var(--toast-offset-y)*-1+calc(var(--toast-index)*var(--gap)*-1)+var(--toast-swipe-movement-y))] absolute right-0 bottom-0 left-auto z-[calc(1000-var(--toast-index))] mr-0 w-full origin-bottom [transform:translateX(var(--toast-swipe-movement-x))_translateY(calc(var(--toast-swipe-movement-y)-(var(--toast-index)*var(--peek))-(var(--shrink)*var(--height))))_scale(var(--scale))] rounded-button border border-border-card bg-background text-foreground shadow-popover select-none after:absolute after:top-full after:left-0 after:h-[calc(var(--gap)+1px)] after:w-full after:content-[''] data-[ending-style]:opacity-0 data-[expanded]:[transform:translateX(var(--toast-swipe-movement-x))_translateY(calc(var(--offset-y)))] data-[limited]:opacity-0 data-[starting-style]:[transform:translateY(150%)] [&[data-ending-style]:not([data-limited]):not([data-swipe-direction])]:[transform:translateY(150%)] data-[ending-style]:data-[swipe-direction=down]:[transform:translateY(calc(var(--toast-swipe-movement-y)+150%))] data-[expanded]:data-[ending-style]:data-[swipe-direction=down]:[transform:translateY(calc(var(--toast-swipe-movement-y)+150%))] data-[ending-style]:data-[swipe-direction=left]:[transform:translateX(calc(var(--toast-swipe-movement-x)-150%))_translateY(var(--offset-y))] data-[expanded]:data-[ending-style]:data-[swipe-direction=left]:[transform:translateX(calc(var(--toast-swipe-movement-x)-150%))_translateY(var(--offset-y))] data-[ending-style]:data-[swipe-direction=right]:[transform:translateX(calc(var(--toast-swipe-movement-x)+150%))_translateY(var(--offset-y))] data-[expanded]:data-[ending-style]:data-[swipe-direction=right]:[transform:translateX(calc(var(--toast-swipe-movement-x)+150%))_translateY(var(--offset-y))] data-[ending-style]:data-[swipe-direction=up]:[transform:translateY(calc(var(--toast-swipe-movement-y)-150%))] data-[expanded]:data-[ending-style]:data-[swipe-direction=up]:[transform:translateY(calc(var(--toast-swipe-movement-y)-150%))] h-[var(--height)] data-[expanded]:h-[var(--toast-height)] [transition:transform_0.5s_cubic-bezier(0.22,1,0.36,1),opacity_0.5s,height_0.15s] focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-foreground focus-visible:ring-offset-2 focus-visible:ring-offset-background";

pub(super) const TOAST_CARD_TOP_CLASS: &str = "[--gap:0.75rem] [--peek:0.75rem] [--scale:calc(max(0,1-(var(--toast-index)*0.1)))] [--shrink:calc(1-var(--scale))] [--height:var(--toast-frontmost-height,var(--toast-height))] [--offset-y:calc(var(--toast-offset-y)+(var(--toast-index)*var(--gap))+var(--toast-swipe-movement-y))] absolute top-0 right-0 left-0 z-[calc(1000-var(--toast-index))] mx-auto w-full origin-top [transform:translateX(var(--toast-swipe-movement-x))_translateY(calc(var(--toast-swipe-movement-y)+(var(--toast-index)*var(--peek))+(var(--shrink)*var(--height))))_scale(var(--scale))] rounded-button border border-border-card bg-background text-foreground shadow-popover select-none after:absolute after:bottom-full after:left-0 after:h-[calc(var(--gap)+1px)] after:w-full after:content-[''] data-[ending-style]:opacity-0 data-[expanded]:[transform:translateX(var(--toast-swipe-movement-x))_translateY(calc(var(--offset-y)))] data-[limited]:opacity-0 data-[starting-style]:[transform:translateY(-150%)] [&[data-ending-style]:not([data-limited]):not([data-swipe-direction])]:[transform:translateY(-150%)] data-[ending-style]:data-[swipe-direction=down]:[transform:translateY(calc(var(--toast-swipe-movement-y)+150%))] data-[expanded]:data-[ending-style]:data-[swipe-direction=down]:[transform:translateY(calc(var(--toast-swipe-movement-y)+150%))] data-[ending-style]:data-[swipe-direction=left]:[transform:translateX(calc(var(--toast-swipe-movement-x)-150%))_translateY(var(--offset-y))] data-[expanded]:data-[ending-style]:data-[swipe-direction=left]:[transform:translateX(calc(var(--toast-swipe-movement-x)-150%))_translateY(var(--offset-y))] data-[ending-style]:data-[swipe-direction=right]:[transform:translateX(calc(var(--toast-swipe-movement-x)+150%))_translateY(var(--offset-y))] data-[expanded]:data-[ending-style]:data-[swipe-direction=right]:[transform:translateX(calc(var(--toast-swipe-movement-x)+150%))_translateY(var(--offset-y))] data-[ending-style]:data-[swipe-direction=up]:[transform:translateY(calc(var(--toast-swipe-movement-y)-150%))] data-[expanded]:data-[ending-style]:data-[swipe-direction=up]:[transform:translateY(calc(var(--toast-swipe-movement-y)-150%))] h-[var(--height)] data-[expanded]:h-[var(--toast-height)] [transition:transform_0.5s_cubic-bezier(0.22,1,0.36,1),opacity_0.5s,height_0.15s] focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-foreground focus-visible:ring-offset-2 focus-visible:ring-offset-background";

pub(super) const TOAST_CONTENT_CLASS: &str = "flex items-center gap-4 p-3 overflow-hidden transition-opacity duration-[250ms] ease-[cubic-bezier(0.22,1,0.36,1)] data-[behind]:opacity-0 data-[expanded]:opacity-100";

pub(super) const TOAST_TEXT_COL_CLASS: &str = "flex min-w-0 flex-1 flex-col gap-1";
pub(super) const TOAST_TITLE_CLASS: &str = "m-0 text-sm leading-5 font-semibold text-foreground";
pub(super) const TOAST_DESCRIPTION_CLASS: &str = "m-0 text-sm leading-5 text-muted-foreground";

pub(super) const ANCHORED_TOAST_CLASS: &str = "relative w-max rounded-button border border-border-card bg-background px-2.5 py-1 text-sm text-foreground origin-[var(--transform-origin)] shadow-popover transition-[scale,opacity] duration-100 ease-out data-[ending-style]:opacity-0 data-[ending-style]:scale-[0.98] data-[starting-style]:opacity-0 data-[starting-style]:scale-[0.98] focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-foreground focus-visible:ring-offset-2 focus-visible:ring-offset-background";

pub(super) const ANCHORED_ARROW_CLASS: &str = "block h-1.5 w-3 overflow-clip data-[side=bottom]:top-[-6px] data-[side=left]:right-[-9px] data-[side=left]:rotate-90 data-[side=right]:left-[-9px] data-[side=right]:-rotate-90 data-[side=top]:bottom-[-6px] data-[side=top]:rotate-180 before:content-[''] before:absolute before:bottom-0 before:left-1/2 before:h-[calc(6px*sqrt(2))] before:w-[calc(6px*sqrt(2))] before:bg-background before:border before:border-border-card before:[transform:translate(-50%,50%)_rotate(45deg)]";

/// Swipe dismissal direction preset mapped to `Vec<Toast::SwipeDirection>`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, StoryChoice)]
pub enum SwipeDirectionChoice {
    #[default]
    DownRight,
    Down,
    Right,
    Up,
    Left,
    None,
}

impl SwipeDirectionChoice {
    pub fn to_swipe_directions(self) -> Vec<Toast::SwipeDirection> {
        match self {
            Self::DownRight => vec![Toast::SwipeDirection::Bottom, Toast::SwipeDirection::Right],
            Self::Down => vec![Toast::SwipeDirection::Bottom],
            Self::Right => vec![Toast::SwipeDirection::Right],
            Self::Up => vec![Toast::SwipeDirection::Top],
            Self::Left => vec![Toast::SwipeDirection::Left],
            Self::None => vec![],
        }
    }

    pub fn rsx_expr(self) -> String {
        match self {
            Self::DownRight => {
                String::from("vec![Toast::SwipeDirection::Bottom, Toast::SwipeDirection::Right]")
            }
            Self::Down => String::from("vec![Toast::SwipeDirection::Bottom]"),
            Self::Right => String::from("vec![Toast::SwipeDirection::Right]"),
            Self::Up => String::from("vec![Toast::SwipeDirection::Top]"),
            Self::Left => String::from("vec![Toast::SwipeDirection::Left]"),
            Self::None => String::from("vec![]"),
        }
    }
}

/// Viewport placement choice mapped to `Toast::Position`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, StoryChoice)]
pub enum ToastPositionChoice {
    TopLeft,
    #[default]
    TopCenter,
    TopRight,
    BottomLeft,
    BottomCenter,
    BottomRight,
}

impl ToastPositionChoice {
    pub const fn to_toast_position(self) -> Toast::Position {
        match self {
            Self::TopLeft => Toast::Position::TopLeft,
            Self::TopCenter => Toast::Position::TopCenter,
            Self::TopRight => Toast::Position::TopRight,
            Self::BottomLeft => Toast::Position::BottomLeft,
            Self::BottomCenter => Toast::Position::BottomCenter,
            Self::BottomRight => Toast::Position::BottomRight,
        }
    }

    pub fn rsx_expr(self) -> String {
        format!("Toast::Position::{}", self.rsx_variant())
    }
}

pub(super) fn viewport_class_for_position(pos: Toast::Position) -> &'static str {
    match pos {
        Toast::Position::TopLeft => {
            "fixed top-[1rem] right-auto bottom-auto left-[1rem] z-50 mx-auto w-[calc(100vw-2rem)] sm:top-[2rem] sm:left-[2rem] sm:w-[22.5rem]"
        }
        Toast::Position::TopCenter => {
            "fixed top-[1rem] right-0 bottom-auto left-0 z-50 mx-auto w-[calc(100vw-2rem)] max-w-[22.5rem]"
        }
        Toast::Position::TopRight => {
            "fixed top-[1rem] right-[1rem] bottom-auto left-auto z-50 mx-auto w-[calc(100vw-2rem)] sm:top-[2rem] sm:right-[2rem] sm:w-[22.5rem]"
        }
        Toast::Position::BottomLeft => {
            "fixed top-auto right-auto bottom-[1rem] left-[1rem] z-50 mx-auto w-[calc(100vw-2rem)] sm:bottom-[2rem] sm:left-[2rem] sm:w-[22.5rem]"
        }
        Toast::Position::BottomCenter => {
            "fixed top-auto right-0 bottom-[1rem] left-0 z-50 mx-auto w-[calc(100vw-2rem)] max-w-[22.5rem]"
        }
        Toast::Position::BottomRight => VIEWPORT_BOTTOM_RIGHT_CLASS,
    }
}

pub(super) fn card_class_for_position(pos: Toast::Position) -> &'static str {
    if pos.is_top() {
        TOAST_CARD_TOP_CLASS
    } else {
        TOAST_CARD_BOTTOM_CLASS
    }
}

pub(super) fn swipe_directions_for_position(pos: Toast::Position) -> Vec<Toast::SwipeDirection> {
    if pos.is_top() {
        vec![Toast::SwipeDirection::Top]
    } else {
        vec![Toast::SwipeDirection::Bottom, Toast::SwipeDirection::Right]
    }
}

/// Returns all 8 official Base UI `Toast` Storybooxus stories in `page.mdx` order.
pub fn stories() -> Vec<ErasedStory> {
    vec![
        toast_story(),
        toast_anchored_story(),
        toast_custom_position_story(),
        toast_undo_story(),
        toast_promise_story(),
        toast_custom_story(),
        toast_deduplicate_story(),
        toast_varying_heights_story(),
    ]
}
