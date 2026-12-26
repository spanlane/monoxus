use std::time::Duration;

use dioxus::prelude::*;
use iconoxus::lucide::{ExternalLink, LoaderCircle, Sparkles};
use monoxus::Button;
use storybooxus::storycore::{
    EventKind, StoryControls, StoryEntryMeta, StoryScenario, VerifyAssertion, VerifyStep,
};
use storybooxus::{ErasedStory, TypedStory, story_rsx};

use super::shared::STORY_CATEGORY;
use super::{STAGE_CLASS, story_presentation};

/// `/docs` `button_demo.rs` primary button classes plus focus ring and busy affordances.
pub const BUTTON_CLASS: &str = "inline-flex h-10 items-center justify-center gap-2 rounded-button bg-dark px-4 text-sm font-medium text-background shadow-btn transition-colors hover:bg-dark/90 active:bg-dark/80 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-foreground focus-visible:ring-offset-2 focus-visible:ring-offset-background disabled:pointer-events-none disabled:opacity-50 aria-[disabled=true]:opacity-50 aria-[busy=true]:cursor-wait aria-[busy=true]:opacity-80";

/// `/docs` `button_demo.rs` outline link button classes.
pub const LINK_BUTTON_CLASS: &str = "inline-flex h-10 items-center justify-center gap-1.5 rounded-button border border-border-card bg-background-alt px-4 text-sm font-medium text-foreground-alt shadow-mini transition-colors hover:bg-muted hover:text-foreground active:bg-muted focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-foreground focus-visible:ring-offset-2 focus-visible:ring-offset-background aria-disabled:pointer-events-none aria-disabled:opacity-50";

const LINK_HREF: &str = "https://github.com/spanlane/monoxus";

// ---------------------------------------------------------------------------
// button (Default)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, StoryControls)]
pub struct ButtonStoryState {
    #[story(control(
        label = "Label",
        binding = "children",
        library_value = "Continue",
        category = "Content"
    ))]
    pub label: String,
    #[story(control(label = "Disabled", library_value = false, category = "State"))]
    pub disabled: bool,
    #[story(control(label = "Pending", library_value = false, category = "State"))]
    pub pending: bool,
    #[story(control(
        label = "Focusable When Disabled",
        library_value = false,
        category = "Behavior"
    ))]
    pub focusable_when_disabled: bool,
    /// Unmarked runtime counter intentionally untouched by `reset_controls()`.
    pub clicks: u32,
}

impl Default for ButtonStoryState {
    fn default() -> Self {
        Self {
            label: String::from("Continue"),
            disabled: false,
            pending: false,
            focusable_when_disabled: false,
            clicks: 0,
        }
    }
}

