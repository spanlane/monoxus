use std::time::Duration;

use dioxus::prelude::*;
use monoxus::Toast;
use storybooxus::storycore::{StoryControls, StoryEntryMeta};
use storybooxus::{ErasedStory, TypedStory, story_rsx};

use super::{
    CLOSE_BUTTON_CLASS, TOAST_CARD_BOTTOM_CLASS, TOAST_CONTENT_CLASS, TOAST_DESCRIPTION_CLASS,
    TOAST_TEXT_COL_CLASS, TOAST_TITLE_CLASS, TRIGGER_BUTTON_CLASS, VIEWPORT_BOTTOM_RIGHT_CLASS,
};
use crate::stories::shared::STORY_CATEGORY;
use crate::stories::{STAGE_CLASS, story_presentation};

// ---------------------------------------------------------------------------
// 5. toast-promise ("Promise")
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Default, StoryControls)]
pub struct ToastPromiseStoryState {}

/// Trigger button spawning a 2-second async `manager.promise_options(...)` toast lifecycle.
#[component]
pub fn ToastPromiseTrigger() -> Element {
    let manager = Toast::use_manager();
    let mut attempt = use_signal(|| 0usize);

    rsx! {
        button {
            r#type: "button",
            class: TRIGGER_BUTTON_CLASS,
            onclick: move |_| {
                let next = attempt() + 1;
                attempt.set(next);
                let manager = manager.clone();
                let should_succeed = !next.is_multiple_of(3);
                spawn(async move {
                    let _ = manager
                        .promise_options(
                            async move {
                                futures_timer::Delay::new(Duration::from_secs(2)).await;
                                if should_succeed {
                                    Ok(String::from("operation completed"))
                                } else {
                                    Err(String::from("operation failed"))
                                }
                            },
                            "Loading data...",
                            |data: &String| format!("Success: {data}"),
                            |err: &String| format!("Error: {err}"),
                        )
                        .await;
                });
            },
            "Run promise"
        }
    }
}

/// Stacked toast list for the Promise demo.
#[component]
pub fn ToastPromiseList() -> Element {
    let manager = Toast::use_manager();
    let toasts = manager.toasts();

    rsx! {
        for item in toasts {
            Toast {
                key: "{item.id}",
                id: item.id,
                toast_type: item.toast_type,
                phase: item.phase,
                content_generation: item.content_generation,
                class: TOAST_CARD_BOTTOM_CLASS,
                Toast::Content {
                    class: TOAST_CONTENT_CLASS,
                    div {
                        class: TOAST_TEXT_COL_CLASS,
                        Toast::Title { class: TOAST_TITLE_CLASS }
                        Toast::Description { class: TOAST_DESCRIPTION_CLASS }
                    }
                    Toast::Close {
                        class: CLOSE_BUTTON_CLASS,
                        "Dismiss"
                    }
                }
            }
        }
    }
}

pub fn toast_promise_story() -> ErasedStory {
    TypedStory::from_view(
        StoryEntryMeta {
            slug: "toast-promise",
            title: "Promise",
            category: STORY_CATEGORY,
            description: "Track an asynchronous future through loading, success, and error states with Toast::Manager::promise_options.",
            component_name: "Toast",
            source_file: "ui/monoxus/site/src/stories/toast_story/demos.rs",
            source_line: line!(),
            substories: &[],
        },
        ToastPromiseStoryState::default(),
        story_rsx! {
            state: |_state: &ToastPromiseStoryState, _ctx|
            imports: [
                "use monoxus::Toast;",
                "use monoxus_site::stories::toast_story::{ToastPromiseList, ToastPromiseTrigger};",
            ],
            stage_setup: {
                let manager = use_hook(Toast::create_manager);
            },
            rsx: {
                #[story(unwrap)]
                div {
                    class: STAGE_CLASS,
                    Toast::Provider {
                        #[story(stage)]
                        toast_manager: manager.clone(),
                        ToastPromiseTrigger {}
                        Toast::Portal {
                            Toast::Viewport {
                                class: VIEWPORT_BOTTOM_RIGHT_CLASS,
                                ToastPromiseList {}
                            }
                        }
                    }
                }
            }
        },
    )
    .with_default_presentation(story_presentation())
    .erase()
}

// ---------------------------------------------------------------------------
// 6. toast-custom ("Custom")
// ---------------------------------------------------------------------------

/// Custom typed payload attached to a toast via `Toast::Options::with_data`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CustomToastData {
    pub user_id: String,
}

#[derive(Debug, Clone, PartialEq, Default, StoryControls)]
pub struct ToastCustomStoryState {}

/// Trigger button dispatching a toast with typed `CustomToastData`.
#[component]
pub fn ToastCustomTrigger() -> Element {
    let manager = Toast::use_manager();

    rsx! {
        button {
            r#type: "button",
            class: TRIGGER_BUTTON_CLASS,
            onclick: move |_| {
                manager.add(
                    "Toast with custom data",
                    Some(Toast::Options::new().with_data(CustomToastData {
                        user_id: String::from("123"),
                    })),
                );
            },
            "Create custom toast"
        }
    }
}

