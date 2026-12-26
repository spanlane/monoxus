mod core;
mod detached;

pub use core::{
    DialogFocusManagementStoryState, DialogInsideScrollStoryState, DialogModalChoice,
    DialogNestedStoryState, DialogOutsideScrollStoryState, DialogStoryState,
};
pub use detached::{
    DialogControlledMultipleTriggersStoryState, DialogDetachedTriggersStoryState,
    DialogOpenFromMenuStoryState, DialogUncontainedStoryState,
};

use storybooxus::ErasedStory;

pub fn stories() -> Vec<ErasedStory> {
    let mut stories = core::core_stories();
    stories.extend(detached::detached_stories());
    stories
}
