use std::time::Duration;

use dioxus::prelude::*;
use iconoxus::lucide::{Check, Clipboard};
use monoxus::{Button, Toast};
use storybooxus::storycore::{StoryControls, StoryEntryMeta};
use storybooxus::{ErasedStory, TypedStory, story_rsx};

use super::{
    ACTION_BUTTON_CLASS, ANCHORED_ARROW_CLASS, ANCHORED_TOAST_CLASS, CLOSE_BUTTON_CLASS,
    ICON_BUTTON_CLASS, TOAST_CARD_BOTTOM_CLASS, TOAST_CONTENT_CLASS, TOAST_DESCRIPTION_CLASS,
    TOAST_TEXT_COL_CLASS, TOAST_TITLE_CLASS, TRIGGER_BUTTON_CLASS, VIEWPORT_BOTTOM_RIGHT_CLASS,
    SwipeDirectionChoice, ToastPositionChoice, card_class_for_position,
    swipe_directions_for_position, viewport_class_for_position,
};
use crate::stories::shared::{AlignChoice, STORY_CATEGORY, SideChoice};
use crate::stories::{STAGE_CLASS, story_presentation};

// ---------------------------------------------------------------------------
// 1. toast (Default — Hero)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, StoryControls)]
pub struct ToastStoryState {
    #[story(control(
        label = "Timeout (ms)",
        min = 0,
        max = 15000,
        step = 500,
        library_value = 5000,
        category = "Behavior"
    ))]
    pub timeout_ms: u64,
    #[story(control(
        label = "Visible Limit",
        min = 1,
        max = 6,
        step = 1,
        library_value = 3,
        category = "Behavior"
    ))]
    pub limit: usize,
    #[story(control(
        label = "Expand Stack",
        library_value = false,
        category = "Behavior"
    ))]
    pub expand: bool,
    #[story(control(
        label = "Dismissible",
        library_value = true,
        category = "Dismissal"
    ))]
    pub dismissible: bool,
    #[story(control(
        label = "Swipe Direction",
        library_value = SwipeDirectionChoice::DownRight,
        category = "Positioning"
    ))]
    pub swipe_direction: SwipeDirectionChoice,
    /// Live active toast count mirrored for the State Inspector.
    pub live_toast_count: usize,
    /// Cumulative number of created toasts mirrored for the State Inspector.
    pub live_created_count: usize,
    /// Monotonic reset epoch triggering `manager.close(None)` on Runtime Reset.
    pub reset_epoch: u64,
}

impl Default for ToastStoryState {
    fn default() -> Self {
        Self {
            timeout_ms: 5000,
            limit: 3,
            expand: false,
            dismissible: true,
            swipe_direction: SwipeDirectionChoice::DownRight,
            live_toast_count: 0,
            live_created_count: 0,
            reset_epoch: 0,
        }
    }
}

/// Trigger button inside `Toast::Provider` for the Hero toast demo.
#[component]
pub fn ToastHeroTrigger(
    #[props(default)] on_created: Option<EventHandler<usize>>,
    #[props(default)] reset_epoch: u64,
) -> Element {
    let manager = Toast::use_manager();
    let mut count = use_signal(|| 0usize);
    let mut last_reset = use_signal(|| reset_epoch);
    if *last_reset.peek() != reset_epoch {
        last_reset.set(reset_epoch);
        count.set(0);
    }

    rsx! {
        button {
            r#type: "button",
            class: TRIGGER_BUTTON_CLASS,
            onclick: move |_| {
                let next = count() + 1;
                count.set(next);
                manager.add(
                    format!("Toast {next} created"),
                    Some(Toast::Options::new().with_description("This is a toast notification.")),
                );
                if let Some(cb) = &on_created {
                    cb.call(next);
                }
            },
            "Create toast"
        }
    }
}

