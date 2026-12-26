use dioxus::prelude::*;
use iconoxus::lucide::{Check, ChevronDown};
use monoxus::Menu;
use storybooxus::storycore::{StoryControls, StoryEntryMeta};
use storybooxus::{ErasedStory, TypedStory, story_rsx};

use super::{
    CHECKABLE_GROUP_LABEL_CLASS, CHECKABLE_ITEM_CLASS, ITEM_CLASS, POPUP_CLASS, POSITIONER_CLASS,
    SEPARATOR_CLASS, TRIGGER_CLASS, format_opt_inspector,
};
use crate::stories::shared::{AlignChoice, STORY_CATEGORY, SideChoice};
use crate::stories::{STAGE_CLASS, story_presentation};

// ---------------------------------------------------------------------------
// 1. menu (Default — Hero)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, StoryControls)]
pub struct MenuStoryState {
    #[story(control(label = "Modal", library_value = true, category = "Behavior"))]
    pub modal: bool,
    #[story(control(label = "Loop Focus", library_value = true, category = "Behavior"))]
    pub loop_focus: bool,
    #[story(control(
        label = "Highlight On Hover",
        library_value = true,
        category = "Behavior"
    ))]
    pub highlight_item_on_hover: bool,
    #[story(control(label = "Disabled", library_value = false, category = "State"))]
    pub disabled: bool,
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
    #[story(control(label = "Close On Click", library_value = true, category = "Behavior"))]
    pub close_on_click: bool,
    /// Live mirror of the uncontrolled Menu open state (State Inspector only).
    pub live_open: bool,
    /// Count of open transitions recorded on stage (State Inspector only).
    pub open_count: u32,
    /// Last activated item label (State Inspector only).
    pub last_action: String,
}

impl Default for MenuStoryState {
    fn default() -> Self {
        Self {
            modal: true,
            loop_focus: true,
            highlight_item_on_hover: true,
            disabled: false,
            side: SideChoice::Bottom,
            align: AlignChoice::Start,
            side_offset: 8.0,
            align_offset: 0.0,
            close_on_click: true,
            live_open: false,
            open_count: 0,
            last_action: String::new(),
        }
    }
}

