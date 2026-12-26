use dioxus::prelude::*;
use iconoxus::lucide::{Check, ChevronDown, ChevronUp, ChevronsUpDown};
use monoxus::Select;
use storybooxus::storycore::{StoryControls, StoryEntryMeta};
use storybooxus::{ErasedStory, TypedStory, story_rsx};

use super::shared::{AlignChoice, DismissBehaviorChoice, STORY_CATEGORY, SideChoice};
use super::{STAGE_CLASS, story_presentation};

pub const LABEL_CLASS: &str = "cursor-default text-sm font-medium text-foreground select-none";
pub const TRIGGER_CLASS: &str = "inline-flex h-9 min-w-40 items-center justify-between gap-3 rounded-input border border-border-input bg-background pl-3 pr-2.5 text-sm leading-none font-normal whitespace-nowrap text-foreground shadow-mini select-none transition-colors hover:bg-background-alt active:bg-muted data-[pressed]:bg-background-alt focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-foreground focus-visible:ring-offset-2 focus-visible:ring-offset-background disabled:cursor-not-allowed disabled:opacity-50 aria-[invalid=true]:border-destructive aria-[invalid=true]:focus-visible:ring-destructive";
const GROUPED_TRIGGER_CLASS: &str = "inline-flex h-9 min-w-44 items-center justify-between gap-3 rounded-input border border-border-input bg-background pl-3 pr-2.5 text-sm leading-none font-normal whitespace-nowrap text-foreground shadow-mini select-none transition-colors hover:bg-background-alt active:bg-muted data-[pressed]:bg-background-alt focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-foreground focus-visible:ring-offset-2 focus-visible:ring-offset-background disabled:cursor-not-allowed disabled:opacity-50";
const MULTI_TRIGGER_CLASS: &str = "inline-flex h-9 min-w-[14rem] items-center justify-between gap-3 rounded-input border border-border-input bg-background pl-3 pr-2.5 text-sm leading-none font-normal whitespace-nowrap text-foreground shadow-mini select-none transition-colors hover:bg-background-alt active:bg-muted data-[pressed]:bg-background-alt focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-foreground focus-visible:ring-offset-2 focus-visible:ring-offset-background disabled:cursor-not-allowed disabled:opacity-50";
const OBJECT_TRIGGER_CLASS: &str = "inline-flex min-h-9 min-w-[16rem] items-center justify-between gap-3 rounded-input border border-border-input bg-background py-1.5 pl-3 pr-2.5 text-sm leading-none font-normal whitespace-nowrap text-foreground shadow-mini select-none transition-colors hover:bg-background-alt active:bg-muted data-[pressed]:bg-background-alt focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-foreground focus-visible:ring-offset-2 focus-visible:ring-offset-background disabled:cursor-not-allowed disabled:opacity-50";
const VALUE_CLASS: &str = "truncate data-[placeholder]:text-muted-foreground";
const ICON_CLASS: &str = "flex text-muted-foreground";
const POSITIONER_CLASS: &str = "z-50 outline-none";
pub const POPUP_CLASS: &str = "group min-w-[var(--anchor-width)] origin-[var(--transform-origin)] overflow-hidden rounded-card-sm border border-border-card bg-background bg-clip-padding text-foreground shadow-popover outline-none transition-[scale,opacity] duration-100 ease-out data-[starting-style]:scale-[0.98] data-[starting-style]:opacity-0 data-[ending-style]:scale-[0.98] data-[ending-style]:opacity-0 data-[side=none]:min-w-[calc(var(--anchor-width)+1.75rem)] data-[side=none]:data-[starting-style]:scale-100 data-[side=none]:data-[starting-style]:opacity-100 data-[side=none]:data-[starting-style]:transition-none data-[side=none]:data-[ending-style]:transition-none";
const MULTI_POPUP_CLASS: &str = "group max-h-[var(--available-height)] min-w-[var(--anchor-width)] origin-[var(--transform-origin)] overflow-y-auto rounded-card-sm border border-border-card bg-background bg-clip-padding p-1 text-foreground shadow-popover outline-none transition-[scale,opacity] duration-100 ease-out data-[starting-style]:scale-[0.98] data-[starting-style]:opacity-0 data-[ending-style]:scale-[0.98] data-[ending-style]:opacity-0 data-[side=none]:min-w-[calc(var(--anchor-width)+1.75rem)] data-[side=none]:data-[starting-style]:scale-100 data-[side=none]:data-[starting-style]:opacity-100 data-[side=none]:data-[starting-style]:transition-none data-[side=none]:data-[ending-style]:transition-none";
const LIST_CLASS: &str = "relative max-h-[var(--available-height)] overflow-y-auto p-1 scroll-py-6";
const SCROLL_UP_ARROW_CLASS: &str = "top-0 z-[1] flex h-4 w-full cursor-default items-center justify-center bg-background text-center text-xs text-muted-foreground";
const SCROLL_DOWN_ARROW_CLASS: &str = "bottom-0 z-[1] flex h-4 w-full cursor-default items-center justify-center bg-background text-center text-xs text-muted-foreground";
pub const ITEM_CLASS: &str = "grid cursor-default grid-cols-[1rem_1fr] items-center gap-2 rounded-button py-1.5 pr-4 pl-2.5 text-sm text-foreground outline-none select-none data-[highlighted]:bg-muted data-[highlighted]:text-foreground data-[disabled]:pointer-events-none data-[disabled]:opacity-50";
const GROUPED_ITEM_CLASS: &str = "grid cursor-default grid-cols-[1rem_1fr] items-center gap-2 rounded-button py-1.5 pr-4 pl-2.5 text-sm text-foreground outline-none select-none group-data-[side=none]:pr-12 data-[highlighted]:bg-muted data-[highlighted]:text-foreground data-[disabled]:pointer-events-none data-[disabled]:opacity-50";
const OBJECT_ITEM_CLASS: &str = "group/item grid cursor-default grid-cols-[1rem_1fr] items-start gap-2 rounded-button py-1.5 pr-4 pl-2.5 text-sm text-foreground outline-none select-none data-[highlighted]:bg-muted data-[highlighted]:text-foreground data-[disabled]:pointer-events-none data-[disabled]:opacity-50";
const GROUP_CLASS: &str = "block pb-0.5 last:pb-0";
const GROUP_LABEL_CLASS: &str = "py-1.5 pr-4 pl-[2.125rem] text-xs font-medium text-muted-foreground select-none";
const SEPARATOR_CLASS: &str = "mx-3 my-1 h-px bg-border-card";