pub fn button_story() -> ErasedStory {
    TypedStory::from_view(
        StoryEntryMeta {
            slug: "button",
            title: "Default",
            category: STORY_CATEGORY,
            description: "Headless polymorphic button with disabled, pending, and focusable-when-disabled states.",
            component_name: "Button",
            source_file: "ui/monoxus/site/src/stories/button_story.rs",
            source_line: line!(),
            substories: &[],
        },
        ButtonStoryState::default(),
        story_rsx! {
            state: |state: &ButtonStoryState, ctx|
            imports: [
                "use monoxus::Button;",
                "use iconoxus::lucide::LoaderCircle;",
            ],
            stage_setup: {
                let ctx_press = ctx.clone();
            },
            rsx: {
                #[story(unwrap)]
                div {
                    class: STAGE_CLASS,
                    Button {
                        #[story(default = false)]
                        disabled: state.disabled,
                        #[story(default = false)]
                        pending: state.pending,
                        #[story(default = false)]
                        focusable_when_disabled: state.focusable_when_disabled,
                        class: BUTTON_CLASS,
                        #[story(stage)]
                        on_press: move |_| {
                            ctx_press.update_state(|st, log| {
                                if st.disabled || st.pending {
                                    return;
                                }
                                let before = st.clicks.to_string();
                                st.clicks = st.clicks.saturating_add(1);
                                log.record_transition(
                                    0,
                                    "press",
                                    before,
                                    st.clicks.to_string(),
                                    Some(String::from("button pressed")),
                                );
                            });
                        },
                        if state.pending {
                            LoaderCircle { class: "h-4 w-4 animate-spin", "aria-hidden": "true" }
                        }
                        "{state.label}"
                    }
                }
            }
        },
    )
    .with_default_presentation(story_presentation())
    .with_state_inspector(|s| vec![(String::from("clicks"), s.clicks.to_string())])
    .with_runtime_reset(|s| s.clicks = 0)
    .with_action("press", |state, log| {
        if state.disabled || state.pending {
            log.record(
                0,
                EventKind::Interaction,
                "press-blocked",
                Some(String::from("button disabled or pending")),
            );
            return Ok(());
        }
        let before = state.clicks.to_string();
        state.clicks = state.clicks.saturating_add(1);
        log.record_transition(
            0,
            "press",
            before,
            state.clicks.to_string(),
            Some(String::from("button pressed")),
        );
        Ok(())
    })
    .with_scenarios([StoryScenario::new("click-logs-press")
        .with_step(VerifyStep::InvokeAction(String::from("press")))
        .with_assertion(VerifyAssertion::EventLogged {
            name: String::from("press"),
            min_count: 1,
        })
        .with_assertion(VerifyAssertion::LastStateAfterEquals(String::from("1")))])
    .erase()
}

// ---------------------------------------------------------------------------
// button-link (As Link)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, StoryControls)]
pub struct ButtonLinkStoryState {
    #[story(control(
        label = "Label",
        binding = "children",
        library_value = "GitHub",
        category = "Content"
    ))]
    pub label: String,
    #[story(control(label = "Disabled", library_value = false, category = "State"))]
    pub disabled: bool,
}

impl Default for ButtonLinkStoryState {
    fn default() -> Self {
        Self {
            label: String::from("GitHub"),
            disabled: false,
        }
    }
}

pub fn button_link_story() -> ErasedStory {
    TypedStory::from_view(
        StoryEntryMeta {
            slug: "button-link",
            title: "As link",
            category: STORY_CATEGORY,
            description: "Button rendered as a polymorphic anchor with href, target, and rel.",
            component_name: "Button",
            source_file: "ui/monoxus/site/src/stories/button_story.rs",
            source_line: line!(),
            substories: &[],
        },
        ButtonLinkStoryState::default(),
        story_rsx! {
            state: |state: &ButtonLinkStoryState, _ctx|
            imports: [
                "use monoxus::Button;",
                "use iconoxus::lucide::ExternalLink;",
            ],
            rsx: {
                #[story(unwrap)]
                div {
                    class: STAGE_CLASS,
                    Button {
                        #[story(eval)]
                        href: LINK_HREF,
                        target: "_blank",
                        rel: "noopener noreferrer",
                        #[story(default = false)]
                        disabled: state.disabled,
                        class: LINK_BUTTON_CLASS,
                        "{state.label}"
                        ExternalLink { class: "h-3.5 w-3.5 text-muted-foreground", "aria-hidden": "true" }
                    }
                }
            }
        },
    )
    .with_default_presentation(story_presentation())
    .erase()
}

// ---------------------------------------------------------------------------
// button-icon (With Icon)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, StoryControls)]
pub struct ButtonIconStoryState {
    #[story(control(
        label = "Label",
        binding = "children",
        library_value = "Generate",
        category = "Content"
    ))]
    pub label: String,
    #[story(control(label = "Disabled", library_value = false, category = "State"))]
    pub disabled: bool,
    #[story(control(label = "Pending", library_value = false, category = "State"))]
    pub pending: bool,
}