pub fn menu_story() -> ErasedStory {
    TypedStory::from_view(
        StoryEntryMeta {
            slug: "menu",
            title: "Default",
            category: STORY_CATEGORY,
            description: "Dropdown song actions menu with keyboard navigation, roving focus, separators, and configurable positioning and dismissal controls.",
            component_name: "Menu",
            source_file: "ui/monoxus/site/src/stories/menu_story/core.rs",
            source_line: line!(),
            substories: &[],
        },
        MenuStoryState::default(),
        story_rsx! {
            state: |state: &MenuStoryState, ctx|
            imports: [
                "use iconoxus::lucide::ChevronDown;",
                "use monoxus::Menu;",
            ],
            stage_setup: {
                let ctx_open = ctx.clone();
                let ctx_lib = ctx.clone();
                let ctx_pl = ctx.clone();
                let ctx_next = ctx.clone();
                let ctx_last = ctx.clone();
                let ctx_fav = ctx.clone();
                let ctx_share = ctx.clone();
            },
            rsx: {
                #[story(unwrap)]
                div {
                    class: STAGE_CLASS,
                    Menu {
                        #[story(default = true)]
                        modal: state.modal,
                        #[story(default = true)]
                        loop_focus: state.loop_focus,
                        #[story(default = true)]
                        highlight_item_on_hover: state.highlight_item_on_hover,
                        #[story(default = false)]
                        disabled: state.disabled,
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
                        Menu::Trigger {
                            class: TRIGGER_CLASS,
                            "Song"
                            ChevronDown { class: "size-4", "aria-hidden": "true" }
                        }
                        Menu::Portal {
                            Menu::Backdrop {}
                            Menu::Positioner {
                                #[story(
                                    default_if = state.side == SideChoice::Bottom,
                                    code = state.side.rsx_expr("Menu::Side")
                                )]
                                side: state.side.to_placement_side(),
                                #[story(
                                    default_if = state.align == AlignChoice::Center,
                                    code = state.align.rsx_expr("Menu::Align")
                                )]
                                align: state.align.to_placement_align(),
                                #[story(default = 0.0_f32)]
                                side_offset: state.side_offset,
                                #[story(default = 0.0_f32)]
                                align_offset: state.align_offset,
                                class: POSITIONER_CLASS,
                                Menu::Popup {
                                    class: POPUP_CLASS,
                                    Menu::Item {
                                        #[story(default = true)]
                                        close_on_click: state.close_on_click,
                                        #[story(stage)]
                                        on_select: move |_| {
                                            ctx_lib.update_state(|s, log| {
                                                let before = format_opt_inspector(&s.last_action);
                                                s.last_action = String::from("Add to Library");
                                                log.record_transition(0, "select", before, s.last_action.clone(), None);
                                            });
                                        },
                                        class: ITEM_CLASS,
                                        "Add to Library"
                                    }
                                    Menu::Item {
                                        #[story(default = true)]
                                        close_on_click: state.close_on_click,
                                        #[story(stage)]
                                        on_select: move |_| {
                                            ctx_pl.update_state(|s, log| {
                                                let before = format_opt_inspector(&s.last_action);
                                                s.last_action = String::from("Add to Playlist");
                                                log.record_transition(0, "select", before, s.last_action.clone(), None);
                                            });
                                        },
                                        class: ITEM_CLASS,
                                        "Add to Playlist"
                                    }
                                    Menu::Separator { class: SEPARATOR_CLASS }
                                    Menu::Item {
                                        #[story(default = true)]
                                        close_on_click: state.close_on_click,
                                        #[story(stage)]
                                        on_select: move |_| {
                                            ctx_next.update_state(|s, log| {
                                                let before = format_opt_inspector(&s.last_action);
                                                s.last_action = String::from("Play Next");
                                                log.record_transition(0, "select", before, s.last_action.clone(), None);
                                            });
                                        },
                                        class: ITEM_CLASS,
                                        "Play Next"
                                    }
                                    Menu::Item {
                                        #[story(default = true)]
                                        close_on_click: state.close_on_click,
                                        #[story(stage)]
                                        on_select: move |_| {
                                            ctx_last.update_state(|s, log| {
                                                let before = format_opt_inspector(&s.last_action);
                                                s.last_action = String::from("Play Last");
                                                log.record_transition(0, "select", before, s.last_action.clone(), None);
                                            });
                                        },
                                        class: ITEM_CLASS,
                                        "Play Last"
                                    }
                                    Menu::Separator { class: SEPARATOR_CLASS }
                                    Menu::Item {
                                        #[story(default = true)]
                                        close_on_click: state.close_on_click,
                                        #[story(stage)]
                                        on_select: move |_| {
                                            ctx_fav.update_state(|s, log| {
                                                let before = format_opt_inspector(&s.last_action);
                                                s.last_action = String::from("Favorite");
                                                log.record_transition(0, "select", before, s.last_action.clone(), None);
                                            });
                                        },
                                        class: ITEM_CLASS,
                                        "Favorite"
                                    }
                                    Menu::Item {
                                        #[story(default = true)]
                                        close_on_click: state.close_on_click,
                                        #[story(stage)]
                                        on_select: move |_| {
                                            ctx_share.update_state(|s, log| {
                                                let before = format_opt_inspector(&s.last_action);
                                                s.last_action = String::from("Share");
                                                log.record_transition(0, "select", before, s.last_action.clone(), None);
                                            });
                                        },
                                        class: ITEM_CLASS,
                                        "Share"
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
        s.last_action = String::new();
    })
    .with_state_inspector(|s| {
        vec![
            (String::from("open"), s.live_open.to_string()),
            (String::from("open_count"), s.open_count.to_string()),
            (String::from("last_action"), format_opt_inspector(&s.last_action)),
        ]
    })
    .erase()
}

// ---------------------------------------------------------------------------
// 2. menu-open-on-hover (Open on hover)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, StoryControls)]
pub struct MenuOpenOnHoverStoryState {
    #[story(control(
        label = "Delay (ms)",
        min = 0.0,
        max = 1000.0,
        step = 50.0,
        library_value = 100_u64,
        category = "Behavior"
    ))]
    pub delay: u64,
    #[story(control(
        label = "Close Delay (ms)",
        min = 0.0,
        max = 1000.0,
        step = 50.0,
        library_value = 0_u64,
        category = "Behavior"
    ))]
    pub close_delay: u64,
    /// Live mirror of the Menu open state (State Inspector only).
    pub live_open: bool,
}