/// Stacked toast list reading `item.data_ref::<CustomToastData>()` inside `Toast::Description`.
#[component]
pub fn ToastCustomList() -> Element {
    let manager = Toast::use_manager();
    let toasts = manager.toasts();

    rsx! {
        for item in toasts {
            Toast {
                key: "{item.id}",
                id: item.id,
                toast_type: item.toast_type,
                phase: item.phase,
                content_generation: item.content_generation,
                class: TOAST_CARD_BOTTOM_CLASS,
                Toast::Content {
                    class: TOAST_CONTENT_CLASS,
                    div {
                        class: TOAST_TEXT_COL_CLASS,
                        Toast::Title { class: TOAST_TITLE_CLASS, "{item.title}" }
                        if let Some(custom) = item.data_ref::<CustomToastData>() {
                            Toast::Description {
                                class: TOAST_DESCRIPTION_CLASS,
                                "data.userId is {custom.user_id}"
                            }
                        } else {
                            Toast::Description { class: TOAST_DESCRIPTION_CLASS }
                        }
                    }
                    Toast::Close {
                        class: CLOSE_BUTTON_CLASS,
                        "Dismiss"
                    }
                }
            }
        }
    }
}

pub fn toast_custom_story() -> ErasedStory {
    TypedStory::from_view(
        StoryEntryMeta {
            slug: "toast-custom",
            title: "Custom",
            category: STORY_CATEGORY,
            description: "Attach type-erased custom payloads via Toast::Options::with_data and downcast them with item.data_ref::<T>() during rendering.",
            component_name: "Toast",
            source_file: "ui/monoxus/site/src/stories/toast_story/demos.rs",
            source_line: line!(),
            substories: &[],
        },
        ToastCustomStoryState::default(),
        story_rsx! {
            state: |_state: &ToastCustomStoryState, _ctx|
            imports: [
                "use monoxus::Toast;",
                "use monoxus_site::stories::toast_story::{ToastCustomList, ToastCustomTrigger};",
            ],
            stage_setup: {
                let manager = use_hook(Toast::create_manager);
            },
            rsx: {
                #[story(unwrap)]
                div {
                    class: STAGE_CLASS,
                    Toast::Provider {
                        #[story(stage)]
                        toast_manager: manager.clone(),
                        ToastCustomTrigger {}
                        Toast::Portal {
                            Toast::Viewport {
                                class: VIEWPORT_BOTTOM_RIGHT_CLASS,
                                ToastCustomList {}
                            }
                        }
                    }
                }
            }
        },
    )
    .with_default_presentation(story_presentation())
    .erase()
}

// ---------------------------------------------------------------------------
// 7. toast-deduplicate ("Deduplicated toast")
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Default, StoryControls)]
pub struct ToastDeduplicateStoryState {}

/// Trigger button upserting fixed `Toast::Id(1)` to replay the pulse animation on repeat clicks.
#[component]
pub fn ToastDeduplicateTrigger() -> Element {
    let manager = Toast::use_manager();

    rsx! {
        button {
            r#type: "button",
            class: TRIGGER_BUTTON_CLASS,
            onclick: move |_| {
                manager.add(
                    "Draft saved",
                    Some(
                        Toast::Options::new()
                            .with_id(Toast::Id(1))
                            .with_description(
                                "Click again while it is visible to replay the pulse.",
                            ),
                    ),
                );
            },
            "Save draft"
        }
    }
}

/// Stacked toast list alternating `animate-toast-pulse-odd` and `animate-toast-pulse-even` by `item.update_key`.
#[component]
pub fn ToastDeduplicateList() -> Element {
    let manager = Toast::use_manager();
    let toasts = manager.toasts();

    rsx! {
        for item in toasts {
            Toast {
                key: "{item.id}",
                id: item.id,
                toast_type: item.toast_type,
                phase: item.phase,
                content_generation: item.content_generation,
                class: match item.update_key {
                    0 => TOAST_CARD_BOTTOM_CLASS.to_string(),
                    k if k.is_multiple_of(2) => {
                        format!("{TOAST_CARD_BOTTOM_CLASS} animate-toast-pulse-even")
                    }
                    _ => format!("{TOAST_CARD_BOTTOM_CLASS} animate-toast-pulse-odd"),
                },
                Toast::Content {
                    class: TOAST_CONTENT_CLASS,
                    div {
                        class: TOAST_TEXT_COL_CLASS,
                        Toast::Title { class: TOAST_TITLE_CLASS }
                        Toast::Description { class: TOAST_DESCRIPTION_CLASS }
                    }
                    Toast::Close {
                        class: CLOSE_BUTTON_CLASS,
                        "Dismiss"
                    }
                }
            }
        }
    }
}

