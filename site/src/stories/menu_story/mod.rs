mod core;
mod demos;

use storybooxus::ErasedStory;

pub use self::core::{
    MenuCheckboxItemsStoryState, MenuGroupLabelsStoryState, MenuOpenOnHoverStoryState,
    MenuRadioItemsStoryState, MenuStoryState, menu_checkbox_items_story, menu_group_labels_story,
    menu_open_on_hover_story, menu_radio_items_story, menu_story,
};
pub use self::demos::{
    MenuAnimatingPanel, MenuAnimatingStoryState, MenuArrowStoryState, MenuControlledMultiItems,
    MenuControlledMultiStoryState, MenuDetachedTriggersStoryState, MenuNestedStoryState,
    menu_animating_story, menu_arrow_story, menu_controlled_multiple_triggers_story,
    menu_detached_triggers_story, menu_nested_story,
};

pub(super) const TRIGGER_CLASS: &str = "inline-flex h-9 items-center justify-center gap-1.5 rounded-button border border-border-input bg-background px-3.5 text-sm font-medium whitespace-nowrap text-foreground shadow-mini select-none transition-colors hover:bg-muted active:bg-muted/80 data-[pressed]:bg-muted focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-foreground focus-visible:ring-offset-2 focus-visible:ring-offset-background disabled:pointer-events-none disabled:opacity-50";
pub(super) const ICON_TRIGGER_CLASS: &str = "inline-flex size-9 items-center justify-center rounded-button border border-border-input bg-background text-foreground shadow-mini select-none transition-colors hover:bg-muted active:bg-muted/80 data-[pressed]:bg-muted focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-foreground focus-visible:ring-offset-2 focus-visible:ring-offset-background disabled:pointer-events-none disabled:opacity-50";
pub(super) const POSITIONER_CLASS: &str = "z-50 outline-none";
pub(super) const POPUP_CLASS: &str = "relative min-w-[10rem] origin-[var(--transform-origin)] rounded-card-sm border border-border-card bg-background p-1 text-foreground shadow-popover outline-none transition-[scale,opacity] duration-100 ease-out data-[starting-style]:scale-[0.98] data-[starting-style]:opacity-0 data-[ending-style]:scale-[0.98] data-[ending-style]:opacity-0";
pub(super) const ITEM_CLASS: &str = "flex cursor-default items-center rounded-button px-3 py-1.5 text-sm leading-4 outline-none select-none data-[highlighted]:bg-muted data-[highlighted]:text-foreground data-[disabled]:pointer-events-none data-[disabled]:opacity-50";
pub(super) const DESTRUCTIVE_ITEM_CLASS: &str = "flex cursor-default items-center rounded-button px-3 py-1.5 text-sm leading-4 text-destructive outline-none select-none data-[highlighted]:bg-muted data-[disabled]:pointer-events-none data-[disabled]:opacity-50";
pub(super) const CHECKABLE_ITEM_CLASS: &str = "grid cursor-default grid-cols-[1rem_1fr] items-center gap-2 rounded-button px-2.5 py-1.5 text-sm leading-4 outline-none select-none data-[highlighted]:bg-muted data-[highlighted]:text-foreground data-[disabled]:pointer-events-none data-[disabled]:opacity-50";
pub(super) const SUBMENU_TRIGGER_CLASS: &str = "flex cursor-default items-center justify-between gap-4 rounded-button px-3 py-1.5 text-sm leading-4 outline-none select-none data-[popup-open]:bg-muted/60 data-[highlighted]:bg-muted data-[highlighted]:text-foreground data-[disabled]:pointer-events-none data-[disabled]:opacity-50";
pub(super) const GROUP_LABEL_CLASS: &str = "px-3 py-1.5 text-xs font-medium text-muted-foreground select-none";
pub(super) const CHECKABLE_GROUP_LABEL_CLASS: &str = "py-1.5 pr-3 pl-8 text-xs font-medium text-muted-foreground select-none";
pub(super) const SEPARATOR_CLASS: &str = "mx-1 my-1 h-px bg-border-card";
pub(super) const ARROW_CLASS: &str = "block h-1.5 w-3 overflow-clip data-[side=bottom]:top-[-6px] data-[side=left]:right-[-9px] data-[side=left]:rotate-90 data-[side=right]:left-[-9px] data-[side=right]:-rotate-90 data-[side=top]:bottom-[-6px] data-[side=top]:rotate-180 before:content-[''] before:absolute before:bottom-0 before:left-1/2 before:h-[calc(6px*sqrt(2))] before:w-[calc(6px*sqrt(2))] before:bg-background before:border before:border-border-card before:[transform:translate(-50%,50%)_rotate(45deg)]";
pub(super) const ANIMATED_POSITIONER_CLASS: &str = "z-50 h-[var(--positioner-height)] w-[var(--positioner-width)] max-w-[var(--available-width)] outline-none transition-[top,left,right,bottom,transform] duration-[0.35s] ease-[cubic-bezier(0.22,1,0.36,1)] data-[instant]:transition-none";
pub(super) const ANIMATED_POPUP_CLASS: &str = "relative h-[var(--popup-height,auto)] w-[var(--popup-width,auto)] min-w-[11rem] origin-[var(--transform-origin)] rounded-card-sm border border-border-card bg-background p-1 text-foreground shadow-popover outline-none transition-[width,height,opacity,scale] duration-[0.35s] ease-[cubic-bezier(0.22,1,0.36,1)] data-[starting-style]:scale-90 data-[starting-style]:opacity-0 data-[ending-style]:scale-90 data-[ending-style]:opacity-0 data-[instant]:transition-none";
pub(super) const ANIMATED_VIEWPORT_CLASS: &str = "relative h-full w-full overflow-clip p-0 [&_[data-current]]:w-[calc(var(--popup-width)-0.5rem-2px)] [&_[data-current]]:translate-x-0 [&_[data-current]]:opacity-100 [&_[data-current]]:transition-[translate,opacity] [&_[data-current]]:duration-[350ms,175ms] [&_[data-current]]:ease-[cubic-bezier(0.22,1,0.36,1)] data-[activation-direction~='left']:[&_[data-current][data-starting-style]]:-translate-x-1/2 data-[activation-direction~='left']:[&_[data-current][data-starting-style]]:opacity-0 data-[activation-direction~='right']:[&_[data-current][data-starting-style]]:translate-x-1/2 data-[activation-direction~='right']:[&_[data-current][data-starting-style]]:opacity-0 [&_[data-previous]]:w-[calc(var(--popup-width)-0.5rem-2px)] [&_[data-previous]]:translate-x-0 [&_[data-previous]]:opacity-100 [&_[data-previous]]:transition-[translate,opacity] [&_[data-previous]]:duration-[350ms,175ms] [&_[data-previous]]:ease-[cubic-bezier(0.22,1,0.36,1)] data-[activation-direction~='left']:[&_[data-previous][data-ending-style]]:translate-x-1/2 data-[activation-direction~='left']:[&_[data-previous][data-ending-style]]:opacity-0 data-[activation-direction~='right']:[&_[data-previous][data-ending-style]]:-translate-x-1/2 data-[activation-direction~='right']:[&_[data-previous][data-ending-style]]:opacity-0";

pub(super) fn format_opt_inspector(v: &str) -> String {
    if v.is_empty() {
        String::from("none")
    } else {
        v.to_string()
    }
}

/// Returns all 10 stable official Base UI `Menu` Storybooxus stories in `page.mdx` order.
pub fn stories() -> Vec<ErasedStory> {
    vec![
        menu_story(),
        menu_open_on_hover_story(),
        menu_checkbox_items_story(),
        menu_radio_items_story(),
        menu_group_labels_story(),
        menu_nested_story(),
        menu_detached_triggers_story(),
        menu_controlled_multiple_triggers_story(),
        menu_arrow_story(),
        menu_animating_story(),
    ]
}
