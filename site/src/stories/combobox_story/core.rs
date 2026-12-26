use dioxus::prelude::*;
use iconoxus::lucide::{Check, ChevronDown, X};
use monoxus::Combobox;
use storybooxus::storycore::{StoryControls, StoryEntryMeta};
use storybooxus::{ErasedStory, TypedStory, story_rsx};

use super::{
    ACTION_BUTTONS_CLASS, CHIP_CLASS, CHIP_REMOVE_CLASS, CHIPS_CLASS, CHIPS_INPUT_CLASS,
    CHIPS_INPUT_GROUP_CLASS, ComboboxAutoHighlightChoice, ComboboxFilterModeChoice, EMPTY_CLASS,
    FIELD_WRAPPER_CLASS, GROUP_CLASS, GROUP_LABEL_CLASS, ICON_BUTTON_CLASS, INPUT_CLASS,
    INPUT_GROUP_CLASS, ITEM_CLASS, LIST_CLASS, POPUP_CLASS, POSITIONER_CLASS, find_language_label,
    format_opt_inspector, format_vec_inspector,
};
use crate::stories::shared::{AlignChoice, DismissBehaviorChoice, STORY_CATEGORY, SideChoice};
use crate::stories::{STAGE_CLASS, story_presentation};

// ---------------------------------------------------------------------------
// 1. combobox (Default — Hero)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, StoryControls)]
pub struct ComboboxStoryState {
    #[story(control(label = "Disabled", library_value = false, category = "State"))]
    pub disabled: bool,
    #[story(control(label = "Read Only", library_value = false, category = "State"))]
    pub read_only: bool,
    #[story(control(label = "Loop Focus", library_value = true, category = "Behavior"))]
    pub loop_focus: bool,
    #[story(control(label = "Allow Deselect", library_value = false, category = "Behavior"))]
    pub allow_deselect: bool,
    #[story(control(
        label = "Highlight On Hover",
        library_value = true,
        category = "Behavior"
    ))]
    pub highlight_item_on_hover: bool,
    #[story(control(
        label = "Open On Input Click",
        library_value = true,
        category = "Behavior"
    ))]
    pub open_on_input_click: bool,
    #[story(control(
        label = "Filter Mode",
        library_value = ComboboxFilterModeChoice::Contains,
        category = "Behavior"
    ))]
    pub filter_mode: ComboboxFilterModeChoice,
    #[story(control(
        label = "Auto Highlight",
        library_value = ComboboxAutoHighlightChoice::Off,
        category = "Behavior"
    ))]
    pub auto_highlight: ComboboxAutoHighlightChoice,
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
        label = "Escape Behavior",
        library_value = DismissBehaviorChoice::Close,
        category = "Dismissal"
    ))]
    pub escape_key_down_behavior: DismissBehaviorChoice,
    #[story(control(
        label = "Interact Outside",
        library_value = DismissBehaviorChoice::Close,
        category = "Dismissal"
    ))]
    pub interact_outside_behavior: DismissBehaviorChoice,
    /// Live mirror of the uncontrolled Combobox open state (State Inspector only).
    pub live_open: bool,
    /// Live mirror of the uncontrolled selected fruit value (State Inspector only).
    pub live_value: String,
    /// Live mirror of the uncontrolled input text (State Inspector only).
    pub live_input_value: String,
    /// Count of open transitions recorded on stage (State Inspector only).
    pub open_count: u32,
}

impl Default for ComboboxStoryState {
    fn default() -> Self {
        Self {
            disabled: false,
            read_only: false,
            loop_focus: true,
            allow_deselect: false,
            highlight_item_on_hover: true,
            open_on_input_click: true,
            filter_mode: ComboboxFilterModeChoice::Contains,
            auto_highlight: ComboboxAutoHighlightChoice::Off,
            side: SideChoice::Bottom,
            align: AlignChoice::Center,
            side_offset: 4.0,
            align_offset: 0.0,
            escape_key_down_behavior: DismissBehaviorChoice::Close,
            interact_outside_behavior: DismissBehaviorChoice::Close,
            live_open: false,
            live_value: String::new(),
            live_input_value: String::new(),
            open_count: 0,
        }
    }
}