const LANGUAGES: &[(&str, &str)] = &[
    ("javascript", "JavaScript"),
    ("typescript", "TypeScript"),
    ("python", "Python"),
    ("java", "Java"),
    ("csharp", "C#"),
    ("php", "PHP"),
    ("cpp", "C++"),
    ("rust", "Rust"),
    ("go", "Go"),
    ("swift", "Swift"),
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct ShippingMethod {
    id: &'static str,
    name: &'static str,
    duration: &'static str,
    price: &'static str,
}

const SHIPPING_METHODS: &[ShippingMethod] = &[
    ShippingMethod {
        id: "standard",
        name: "Standard",
        duration: "Delivers in 4-6 business days",
        price: "$4.99",
    },
    ShippingMethod {
        id: "express",
        name: "Express",
        duration: "Delivers in 2-3 business days",
        price: "$9.99",
    },
    ShippingMethod {
        id: "overnight",
        name: "Overnight",
        duration: "Delivers next business day",
        price: "$19.99",
    },
];

fn pairs_to_items(rows: &[(&str, &str)]) -> Vec<Select::ItemData> {
    rows.iter()
        .map(|(v, l)| Select::ItemData::new(*v, *l, false))
        .collect()
}

fn format_opt_value(v: &str) -> String {
    if v.is_empty() {
        String::from("none")
    } else {
        v.to_string()
    }
}

fn format_languages_value(values: &[String]) -> String {
    let Some(first_key) = values.first() else {
        return String::from("Select languages");
    };
    let first_label = LANGUAGES
        .iter()
        .find(|(k, _)| k == first_key)
        .map(|(_, l)| *l)
        .unwrap_or(first_key.as_str());
    if values.len() > 1 {
        format!("{first_label} (+{} more)", values.len() - 1)
    } else {
        first_label.to_string()
    }
}

fn find_shipping_method(id: &str) -> ShippingMethod {
    SHIPPING_METHODS
        .iter()
        .copied()
        .find(|m| m.id == id)
        .unwrap_or(SHIPPING_METHODS[0])
}

// ---------------------------------------------------------------------------
// 1. select (Default — Hero)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, StoryControls)]
pub struct SelectStoryState {
    #[story(control(
        label = "Placeholder",
        library_value = "Select apple",
        category = "Content"
    ))]
    pub placeholder: String,
    #[story(control(label = "Disabled", library_value = false, category = "State"))]
    pub disabled: bool,
    #[story(control(label = "Read Only", library_value = false, category = "State"))]
    pub read_only: bool,
    #[story(control(label = "Invalid", library_value = false, category = "State"))]
    pub invalid: bool,
    #[story(control(label = "Modal", library_value = true, category = "Behavior"))]
    pub modal: bool,
    #[story(control(
        label = "Highlight On Hover",
        library_value = true,
        category = "Behavior"
    ))]
    pub highlight_item_on_hover: bool,
    #[story(control(label = "Allow Deselect", library_value = false, category = "Behavior"))]
    pub allow_deselect: bool,
    #[story(control(label = "Loop Selection", library_value = false, category = "Behavior"))]
    pub loop_selection: bool,
    #[story(control(
        label = "Align Item With Trigger",
        library_value = true,
        category = "Positioning"
    ))]
    pub align_item_with_trigger: bool,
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
        library_value = 0.0,
        min = 0.0,
        max = 24.0,
        step = 2.0,
        category = "Positioning"
    ))]
    pub side_offset: f32,
    #[story(control(
        label = "Align Offset",
        library_value = 0.0,
        min = -24.0,
        max = 24.0,
        step = 4.0,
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
    /// Live mirror of the uncontrolled Select value (State Inspector only; empty = none).
    pub live_value: String,
    /// Live mirror of the uncontrolled Select open state (State Inspector only).
    pub live_open: bool,
    /// Live mirror of the currently highlighted item value (State Inspector only).
    pub live_highlighted: String,
}