/// Stacked toast list inside `Toast::Viewport` for the Hero toast demo.
#[component]
pub fn ToastHeroList(
    #[props(default = true)] dismissible: bool,
    #[props(default)] swipe_direction: Option<Vec<Toast::SwipeDirection>>,
) -> Element {
    let manager = Toast::use_manager();
    let toasts = manager.toasts();

    rsx! {
        for item in toasts {
            Toast {
                key: "{item.id}",
                id: item.id,
                toast_type: item.toast_type,
                phase: item.phase,
                dismissible: dismissible,
                swipe_direction: swipe_direction.clone(),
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

pub fn toast_story() -> ErasedStory {
    TypedStory::from_view(
        StoryEntryMeta {
            slug: "toast",
            title: "Default",
            category: STORY_CATEGORY,
            description: "Stacked bottom-right notifications with Toast::Provider, Toast::Portal, Toast::Viewport, hover/focus expansion, swipe dismissal, and accessible close triggers.",
            component_name: "Toast",
            source_file: "ui/monoxus/site/src/stories/toast_story/core.rs",
            source_line: line!(),
            substories: &[],
        },
        ToastStoryState::default(),
        story_rsx! {
            state: |state: &ToastStoryState, ctx|
            imports: [
                "use std::time::Duration;",
                "use monoxus::Toast;",
                "use monoxus_site::stories::toast_story::{ToastHeroList, ToastHeroTrigger};",
            ],
            stage_setup: {
                let manager = use_hook(Toast::create_manager);
                let mut last_reset = use_signal(|| state.reset_epoch);
                if *last_reset.peek() != state.reset_epoch {
                    last_reset.set(state.reset_epoch);
                    manager.close(None);
                }
                let ctx_sync = ctx.clone();
                let manager_sync = manager.clone();
                let mut last_count = use_signal(|| 0usize);
                use_effect(move || {
                    let active_count = manager_sync.toasts().len();
                    if *last_count.peek() != active_count {
                        last_count.set(active_count);
                        ctx_sync.update_state(|s, _| {
                            s.live_toast_count = active_count;
                        });
                    }
                });
                let ctx_created = ctx.clone();
            },
            rsx: {
                #[story(unwrap)]
                div {
                    class: STAGE_CLASS,
                    Toast::Provider {
                        #[story(default_if = state.timeout_ms == 5000, code = format!("Duration::from_millis({})", state.timeout_ms))]
                        timeout: Duration::from_millis(state.timeout_ms),
                        #[story(default = 3)]
                        limit: state.limit,
                        #[story(default = false)]
                        expand: state.expand,
                        #[story(stage)]
                        toast_manager: manager.clone(),
                        ToastHeroTrigger {
                            #[story(stage)]
                            reset_epoch: state.reset_epoch,
                            #[story(stage)]
                            on_created: move |next: usize| {
                                ctx_created.update_state(|s, log| {
                                    let before = s.live_created_count.to_string();
                                    s.live_created_count = next;
                                    log.record_transition(
                                        0,
                                        "toast_created",
                                        before,
                                        next.to_string(),
                                        None,
                                    );
                                });
                            },
                        }
                        Toast::Portal {
                            Toast::Viewport {
                                class: VIEWPORT_BOTTOM_RIGHT_CLASS,
                                ToastHeroList {
                                    #[story(default = true)]
                                    dismissible: state.dismissible,
                                    #[story(
                                        default_if = state.swipe_direction == SwipeDirectionChoice::DownRight,
                                        code = state.swipe_direction.rsx_expr()
                                    )]
                                    swipe_direction: state.swipe_direction.to_swipe_directions(),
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
            (String::from("toast_count"), s.live_toast_count.to_string()),
            (
                String::from("created_count"),
                s.live_created_count.to_string(),
            ),
        ]
    })
    .with_runtime_reset(|s| {
        s.live_toast_count = 0;
        s.live_created_count = 0;
        s.reset_epoch = s.reset_epoch.saturating_add(1);
    })
    .erase()
}

// ---------------------------------------------------------------------------
// 2. toast-anchored ("Anchored toasts")
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, StoryControls)]
pub struct ToastAnchoredStoryState {
    #[story(control(
        label = "Side",
        library_value = SideChoice::Top,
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
}

impl Default for ToastAnchoredStoryState {
    fn default() -> Self {
        Self {
            side: SideChoice::Top,
            align: AlignChoice::Center,
            side_offset: 10.0,
            align_offset: 0.0,
        }
    }
}

/// Copy button dispatching a 1500ms anchored toast with `focusable_when_disabled`.
#[component]
pub fn ToastAnchoredCopyButton() -> Element {
    let manager = Toast::use_manager();
    let mut copied = use_signal(|| false);

    rsx! {
        Button {
            id: "toast-anchored-copy-btn",
            class: ICON_BUTTON_CLASS,
            aria_label: "Copy to clipboard",
            disabled: copied(),
            focusable_when_disabled: true,
            on_press: move |_| {
                if copied() {
                    return;
                }
                copied.set(true);
                manager.add(
                    "",
                    Some(
                        Toast::Options::new()
                            .with_description("Copied")
                            .with_timeout(Duration::from_millis(1500))
                            .with_positioner_props(
                                Toast::PositionerConfig::new()
                                    .with_anchor("toast-anchored-copy-btn")
                                    .with_side_offset(10.0),
                            )
                            .with_on_dismiss(move || {
                                if let Ok(mut value) = copied.try_write() {
                                    *value = false;
                                }
                            }),
                    ),
                );
            },
            if copied() {
                Check { size: "16", "aria-hidden": "true" }
            } else {
                Clipboard { size: "16", "aria-hidden": "true" }
            }
        }
    }
}

/// Anchored toast list rendered inside `Toast::Viewport` using `Toast::Positioner` + `Toast::Arrow`.
#[component]
pub fn ToastAnchoredList(
    #[props(default)] side: Option<Toast::Side>,
    #[props(default)] align: Option<Toast::Align>,
    #[props(default)] side_offset: Option<f32>,
    #[props(default)] align_offset: Option<f32>,
) -> Element {
    let manager = Toast::use_manager();
    let toasts = manager.toasts();

    rsx! {
        for item in toasts {
            Toast::Positioner {
                key: "{item.id}",
                toast_id: item.id,
                side: side,
                align: align,
                side_offset: side_offset,
                align_offset: align_offset,
                class: "z-50",
                Toast {
                    id: item.id,
                    toast_type: item.toast_type,
                    phase: item.phase,
                    content_generation: item.content_generation,
                    class: ANCHORED_TOAST_CLASS,
                    Toast::Arrow { class: ANCHORED_ARROW_CLASS }
                    Toast::Content {
                        Toast::Description {}
                    }
                }
            }
        }
    }
}

pub fn toast_anchored_story() -> ErasedStory {
    TypedStory::from_view(
        StoryEntryMeta {
            slug: "toast-anchored",
            title: "Anchored toasts",
            category: STORY_CATEGORY,
            description: "Position a toast directly next to an arbitrary trigger element using a dedicated Toast::Manager, Toast::Positioner, and Toast::Arrow.",
            component_name: "Toast",
            source_file: "ui/monoxus/site/src/stories/toast_story/core.rs",
            source_line: line!(),
            substories: &[],
        },
        ToastAnchoredStoryState::default(),
        story_rsx! {
            state: |state: &ToastAnchoredStoryState, _ctx|
            imports: [
                "use monoxus::Toast;",
                "use monoxus_site::stories::toast_story::{ToastAnchoredCopyButton, ToastAnchoredList};",
            ],
            preamble: {
                let anchored_manager = use_hook(Toast::create_manager);
            },
            rsx: {
                #[story(unwrap)]
                div {
                    class: STAGE_CLASS,
                    Toast::Provider {
                        toast_manager: anchored_manager.clone(),
                        Toast::Portal {
                            Toast::Viewport {
                                class: "outline-0",
                                ToastAnchoredList {
                                    #[story(
                                        default_if = state.side == SideChoice::Top,
                                        code = state.side.rsx_expr("Toast::Side")
                                    )]
                                    side: state.side.to_placement_side(),
                                    #[story(
                                        default_if = state.align == AlignChoice::Center,
                                        code = state.align.rsx_expr("Toast::Align")
                                    )]
                                    align: state.align.to_placement_align(),
                                    #[story(default = 0.0_f32)]
                                    side_offset: state.side_offset,
                                    #[story(default = 0.0_f32)]
                                    align_offset: state.align_offset,
                                }
                            }
                        }
                        ToastAnchoredCopyButton {}
                    }
                }
            }
        },
    )
    .with_default_presentation(story_presentation())
    .erase()
}

// ---------------------------------------------------------------------------
// 3. toast-custom-position ("Custom position")
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, StoryControls)]
pub struct ToastCustomPositionStoryState {
    #[story(control(
        label = "Position",
        library_value = ToastPositionChoice::BottomRight,
        category = "Positioning"
    ))]
    pub position: ToastPositionChoice,
}