pub fn combobox_story() -> ErasedStory {
    TypedStory::from_view(
        StoryEntryMeta {
            slug: "combobox",
            title: "Default",
            category: STORY_CATEGORY,
            description: "Filterable fruit combobox with input group, clear button, floating positioner/popup, empty state, and configurable behavior controls.",
            component_name: "Combobox",
            source_file: "ui/monoxus/site/src/stories/combobox_story/core.rs",
            source_line: line!(),
            substories: &[],
        },
        ComboboxStoryState::default(),
        story_rsx! {
            state: |state: &ComboboxStoryState, ctx|
            imports: [
                "use iconoxus::lucide::{Check, ChevronDown, X};",
                "use monoxus::Combobox;",
            ],
            preamble: {
                const FRUITS: [(&str, &str); 25] = [
                    ("apple", "Apple"),
                    ("banana", "Banana"),
                    ("orange", "Orange"),
                    ("pineapple", "Pineapple"),
                    ("grape", "Grape"),
                    ("mango", "Mango"),
                    ("strawberry", "Strawberry"),
                    ("blueberry", "Blueberry"),
                    ("raspberry", "Raspberry"),
                    ("blackberry", "Blackberry"),
                    ("cherry", "Cherry"),
                    ("peach", "Peach"),
                    ("pear", "Pear"),
                    ("plum", "Plum"),
                    ("kiwi", "Kiwi"),
                    ("watermelon", "Watermelon"),
                    ("cantaloupe", "Cantaloupe"),
                    ("honeydew", "Honeydew"),
                    ("papaya", "Papaya"),
                    ("guava", "Guava"),
                    ("lychee", "Lychee"),
                    ("pomegranate", "Pomegranate"),
                    ("apricot", "Apricot"),
                    ("grapefruit", "Grapefruit"),
                    ("passionfruit", "Passionfruit"),
                ];
            },
            stage_setup: {
                let ctx_open = ctx.clone();
                let ctx_val = ctx.clone();
                let ctx_input = ctx.clone();
            },
            rsx: {
                #[story(unwrap)]
                div {
                    class: STAGE_CLASS,
                    Combobox {
                        #[story(default = false)]
                        disabled: state.disabled,
                        #[story(default = false)]
                        read_only: state.read_only,
                        #[story(default = true)]
                        loop_focus: state.loop_focus,
                        #[story(default = false)]
                        allow_deselect: state.allow_deselect,
                        #[story(default = true)]
                        highlight_item_on_hover: state.highlight_item_on_hover,
                        #[story(default = true)]
                        open_on_input_click: state.open_on_input_click,
                        #[story(
                            default_if = state.filter_mode == ComboboxFilterModeChoice::Contains,
                            code = state.filter_mode.rsx_expr()
                        )]
                        filter_mode: state.filter_mode.to_filter_mode(),
                        #[story(
                            default_if = state.auto_highlight == ComboboxAutoHighlightChoice::Off,
                            code = state.auto_highlight.rsx_expr()
                        )]
                        auto_highlight: state.auto_highlight.to_auto_highlight(),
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
                        #[story(stage)]
                        on_value_change: move |next_val: Option<String>| {
                            ctx_val.update_state(|s, log| {
                                let before = format_opt_inspector(&s.live_value);
                                s.live_value = next_val.unwrap_or_default();
                                log.record_transition(
                                    0,
                                    "value_change",
                                    before,
                                    format_opt_inspector(&s.live_value),
                                    None,
                                );
                            });
                        },
                        #[story(stage)]
                        on_input_value_change: move |next_input: String| {
                            ctx_input.update_state(|s, _log| {
                                s.live_input_value = next_input;
                            });
                        },
                        div {
                            class: FIELD_WRAPPER_CLASS,
                            label {
                                r#for: "combobox-hero-input",
                                "Choose a fruit"
                            }
                            Combobox::InputGroup {
                                class: INPUT_GROUP_CLASS,
                                Combobox::Input {
                                    id: "combobox-hero-input",
                                    placeholder: "e.g. Apple",
                                    class: INPUT_CLASS,
                                }
                                div {
                                    class: ACTION_BUTTONS_CLASS,
                                    Combobox::Clear {
                                        class: ICON_BUTTON_CLASS,
                                        "aria-label": "Clear selection",
                                        X { class: "size-3.5", "aria-hidden": "true" }
                                    }
                                    Combobox::Trigger {
                                        class: ICON_BUTTON_CLASS,
                                        "aria-label": "Open popup",
                                        ChevronDown { class: "size-4", "aria-hidden": "true" }
                                    }
                                }
                            }
                        }
                        Combobox::Portal {
                            Combobox::Positioner {
                                #[story(
                                    default_if = state.side == SideChoice::Bottom,
                                    code = state.side.rsx_expr("Combobox::Side")
                                )]
                                side: state.side.to_placement_side(),
                                #[story(
                                    default_if = state.align == AlignChoice::Center,
                                    code = state.align.rsx_expr("Combobox::Align")
                                )]
                                align: state.align.to_placement_align(),
                                #[story(default = 0.0_f32)]
                                side_offset: state.side_offset,
                                #[story(default = 0.0_f32)]
                                align_offset: state.align_offset,
                                class: POSITIONER_CLASS,
                                Combobox::Popup {
                                    #[story(
                                        default_if = state.escape_key_down_behavior == DismissBehaviorChoice::Close,
                                        code = state.escape_key_down_behavior.rsx_expr("Combobox::DismissBehavior")
                                    )]
                                    escape_key_down_behavior:
                                        state.escape_key_down_behavior.to_dismiss_behavior(),
                                    #[story(
                                        default_if = state.interact_outside_behavior == DismissBehaviorChoice::Close,
                                        code = state.interact_outside_behavior.rsx_expr("Combobox::DismissBehavior")
                                    )]
                                    interact_outside_behavior:
                                        state.interact_outside_behavior.to_dismiss_behavior(),
                                    class: POPUP_CLASS,
                                    Combobox::Empty {
                                        div {
                                            class: EMPTY_CLASS,
                                            "No fruits found."
                                        }
                                    }
                                    Combobox::List {
                                        class: LIST_CLASS,
                                        for (value, label) in FRUITS {
                                            Combobox::Item {
                                                key: "{value}",
                                                value: value,
                                                label: label,
                                                class: ITEM_CLASS,
                                                Combobox::ItemIndicator {
                                                    class: "col-start-1 flex items-center justify-center",
                                                    Check { class: "size-3.5", "aria-hidden": "true" }
                                                }
                                                span {
                                                    class: "col-start-2",
                                                    "{label}"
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
    .with_state_inspector(|state| {
        vec![
            (String::from("open"), state.live_open.to_string()),
            (String::from("value"), format_opt_inspector(&state.live_value)),
            (
                String::from("input_value"),
                format_opt_inspector(&state.live_input_value),
            ),
            (String::from("open_count"), state.open_count.to_string()),
        ]
    })
    .with_runtime_reset(|state| {
        state.live_open = false;
        state.live_value.clear();
        state.live_input_value.clear();
        state.open_count = 0;
    })
    .erase()
}

// ---------------------------------------------------------------------------
// 4. combobox-create-items (Value selection with IDs)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, StoryControls)]
pub struct ComboboxCreateItemsStoryState {
    pub live_open: bool,
    pub live_value: String,
    pub live_input_value: String,
}

impl Default for ComboboxCreateItemsStoryState {
    fn default() -> Self {
        Self {
            live_open: false,
            live_value: String::from("banana"),
            live_input_value: String::from("Banana"),
        }
    }
}

pub fn combobox_create_items_story() -> ErasedStory {
    TypedStory::from_view(
        StoryEntryMeta {
            slug: "combobox-create-items",
            title: "Value selection with IDs",
            category: STORY_CATEGORY,
            description: "Uses Combobox::create_items to map stable IDs and display labels with an initial default value and clear button.",
            component_name: "Combobox",
            source_file: "ui/monoxus/site/src/stories/combobox_story/core.rs",
            source_line: line!(),
            substories: &[],
        },
        ComboboxCreateItemsStoryState::default(),
        story_rsx! {
            state: |_state: &ComboboxCreateItemsStoryState, ctx|
            imports: [
                "use iconoxus::lucide::{Check, ChevronDown, X};",
                "use monoxus::Combobox;",
            ],
            preamble: {
                const FRUITS: [(&str, &str); 16] = [
                    ("apple", "Apple"),
                    ("banana", "Banana"),
                    ("orange", "Orange"),
                    ("pineapple", "Pineapple"),
                    ("grape", "Grape"),
                    ("mango", "Mango"),
                    ("strawberry", "Strawberry"),
                    ("blueberry", "Blueberry"),
                    ("raspberry", "Raspberry"),
                    ("blackberry", "Blackberry"),
                    ("cherry", "Cherry"),
                    ("peach", "Peach"),
                    ("pear", "Pear"),
                    ("plum", "Plum"),
                    ("kiwi", "Kiwi"),
                    ("watermelon", "Watermelon"),
                ];
                let items = Combobox::create_items(FRUITS, |(id, _)| *id, |(_, name)| *name);
            },
            stage_setup: {
                let ctx_open = ctx.clone();
                let ctx_val = ctx.clone();
                let ctx_input = ctx.clone();
            },
            rsx: {
                #[story(unwrap)]
                div {
                    class: STAGE_CLASS,
                    Combobox {
                        items: items,
                        default_value: "banana",
                        #[story(stage)]
                        on_open_change: move |next_open: bool| {
                            ctx_open.update_state(|s, _log| {
                                s.live_open = next_open;
                            });
                        },
                        #[story(stage)]
                        on_value_change: move |next_val: Option<String>| {
                            ctx_val.update_state(|s, log| {
                                let before = format_opt_inspector(&s.live_value);
                                s.live_value = next_val.unwrap_or_default();
                                log.record_transition(
                                    0,
                                    "value_change",
                                    before,
                                    format_opt_inspector(&s.live_value),
                                    None,
                                );
                            });
                        },
                        #[story(stage)]
                        on_input_value_change: move |next_input: String| {
                            ctx_input.update_state(|s, _log| {
                                s.live_input_value = next_input;
                            });
                        },
                        div {
                            class: FIELD_WRAPPER_CLASS,
                            label {
                                r#for: "combobox-create-items-input",
                                "Choose a fruit"
                            }
                            Combobox::InputGroup {
                                class: INPUT_GROUP_CLASS,
                                Combobox::Input {
                                    id: "combobox-create-items-input",
                                    placeholder: "e.g. Apple",
                                    class: INPUT_CLASS,
                                }
                                div {
                                    class: ACTION_BUTTONS_CLASS,
                                    Combobox::Clear {
                                        class: ICON_BUTTON_CLASS,
                                        "aria-label": "Clear selection",
                                        X { class: "size-3.5", "aria-hidden": "true" }
                                    }
                                    Combobox::Trigger {
                                        class: ICON_BUTTON_CLASS,
                                        "aria-label": "Open popup",
                                        ChevronDown { class: "size-4", "aria-hidden": "true" }
                                    }
                                }
                            }
                        }
                        Combobox::Portal {
                            Combobox::Positioner {
                                side_offset: 4.0,
                                class: POSITIONER_CLASS,
                                Combobox::Popup {
                                    class: POPUP_CLASS,
                                    Combobox::Empty {
                                        div {
                                            class: EMPTY_CLASS,
                                            "No fruits found."
                                        }
                                    }
                                    Combobox::List {
                                        class: LIST_CLASS,
                                        for (id, name) in FRUITS {
                                            Combobox::Item {
                                                key: "{id}",
                                                value: id,
                                                label: name,
                                                class: ITEM_CLASS,
                                                Combobox::ItemIndicator {
                                                    class: "col-start-1 flex items-center justify-center",
                                                    Check { class: "size-3.5", "aria-hidden": "true" }
                                                }
                                                span {
                                                    class: "col-start-2",
                                                    "{name}"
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
    .with_state_inspector(|state| {
        vec![
            (String::from("open"), state.live_open.to_string()),
            (String::from("value"), format_opt_inspector(&state.live_value)),
            (
                String::from("input_value"),
                format_opt_inspector(&state.live_input_value),
            ),
        ]
    })
    .with_runtime_reset(|state| {
        state.live_open = false;
        state.live_value = String::from("banana");
        state.live_input_value = String::from("Banana");
    })
    .erase()
}

// ---------------------------------------------------------------------------
// 5. combobox-grouped (Grouped)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Default, StoryControls)]
pub struct ComboboxGroupedStoryState {
    pub live_open: bool,
    pub live_value: String,
    pub live_input_value: String,
}

pub fn combobox_grouped_story() -> ErasedStory {
    TypedStory::from_view(
        StoryEntryMeta {
            slug: "combobox-grouped",
            title: "Grouped",
            category: STORY_CATEGORY,
            description: "Organizes fruits and vegetables into labeled option groups with Combobox::Group, Combobox::GroupLabel, and Combobox::Collection.",
            component_name: "Combobox",
            source_file: "ui/monoxus/site/src/stories/combobox_story/core.rs",
            source_line: line!(),
            substories: &[],
        },
        ComboboxGroupedStoryState::default(),
        story_rsx! {
            state: |_state: &ComboboxGroupedStoryState, ctx|
            imports: [
                "use iconoxus::lucide::{Check, ChevronDown, X};",
                "use monoxus::Combobox;",
            ],
            preamble: {
                const PRODUCE_FRUITS: [(&str, &str); 8] = [
                    ("fruit-apple", "Apple"),
                    ("fruit-banana", "Banana"),
                    ("fruit-mango", "Mango"),
                    ("fruit-kiwi", "Kiwi"),
                    ("fruit-grape", "Grape"),
                    ("fruit-orange", "Orange"),
                    ("fruit-strawberry", "Strawberry"),
                    ("fruit-watermelon", "Watermelon"),
                ];
                const PRODUCE_VEGETABLES: [(&str, &str); 8] = [
                    ("veg-broccoli", "Broccoli"),
                    ("veg-carrot", "Carrot"),
                    ("veg-cauliflower", "Cauliflower"),
                    ("veg-cucumber", "Cucumber"),
                    ("veg-kale", "Kale"),
                    ("veg-pepper", "Bell pepper"),
                    ("veg-spinach", "Spinach"),
                    ("veg-zucchini", "Zucchini"),
                ];
            },
            stage_setup: {
                let ctx_open = ctx.clone();
                let ctx_val = ctx.clone();
                let ctx_input = ctx.clone();
            },
            rsx: {
                #[story(unwrap)]
                div {
                    class: STAGE_CLASS,
                    Combobox {
                        #[story(stage)]
                        on_open_change: move |next_open: bool| {
                            ctx_open.update_state(|s, _log| {
                                s.live_open = next_open;
                            });
                        },
                        #[story(stage)]
                        on_value_change: move |next_val: Option<String>| {
                            ctx_val.update_state(|s, log| {
                                let before = format_opt_inspector(&s.live_value);
                                s.live_value = next_val.unwrap_or_default();
                                log.record_transition(
                                    0,
                                    "value_change",
                                    before,
                                    format_opt_inspector(&s.live_value),
                                    None,
                                );
                            });
                        },
                        #[story(stage)]
                        on_input_value_change: move |next_input: String| {
                            ctx_input.update_state(|s, _log| {
                                s.live_input_value = next_input;
                            });
                        },
                        div {
                            class: FIELD_WRAPPER_CLASS,
                            label {
                                r#for: "combobox-grouped-input",
                                "Select produce"
                            }
                            Combobox::InputGroup {
                                class: INPUT_GROUP_CLASS,
                                Combobox::Input {
                                    id: "combobox-grouped-input",
                                    placeholder: "e.g. Mango",
                                    class: INPUT_CLASS,
                                }
                                div {
                                    class: ACTION_BUTTONS_CLASS,
                                    Combobox::Clear {
                                        class: ICON_BUTTON_CLASS,
                                        "aria-label": "Clear selection",
                                        X { class: "size-3.5", "aria-hidden": "true" }
                                    }
                                    Combobox::Trigger {
                                        class: ICON_BUTTON_CLASS,
                                        "aria-label": "Open popup",
                                        ChevronDown { class: "size-4", "aria-hidden": "true" }
                                    }
                                }
                            }
                        }
                        Combobox::Portal {
                            Combobox::Positioner {
                                side_offset: 4.0,
                                class: POSITIONER_CLASS,
                                Combobox::Popup {
                                    class: POPUP_CLASS,
                                    Combobox::Empty {
                                        div {
                                            class: EMPTY_CLASS,
                                            "No produce found."
                                        }
                                    }
                                    Combobox::List {
                                        class: LIST_CLASS,
                                        Combobox::Group {
                                            #[story(stage)]
                                            group_key: "fruits",
                                            class: GROUP_CLASS,
                                            Combobox::GroupLabel {
                                                class: GROUP_LABEL_CLASS,
                                                "Fruits"
                                            }
                                            Combobox::Collection {
                                                for (id, label) in PRODUCE_FRUITS {
                                                    Combobox::Item {
                                                        key: "{id}",
                                                        value: id,
                                                        label: label,
                                                        class: ITEM_CLASS,
                                                        Combobox::ItemIndicator {
                                                            class: "col-start-1 flex items-center justify-center",
                                                            Check { class: "size-3.5", "aria-hidden": "true" }
                                                        }
                                                        span {
                                                            class: "col-start-2",
                                                            "{label}"
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                        Combobox::Group {
                                            #[story(stage)]
                                            group_key: "vegetables",
                                            class: GROUP_CLASS,
                                            Combobox::GroupLabel {
                                                class: GROUP_LABEL_CLASS,
                                                "Vegetables"
                                            }
                                            Combobox::Collection {
                                                for (id, label) in PRODUCE_VEGETABLES {
                                                    Combobox::Item {
                                                        key: "{id}",
                                                        value: id,
                                                        label: label,
                                                        class: ITEM_CLASS,
                                                        Combobox::ItemIndicator {
                                                            class: "col-start-1 flex items-center justify-center",
                                                            Check { class: "size-3.5", "aria-hidden": "true" }
                                                        }
                                                        span {
                                                            class: "col-start-2",
                                                            "{label}"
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
            }
        },
    )
    .with_default_presentation(story_presentation())
    .with_state_inspector(|state| {
        vec![
            (String::from("open"), state.live_open.to_string()),
            (String::from("value"), format_opt_inspector(&state.live_value)),
            (
                String::from("input_value"),
                format_opt_inspector(&state.live_input_value),
            ),
        ]
    })
    .with_runtime_reset(|state| {
        state.live_open = false;
        state.live_value.clear();
        state.live_input_value.clear();
    })
    .erase()
}

// ---------------------------------------------------------------------------
// 6. combobox-multiple (Multiple select)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Default, StoryControls)]
pub struct ComboboxMultipleStoryState {
    pub live_open: bool,
    pub live_values: Vec<String>,
    pub live_input_value: String,
}

pub fn combobox_multiple_story() -> ErasedStory {
    TypedStory::from_view(
        StoryEntryMeta {
            slug: "combobox-multiple",
            title: "Multiple select",
            category: STORY_CATEGORY,
            description: "Multi-value programming language selector rendering removable Combobox::Chip tokens inside Combobox::Chips with RTL roving keyboard navigation.",
            component_name: "Combobox",
            source_file: "ui/monoxus/site/src/stories/combobox_story/core.rs",
            source_line: line!(),
            substories: &[],
        },
        ComboboxMultipleStoryState::default(),
        story_rsx! {
            state: |_state: &ComboboxMultipleStoryState, ctx|
            imports: [
                "use iconoxus::lucide::{Check, X};",
                "use monoxus::Combobox;",
            ],
            preamble: {
                const LANGUAGES: [(&str, &str); 11] = [
                    ("js", "JavaScript"),
                    ("ts", "TypeScript"),
                    ("py", "Python"),
                    ("java", "Java"),
                    ("cpp", "C++"),
                    ("cs", "C#"),
                    ("php", "PHP"),
                    ("ruby", "Ruby"),
                    ("go", "Go"),
                    ("rust", "Rust"),
                    ("swift", "Swift"),
                ];
            },
            stage_setup: {
                let ctx_open = ctx.clone();
                let ctx_vals = ctx.clone();
                let ctx_input = ctx.clone();
                let render_chips = move |selected: Vec<String>| {
                    let placeholder_text = if selected.is_empty() {
                        "e.g. TypeScript"
                    } else {
                        ""
                    };
                    let chips_label = if selected.is_empty() {
                        None
                    } else {
                        Some("Selected languages")
                    };
                    let input_desc = if selected.is_empty() {
                        None
                    } else {
                        Some(format!(
                            "{} selected. From the start of the input, press Left Arrow to focus the selected items",
                            selected.len()
                        ))
                    };
                    rsx! {
                        Combobox::Chips {
                            class: CHIPS_CLASS,
                            "aria-label": chips_label,
                            for id in selected {
                                Combobox::Chip {
                                    key: "{id}",
                                    value: id.clone(),
                                    class: CHIP_CLASS,
                                    "aria-label": find_language_label(&id),
                                    "aria-description": "Press Backspace or Delete to remove",
                                    "{find_language_label(&id)}"
                                    Combobox::ChipRemove {
                                        class: CHIP_REMOVE_CLASS,
                                        "aria-label": format!("Remove {}", find_language_label(&id)),
                                        X { class: "size-3", "aria-hidden": "true" }
                                    }
                                }
                            }
                            Combobox::Input {
                                id: "combobox-multiple-input",
                                placeholder: placeholder_text,
                                "aria-description": input_desc,
                                class: CHIPS_INPUT_CLASS,
                            }
                        }
                    }
                };
            },
            rsx: {
                #[story(unwrap)]
                div {
                    class: STAGE_CLASS,
                    Combobox {
                        multiple: true,
                        #[story(stage)]
                        on_open_change: move |next_open: bool| {
                            ctx_open.update_state(|s, _log| {
                                s.live_open = next_open;
                            });
                        },
                        #[story(stage)]
                        on_values_change: move |next_vals: Vec<String>| {
                            ctx_vals.update_state(|s, log| {
                                let before = format_vec_inspector(&s.live_values);
                                s.live_values = next_vals;
                                log.record_transition(
                                    0,
                                    "values_change",
                                    before,
                                    format_vec_inspector(&s.live_values),
                                    None,
                                );
                            });
                        },
                        #[story(stage)]
                        on_input_value_change: move |next_input: String| {
                            ctx_input.update_state(|s, _log| {
                                s.live_input_value = next_input;
                            });
                        },
                        div {
                            class: FIELD_WRAPPER_CLASS,
                            label {
                                r#for: "combobox-multiple-input",
                                "Programming languages"
                            }
                            Combobox::InputGroup {
                                class: CHIPS_INPUT_GROUP_CLASS,
                                Combobox::Value {
                                    #[story(code = "|selected: Vec<String>| rsx! { Combobox::Chips { for value in selected { Combobox::Chip { value: value.clone(), \"{value}\" Combobox::ChipRemove { X { \"aria-hidden\": \"true\" } } } } Combobox::Input { id: \"combobox-multiple-input\", placeholder: \"e.g. TypeScript\" } } }")]
                                    render_children: render_chips,
                                }
                            }
                        }
                        Combobox::Portal {
                            Combobox::Positioner {
                                side_offset: 4.0,
                                class: POSITIONER_CLASS,
                                Combobox::Popup {
                                    class: POPUP_CLASS,
                                    Combobox::Empty {
                                        div {
                                            class: EMPTY_CLASS,
                                            "No languages found."
                                        }
                                    }
                                    Combobox::List {
                                        class: LIST_CLASS,
                                        for (id, label) in LANGUAGES {
                                            Combobox::Item {
                                                key: "{id}",
                                                value: id,
                                                label: label,
                                                class: ITEM_CLASS,
                                                Combobox::ItemIndicator {
                                                    class: "col-start-1 flex items-center justify-center",
                                                    Check { class: "size-3.5", "aria-hidden": "true" }
                                                }
                                                span {
                                                    class: "col-start-2",
                                                    "{label}"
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
    .with_state_inspector(|state| {
        vec![
            (String::from("open"), state.live_open.to_string()),
            (
                String::from("values"),
                format_vec_inspector(&state.live_values),
            ),
            (
                String::from("input_value"),
                format_opt_inspector(&state.live_input_value),
            ),
        ]
    })
    .with_runtime_reset(|state| {
        state.live_open = false;
        state.live_values.clear();
        state.live_input_value.clear();
    })
    .erase()
}
