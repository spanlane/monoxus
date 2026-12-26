use dioxus::prelude::*;
use iconoxus::lucide::Plus;
use monoxus::Accordion;
use storybooxus::storycore::{StoryControls, StoryEntryMeta};
use storybooxus::{ErasedStory, TypedStory, story_rsx};

use super::shared::STORY_CATEGORY;
use super::{STAGE_CLASS, story_presentation};

pub const ACCORDION_ROOT_CLASS: &str = "flex w-full max-w-80 flex-col overflow-hidden rounded-card-sm border border-border-card bg-background text-foreground shadow-mini";
pub const ACCORDION_ITEM_DIVIDER_CLASS: &str = "border-t border-border-card";
pub const ACCORDION_TRIGGER_CLASS: &str = "group flex w-full items-center justify-between gap-4 bg-transparent px-3.5 py-2.5 text-left text-sm font-medium text-foreground select-none transition-colors hover:bg-muted focus-visible:relative focus-visible:z-10 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-inset focus-visible:ring-foreground data-[disabled]:pointer-events-none data-[disabled]:opacity-50 disabled:pointer-events-none disabled:opacity-50";
pub const ACCORDION_PANEL_CLASS: &str = "h-[var(--accordion-panel-height)] overflow-hidden text-sm text-muted-foreground transition-[height] duration-150 ease-out [&[hidden]:not([hidden='until-found'])]:hidden data-[ending-style]:h-0 data-[starting-style]:h-0";
pub const ACCORDION_BODY_CLASS: &str = "px-3.5 pb-3 pt-1 leading-relaxed";
pub const ACCORDION_ICON_CLASS: &str =
    "size-4 shrink-0 transition-transform duration-150 ease-out group-data-[panel-open]:rotate-45";

fn format_opt_inspector(v: &str) -> String {
    if v.is_empty() {
        String::from("none")
    } else {
        v.to_string()
    }
}

/// Returns all 3 official Base UI `Accordion` Storybooxus stories in catalog order.
pub fn stories() -> Vec<ErasedStory> {
    vec![
        accordion_story(),
        accordion_multiple_story(),
        accordion_hidden_until_found_story(),
    ]
}

// ---------------------------------------------------------------------------
// 1. accordion (Default — Hero)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, StoryControls)]
pub struct AccordionStoryState {
    #[story(control(
        label = "First Heading",
        binding = "children",
        library_value = "What is Monoxus?",
        category = "Content"
    ))]
    pub first_heading: String,
    #[story(control(label = "Disabled", library_value = false, category = "State"))]
    pub disabled: bool,
    #[story(control(
        label = "Second Item Disabled",
        library_value = false,
        category = "State"
    ))]
    pub item_disabled: bool,
    #[story(control(
        label = "Third Trigger Disabled",
        library_value = false,
        category = "State"
    ))]
    pub trigger_disabled: bool,
    #[story(control(
        label = "Keep Mounted",
        library_value = false,
        category = "Behavior"
    ))]
    pub keep_mounted: bool,
    #[story(control(
        label = "Loop Focus",
        library_value = true,
        category = "Behavior"
    ))]
    pub loop_focus: bool,
    /// Live mirror of the currently expanded item value (State Inspector only).
    pub active_value: String,
    /// Count of open transitions recorded on stage (State Inspector only).
    pub open_count: u32,
}

impl Default for AccordionStoryState {
    fn default() -> Self {
        Self {
            first_heading: String::from("What is Monoxus?"),
            disabled: false,
            item_disabled: false,
            trigger_disabled: false,
            keep_mounted: false,
            loop_focus: true,
            active_value: String::new(),
            open_count: 0,
        }
    }
}