impl Default for MenuOpenOnHoverStoryState {
    fn default() -> Self {
        Self {
            delay: 100,
            close_delay: 0,
            live_open: false,
        }
    }
}

pub fn menu_open_on_hover_story() -> ErasedStory {
    TypedStory::from_view(
        StoryEntryMeta {
            slug: "menu-open-on-hover",
            title: "Open on hover",
            category: STORY_CATEGORY,
            description: "Hover-activated non-modal menu configured with `Menu::Trigger { open_on_hover: true }` and adjustable open/close delays.",
            component_name: "Menu",
            source_file: "ui/monoxus/site/src/stories/menu_story/core.rs",
            source_line: line!(),
            substories: &[],
        },
        MenuOpenOnHoverStoryState::default(),
        story_rsx! {
            state: |state: &MenuOpenOnHoverStoryState, ctx|
            imports: [
                "use iconoxus::lucide::ChevronDown;",
                "use monoxus::Menu;",
            ],
            stage_setup: {
                let ctx_open = ctx.clone();
            },
            rsx: {
                #[story(unwrap)]
                div {
                    class: STAGE_CLASS,
                    Menu {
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
                        Menu::Trigger {
                            open_on_hover: true,
                            #[story(default = 100)]
                            delay: state.delay,
                            #[story(default = 0)]
                            close_delay: state.close_delay,
                            class: TRIGGER_CLASS,
                            "Add to playlist"
                            ChevronDown { class: "size-4", "aria-hidden": "true" }
                        }
                        Menu::Portal {
                            Menu::Positioner {
                                side_offset: 8.0,
                                align: Menu::Align::Start,
                                class: POSITIONER_CLASS,
                                Menu::Popup {
                                    class: POPUP_CLASS,
                                    Menu::Item { class: ITEM_CLASS, "Get Up!" }
                                    Menu::Item { class: ITEM_CLASS, "Inside Out" }
                                    Menu::Item { class: ITEM_CLASS, "Night Beats" }
                                    Menu::Separator { class: SEPARATOR_CLASS }
                                    Menu::Item { class: ITEM_CLASS, "New playlist…" }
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
    })
    .with_state_inspector(|s| vec![(String::from("open"), s.live_open.to_string())])
    .erase()
}

// ---------------------------------------------------------------------------
// 3. menu-checkbox-items (Checkbox items)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, StoryControls)]
pub struct MenuCheckboxItemsStoryState {
    #[story(control(label = "Close On Click", library_value = false, category = "Behavior"))]
    pub close_on_click: bool,
    /// Live mirror of Minimap checked state (State Inspector only).
    pub show_minimap: bool,
    /// Live mirror of Search checked state (State Inspector only).
    pub show_search: bool,
    /// Live mirror of Sidebar checked state (State Inspector only).
    pub show_sidebar: bool,
}

impl Default for MenuCheckboxItemsStoryState {
    fn default() -> Self {
        Self {
            close_on_click: false,
            show_minimap: true,
            show_search: true,
            show_sidebar: false,
        }
    }
}

pub fn menu_checkbox_items_story() -> ErasedStory {
    TypedStory::from_view(
        StoryEntryMeta {
            slug: "menu-checkbox-items",
            title: "Checkbox items",
            category: STORY_CATEGORY,
            description: "Toggleable `Menu::CheckboxItem` options with `Menu::CheckboxItemIndicator` that stay open on click by default.",
            component_name: "Menu",
            source_file: "ui/monoxus/site/src/stories/menu_story/core.rs",
            source_line: line!(),
            substories: &[],
        },
        MenuCheckboxItemsStoryState::default(),
        story_rsx! {
            state: |state: &MenuCheckboxItemsStoryState, ctx|
            imports: [
                "use iconoxus::lucide::{Check, ChevronDown};",
                "use monoxus::Menu;",
            ],
            preamble: {
                let mut show_minimap = use_signal(|| Menu::CheckedState::Checked);
                let mut show_search = use_signal(|| Menu::CheckedState::Checked);
                let mut show_sidebar = use_signal(|| Menu::CheckedState::Unchecked);
            },
            stage_setup: {
                let ctx_minimap = ctx.clone();
                let ctx_search = ctx.clone();
                let ctx_sidebar = ctx.clone();
            },
            rsx: {
                #[story(unwrap)]
                div {
                    class: STAGE_CLASS,
                    Menu {
                        Menu::Trigger {
                            class: TRIGGER_CLASS,
                            "Workspace"
                            ChevronDown { class: "size-4", "aria-hidden": "true" }
                        }
                        Menu::Portal {
                            Menu::Positioner {
                                side_offset: 8.0,
                                align: Menu::Align::Start,
                                class: POSITIONER_CLASS,
                                Menu::Popup {
                                    class: POPUP_CLASS,
                                    Menu::CheckboxItem {
                                        checked: show_minimap(),
                                        #[story(default = false)]
                                        close_on_click: state.close_on_click,
                                        #[story(code = "move |next| show_minimap.set(next)")]
                                        on_checked_change: move |next: Menu::CheckedState| {
                                            show_minimap.set(next);
                                            let is_checked = next == Menu::CheckedState::Checked;
                                            ctx_minimap.update_state(|s, log| {
                                                let before = s.show_minimap.to_string();
                                                s.show_minimap = is_checked;
                                                log.record_transition(0, "minimap", before, is_checked.to_string(), None);
                                            });
                                        },
                                        class: CHECKABLE_ITEM_CLASS,
                                        Menu::CheckboxItemIndicator {
                                            class: "col-start-1 inline-flex items-center justify-center",
                                            Check { class: "size-4", "aria-hidden": "true" }
                                        }
                                        span { class: "col-start-2", "Minimap" }
                                    }
                                    Menu::CheckboxItem {
                                        checked: show_search(),
                                        #[story(default = false)]
                                        close_on_click: state.close_on_click,
                                        #[story(code = "move |next| show_search.set(next)")]
                                        on_checked_change: move |next: Menu::CheckedState| {
                                            show_search.set(next);
                                            let is_checked = next == Menu::CheckedState::Checked;
                                            ctx_search.update_state(|s, log| {
                                                let before = s.show_search.to_string();
                                                s.show_search = is_checked;
                                                log.record_transition(0, "search", before, is_checked.to_string(), None);
                                            });
                                        },
                                        class: CHECKABLE_ITEM_CLASS,
                                        Menu::CheckboxItemIndicator {
                                            class: "col-start-1 inline-flex items-center justify-center",
                                            Check { class: "size-4", "aria-hidden": "true" }
                                        }
                                        span { class: "col-start-2", "Search" }
                                    }
                                    Menu::CheckboxItem {
                                        checked: show_sidebar(),
                                        #[story(default = false)]
                                        close_on_click: state.close_on_click,
                                        #[story(code = "move |next| show_sidebar.set(next)")]
                                        on_checked_change: move |next: Menu::CheckedState| {
                                            show_sidebar.set(next);
                                            let is_checked = next == Menu::CheckedState::Checked;
                                            ctx_sidebar.update_state(|s, log| {
                                                let before = s.show_sidebar.to_string();
                                                s.show_sidebar = is_checked;
                                                log.record_transition(0, "sidebar", before, is_checked.to_string(), None);
                                            });
                                        },
                                        class: CHECKABLE_ITEM_CLASS,
                                        Menu::CheckboxItemIndicator {
                                            class: "col-start-1 inline-flex items-center justify-center",
                                            Check { class: "size-4", "aria-hidden": "true" }
                                        }
                                        span { class: "col-start-2", "Sidebar" }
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
        s.show_minimap = true;
        s.show_search = true;
        s.show_sidebar = false;
    })
    .with_state_inspector(|s| {
        vec![
            (String::from("minimap"), s.show_minimap.to_string()),
            (String::from("search"), s.show_search.to_string()),
            (String::from("sidebar"), s.show_sidebar.to_string()),
        ]
    })
    .erase()
}

// ---------------------------------------------------------------------------
// 4. menu-radio-items (Radio items)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, StoryControls)]
pub struct MenuRadioItemsStoryState {
    #[story(control(label = "Group Disabled", library_value = false, category = "State"))]
    pub disabled: bool,
    /// Live mirror of selected sort value (State Inspector only).
    pub live_value: String,
}

impl Default for MenuRadioItemsStoryState {
    fn default() -> Self {
        Self {
            disabled: false,
            live_value: String::from("date"),
        }
    }
}

pub fn menu_radio_items_story() -> ErasedStory {
    TypedStory::from_view(
        StoryEntryMeta {
            slug: "menu-radio-items",
            title: "Radio items",
            category: STORY_CATEGORY,
            description: "Exclusive single-choice `Menu::RadioGroup` and `Menu::RadioItem` options with `Menu::RadioItemIndicator` and group-wide disabled control.",
            component_name: "Menu",
            source_file: "ui/monoxus/site/src/stories/menu_story/core.rs",
            source_line: line!(),
            substories: &[],
        },
        MenuRadioItemsStoryState::default(),
        story_rsx! {
            state: |state: &MenuRadioItemsStoryState, ctx|
            imports: [
                "use iconoxus::lucide::{Check, ChevronDown};",
                "use monoxus::Menu;",
            ],
            preamble: {
                let mut sort_by = use_signal(|| String::from("date"));
            },
            stage_setup: {
                let ctx_sort = ctx.clone();
            },
            rsx: {
                #[story(unwrap)]
                div {
                    class: STAGE_CLASS,
                    Menu {
                        Menu::Trigger {
                            class: TRIGGER_CLASS,
                            "Sort"
                            ChevronDown { class: "size-4", "aria-hidden": "true" }
                        }
                        Menu::Portal {
                            Menu::Positioner {
                                side_offset: 8.0,
                                align: Menu::Align::Start,
                                class: POSITIONER_CLASS,
                                Menu::Popup {
                                    class: POPUP_CLASS,
                                    Menu::RadioGroup {
                                        value: sort_by(),
                                        #[story(default = false)]
                                        disabled: state.disabled,
                                        #[story(code = "move |next: String| sort_by.set(next)")]
                                        on_value_change: move |next: String| {
                                            sort_by.set(next.clone());
                                            ctx_sort.update_state(|s, log| {
                                                let before = s.live_value.clone();
                                                s.live_value = next.clone();
                                                log.record_transition(0, "sort", before, next, None);
                                            });
                                        },
                                        Menu::RadioItem {
                                            value: "date",
                                            class: CHECKABLE_ITEM_CLASS,
                                            Menu::RadioItemIndicator {
                                                class: "col-start-1 inline-flex items-center justify-center",
                                                Check { class: "size-4", "aria-hidden": "true" }
                                            }
                                            span { class: "col-start-2", "Date" }
                                        }
                                        Menu::RadioItem {
                                            value: "name",
                                            class: CHECKABLE_ITEM_CLASS,
                                            Menu::RadioItemIndicator {
                                                class: "col-start-1 inline-flex items-center justify-center",
                                                Check { class: "size-4", "aria-hidden": "true" }
                                            }
                                            span { class: "col-start-2", "Name" }
                                        }
                                        Menu::RadioItem {
                                            value: "type",
                                            class: CHECKABLE_ITEM_CLASS,
                                            Menu::RadioItemIndicator {
                                                class: "col-start-1 inline-flex items-center justify-center",
                                                Check { class: "size-4", "aria-hidden": "true" }
                                            }
                                            span { class: "col-start-2", "Type" }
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
        s.live_value = String::from("date");
    })
    .with_state_inspector(|s| vec![(String::from("sort"), s.live_value.clone())])
    .erase()
}

// ---------------------------------------------------------------------------
// 5. menu-group-labels (Group labels)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, StoryControls)]
pub struct MenuGroupLabelsStoryState {
    /// Live mirror of selected sort value (State Inspector only).
    pub sort_value: String,
    /// Live mirror of Minimap checked state (State Inspector only).
    pub show_minimap: bool,
    /// Live mirror of Search checked state (State Inspector only).
    pub show_search: bool,
    /// Live mirror of Sidebar checked state (State Inspector only).
    pub show_sidebar: bool,
}

impl Default for MenuGroupLabelsStoryState {
    fn default() -> Self {
        Self {
            sort_value: String::from("date"),
            show_minimap: true,
            show_search: true,
            show_sidebar: false,
        }
    }
}

pub fn menu_group_labels_story() -> ErasedStory {
    TypedStory::from_view(
        StoryEntryMeta {
            slug: "menu-group-labels",
            title: "Group labels",
            category: STORY_CATEGORY,
            description: "Grouped radio and checkbox menu sections labeled with `Menu::GroupLabel` (`aria-labelledby`) and `Menu::Separator`.",
            component_name: "Menu",
            source_file: "ui/monoxus/site/src/stories/menu_story/core.rs",
            source_line: line!(),
            substories: &[],
        },
        MenuGroupLabelsStoryState::default(),
        story_rsx! {
            state: |_state: &MenuGroupLabelsStoryState, ctx|
            imports: [
                "use iconoxus::lucide::{Check, ChevronDown};",
                "use monoxus::Menu;",
            ],
            preamble: {
                let mut sort_by = use_signal(|| String::from("date"));
                let mut show_minimap = use_signal(|| Menu::CheckedState::Checked);
                let mut show_search = use_signal(|| Menu::CheckedState::Checked);
                let mut show_sidebar = use_signal(|| Menu::CheckedState::Unchecked);
            },
            stage_setup: {
                let ctx_sort = ctx.clone();
                let ctx_minimap = ctx.clone();
                let ctx_search = ctx.clone();
                let ctx_sidebar = ctx.clone();
            },
            rsx: {
                #[story(unwrap)]
                div {
                    class: STAGE_CLASS,
                    Menu {
                        Menu::Trigger {
                            class: TRIGGER_CLASS,
                            "View"
                            ChevronDown { class: "size-4", "aria-hidden": "true" }
                        }
                        Menu::Portal {
                            Menu::Positioner {
                                side_offset: 8.0,
                                align: Menu::Align::Start,
                                class: POSITIONER_CLASS,
                                Menu::Popup {
                                    class: POPUP_CLASS,
                                    Menu::RadioGroup {
                                        value: sort_by(),
                                        #[story(code = "move |next: String| sort_by.set(next)")]
                                        on_value_change: move |next: String| {
                                            sort_by.set(next.clone());
                                            ctx_sort.update_state(|s, log| {
                                                let before = s.sort_value.clone();
                                                s.sort_value = next.clone();
                                                log.record_transition(0, "sort", before, next, None);
                                            });
                                        },
                                        Menu::GroupLabel { class: CHECKABLE_GROUP_LABEL_CLASS, "Sort" }
                                        Menu::RadioItem {
                                            value: "date",
                                            class: CHECKABLE_ITEM_CLASS,
                                            Menu::RadioItemIndicator {
                                                class: "col-start-1 inline-flex items-center justify-center",
                                                Check { class: "size-4", "aria-hidden": "true" }
                                            }
                                            span { class: "col-start-2", "Date" }
                                        }
                                        Menu::RadioItem {
                                            value: "name",
                                            class: CHECKABLE_ITEM_CLASS,
                                            Menu::RadioItemIndicator {
                                                class: "col-start-1 inline-flex items-center justify-center",
                                                Check { class: "size-4", "aria-hidden": "true" }
                                            }
                                            span { class: "col-start-2", "Name" }
                                        }
                                        Menu::RadioItem {
                                            value: "type",
                                            class: CHECKABLE_ITEM_CLASS,
                                            Menu::RadioItemIndicator {
                                                class: "col-start-1 inline-flex items-center justify-center",
                                                Check { class: "size-4", "aria-hidden": "true" }
                                            }
                                            span { class: "col-start-2", "Type" }
                                        }
                                    }
                                    Menu::Separator { class: SEPARATOR_CLASS }
                                    Menu::Group {
                                        Menu::GroupLabel { class: CHECKABLE_GROUP_LABEL_CLASS, "Workspace" }
                                        Menu::CheckboxItem {
                                            checked: show_minimap(),
                                            #[story(code = "move |next| show_minimap.set(next)")]
                                            on_checked_change: move |next: Menu::CheckedState| {
                                                show_minimap.set(next);
                                                let is_checked = next == Menu::CheckedState::Checked;
                                                ctx_minimap.update_state(|s, log| {
                                                    let before = s.show_minimap.to_string();
                                                    s.show_minimap = is_checked;
                                                    log.record_transition(0, "minimap", before, is_checked.to_string(), None);
                                                });
                                            },
                                            class: CHECKABLE_ITEM_CLASS,
                                            Menu::CheckboxItemIndicator {
                                                class: "col-start-1 inline-flex items-center justify-center",
                                                Check { class: "size-4", "aria-hidden": "true" }
                                            }
                                            span { class: "col-start-2", "Minimap" }
                                        }
                                        Menu::CheckboxItem {
                                            checked: show_search(),
                                            #[story(code = "move |next| show_search.set(next)")]
                                            on_checked_change: move |next: Menu::CheckedState| {
                                                show_search.set(next);
                                                let is_checked = next == Menu::CheckedState::Checked;
                                                ctx_search.update_state(|s, log| {
                                                    let before = s.show_search.to_string();
                                                    s.show_search = is_checked;
                                                    log.record_transition(0, "search", before, is_checked.to_string(), None);
                                                });
                                            },
                                            class: CHECKABLE_ITEM_CLASS,
                                            Menu::CheckboxItemIndicator {
                                                class: "col-start-1 inline-flex items-center justify-center",
                                                Check { class: "size-4", "aria-hidden": "true" }
                                            }
                                            span { class: "col-start-2", "Search" }
                                        }
                                        Menu::CheckboxItem {
                                            checked: show_sidebar(),
                                            #[story(code = "move |next| show_sidebar.set(next)")]
                                            on_checked_change: move |next: Menu::CheckedState| {
                                                show_sidebar.set(next);
                                                let is_checked = next == Menu::CheckedState::Checked;
                                                ctx_sidebar.update_state(|s, log| {
                                                    let before = s.show_sidebar.to_string();
                                                    s.show_sidebar = is_checked;
                                                    log.record_transition(0, "sidebar", before, is_checked.to_string(), None);
                                                });
                                            },
                                            class: CHECKABLE_ITEM_CLASS,
                                            Menu::CheckboxItemIndicator {
                                                class: "col-start-1 inline-flex items-center justify-center",
                                                Check { class: "size-4", "aria-hidden": "true" }
                                            }
                                            span { class: "col-start-2", "Sidebar" }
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
        s.sort_value = String::from("date");
        s.show_minimap = true;
        s.show_search = true;
        s.show_sidebar = false;
    })
    .with_state_inspector(|s| {
        vec![
            (String::from("sort"), s.sort_value.clone()),
            (String::from("minimap"), s.show_minimap.to_string()),
            (String::from("search"), s.show_search.to_string()),
            (String::from("sidebar"), s.show_sidebar.to_string()),
        ]
    })
    .erase()
}
