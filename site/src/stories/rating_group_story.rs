use dioxus::prelude::*;
use iconoxus::lucide::Star;
use monoxus::RatingGroup;
use storybooxus::storycore::{StoryControls, StoryEntryMeta};
use storybooxus::{ErasedStory, TypedStory, story_rsx};

use super::shared::STORY_CATEGORY;
use super::{STAGE_CLASS, story_presentation};

const CONTAINER_CLASS: &str = "flex flex-col items-center gap-3";
const ROOT_CLASS: &str = "inline-flex items-center gap-1 rounded-button border border-border-card bg-background-alt px-3 py-2 outline-none focus-visible:ring-2 focus-visible:ring-foreground data-[disabled]:cursor-not-allowed data-[disabled]:opacity-50 data-[invalid]:border-destructive";
const ITEM_CLASS: &str = "relative inline-flex h-7 w-7 cursor-pointer items-center justify-center text-xl leading-none select-none transition-transform hover:scale-105 data-[disabled]:cursor-not-allowed data-[disabled]:hover:scale-100";
const READOUT_CLASS: &str = "text-xs text-muted-foreground";

const RENDER_ITEMS_HEADLESS: &str = "move |items: Vec<RatingGroup::ItemData>| rsx! {\n    for item in items {\n        RatingGroup::Item {\n            index: item.index,\n            match item.state {\n                RatingGroup::ItemState::Active => rsx! { Star { fill: \"currentColor\", \"aria-hidden\": \"true\" } },\n                RatingGroup::ItemState::Partial => rsx! { Star { fill: \"currentColor\", \"aria-hidden\": \"true\" } },\n                RatingGroup::ItemState::Inactive => rsx! { Star { \"aria-hidden\": \"true\" } },\n            }\n        }\n    }\n}";

/// Returns all `Rating Group` Storybooxus stories in catalog order.
pub fn stories() -> Vec<ErasedStory> {
    vec![rating_group_story(), rating_group_half_stars_story()]
}

// ---------------------------------------------------------------------------
// 1. rating-group (Default — Hero)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, StoryControls)]
pub struct RatingGroupStoryState {
    #[story(control(label = "Allow Half", library_value = false, category = "Behavior"))]
    pub allow_half: bool,
    #[story(control(label = "Hover Preview", library_value = true, category = "Behavior"))]
    pub hover_preview: bool,
    #[story(control(label = "Disabled", library_value = false, category = "State"))]
    pub disabled: bool,
    #[story(control(label = "Read Only", library_value = false, category = "State"))]
    pub read_only: bool,
    #[story(control(label = "Required", library_value = false, category = "State"))]
    pub required: bool,
    #[story(control(label = "Invalid", library_value = false, category = "State"))]
    pub invalid: bool,
    /// Live committed rating value (State Inspector only).
    pub live_value: f64,
    /// Number of value changes observed (State Inspector only).
    pub change_count: u32,
}

impl Default for RatingGroupStoryState {
    fn default() -> Self {
        Self {
            allow_half: false,
            hover_preview: true,
            disabled: false,
            read_only: false,
            required: false,
            invalid: false,
            live_value: 3.0,
            change_count: 0,
        }
    }
}

pub fn rating_group_story() -> ErasedStory {
    TypedStory::from_view(
        StoryEntryMeta {
            slug: "rating-group",
            title: "Default",
            category: STORY_CATEGORY,
            description: "Five-star slider rating control with keyboard navigation, hover preview, and accessible fill states.",
            component_name: "Rating Group",
            source_file: "ui/monoxus/site/src/stories/rating_group_story.rs",
            source_line: line!(),
            substories: &[],
        },
        RatingGroupStoryState::default(),
        story_rsx! {
            state: |state: &RatingGroupStoryState, ctx|
            imports: [
                "use iconoxus::lucide::Star;",
                "use monoxus::RatingGroup;",
            ],
            stage_setup: {
                let ctx_change = ctx.clone();
                let mut rating = use_signal(|| 3.0_f64);
            },
            rsx: {
                #[story(unwrap)]
                div {
                    class: STAGE_CLASS,
                    #[story(unwrap)]
                    div {
                        class: CONTAINER_CLASS,
                        RatingGroup {
                            default_value: 3.0,
                            #[story(default = 5)]
                            max: 5,
                            #[story(default = false)]
                            allow_half: state.allow_half,
                            #[story(default = true)]
                            hover_preview: state.hover_preview,
                            #[story(default = false)]
                            disabled: state.disabled,
                            #[story(default = false)]
                            read_only: state.read_only,
                            #[story(default = false)]
                            required: state.required,
                            #[story(default_if = !state.invalid, code = "true")]
                            invalid: if state.invalid { Some(true) } else { None },
                            class: ROOT_CLASS,
                            #[story(stage)]
                            on_value_change: move |next: f64| {
                                rating.set(next);
                                ctx_change.update_state(|s, log| {
                                    let before = format!("{:.1}", s.live_value);
                                    s.live_value = next;
                                    s.change_count += 1;
                                    log.record_transition(
                                        0,
                                        "value_change",
                                        before,
                                        format!("{next:.1}"),
                                        None,
                                    );
                                });
                            },
                            #[story(code = RENDER_ITEMS_HEADLESS)]
                            render_items: move |items: Vec<RatingGroup::ItemData>| rsx! {
                                for item in items {
                                    RatingGroup::Item {
                                        key: "{item.index}",
                                        index: item.index,
                                        class: ITEM_CLASS,
                                        match item.state {
                                            RatingGroup::ItemState::Active => rsx! {
                                                Star { class: "h-5 w-5 text-foreground", fill: "currentColor", "aria-hidden": "true" }
                                            },
                                            RatingGroup::ItemState::Partial => rsx! {
                                                span { class: "relative inline-flex h-5 w-5 text-muted-foreground/35",
                                                    Star { class: "h-5 w-5", fill: "currentColor", "aria-hidden": "true" }
                                                    span {
                                                        class: "absolute inset-0 overflow-hidden text-foreground",
                                                        style: "width: 50%;",
                                                        Star { class: "h-5 w-5 shrink-0", fill: "currentColor", "aria-hidden": "true" }
                                                    }
                                                }
                                            },
                                            RatingGroup::ItemState::Inactive => rsx! {
                                                Star { class: "h-5 w-5 text-muted-foreground/35", fill: "currentColor", "aria-hidden": "true" }
                                            },
                                        }
                                    }
                                }
                            },
                        }
                        #[story(stage)]
                        p { class: READOUT_CLASS,
                            "Rating: "
                            span { class: "font-medium text-foreground", "{rating():.1} / 5.0" }
                        }
                    }
                }
            }
        },
    )
    .with_state_inspector(|state| {
        vec![
            ("live_value".into(), format!("{:.1}", state.live_value)),
            ("change_count".into(), state.change_count.to_string()),
        ]
    })
    .with_runtime_reset(|state| {
        state.live_value = 3.0;
        state.change_count = 0;
    })
    .with_default_presentation(story_presentation())
    .erase()
}