impl Default for ButtonIconStoryState {
    fn default() -> Self {
        Self {
            label: String::from("Generate"),
            disabled: false,
            pending: false,
        }
    }
}

pub fn button_icon_story() -> ErasedStory {
    TypedStory::from_view(
        StoryEntryMeta {
            slug: "button-icon",
            title: "With icon",
            category: STORY_CATEGORY,
            description: "Button with a leading icon that swaps to a spinner while pending.",
            component_name: "Button",
            source_file: "ui/monoxus/site/src/stories/button_story.rs",
            source_line: line!(),
            substories: &[],
        },
        ButtonIconStoryState::default(),
        story_rsx! {
            state: |state: &ButtonIconStoryState, _ctx|
            imports: [
                "use monoxus::Button;",
                "use iconoxus::lucide::{LoaderCircle, Sparkles};",
            ],
            rsx: {
                #[story(unwrap)]
                div {
                    class: STAGE_CLASS,
                    Button {
                        #[story(default = false)]
                        disabled: state.disabled,
                        #[story(default = false)]
                        pending: state.pending,
                        class: BUTTON_CLASS,
                        if state.pending {
                            LoaderCircle { class: "h-4 w-4 animate-spin", "aria-hidden": "true" }
                        } else {
                            Sparkles { class: "h-4 w-4", "aria-hidden": "true" }
                        }
                        "{state.label}"
                    }
                }
            }
        },
    )
    .with_default_presentation(story_presentation())
    .erase()
}

// ---------------------------------------------------------------------------
// button-async (Async Action)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, StoryControls)]
pub struct ButtonAsyncStoryState {
    #[story(control(
        label = "Label",
        binding = "children",
        library_value = "Save changes",
        category = "Content"
    ))]
    pub label: String,
    #[story(control(label = "Disabled", library_value = false, category = "State"))]
    pub disabled: bool,
    /// Unmarked runtime counter mirroring completed async actions (State Inspector only).
    pub completed: u32,
}

impl Default for ButtonAsyncStoryState {
    fn default() -> Self {
        Self {
            label: String::from("Save changes"),
            disabled: false,
            completed: 0,
        }
    }
}

pub fn button_async_story() -> ErasedStory {
    TypedStory::from_view(
        StoryEntryMeta {
            slug: "button-async",
            title: "Async action",
            category: STORY_CATEGORY,
            description: "Button with built-in async double-submit guard and automatic pending state.",
            component_name: "Button",
            source_file: "ui/monoxus/site/src/stories/button_story.rs",
            source_line: line!(),
            substories: &[],
        },
        ButtonAsyncStoryState::default(),
        story_rsx! {
            state: |state: &ButtonAsyncStoryState, ctx|
            imports: [
                "use monoxus::Button;",
            ],
            stage_setup: {
                let ctx_action = ctx.clone();
            },
            rsx: {
                #[story(unwrap)]
                div {
                    class: STAGE_CLASS,
                    Button {
                        #[story(default = false)]
                        disabled: state.disabled,
                        class: BUTTON_CLASS,
                        #[story(code = "|_| async { futures_timer::Delay::new(std::time::Duration::from_millis(800)).await; }")]
                        on_action: move |_| {
                            let ctx_done = ctx_action.clone();
                            async move {
                                futures_timer::Delay::new(Duration::from_millis(800)).await;
                                ctx_done.update_state(|st, log| {
                                    let before = st.completed.to_string();
                                    st.completed = st.completed.saturating_add(1);
                                    log.record_transition(
                                        0,
                                        "async_action_complete",
                                        before,
                                        st.completed.to_string(),
                                        Some(String::from("async action completed")),
                                    );
                                });
                            }
                        },
                        "{state.label}"
                    }
                }
            }
        },
    )
    .with_default_presentation(story_presentation())
    .with_state_inspector(|s| vec![(String::from("completed"), s.completed.to_string())])
    .with_runtime_reset(|s| s.completed = 0)
    .erase()
}