impl Default for SelectStoryState {
    fn default() -> Self {
        Self {
            placeholder: String::from("Select apple"),
            disabled: false,
            read_only: false,
            invalid: false,
            modal: true,
            highlight_item_on_hover: true,
            allow_deselect: false,
            loop_selection: false,
            align_item_with_trigger: true,
            side: SideChoice::Bottom,
            align: AlignChoice::Center,
            side_offset: 4.0,
            align_offset: 0.0,
            escape_key_down_behavior: DismissBehaviorChoice::Close,
            interact_outside_behavior: DismissBehaviorChoice::Close,
            live_value: String::new(),
            live_open: false,
            live_highlighted: String::new(),
        }
    }
}

pub fn select_story() -> ErasedStory {
    TypedStory::from_view(
        StoryEntryMeta {
            slug: "select",
            title: "Default",
            category: STORY_CATEGORY,
            description: "Item-aligned apple selector with Select::Label, Select::Positioner, Select::Popup, Select::List, and scroll arrows.",
            component_name: "Select",
            source_file: "ui/monoxus/site/src/stories/select_story.rs",
            source_line: line!(),
            substories: &[],
        },
        SelectStoryState::default(),
        story_rsx! {
            state: |state: &SelectStoryState, ctx|
            imports: [
                "use monoxus::Select;",
                "use iconoxus::lucide::{Check, ChevronDown, ChevronUp, ChevronsUpDown};",
            ],
            preamble: {
                const APPLES: [(&str, &str); 5] = [
                    ("gala", "Gala"),
                    ("fuji", "Fuji"),
                    ("honeycrisp", "Honeycrisp"),
                    ("granny-smith", "Granny Smith"),
                    ("pink-lady", "Pink Lady"),
                ];
            },
            stage_setup: {
                let items = pairs_to_items(&APPLES);
                let ctx_val = ctx.clone();
                let ctx_open = ctx.clone();
                let ctx_hl = ctx.clone();
            },
            rsx: {
                #[story(unwrap)]
                div {
                    class: STAGE_CLASS,
                    div {
                        class: "flex flex-col items-start gap-1",
                        Select {
                            #[story(default = false)]
                            disabled: state.disabled,
                            #[story(default = false)]
                            read_only: state.read_only,
                            #[story(default = false)]
                            invalid: state.invalid,
                            #[story(default = true)]
                            modal: state.modal,
                            #[story(default = true)]
                            highlight_item_on_hover: state.highlight_item_on_hover,
                            #[story(default = false)]
                            allow_deselect: state.allow_deselect,
                            #[story(default = false)]
                            loop_selection: state.loop_selection,
                            #[story(stage)]
                            items,
                            #[story(stage)]
                            on_value_change: move |next: Option<String>| {
                                let next = next.unwrap_or_default();
                                ctx_val.update_state(|s, log| {
                                    let before = s.live_value.clone();
                                    s.live_value = next.clone();
                                    log.record_transition(0, "value_change", before, next, None);
                                });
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
                            #[story(stage)]
                            on_item_highlighted: move |next: Option<String>| {
                                let next = next.unwrap_or_default();
                                ctx_hl.update_state(|s, log| {
                                    let before = s.live_highlighted.clone();
                                    s.live_highlighted = next.clone();
                                    log.record_transition(0, "item_highlighted", before, next, None);
                                });
                            },

                            Select::Label {
                                class: LABEL_CLASS,
                                "Apple"
                            }

                            Select::Trigger {
                                class: TRIGGER_CLASS,
                                Select::Value {
                                    placeholder: "{state.placeholder}",
                                    class: VALUE_CLASS,
                                }
                                Select::Icon {
                                    class: ICON_CLASS,
                                    ChevronsUpDown { class: "h-4 w-4", "aria-hidden": "true" }
                                }
                            }

                            Select::Portal {
                                Select::Positioner {
                                    #[story(default = true)]
                                    align_item_with_trigger: state.align_item_with_trigger,
                                    #[story(
                                        default_if = state.side == SideChoice::Bottom,
                                        code = state.side.rsx_expr("Select::Side")
                                    )]
                                    side: state.side.to_placement_side(),
                                    #[story(
                                        default_if = state.align == AlignChoice::Center,
                                        code = state.align.rsx_expr("Select::Align")
                                    )]
                                    align: state.align.to_placement_align(),
                                    #[story(default = 0.0)]
                                    side_offset: state.side_offset,
                                    #[story(default = 0.0)]
                                    align_offset: state.align_offset,
                                    class: POSITIONER_CLASS,
                                    Select::Popup {
                                        #[story(
                                            default_if = state.escape_key_down_behavior == DismissBehaviorChoice::Close,
                                            code = state.escape_key_down_behavior.rsx_expr("Select::DismissBehavior")
                                        )]
                                        escape_key_down_behavior: state.escape_key_down_behavior.to_dismiss_behavior(),
                                        #[story(
                                            default_if = state.interact_outside_behavior == DismissBehaviorChoice::Close,
                                            code = state.interact_outside_behavior.rsx_expr("Select::DismissBehavior")
                                        )]
                                        interact_outside_behavior: state.interact_outside_behavior.to_dismiss_behavior(),
                                        class: POPUP_CLASS,
                                        Select::ScrollUpArrow {
                                            class: SCROLL_UP_ARROW_CLASS,
                                            ChevronUp { class: "h-3.5 w-3.5", "aria-hidden": "true" }
                                        }
                                        Select::List {
                                            class: LIST_CLASS,
                                            for (value, label) in APPLES {
                                                Select::Item {
                                                    key: "{value}",
                                                    value: value,
                                                    label: label,
                                                    class: ITEM_CLASS,
                                                    Select::ItemIndicator {
                                                        class: "col-start-1",
                                                        Check { class: "h-3.5 w-3.5", "aria-hidden": "true" }
                                                    }
                                                    Select::ItemText {
                                                        class: "col-start-2",
                                                        "{label}"
                                                    }
                                                }
                                            }
                                        }
                                        Select::ScrollDownArrow {
                                            class: SCROLL_DOWN_ARROW_CLASS,
                                            ChevronDown { class: "h-3.5 w-3.5", "aria-hidden": "true" }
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
        s.live_value = String::new();
        s.live_open = false;
        s.live_highlighted = String::new();
    })
    .with_state_inspector(|s| {
        vec![
            (String::from("value"), format_opt_value(&s.live_value)),
            (String::from("open"), s.live_open.to_string()),
            (
                String::from("highlighted"),
                format_opt_value(&s.live_highlighted),
            ),
        ]
    })
    .erase()
}

// ---------------------------------------------------------------------------
// 2. select-grouped (Grouped)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, StoryControls)]
pub struct SelectGroupedStoryState {
    #[story(control(
        label = "Placeholder",
        library_value = "Select produce",
        category = "Content"
    ))]
    pub placeholder: String,
    #[story(control(label = "Disabled", library_value = false, category = "State"))]
    pub disabled: bool,
    #[story(control(
        label = "Align Item With Trigger",
        library_value = true,
        category = "Positioning"
    ))]
    pub align_item_with_trigger: bool,
    /// Live mirror of the uncontrolled Select value (State Inspector only).
    pub live_value: String,
    /// Live mirror of the uncontrolled Select open state (State Inspector only).
    pub live_open: bool,
}