pub fn accordion_story() -> ErasedStory {
    TypedStory::from_view(
        StoryEntryMeta {
            slug: "accordion",
            title: "Default",
            category: STORY_CATEGORY,
            description: "A set of collapsible panels with headings allowing one panel to be open at a time.",
            component_name: "Accordion",
            source_file: "ui/monoxus/site/src/stories/accordion_story.rs",
            source_line: line!(),
            substories: &[],
        },
        AccordionStoryState::default(),
        story_rsx! {
            state: |state: &AccordionStoryState, ctx|
            imports: [
                "use iconoxus::lucide::Plus;",
                "use monoxus::Accordion;",
            ],
            stage_setup: {
                let ctx_val = ctx.clone();
            },
            rsx: {
                #[story(unwrap)]
                div {
                    class: STAGE_CLASS,
                    Accordion {
                        #[story(default = false)]
                        disabled: state.disabled,
                        #[story(default = false)]
                        keep_mounted: state.keep_mounted,
                        #[story(default = true)]
                        loop_focus: state.loop_focus,
                        class: ACCORDION_ROOT_CLASS,
                        #[story(stage)]
                        on_value_change: move |next_val: String| {
                            ctx_val.update_state(|s, log| {
                                let before = format_opt_inspector(&s.active_value);
                                if !next_val.is_empty() && next_val != s.active_value {
                                    s.open_count += 1;
                                }
                                s.active_value = next_val.clone();
                                log.record_transition(
                                    0,
                                    "value_change",
                                    before,
                                    format_opt_inspector(&next_val),
                                    None,
                                );
                            });
                        },
                        Accordion::Item {
                            Accordion::Header {
                                Accordion::Trigger {
                                    class: ACCORDION_TRIGGER_CLASS,
                                    "{state.first_heading}"
                                    Plus {
                                        class: ACCORDION_ICON_CLASS,
                                        "aria-hidden": "true",
                                    }
                                }
                            }
                            Accordion::Panel {
                                class: ACCORDION_PANEL_CLASS,
                                div {
                                    class: ACCORDION_BODY_CLASS,
                                    "Monoxus is a library of high-quality headless Dioxus primitives for design systems and web or native apps."
                                }
                            }
                        }
                        Accordion::Item {
                            #[story(default = false)]
                            disabled: state.item_disabled,
                            class: ACCORDION_ITEM_DIVIDER_CLASS,
                            Accordion::Header {
                                Accordion::Trigger {
                                    class: ACCORDION_TRIGGER_CLASS,
                                    "How do I get started?"
                                    Plus {
                                        class: ACCORDION_ICON_CLASS,
                                        "aria-hidden": "true",
                                    }
                                }
                            }
                            Accordion::Panel {
                                class: ACCORDION_PANEL_CLASS,
                                div {
                                    class: ACCORDION_BODY_CLASS,
                                    "Head to the “Quick start” guide in the docs. If you’ve used unstyled libraries before, you’ll feel at home."
                                }
                            }
                        }
                        Accordion::Item {
                            class: ACCORDION_ITEM_DIVIDER_CLASS,
                            Accordion::Header {
                                Accordion::Trigger {
                                    #[story(default = false)]
                                    disabled: state.trigger_disabled,
                                    class: ACCORDION_TRIGGER_CLASS,
                                    "Can I use it for my project?"
                                    Plus {
                                        class: ACCORDION_ICON_CLASS,
                                        "aria-hidden": "true",
                                    }
                                }
                            }
                            Accordion::Panel {
                                class: ACCORDION_PANEL_CLASS,
                                div {
                                    class: ACCORDION_BODY_CLASS,
                                    "Of course! Monoxus is free and open source."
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
            (String::from("active_value"), format_opt_inspector(&s.active_value)),
            (String::from("open_count"), s.open_count.to_string()),
        ]
    })
    .with_runtime_reset(|s| {
        s.active_value.clear();
        s.open_count = 0;
    })
    .erase()
}

// ---------------------------------------------------------------------------
// 2. accordion-multiple (Open multiple panels)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Default, StoryControls)]
pub struct AccordionMultipleStoryState {
    #[story(control(label = "Disabled", library_value = false, category = "State"))]
    pub disabled: bool,
    #[story(control(
        label = "Keep Mounted",
        library_value = false,
        category = "Behavior"
    ))]
    pub keep_mounted: bool,
    /// Comma-separated open values (State Inspector only).
    pub open_values: String,
    /// Count of values-change updates recorded on stage (State Inspector only).
    pub change_count: u32,
}

pub fn accordion_multiple_story() -> ErasedStory {
    TypedStory::from_view(
        StoryEntryMeta {
            slug: "accordion-multiple",
            title: "Open multiple panels",
            category: STORY_CATEGORY,
            description: "Set multiple: true on Accordion to allow multiple panels to be expanded at the same time.",
            component_name: "Accordion",
            source_file: "ui/monoxus/site/src/stories/accordion_story.rs",
            source_line: line!(),
            substories: &[],
        },
        AccordionMultipleStoryState::default(),
        story_rsx! {
            state: |state: &AccordionMultipleStoryState, ctx|
            imports: [
                "use iconoxus::lucide::Plus;",
                "use monoxus::Accordion;",
            ],
            stage_setup: {
                let ctx_vals = ctx.clone();
            },
            rsx: {
                #[story(unwrap)]
                div {
                    class: STAGE_CLASS,
                    Accordion {
                        multiple: true,
                        #[story(default = false)]
                        disabled: state.disabled,
                        #[story(default = false)]
                        keep_mounted: state.keep_mounted,
                        class: ACCORDION_ROOT_CLASS,
                        #[story(stage)]
                        on_values_change: move |vals: Vec<String>| {
                            let joined = vals.join(", ");
                            ctx_vals.update_state(|s, log| {
                                let before = format_opt_inspector(&s.open_values);
                                s.open_values = joined.clone();
                                s.change_count += 1;
                                log.record_transition(
                                    0,
                                    "values_change",
                                    before,
                                    format_opt_inspector(&joined),
                                    None,
                                );
                            });
                        },
                        Accordion::Item {
                            Accordion::Header {
                                Accordion::Trigger {
                                    class: ACCORDION_TRIGGER_CLASS,
                                    "What is Monoxus?"
                                    Plus {
                                        class: ACCORDION_ICON_CLASS,
                                        "aria-hidden": "true",
                                    }
                                }
                            }
                            Accordion::Panel {
                                class: ACCORDION_PANEL_CLASS,
                                div {
                                    class: ACCORDION_BODY_CLASS,
                                    "Monoxus is a library of high-quality headless Dioxus primitives for design systems and web or native apps."
                                }
                            }
                        }
                        Accordion::Item {
                            class: ACCORDION_ITEM_DIVIDER_CLASS,
                            Accordion::Header {
                                Accordion::Trigger {
                                    class: ACCORDION_TRIGGER_CLASS,
                                    "How do I get started?"
                                    Plus {
                                        class: ACCORDION_ICON_CLASS,
                                        "aria-hidden": "true",
                                    }
                                }
                            }
                            Accordion::Panel {
                                class: ACCORDION_PANEL_CLASS,
                                div {
                                    class: ACCORDION_BODY_CLASS,
                                    "Head to the “Quick start” guide in the docs. If you’ve used unstyled libraries before, you’ll feel at home."
                                }
                            }
                        }
                        Accordion::Item {
                            class: ACCORDION_ITEM_DIVIDER_CLASS,
                            Accordion::Header {
                                Accordion::Trigger {
                                    class: ACCORDION_TRIGGER_CLASS,
                                    "Can I use it for my project?"
                                    Plus {
                                        class: ACCORDION_ICON_CLASS,
                                        "aria-hidden": "true",
                                    }
                                }
                            }
                            Accordion::Panel {
                                class: ACCORDION_PANEL_CLASS,
                                div {
                                    class: ACCORDION_BODY_CLASS,
                                    "Of course! Monoxus is free and open source."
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
            (String::from("open_values"), format_opt_inspector(&s.open_values)),
            (String::from("change_count"), s.change_count.to_string()),
        ]
    })
    .with_runtime_reset(|s| {
        s.open_values.clear();
        s.change_count = 0;
    })
    .erase()
}

// ---------------------------------------------------------------------------
// 3. accordion-hidden-until-found (Hidden until found)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, StoryControls)]
pub struct AccordionHiddenUntilFoundStoryState {
    #[story(control(
        label = "Hidden Until Found",
        library_value = false,
        category = "Behavior"
    ))]
    pub hidden_until_found: bool,
    #[story(control(label = "Disabled", library_value = false, category = "State"))]
    pub disabled: bool,
    /// Live mirror of the currently expanded item value (State Inspector only).
    pub active_value: String,
    /// Count of open transitions recorded on stage (State Inspector only).
    pub open_count: u32,
}

impl Default for AccordionHiddenUntilFoundStoryState {
    fn default() -> Self {
        Self {
            hidden_until_found: true,
            disabled: false,
            active_value: String::new(),
            open_count: 0,
        }
    }
}

pub fn accordion_hidden_until_found_story() -> ErasedStory {
    TypedStory::from_view(
        StoryEntryMeta {
            slug: "accordion-hidden-until-found",
            title: "Hidden until found",
            category: STORY_CATEGORY,
            description: "Hides closed panels with hidden=\"until-found\" so browser find-in-page (Ctrl+F / Cmd+F) searches their contents and reveals matching panels automatically.",
            component_name: "Accordion",
            source_file: "ui/monoxus/site/src/stories/accordion_story.rs",
            source_line: line!(),
            substories: &[],
        },
        AccordionHiddenUntilFoundStoryState::default(),
        story_rsx! {
            state: |state: &AccordionHiddenUntilFoundStoryState, ctx|
            imports: [
                "use iconoxus::lucide::Plus;",
                "use monoxus::Accordion;",
            ],
            stage_setup: {
                let ctx_val = ctx.clone();
            },
            rsx: {
                #[story(unwrap)]
                div {
                    class: STAGE_CLASS,
                    Accordion {
                        #[story(default = false)]
                        hidden_until_found: state.hidden_until_found,
                        #[story(default = false)]
                        disabled: state.disabled,
                        class: ACCORDION_ROOT_CLASS,
                        #[story(stage)]
                        on_value_change: move |next_val: String| {
                            ctx_val.update_state(|s, log| {
                                let before = format_opt_inspector(&s.active_value);
                                if !next_val.is_empty() && next_val != s.active_value {
                                    s.open_count += 1;
                                }
                                s.active_value = next_val.clone();
                                log.record_transition(
                                    0,
                                    "value_change",
                                    before,
                                    format_opt_inspector(&next_val),
                                    None,
                                );
                            });
                        },
                        Accordion::Item {
                            Accordion::Header {
                                Accordion::Trigger {
                                    class: ACCORDION_TRIGGER_CLASS,
                                    "How long does shipping take?"
                                    Plus {
                                        class: ACCORDION_ICON_CLASS,
                                        "aria-hidden": "true",
                                    }
                                }
                            }
                            Accordion::Panel {
                                class: ACCORDION_PANEL_CLASS,
                                div {
                                    class: ACCORDION_BODY_CLASS,
                                    "Standard shipping takes 3–5 business days. Express delivery arrives in 1–2 business days."
                                }
                            }
                        }
                        Accordion::Item {
                            class: ACCORDION_ITEM_DIVIDER_CLASS,
                            Accordion::Header {
                                Accordion::Trigger {
                                    class: ACCORDION_TRIGGER_CLASS,
                                    "What is your return policy?"
                                    Plus {
                                        class: ACCORDION_ICON_CLASS,
                                        "aria-hidden": "true",
                                    }
                                }
                            }
                            Accordion::Panel {
                                class: ACCORDION_PANEL_CLASS,
                                div {
                                    class: ACCORDION_BODY_CLASS,
                                    "You can return any item within 30 days of delivery. Opened items may be subject to a 10% restocking fee."
                                }
                            }
                        }
                        Accordion::Item {
                            class: ACCORDION_ITEM_DIVIDER_CLASS,
                            Accordion::Header {
                                Accordion::Trigger {
                                    class: ACCORDION_TRIGGER_CLASS,
                                    "Do you ship internationally?"
                                    Plus {
                                        class: ACCORDION_ICON_CLASS,
                                        "aria-hidden": "true",
                                    }
                                }
                            }
                            Accordion::Panel {
                                class: ACCORDION_PANEL_CLASS,
                                div {
                                    class: ACCORDION_BODY_CLASS,
                                    "Yes, we ship to over 40 countries. International orders typically arrive within 7–14 business days."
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
            (String::from("active_value"), format_opt_inspector(&s.active_value)),
            (String::from("open_count"), s.open_count.to_string()),
        ]
    })
    .with_runtime_reset(|s| {
        s.active_value.clear();
        s.open_count = 0;
    })
    .erase()
}
