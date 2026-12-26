pub mod accessible_icon_story;
pub mod accordion_story;
pub mod alert_dialog_story;
pub mod aspect_ratio_story;
pub mod avatar_story;
pub mod button_story;
pub mod calendar_story;
pub mod carousel_story;
pub mod checkbox_story;
pub mod collapsible_story;
pub mod combobox_story;
pub mod command_story;
pub mod context_menu_story;
pub mod date_field_story;
pub mod date_picker_story;
pub mod date_range_field_story;
pub mod date_range_picker_story;
pub mod dialog_story;
pub mod drawer_story;
pub mod field_story;
pub mod label_story;
pub mod menu_story;
pub mod menubar_story;
pub mod meter_story;
pub mod navigation_menu_story;
pub mod otp_field_story;
pub mod pagination_story;
pub mod popover_story;
pub mod preview_card_story;
pub mod progress_story;
pub mod radio_group_story;
pub mod range_calendar_story;
pub mod rating_group_story;
pub mod resizable_story;
pub mod scroll_area_story;
pub mod select_story;
pub mod separator_story;
pub mod shared;
pub mod slider_story;
pub mod switch_story;
pub mod tabs_story;
pub mod time_field_story;
pub mod time_range_field_story;
pub mod toast_story;
pub mod toggle_group_story;
pub mod toggle_story;
pub mod toolbar_story;
pub mod tooltip_story;
pub mod visually_hidden_story;

use storybooxus::storycore::PresentationSpec;
use storybooxus::{ErasedStory, StoryCatalog};

/// Canonical 640x480 preview fallback stage dimensions for stories.
pub const PILOT_STAGE_WIDTH: u32 = 640;
pub const PILOT_STAGE_HEIGHT: u32 = 480;

/// Full-size centered stage shared by every Storybooxus story.
pub const STAGE_CLASS: &str = "flex h-full w-full items-center justify-center p-6";

/// Default presentation metadata (`ViewportPreset::Responsive`) for every story.
pub fn story_presentation() -> PresentationSpec {
    PresentationSpec::new()
}

/// Returns all standalone CSF stories in strict lexicographical `component_name` order,
/// with `"Default"` first per component.
pub fn all_stories() -> Vec<ErasedStory> {
    let mut stories = Vec::new();
    stories.extend(accessible_icon_story::stories());
    stories.extend(accordion_story::stories());
    stories.extend(alert_dialog_story::stories());
    stories.extend(aspect_ratio_story::stories());
    stories.extend(avatar_story::stories());
    stories.extend([
        button_story::button_story(),
        button_story::button_link_story(),
        button_story::button_icon_story(),
        button_story::button_async_story(),
    ]);
    stories.extend(calendar_story::stories());
    stories.extend(carousel_story::stories());
    stories.extend(checkbox_story::stories());
    stories.extend(collapsible_story::stories());
    stories.extend(combobox_story::stories());
    stories.extend(command_story::stories());
    stories.extend(context_menu_story::stories());
    stories.extend(date_field_story::stories());
    stories.extend(date_picker_story::stories());
    stories.extend(date_range_field_story::stories());
    stories.extend(date_range_picker_story::stories());
    stories.extend(dialog_story::stories());
    stories.extend([
        drawer_story::drawer_story(),
        drawer_story::drawer_detached_story(),
        drawer_story::drawer_indent_story(),
        drawer_story::drawer_nested_story(),
        drawer_story::drawer_non_modal_story(),
        drawer_story::drawer_snap_points_story(),
        drawer_story::drawer_swipe_area_story(),
        drawer_story::drawer_virtual_keyboard_story(),
    ]);
    stories.extend(field_story::stories());
    stories.extend(label_story::stories());
    stories.extend(menu_story::stories());
    stories.extend(menubar_story::stories());
    stories.extend(meter_story::stories());
    stories.extend(navigation_menu_story::stories());
    stories.extend(otp_field_story::stories());
    stories.extend(pagination_story::stories());
    stories.extend(popover_story::stories());
    stories.extend(preview_card_story::stories());
    stories.extend(progress_story::stories());
    stories.extend(radio_group_story::stories());
    stories.extend(range_calendar_story::stories());
    stories.extend(rating_group_story::stories());
    stories.extend(resizable_story::stories());
    stories.extend(scroll_area_story::stories());
    stories.extend([
        select_story::select_story(),
        select_story::select_grouped_story(),
        select_story::select_multiple_story(),
        select_story::select_object_values_story(),
    ]);
    stories.extend(separator_story::stories());
    stories.extend(slider_story::stories());
    stories.extend(switch_story::stories());
    stories.extend(tabs_story::stories());
    stories.extend(time_field_story::stories());
    stories.extend(time_range_field_story::stories());
    stories.extend(toast_story::stories());
    stories.extend(toggle_story::stories());
    stories.extend(toggle_group_story::stories());
    stories.extend(toolbar_story::stories());
    stories.extend(tooltip_story::stories());
    stories.extend(visually_hidden_story::stories());
    stories
}

/// Builds the full [`StoryCatalog`].
pub fn story_catalog() -> StoryCatalog {
    StoryCatalog::new().with_stories(all_stories())
}

/// Looks up a story by exact slug.
pub fn find_story(slug: &str) -> Option<ErasedStory> {
    story_catalog().find(slug).cloned()
}

/// Returns all stories matching `component_name` in catalog order (`"Default"` first,
/// then alphabetical by slug).
pub fn stories_for_component(component_name: &str) -> Vec<ErasedStory> {
    all_stories()
        .into_iter()
        .filter(|s| s.meta().component_name == component_name)
        .collect()
}
