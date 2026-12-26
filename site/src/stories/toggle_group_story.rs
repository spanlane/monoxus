use dioxus::prelude::*;
use iconoxus::lucide::{
    Bold, Italic, TextAlignCenter, TextAlignEnd, TextAlignStart, Underline,
};
use monoxus::{Toggle, ToggleGroup};
use storybooxus::storycore::{StoryChoice, StoryControls, StoryEntryMeta};
use storybooxus::{ErasedStory, TypedStory, story_rsx};

use super::shared::STORY_CATEGORY;
use super::{STAGE_CLASS, story_presentation};

const GROUP_CLASS: &str = "inline-flex gap-0.5 rounded-card-sm border border-border-card bg-background p-0.5 text-foreground shadow-mini data-[orientation=vertical]:flex-col data-[disabled]:opacity-60";
const ITEM_CLASS: &str = "inline-flex size-8 items-center justify-center rounded-button border-0 bg-transparent text-foreground select-none transition-colors hover:not-data-[disabled]:bg-muted active:not-data-[disabled]:not-data-[pressed]:bg-muted/80 data-[pressed]:bg-dark data-[pressed]:text-background data-[pressed]:hover:not-data-[disabled]:bg-dark/90 data-[disabled]:pointer-events-none data-[disabled]:opacity-50 focus-visible:relative focus-visible:z-10 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-foreground focus-visible:ring-offset-1 focus-visible:ring-offset-background";

fn format_single_value(val: &str) -> String {
    if val.is_empty() {
        String::from("none")
    } else {
        val.to_string()
    }
}

fn format_multi_values(values: &[String]) -> String {
    if values.is_empty() {
        String::from("none")
    } else {
        values.join(", ")
    }
}

/// Toggle group orientation mapped to `ToggleGroup::Orientation`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, StoryChoice)]
pub enum ToggleGroupOrientationChoice {
    #[default]
    Horizontal,
    Vertical,
}

impl ToggleGroupOrientationChoice {
    pub const fn to_orientation(self) -> ToggleGroup::Orientation {
        match self {
            Self::Horizontal => ToggleGroup::Orientation::Horizontal,
            Self::Vertical => ToggleGroup::Orientation::Vertical,
        }
    }

    pub fn rsx_expr(self) -> String {
        format!("ToggleGroup::Orientation::{}", self.rsx_variant())
    }
}

/// Returns both `Toggle Group` Storybooxus stories in catalog order.
pub fn stories() -> Vec<ErasedStory> {
    vec![toggle_group_story(), toggle_group_multiple_story()]
}

// ---------------------------------------------------------------------------
// 1. toggle-group (Default — Hero)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, StoryControls)]
pub struct ToggleGroupStoryState {
    #[story(control(
        label = "Orientation",
        library_value = ToggleGroupOrientationChoice::Horizontal,
        category = "Behavior"
    ))]
    pub orientation: ToggleGroupOrientationChoice,
    #[story(control(label = "Loop Focus", library_value = true, category = "Behavior"))]
    pub loop_focus: bool,
    #[story(control(label = "Disabled", library_value = false, category = "State"))]
    pub disabled: bool,
    /// Active single value (State Inspector only).
    pub value: String,
    /// Number of value changes observed (State Inspector only).
    pub change_count: u32,
}

impl Default for ToggleGroupStoryState {
    fn default() -> Self {
        Self {
            orientation: ToggleGroupOrientationChoice::Horizontal,
            loop_focus: true,
            disabled: false,
            value: String::from("left"),
            change_count: 0,
        }
    }
}