pub fn toast_deduplicate_story() -> ErasedStory {
    TypedStory::from_view(
        StoryEntryMeta {
            slug: "toast-deduplicate",
            title: "Deduplicated toast",
            category: STORY_CATEGORY,
            description: "Deduplicate repeated triggers by reusing a fixed Toast::Id and alternating pulse keyframes on item.update_key.",
            component_name: "Toast",
            source_file: "ui/monoxus/site/src/stories/toast_story/demos.rs",
            source_line: line!(),
            substories: &[],
        },
        ToastDeduplicateStoryState::default(),
        story_rsx! {
            state: |_state: &ToastDeduplicateStoryState, _ctx|
            imports: [
                "use monoxus::Toast;",
                "use monoxus_site::stories::toast_story::{ToastDeduplicateList, ToastDeduplicateTrigger};",
            ],
            stage_setup: {
                let manager = use_hook(Toast::create_manager);
            },
            rsx: {
                #[story(unwrap)]
                div {
                    class: STAGE_CLASS,
                    Toast::Provider {
                        #[story(stage)]
                        toast_manager: manager.clone(),
                        ToastDeduplicateTrigger {}
                        Toast::Portal {
                            Toast::Viewport {
                                class: VIEWPORT_BOTTOM_RIGHT_CLASS,
                                ToastDeduplicateList {}
                            }
                        }
                    }
                }
            }
        },
    )
    .with_default_presentation(story_presentation())
    .erase()
}

// ---------------------------------------------------------------------------
// 8. toast-varying-heights ("Varying heights")
// ---------------------------------------------------------------------------

const VARYING_HEIGHT_DESCRIPTIONS: [&str; 4] = [
    "Short message.",
    "A bit longer message that spans two lines.",
    "This is a longer description that intentionally takes more vertical space to demonstrate stacking with varying heights.",
    "An even longer description that should span multiple lines so we can verify the clamped collapsed height and smooth expansion animation when hovering or focusing the viewport.",
];

#[derive(Debug, Clone, PartialEq, Default, StoryControls)]
pub struct ToastVaryingHeightsStoryState {}

/// Trigger button cycling 4 descriptions of varying line lengths.
#[component]
pub fn ToastVaryingHeightsTrigger() -> Element {
    let manager = Toast::use_manager();
    let mut count = use_signal(|| 0usize);

    rsx! {
        button {
            r#type: "button",
            class: TRIGGER_BUTTON_CLASS,
            onclick: move |_| {
                let next = count() + 1;
                count.set(next);
                let desc = VARYING_HEIGHT_DESCRIPTIONS[(next - 1) % VARYING_HEIGHT_DESCRIPTIONS.len()];
                manager.add(
                    format!("Toast {next} created"),
                    Some(Toast::Options::new().with_description(desc)),
                );
            },
            "Create varying height toast"
        }
    }
}

/// Stacked toast list demonstrating `--toast-frontmost-height` clamping and `data-[behind]` opacity transitions.
#[component]
pub fn ToastVaryingHeightsList() -> Element {
    let manager = Toast::use_manager();
    let toasts = manager.toasts();

    rsx! {
        for item in toasts {
            Toast {
                key: "{item.id}",
                id: item.id,
                toast_type: item.toast_type,
                phase: item.phase,
                content_generation: item.content_generation,
                class: TOAST_CARD_BOTTOM_CLASS,
                Toast::Content {
                    class: TOAST_CONTENT_CLASS,
                    div {
                        class: TOAST_TEXT_COL_CLASS,
                        Toast::Title { class: TOAST_TITLE_CLASS }
                        Toast::Description { class: TOAST_DESCRIPTION_CLASS }
                    }
                    Toast::Close {
                        class: CLOSE_BUTTON_CLASS,
                        "Dismiss"
                    }
                }
            }
        }
    }
}

pub fn toast_varying_heights_story() -> ErasedStory {
    TypedStory::from_view(
        StoryEntryMeta {
            slug: "toast-varying-heights",
            title: "Varying heights",
            category: STORY_CATEGORY,
            description: "Cycle toasts of varying line lengths to demonstrate ResizeObserver height measurement, --toast-frontmost-height collapsed clamping, and smooth stack expansion.",
            component_name: "Toast",
            source_file: "ui/monoxus/site/src/stories/toast_story/demos.rs",
            source_line: line!(),
            substories: &[],
        },
        ToastVaryingHeightsStoryState::default(),
        story_rsx! {
            state: |_state: &ToastVaryingHeightsStoryState, _ctx|
            imports: [
                "use monoxus::Toast;",
                "use monoxus_site::stories::toast_story::{ToastVaryingHeightsList, ToastVaryingHeightsTrigger};",
            ],
            stage_setup: {
                let manager = use_hook(Toast::create_manager);
            },
            rsx: {
                #[story(unwrap)]
                div {
                    class: STAGE_CLASS,
                    Toast::Provider {
                        #[story(stage)]
                        toast_manager: manager.clone(),
                        ToastVaryingHeightsTrigger {}
                        Toast::Portal {
                            Toast::Viewport {
                                class: VIEWPORT_BOTTOM_RIGHT_CLASS,
                                ToastVaryingHeightsList {}
                            }
                        }
                    }
                }
            }
        },
    )
    .with_default_presentation(story_presentation())
    .erase()
}