impl Default for ToastCustomPositionStoryState {
    fn default() -> Self {
        Self {
            position: ToastPositionChoice::TopCenter,
        }
    }
}

/// Trigger button dispatching a toast with explicit `.with_position(position)`.
#[component]
pub fn ToastCustomPositionTrigger(position: Toast::Position) -> Element {
    let manager = Toast::use_manager();
    let mut count = use_signal(|| 0usize);

    rsx! {
        button {
            r#type: "button",
            class: TRIGGER_BUTTON_CLASS,
            onclick: move |_| {
                let next = count() + 1;
                count.set(next);
                manager.add(
                    format!("Toast {next} created"),
                    Some(
                        Toast::Options::new()
                            .with_description("This is a toast notification.")
                            .with_position(position),
                    ),
                );
            },
            "Create toast"
        }
    }
}

/// Stacked toast list adapting card origin, `--offset-y`, and swipe direction to all 6 `Toast::Position` variants.
#[component]
pub fn ToastCustomPositionList(position: Toast::Position) -> Element {
    let manager = Toast::use_manager();
    let toasts = manager.toasts();
    let card_class = card_class_for_position(position);
    let swipe_dirs = swipe_directions_for_position(position);

    rsx! {
        for item in toasts {
            Toast {
                key: "{item.id}",
                id: item.id,
                toast_type: item.toast_type,
                phase: item.phase,
                position,
                swipe_direction: swipe_dirs.clone(),
                content_generation: item.content_generation,
                class: card_class,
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

pub fn toast_custom_position_story() -> ErasedStory {
    TypedStory::from_view(
        StoryEntryMeta {
            slug: "toast-custom-position",
            title: "Custom position",
            category: STORY_CATEGORY,
            description: "Render stacked toasts at any viewport edge or corner (defaulting to TopCenter) with matching entrance direction, inverted --offset-y, and swipe directions.",
            component_name: "Toast",
            source_file: "ui/monoxus/site/src/stories/toast_story/core.rs",
            source_line: line!(),
            substories: &[],
        },
        ToastCustomPositionStoryState::default(),
        story_rsx! {
            state: |state: &ToastCustomPositionStoryState, _ctx|
            imports: [
                "use monoxus::Toast;",
                "use monoxus_site::stories::toast_story::{ToastCustomPositionList, ToastCustomPositionTrigger};",
            ],
            setup: {
                let pos = state.position.to_toast_position();
                let viewport_class = viewport_class_for_position(pos);
            },
            stage_setup: {
                let manager = use_hook(Toast::create_manager);
                let mut last_pos = use_signal(|| pos);
                if *last_pos.peek() != pos {
                    last_pos.set(pos);
                    manager.set_position(pos);
                } else {
                    manager.set_position(pos);
                }
            },
            rsx: {
                #[story(unwrap)]
                div {
                    class: STAGE_CLASS,
                    Toast::Provider {
                        #[story(stage)]
                        toast_manager: manager.clone(),
                        ToastCustomPositionTrigger {
                            #[story(code = format!("Toast::Position::{}", state.position.rsx_variant()))]
                            position: pos,
                        }
                        Toast::Portal {
                            Toast::Viewport {
                                #[story(
                                    default_if = state.position == ToastPositionChoice::BottomRight,
                                    code = state.position.rsx_expr()
                                )]
                                position: pos,
                                class: viewport_class,
                                ToastCustomPositionList {
                                    #[story(code = format!("Toast::Position::{}", state.position.rsx_variant()))]
                                    position: pos,
                                }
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
// 4. toast-undo ("Undo action")
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Default, StoryControls)]
pub struct ToastUndoStoryState {
    /// Cumulative number of undone actions mirrored for the State Inspector.
    pub live_undone_count: usize,
    /// Monotonic reset epoch triggering `manager.close(None)` on Runtime Reset.
    pub reset_epoch: u64,
}

/// Trigger button dispatching a 10s success toast with a `"Undo"` action button.
#[component]
pub fn ToastUndoTrigger() -> Element {
    let manager = Toast::use_manager();

    rsx! {
        button {
            r#type: "button",
            class: TRIGGER_BUTTON_CLASS,
            onclick: move |_| {
                manager.success(
                    "Action performed",
                    Some(
                        Toast::Options::new()
                            .with_description("You can undo this action.")
                            .with_timeout(Duration::from_secs(10))
                            .with_action(Toast::ActionData::with_label("Undo")),
                    ),
                );
            },
            "Perform action"
        }
    }
}

/// Stacked toast list rendering empty-children `Toast::Action` so `"Action undone"` omits the button.
#[component]
pub fn ToastUndoList(#[props(default)] on_undone: Option<EventHandler<()>>) -> Element {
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
                    Toast::Action {
                        class: ACTION_BUTTON_CLASS,
                        on_click: {
                            let manager = manager.clone();
                            let toast_id = item.id;
                            let on_undone = on_undone;
                            move |_| {
                                manager.close(Some(toast_id));
                                manager.add("Action undone", None);
                                if let Some(cb) = &on_undone {
                                    cb.call(());
                                }
                            }
                        },
                    }
                }
            }
        }
    }
}

pub fn toast_undo_story() -> ErasedStory {
    TypedStory::from_view(
        StoryEntryMeta {
            slug: "toast-undo",
            title: "Undo action",
            category: STORY_CATEGORY,
            description: "Attach an interactive Toast::Action button to dismiss a toast and dispatch a follow-up confirmation without an action button.",
            component_name: "Toast",
            source_file: "ui/monoxus/site/src/stories/toast_story/core.rs",
            source_line: line!(),
            substories: &[],
        },
        ToastUndoStoryState::default(),
        story_rsx! {
            state: |_state: &ToastUndoStoryState, ctx|
            imports: [
                "use monoxus::Toast;",
                "use monoxus_site::stories::toast_story::{ToastUndoList, ToastUndoTrigger};",
            ],
            stage_setup: {
                let manager = use_hook(Toast::create_manager);
                let mut last_reset = use_signal(|| _state.reset_epoch);
                if *last_reset.peek() != _state.reset_epoch {
                    last_reset.set(_state.reset_epoch);
                    manager.close(None);
                }
                let ctx_undone = ctx.clone();
            },
            rsx: {
                #[story(unwrap)]
                div {
                    class: STAGE_CLASS,
                    Toast::Provider {
                        #[story(stage)]
                        toast_manager: manager.clone(),
                        ToastUndoTrigger {}
                        Toast::Portal {
                            Toast::Viewport {
                                class: VIEWPORT_BOTTOM_RIGHT_CLASS,
                                ToastUndoList {
                                    #[story(stage)]
                                    on_undone: move |()| {
                                        ctx_undone.update_state(|s, log| {
                                            let before = s.live_undone_count.to_string();
                                            s.live_undone_count = s.live_undone_count.saturating_add(1);
                                            log.record_transition(
                                                0,
                                                "action_undone",
                                                before,
                                                s.live_undone_count.to_string(),
                                                None,
                                            );
                                        });
                                    },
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
        vec![(
            String::from("undone_count"),
            s.live_undone_count.to_string(),
        )]
    })
    .with_runtime_reset(|s| {
        s.live_undone_count = 0;
        s.reset_epoch = s.reset_epoch.saturating_add(1);
    })
    .erase()
}