pub fn toggle_group_story() -> ErasedStory {
    TypedStory::from_view(
        StoryEntryMeta {
            slug: "toggle-group",
            title: "Default",
            category: STORY_CATEGORY,
            description: "Single-selection text alignment toggle group composing Toggle buttons under a single roving tab stop.",
            component_name: "Toggle Group",
            source_file: "ui/monoxus/site/src/stories/toggle_group_story.rs",
            source_line: line!(),
            substories: &[],
        },
        ToggleGroupStoryState::default(),
        story_rsx! {
            state: |state: &ToggleGroupStoryState, ctx|
            imports: [
                "use iconoxus::lucide::{TextAlignCenter, TextAlignEnd, TextAlignStart};",
                "use monoxus::{Toggle, ToggleGroup};",
            ],
            stage_setup: {
                let ctx_val = ctx.clone();
            },
            rsx: {
                #[story(unwrap)]
                div {
                    class: STAGE_CLASS,
                    ToggleGroup {
                        "aria-label": "Text alignment",
                        default_value: "left",
                        #[story(
                            default_if = state.orientation == ToggleGroupOrientationChoice::Horizontal,
                            code = state.orientation.rsx_expr()
                        )]
                        orientation: state.orientation.to_orientation(),
                        #[story(default = true)]
                        loop_focus: state.loop_focus,
                        #[story(default = false)]
                        disabled: state.disabled,
                        class: GROUP_CLASS,
                        #[story(stage)]
                        on_value_change: move |next: String| {
                            ctx_val.update_state(|s, log| {
                                let before = format_single_value(&s.value);
                                let after = format_single_value(&next);
                                s.value = next;
                                s.change_count += 1;
                                log.record_transition(0, "value_change", before, after, None);
                            });
                        },
                        Toggle {
                            value: "left",
                            "aria-label": "Align left",
                            class: ITEM_CLASS,
                            TextAlignStart { class: "size-4" }
                        }
                        Toggle {
                            value: "center",
                            "aria-label": "Align center",
                            class: ITEM_CLASS,
                            TextAlignCenter { class: "size-4" }
                        }
                        Toggle {
                            value: "right",
                            "aria-label": "Align right",
                            class: ITEM_CLASS,
                            TextAlignEnd { class: "size-4" }
                        }
                    }
                }
            }
        },
    )
    .with_default_presentation(story_presentation())
    .with_state_inspector(|s| {
        vec![
            (String::from("value"), format_single_value(&s.value)),
            (String::from("changes"), s.change_count.to_string()),
        ]
    })
    .with_runtime_reset(|s| {
        s.value = String::from("left");
        s.change_count = 0;
    })
    .erase()
}

// ---------------------------------------------------------------------------
// 2. toggle-group-multiple (Multiple)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, StoryControls)]
pub struct ToggleGroupMultipleStoryState {
    #[story(control(label = "Disabled", library_value = false, category = "State"))]
    pub disabled: bool,
    /// Active multiple values (State Inspector only).
    pub values: Vec<String>,
    /// Number of values changes observed (State Inspector only).
    pub change_count: u32,
}

impl Default for ToggleGroupMultipleStoryState {
    fn default() -> Self {
        Self {
            disabled: false,
            values: vec![String::from("bold"), String::from("italic")],
            change_count: 0,
        }
    }
}

pub fn toggle_group_multiple_story() -> ErasedStory {
    TypedStory::from_view(
        StoryEntryMeta {
            slug: "toggle-group-multiple",
            title: "Multiple",
            category: STORY_CATEGORY,
            description: "Multi-selection text formatting toggle group allowing multiple Toggle buttons to remain pressed simultaneously.",
            component_name: "Toggle Group",
            source_file: "ui/monoxus/site/src/stories/toggle_group_story.rs",
            source_line: line!(),
            substories: &[],
        },
        ToggleGroupMultipleStoryState::default(),
        story_rsx! {
            state: |state: &ToggleGroupMultipleStoryState, ctx|
            imports: [
                "use iconoxus::lucide::{Bold, Italic, Underline};",
                "use monoxus::{Toggle, ToggleGroup};",
            ],
            stage_setup: {
                let ctx_vals = ctx.clone();
            },
            rsx: {
                #[story(unwrap)]
                div {
                    class: STAGE_CLASS,
                    ToggleGroup {
                        "aria-label": "Text formatting options",
                        multiple: true,
                        #[story(code = "vec![\"bold\".to_string(), \"italic\".to_string()]")]
                        default_values: vec![String::from("bold"), String::from("italic")],
                        #[story(default = false)]
                        disabled: state.disabled,
                        class: GROUP_CLASS,
                        #[story(stage)]
                        on_values_change: move |next: Vec<String>| {
                            ctx_vals.update_state(|s, log| {
                                let before = format_multi_values(&s.values);
                                let after = format_multi_values(&next);
                                s.values = next;
                                s.change_count += 1;
                                log.record_transition(0, "values_change", before, after, None);
                            });
                        },
                        Toggle {
                            value: "bold",
                            "aria-label": "Bold",
                            class: ITEM_CLASS,
                            Bold { class: "size-4" }
                        }
                        Toggle {
                            value: "italic",
                            "aria-label": "Italic",
                            class: ITEM_CLASS,
                            Italic { class: "size-4" }
                        }
                        Toggle {
                            value: "underline",
                            "aria-label": "Underline",
                            class: ITEM_CLASS,
                            Underline { class: "size-4" }
                        }
                    }
                }
            }
        },
    )
    .with_default_presentation(story_presentation())
    .with_state_inspector(|s| {
        vec![
            (String::from("values"), format_multi_values(&s.values)),
            (String::from("changes"), s.change_count.to_string()),
        ]
    })
    .with_runtime_reset(|s| {
        s.values = vec![String::from("bold"), String::from("italic")];
        s.change_count = 0;
    })
    .erase()
}