impl Default for SelectGroupedStoryState {
    fn default() -> Self {
        Self {
            placeholder: String::from("Select produce"),
            disabled: false,
            align_item_with_trigger: true,
            live_value: String::new(),
            live_open: false,
        }
    }
}

pub fn select_grouped_story() -> ErasedStory {
    TypedStory::from_view(
        StoryEntryMeta {
            slug: "select-grouped",
            title: "Grouped",
            category: STORY_CATEGORY,
            description: "Produce selector organized into Fruits and Vegetables groups with Select::GroupLabel and Select::Separator.",
            component_name: "Select",
            source_file: "ui/monoxus/site/src/stories/select_story.rs",
            source_line: line!(),
            substories: &[],
        },
        SelectGroupedStoryState::default(),
        story_rsx! {
            state: |state: &SelectGroupedStoryState, ctx|
            imports: [
                "use monoxus::Select;",
                "use iconoxus::lucide::{Check, ChevronDown, ChevronUp, ChevronsUpDown};",
            ],
            preamble: {
                const FRUITS: [(&str, &str); 8] = [
                    ("apple", "Apple"),
                    ("banana", "Banana"),
                    ("mango", "Mango"),
                    ("kiwi", "Kiwi"),
                    ("grape", "Grape"),
                    ("orange", "Orange"),
                    ("strawberry", "Strawberry"),
                    ("watermelon", "Watermelon"),
                ];
                const VEGETABLES: [(&str, &str); 8] = [
                    ("broccoli", "Broccoli"),
                    ("carrot", "Carrot"),
                    ("cauliflower", "Cauliflower"),
                    ("cucumber", "Cucumber"),
                    ("kale", "Kale"),
                    ("pepper", "Bell pepper"),
                    ("spinach", "Spinach"),
                    ("zucchini", "Zucchini"),
                ];
            },
            stage_setup: {
                let mut rows: Vec<(&str, &str)> = FRUITS.to_vec();
                rows.extend_from_slice(&VEGETABLES);
                let items = pairs_to_items(&rows);
                let ctx_val = ctx.clone();
                let ctx_open = ctx.clone();
            },
            rsx: {
                #[story(unwrap)]
                div {
                    class: STAGE_CLASS,
                    div {
                        class: "flex flex-col items-start gap-1",
                        Select {
                            #[story(default = false)]
                            disabled: state.disabled,
                            #[story(stage)]
                            items,
                            #[story(stage)]
                            on_value_change: move |next: Option<String>| {
                                let next = next.unwrap_or_default();
                                ctx_val.update_state(|s, log| {
                                    let before = s.live_value.clone();
                                    s.live_value = next.clone();
                                    log.record_transition(0, "value_change", before, next, None);
                                });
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

                            Select::Label {
                                class: LABEL_CLASS,
                                "Produce"
                            }

                            Select::Trigger {
                                class: GROUPED_TRIGGER_CLASS,
                                Select::Value {
                                    placeholder: "{state.placeholder}",
                                    class: VALUE_CLASS,
                                }
                                Select::Icon {
                                    class: ICON_CLASS,
                                    ChevronsUpDown { class: "h-4 w-4", "aria-hidden": "true" }
                                }
                            }

                            Select::Portal {
                                Select::Positioner {
                                    #[story(default = true)]
                                    align_item_with_trigger: state.align_item_with_trigger,
                                    side_offset: 4.0,
                                    class: POSITIONER_CLASS,
                                    Select::Popup {
                                        class: POPUP_CLASS,
                                        Select::ScrollUpArrow {
                                            class: SCROLL_UP_ARROW_CLASS,
                                            ChevronUp { class: "h-3.5 w-3.5", "aria-hidden": "true" }
                                        }
                                        Select::List {
                                            class: LIST_CLASS,
                                            Select::Group {
                                                class: GROUP_CLASS,
                                                Select::GroupLabel {
                                                    class: GROUP_LABEL_CLASS,
                                                    "Fruits"
                                                }
                                                for (value, label) in FRUITS {
                                                    Select::Item {
                                                        key: "{value}",
                                                        value: value,
                                                        label: label,
                                                        class: GROUPED_ITEM_CLASS,
                                                        Select::ItemIndicator {
                                                            class: "col-start-1",
                                                            Check { class: "h-3.5 w-3.5", "aria-hidden": "true" }
                                                        }
                                                        Select::ItemText {
                                                            class: "col-start-2",
                                                            "{label}"
                                                        }
                                                    }
                                                }
                                            }
                                            Select::Separator { class: SEPARATOR_CLASS }
                                            Select::Group {
                                                class: GROUP_CLASS,
                                                Select::GroupLabel {
                                                    class: GROUP_LABEL_CLASS,
                                                    "Vegetables"
                                                }
                                                for (value, label) in VEGETABLES {
                                                    Select::Item {
                                                        key: "{value}",
                                                        value: value,
                                                        label: label,
                                                        class: GROUPED_ITEM_CLASS,
                                                        Select::ItemIndicator {
                                                            class: "col-start-1",
                                                            Check { class: "h-3.5 w-3.5", "aria-hidden": "true" }
                                                        }
                                                        Select::ItemText {
                                                            class: "col-start-2",
                                                            "{label}"
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                        Select::ScrollDownArrow {
                                            class: SCROLL_DOWN_ARROW_CLASS,
                                            ChevronDown { class: "h-3.5 w-3.5", "aria-hidden": "true" }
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
        s.live_value = String::new();
        s.live_open = false;
    })
    .with_state_inspector(|s| {
        vec![
            (String::from("value"), format_opt_value(&s.live_value)),
            (String::from("open"), s.live_open.to_string()),
        ]
    })
    .erase()
}

// ---------------------------------------------------------------------------
// 3. select-multiple (Multiple selection)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, StoryControls)]
pub struct SelectMultipleStoryState {
    #[story(control(label = "Disabled", library_value = false, category = "State"))]
    pub disabled: bool,
    #[story(control(
        label = "Align Item With Trigger",
        library_value = true,
        category = "Positioning"
    ))]
    pub align_item_with_trigger: bool,
    /// Live mirror of the uncontrolled multi-select values (State Inspector only).
    pub live_values: Vec<String>,
    /// Live mirror of the uncontrolled Select open state (State Inspector only).
    pub live_open: bool,
}

impl Default for SelectMultipleStoryState {
    fn default() -> Self {
        Self {
            disabled: false,
            align_item_with_trigger: false,
            live_values: vec![String::from("javascript"), String::from("typescript")],
            live_open: false,
        }
    }
}

impl SelectMultipleStoryState {
    fn display_value(&self) -> String {
        format_languages_value(&self.live_values)
    }
}

pub fn select_multiple_story() -> ErasedStory {
    TypedStory::from_view(
        StoryEntryMeta {
            slug: "select-multiple",
            title: "Multiple selection",
            category: STORY_CATEGORY,
            description: "Multi-selection programming language picker with custom summary formatting and direct popup items.",
            component_name: "Select",
            source_file: "ui/monoxus/site/src/stories/select_story.rs",
            source_line: line!(),
            substories: &[],
        },
        SelectMultipleStoryState::default(),
        story_rsx! {
            state: |state: &SelectMultipleStoryState, ctx|
            imports: [
                "use monoxus::Select;",
                "use iconoxus::lucide::{Check, ChevronsUpDown};",
            ],
            preamble: {
                const LANGUAGES: [(&str, &str); 10] = [
                    ("javascript", "JavaScript"),
                    ("typescript", "TypeScript"),
                    ("python", "Python"),
                    ("java", "Java"),
                    ("csharp", "C#"),
                    ("php", "PHP"),
                    ("cpp", "C++"),
                    ("rust", "Rust"),
                    ("go", "Go"),
                    ("swift", "Swift"),
                ];
            },
            stage_setup: {
                let items = pairs_to_items(&LANGUAGES);
                let ctx_vals = ctx.clone();
                let ctx_open = ctx.clone();
            },
            rsx: {
                #[story(unwrap)]
                div {
                    class: STAGE_CLASS,
                    div {
                        class: "flex flex-col items-start gap-1",
                        Select {
                            multiple: true,
                            default_values: vec![
                                String::from("javascript"),
                                String::from("typescript"),
                            ],
                            #[story(default = false)]
                            disabled: state.disabled,
                            #[story(stage)]
                            items,
                            #[story(stage)]
                            on_values_change: move |next: Vec<String>| {
                                ctx_vals.update_state(|s, log| {
                                    let before = s.live_values.join(", ");
                                    let after = next.join(", ");
                                    s.live_values = next;
                                    log.record_transition(0, "values_change", before, after, None);
                                });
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

                            Select::Label {
                                class: LABEL_CLASS,
                                "Languages"
                            }

                            Select::Trigger {
                                class: MULTI_TRIGGER_CLASS,
                                Select::Value {
                                    class: VALUE_CLASS,
                                    "{state.display_value()}"
                                }
                                Select::Icon {
                                    class: ICON_CLASS,
                                    ChevronsUpDown { class: "h-4 w-4", "aria-hidden": "true" }
                                }
                            }

                            Select::Portal {
                                Select::Positioner {
                                    side_offset: 4.0,
                                    #[story(default = true)]
                                    align_item_with_trigger: state.align_item_with_trigger,
                                    class: POSITIONER_CLASS,
                                    Select::Popup {
                                        class: MULTI_POPUP_CLASS,
                                        for (value, label) in LANGUAGES {
                                            Select::Item {
                                                key: "{value}",
                                                value: value,
                                                label: label,
                                                class: ITEM_CLASS,
                                                Select::ItemIndicator {
                                                    class: "col-start-1",
                                                    Check { class: "h-3.5 w-3.5", "aria-hidden": "true" }
                                                }
                                                Select::ItemText {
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
    .with_runtime_reset(|s| {
        s.live_values = vec![String::from("javascript"), String::from("typescript")];
        s.live_open = false;
    })
    .with_state_inspector(|s| {
        vec![
            (
                String::from("values"),
                if s.live_values.is_empty() {
                    String::from("none")
                } else {
                    s.live_values.join(", ")
                },
            ),
            (String::from("open"), s.live_open.to_string()),
        ]
    })
    .erase()
}

// ---------------------------------------------------------------------------
// 4. select-object-values (Object values)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, StoryControls)]
pub struct SelectObjectValuesStoryState {
    #[story(control(label = "Disabled", library_value = false, category = "State"))]
    pub disabled: bool,
    #[story(control(
        label = "Align Item With Trigger",
        library_value = true,
        category = "Positioning"
    ))]
    pub align_item_with_trigger: bool,
    /// Live mirror of the selected shipping method ID (State Inspector only).
    pub live_value: String,
    /// Live mirror of the uncontrolled Select open state (State Inspector only).
    pub live_open: bool,
}

impl Default for SelectObjectValuesStoryState {
    fn default() -> Self {
        Self {
            disabled: false,
            align_item_with_trigger: true,
            live_value: String::from("standard"),
            live_open: false,
        }
    }
}

impl SelectObjectValuesStoryState {
    fn selected_name(&self) -> &'static str {
        find_shipping_method(&self.live_value).name
    }

    fn selected_detail(&self) -> String {
        let method = find_shipping_method(&self.live_value);
        format!("{} ({})", method.duration, method.price)
    }
}

pub fn select_object_values_story() -> ErasedStory {
    TypedStory::from_view(
        StoryEntryMeta {
            slug: "select-object-values",
            title: "Object values",
            category: STORY_CATEGORY,
            description: "Structured shipping method options with two-line custom Select::Value and Select::ItemText rendering.",
            component_name: "Select",
            source_file: "ui/monoxus/site/src/stories/select_story.rs",
            source_line: line!(),
            substories: &[],
        },
        SelectObjectValuesStoryState::default(),
        story_rsx! {
            state: |state: &SelectObjectValuesStoryState, ctx|
            imports: [
                "use monoxus::Select;",
                "use iconoxus::lucide::{Check, ChevronDown, ChevronUp, ChevronsUpDown};",
            ],
            preamble: {
                const METHODS: [(&str, &str, &str, &str); 3] = [
                    ("standard", "Standard", "Delivers in 4-6 business days", "$4.99"),
                    ("express", "Express", "Delivers in 2-3 business days", "$9.99"),
                    ("overnight", "Overnight", "Delivers next business day", "$19.99"),
                ];
            },
            stage_setup: {
                let items: Vec<Select::ItemData> = SHIPPING_METHODS
                    .iter()
                    .map(|m| Select::ItemData::new(m.id, m.name, false))
                    .collect();
                let ctx_val = ctx.clone();
                let ctx_open = ctx.clone();
            },
            rsx: {
                #[story(unwrap)]
                div {
                    class: STAGE_CLASS,
                    div {
                        class: "flex flex-col items-start gap-1",
                        Select {
                            default_value: "standard",
                            #[story(default = false)]
                            disabled: state.disabled,
                            #[story(stage)]
                            items,
                            #[story(stage)]
                            on_value_change: move |next: Option<String>| {
                                let next = next.unwrap_or_default();
                                ctx_val.update_state(|s, log| {
                                    let before = s.live_value.clone();
                                    s.live_value = next.clone();
                                    log.record_transition(0, "value_change", before, next, None);
                                });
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

                            Select::Label {
                                class: LABEL_CLASS,
                                "Shipping method"
                            }

                            Select::Trigger {
                                class: OBJECT_TRIGGER_CLASS,
                                Select::Value {
                                    span {
                                        class: "flex flex-col items-start gap-0.5",
                                        span { class: "text-sm", "{state.selected_name()}" }
                                        span {
                                            class: "text-xs text-muted-foreground",
                                            "{state.selected_detail()}"
                                        }
                                    }
                                }
                                Select::Icon {
                                    class: ICON_CLASS,
                                    ChevronsUpDown { class: "h-4 w-4", "aria-hidden": "true" }
                                }
                            }

                            Select::Portal {
                                Select::Positioner {
                                    #[story(default = true)]
                                    align_item_with_trigger: state.align_item_with_trigger,
                                    side_offset: 4.0,
                                    class: POSITIONER_CLASS,
                                    Select::Popup {
                                        class: POPUP_CLASS,
                                        Select::ScrollUpArrow {
                                            class: SCROLL_UP_ARROW_CLASS,
                                            ChevronUp { class: "h-3.5 w-3.5", "aria-hidden": "true" }
                                        }
                                        Select::List {
                                            class: LIST_CLASS,
                                            for (id, name, duration, price) in METHODS {
                                                Select::Item {
                                                    key: "{id}",
                                                    value: id,
                                                    label: name,
                                                    class: OBJECT_ITEM_CLASS,
                                                    Select::ItemIndicator {
                                                        class: "col-start-1 relative top-[0.35em] flex items-center justify-center self-start",
                                                        Check { class: "h-3.5 w-3.5", "aria-hidden": "true" }
                                                    }
                                                    Select::ItemText {
                                                        class: "col-start-2 flex flex-col gap-0.5",
                                                        span { class: "text-sm", "{name}" }
                                                        span {
                                                            class: "text-xs text-muted-foreground",
                                                            "{duration} ({price})"
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                        Select::ScrollDownArrow {
                                            class: SCROLL_DOWN_ARROW_CLASS,
                                            ChevronDown { class: "h-3.5 w-3.5", "aria-hidden": "true" }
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
        s.live_value = String::from("standard");
        s.live_open = false;
    })
    .with_state_inspector(|s| {
        vec![
            (String::from("value"), format_opt_value(&s.live_value)),
            (String::from("open"), s.live_open.to_string()),
        ]
    })
    .erase()
}