// ---------------------------------------------------------------------------
// 2. rating-group-half-stars (Half stars)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, StoryControls)]
pub struct RatingGroupHalfStarsStoryState {
    #[story(control(label = "Hover Preview", library_value = true, category = "Behavior"))]
    pub hover_preview: bool,
    #[story(control(label = "Disabled", library_value = false, category = "State"))]
    pub disabled: bool,
    /// Live committed rating value (State Inspector only).
    pub live_value: f64,
    /// Number of value changes observed (State Inspector only).
    pub change_count: u32,
}

impl Default for RatingGroupHalfStarsStoryState {
    fn default() -> Self {
        Self {
            hover_preview: true,
            disabled: false,
            live_value: 3.5,
            change_count: 0,
        }
    }
}

pub fn rating_group_half_stars_story() -> ErasedStory {
    TypedStory::from_view(
        StoryEntryMeta {
            slug: "rating-group-half-stars",
            title: "Half stars",
            category: STORY_CATEGORY,
            description: "Half-star precision rating group supporting 0.5-step pointer hit testing, keyboard increments, and partial star fill.",
            component_name: "Rating Group",
            source_file: "ui/monoxus/site/src/stories/rating_group_story.rs",
            source_line: line!(),
            substories: &[],
        },
        RatingGroupHalfStarsStoryState::default(),
        story_rsx! {
            state: |state: &RatingGroupHalfStarsStoryState, ctx|
            imports: [
                "use iconoxus::lucide::Star;",
                "use monoxus::RatingGroup;",
            ],
            stage_setup: {
                let ctx_change = ctx.clone();
                let mut rating = use_signal(|| 3.5_f64);
            },
            rsx: {
                #[story(unwrap)]
                div {
                    class: STAGE_CLASS,
                    #[story(unwrap)]
                    div {
                        class: CONTAINER_CLASS,
                        RatingGroup {
                            default_value: 3.5,
                            #[story(default = 5)]
                            max: 5,
                            allow_half: true,
                            #[story(default = true)]
                            hover_preview: state.hover_preview,
                            #[story(default = false)]
                            disabled: state.disabled,
                            class: ROOT_CLASS,
                            #[story(stage)]
                            on_value_change: move |next: f64| {
                                rating.set(next);
                                ctx_change.update_state(|s, log| {
                                    let before = format!("{:.1}", s.live_value);
                                    s.live_value = next;
                                    s.change_count += 1;
                                    log.record_transition(
                                        0,
                                        "value_change",
                                        before,
                                        format!("{next:.1}"),
                                        None,
                                    );
                                });
                            },
                            #[story(code = RENDER_ITEMS_HEADLESS)]
                            render_items: move |items: Vec<RatingGroup::ItemData>| rsx! {
                                for item in items {
                                    RatingGroup::Item {
                                        key: "{item.index}",
                                        index: item.index,
                                        class: ITEM_CLASS,
                                        match item.state {
                                            RatingGroup::ItemState::Active => rsx! {
                                                Star { class: "h-5 w-5 text-foreground", fill: "currentColor", "aria-hidden": "true" }
                                            },
                                            RatingGroup::ItemState::Partial => rsx! {
                                                span { class: "relative inline-flex h-5 w-5 text-muted-foreground/35",
                                                    Star { class: "h-5 w-5", fill: "currentColor", "aria-hidden": "true" }
                                                    span {
                                                        class: "absolute inset-0 overflow-hidden text-foreground",
                                                        style: "width: 50%;",
                                                        Star { class: "h-5 w-5 shrink-0", fill: "currentColor", "aria-hidden": "true" }
                                                    }
                                                }
                                            },
                                            RatingGroup::ItemState::Inactive => rsx! {
                                                Star { class: "h-5 w-5 text-muted-foreground/35", fill: "currentColor", "aria-hidden": "true" }
                                            },
                                        }
                                    }
                                }
                            },
                        }
                        #[story(stage)]
                        p { class: READOUT_CLASS,
                            "Rating: "
                            span { class: "font-medium text-foreground", "{rating():.1} / 5.0" }
                        }
                    }
                }
            }
        },
    )
    .with_state_inspector(|state| {
        vec![
            ("live_value".into(), format!("{:.1}", state.live_value)),
            ("change_count".into(), state.change_count.to_string()),
        ]
    })
    .with_runtime_reset(|state| {
        state.live_value = 3.5;
        state.change_count = 0;
    })
    .with_default_presentation(story_presentation())
    .erase()
}
