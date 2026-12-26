use std::time::Duration;

use dioxus::prelude::*;
use futures_timer::Delay;
use iconoxus::lucide::{Check, ChevronDown, X};
use monoxus::Combobox;
use storybooxus::storycore::{StoryControls, StoryEntryMeta};
use storybooxus::{ErasedStory, TypedStory, story_rsx};

use super::{
    ACTION_BUTTONS_CLASS, CHIP_CLASS, CHIP_REMOVE_CLASS, CHIPS_CLASS, CHIPS_INPUT_CLASS,
    CHIPS_INPUT_GROUP_CLASS, DIRECTORY_USERS, DirectoryUser, EMPTY_CLASS, FIELD_WRAPPER_CLASS,
    ICON_BUTTON_CLASS, INPUT_CLASS, INPUT_GROUP_WIDE_CLASS, ITEM_CLASS, POPUP_CLASS,
    POSITIONER_CLASS, STATUS_CLASS, USER_ITEM_CLASS, VIRTUALIZED_INPUT_CLASS, find_directory_user,
    format_opt_inspector, format_vec_inspector,
};
use crate::stories::shared::STORY_CATEGORY;
use crate::stories::{STAGE_CLASS, story_presentation};

fn filter_directory_users(query: &str, filter: Combobox::Filter) -> Vec<DirectoryUser> {
    DIRECTORY_USERS
        .iter()
        .copied()
        .filter(|user| {
            filter.contains(user.name, query)
                || filter.contains(user.username, query)
                || filter.contains(user.email, query)
                || filter.contains(user.title, query)
        })
        .collect()
}

fn directory_user_items(users: &[DirectoryUser]) -> Vec<Combobox::ItemData> {
    Combobox::create_items(users.iter().copied(), |u| u.id, |u| u.name)
}

fn build_virtualized_items() -> Vec<Combobox::ItemData> {
    (1..=10_000_usize)
        .map(|idx| Combobox::ItemData::new(idx.to_string(), format!("Item {idx:04}"), false))
        .collect()
}

// ---------------------------------------------------------------------------
// 2. combobox-async-multiple (Async search (multiple))
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Default, StoryControls)]
pub struct ComboboxAsyncMultipleStoryState {
    pub live_open: bool,
    pub live_values: Vec<String>,
    pub live_input_value: String,
    pub live_pending: bool,
    pub live_error: String,
}

pub fn combobox_async_multiple_story() -> ErasedStory {
    TypedStory::from_view(
        StoryEntryMeta {
            slug: "combobox-async-multiple",
            title: "Async search (multiple)",
            category: STORY_CATEGORY,
            description: "Asynchronously searches directory reviewers with multiple chip selection, live Combobox::Status announcements, and error handling (type `will_error`).",
            component_name: "Combobox",
            source_file: "ui/monoxus/site/src/stories/combobox_story/demos.rs",
            source_line: line!(),
            substories: &[],
        },
        ComboboxAsyncMultipleStoryState::default(),
        story_rsx! {
            state: |_state: &ComboboxAsyncMultipleStoryState, ctx|
            imports: [
                "use iconoxus::lucide::{Check, X};",
                "use monoxus::Combobox;",
            ],
            stage_setup: {
                let filter = Combobox::use_filter();
                let mut search_results = use_signal(Vec::<DirectoryUser>::new);
                let mut selected_ids = use_signal(Vec::<String>::new);
                let mut search_value = use_signal(String::new);
                let mut is_pending = use_signal(|| false);
                let mut error_msg = use_signal(|| Option::<String>::None);
                let mut block_start_status = use_signal(|| false);
                let mut request_seq = use_signal(|| 0_u64);

                let merged_users: Vec<DirectoryUser> = {
                    let mut merged = search_results.read().clone();
                    for id in selected_ids.read().iter() {
                        if !merged.iter().any(|u| u.id == id.as_str())
                            && let Some(user) = find_directory_user(id)
                        {
                            merged.push(user);
                        }
                    }
                    merged
                };
                let item_data = directory_user_items(&merged_users);
                let trimmed_query = search_value.read().trim().to_owned();
                let pending_now = *is_pending.read();
                let error_now = error_msg.read().clone();
                let results_empty = search_results.read().is_empty();
                let has_selected = !selected_ids.read().is_empty();
                let block_start = *block_start_status.read();

                let status_text: Option<String> = if pending_now {
                    Some(String::from("Searching…"))
                } else if let Some(ref err) = error_now {
                    Some(err.clone())
                } else if trimmed_query.is_empty() && !block_start {
                    if has_selected {
                        None
                    } else {
                        Some(String::from("Start typing to search people…"))
                    }
                } else if results_empty && !block_start {
                    Some(format!("No matches for \"{trimmed_query}\"."))
                } else {
                    None
                };

                let empty_message: Option<&'static str> = if trimmed_query.is_empty()
                    || pending_now
                    || !results_empty
                    || error_now.is_some()
                {
                    None
                } else {
                    Some("Try a different search term.")
                };

                let ctx_open = ctx.clone();
                let ctx_vals = ctx.clone();
                let ctx_input = ctx.clone();
                let ctx_err = ctx.clone();

                let render_chips = move |selected: Vec<String>| {
                    let placeholder_text = if selected.is_empty() {
                        "e.g. Michael"
                    } else {
                        ""
                    };
                    let chips_label = if selected.is_empty() {
                        None
                    } else {
                        Some("Selected reviewers")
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
                                    "aria-label": find_directory_user(&id).map(|u| u.name).unwrap_or(id.as_str()),
                                    "aria-description": "Press Backspace or Delete to remove",
                                    "{find_directory_user(&id).map(|u| u.name).unwrap_or(id.as_str())}"
                                    Combobox::ChipRemove {
                                        class: CHIP_REMOVE_CLASS,
                                        "aria-label": format!(
                                            "Remove {}",
                                            find_directory_user(&id).map(|u| u.name).unwrap_or(id.as_str())
                                        ),
                                        X { class: "size-3", "aria-hidden": "true" }
                                    }
                                }
                            }
                            Combobox::Input {
                                id: "combobox-async-multiple-input",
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
                        should_filter: false,
                        #[story(stage)]
                        items: item_data,
                        #[story(stage)]
                        on_open_change: move |next_open: bool| {
                            ctx_open.update_state(|s, _log| {
                                s.live_open = next_open;
                            });
                        },
                        #[story(stage)]
                        on_open_change_complete: move |next_open: bool| {
                            if !next_open {
                                let kept: Vec<DirectoryUser> = selected_ids
                                    .read()
                                    .iter()
                                    .filter_map(|id| find_directory_user(id))
                                    .collect();
                                search_results.set(kept);
                                block_start_status.set(false);
                            }
                        },
                        #[story(stage)]
                        on_values_change: move |next_vals: Vec<String>| {
                            selected_ids.set(next_vals.clone());
                            search_value.set(String::new());
                            error_msg.set(None);
                            if next_vals.is_empty() {
                                search_results.set(Vec::new());
                                block_start_status.set(false);
                            } else {
                                block_start_status.set(true);
                            }
                            ctx_vals.update_state(|s, log| {
                                let before = format_vec_inspector(&s.live_values);
                                s.live_values = next_vals;
                                s.live_error.clear();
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
                        on_input_value_change_details: move |evt: Combobox::ChangeEvent<String>| {
                            let next_query = evt.value().clone();
                            search_value.set(next_query.clone());
                            let seq = request_seq.peek().wrapping_add(1);
                            request_seq.set(seq);
                            is_pending.set(false);
                            ctx_input.update_state(|s, _log| {
                                s.live_input_value = next_query.clone();
                                s.live_pending = false;
                            });

                            if matches!(
                                evt.reason(),
                                Combobox::ChangeReason::Selection
                                    | Combobox::ChangeReason::Programmatic
                            ) {
                                return;
                            }

                            let trimmed = next_query.trim();
                            if trimmed.is_empty() {
                                search_results.set(Vec::new());
                                error_msg.set(None);
                                block_start_status.set(false);
                                ctx_err.update_state(|s, _log| {
                                    s.live_pending = false;
                                    s.live_error.clear();
                                });
                                return;
                            }

                            is_pending.set(true);
                            error_msg.set(None);
                            let ctx_done = ctx_err.clone();
                            ctx_done.update_state(|s, _log| {
                                s.live_pending = true;
                                s.live_error.clear();
                            });
                            spawn(async move {
                                Delay::new(Duration::from_millis(180)).await;
                                if *request_seq.peek() != seq {
                                    return;
                                }
                                if next_query.trim() == "will_error" {
                                    let err = String::from("Failed to fetch people. Please try again.");
                                    search_results.set(Vec::new());
                                    error_msg.set(Some(err.clone()));
                                    is_pending.set(false);
                                    ctx_done.update_state(|s, _log| {
                                        s.live_pending = false;
                                        s.live_error = err;
                                    });
                                } else {
                                    let matches = filter_directory_users(&next_query, filter);
                                    search_results.set(matches);
                                    error_msg.set(None);
                                    is_pending.set(false);
                                    ctx_done.update_state(|s, _log| {
                                        s.live_pending = false;
                                        s.live_error.clear();
                                    });
                                }
                            });
                        },
                        div {
                            class: FIELD_WRAPPER_CLASS,
                            label {
                                r#for: "combobox-async-multiple-input",
                                "Assign reviewers"
                            }
                            Combobox::InputGroup {
                                class: CHIPS_INPUT_GROUP_CLASS,
                                Combobox::Value {
                                    #[story(code = "|selected: Vec<String>| rsx! { Combobox::Chips { for id in selected { Combobox::Chip { value: id.clone(), \"{id}\" Combobox::ChipRemove { X { \"aria-hidden\": \"true\" } } } } Combobox::Input { id: \"combobox-async-multiple-input\", placeholder: \"e.g. Michael\" } } }")]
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
                                    "aria-busy": pending_now.then_some("true"),
                                    div {
                                        class: "max-h-[min(var(--available-height),24.5rem)] overflow-y-auto overscroll-contain p-1 scroll-py-1",
                                        Combobox::Status {
                                            #[story(stage)]
                                            if let Some(ref text) = status_text {
                                                div {
                                                    class: STATUS_CLASS,
                                                    if pending_now {
                                                        span {
                                                            "aria-hidden": "true",
                                                            class: "inline-block size-3 animate-spin rounded-full border border-current border-r-transparent",
                                                        }
                                                    }
                                                    "{text}"
                                                }
                                            }
                                        }
                                        Combobox::Empty {
                                            #[story(stage)]
                                            if let Some(msg) = empty_message {
                                                div {
                                                    class: EMPTY_CLASS,
                                                    "{msg}"
                                                }
                                            }
                                        }
                                        Combobox::List {
                                            #[story(stage)]
                                            for user in merged_users {
                                                Combobox::Item {
                                                    key: "{user.id}",
                                                    value: user.id,
                                                    label: user.name,
                                                    class: USER_ITEM_CLASS,
                                                    Combobox::ItemIndicator {
                                                        class: "col-start-1 mt-0.5 flex items-center justify-center",
                                                        Check { class: "size-3.5", "aria-hidden": "true" }
                                                    }
                                                    span {
                                                        class: "col-start-2 flex flex-col gap-0.5",
                                                        span { class: "text-sm leading-5 font-medium text-foreground", "{user.name}" }
                                                        span { class: "text-xs text-muted-foreground", "{user.email}" }
                                                        span {
                                                            class: "flex flex-wrap gap-2 text-xs text-muted-foreground",
                                                            span { "@{user.username}" }
                                                            span { "{user.title}" }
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
            (
                String::from("values"),
                format_vec_inspector(&state.live_values),
            ),
            (
                String::from("input_value"),
                format_opt_inspector(&state.live_input_value),
            ),
            (String::from("pending"), state.live_pending.to_string()),
            (String::from("error"), format_opt_inspector(&state.live_error)),
        ]
    })
    .with_runtime_reset(|state| {
        state.live_open = false;
        state.live_values.clear();
        state.live_input_value.clear();
        state.live_pending = false;
        state.live_error.clear();
    })
    .erase()
}

// ---------------------------------------------------------------------------
// 3. combobox-async-single (Async search (single))
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Default, StoryControls)]
pub struct ComboboxAsyncSingleStoryState {
    pub live_open: bool,
    pub live_value: String,
    pub live_input_value: String,
    pub live_pending: bool,
    pub live_error: String,
}

pub fn combobox_async_single_story() -> ErasedStory {
    TypedStory::from_view(
        StoryEntryMeta {
            slug: "combobox-async-single",
            title: "Async search (single)",
            category: STORY_CATEGORY,
            description: "Asynchronously searches directory reviewers for single selection with live Combobox::Status feedback and simulated errors (type `will_error`).",
            component_name: "Combobox",
            source_file: "ui/monoxus/site/src/stories/combobox_story/demos.rs",
            source_line: line!(),
            substories: &[],
        },
        ComboboxAsyncSingleStoryState::default(),
        story_rsx! {
            state: |_state: &ComboboxAsyncSingleStoryState, ctx|
            imports: [
                "use iconoxus::lucide::{Check, ChevronDown, X};",
                "use monoxus::Combobox;",
            ],
            stage_setup: {
                let filter = Combobox::use_filter();
                let mut search_results = use_signal(Vec::<DirectoryUser>::new);
                let mut selected_id = use_signal(|| Option::<String>::None);
                let mut search_value = use_signal(String::new);
                let mut is_pending = use_signal(|| false);
                let mut error_msg = use_signal(|| Option::<String>::None);
                let mut request_seq = use_signal(|| 0_u64);

                let merged_users: Vec<DirectoryUser> = {
                    let mut merged = search_results.read().clone();
                    if let Some(ref id) = *selected_id.read()
                        && !merged.iter().any(|u| u.id == id.as_str())
                        && let Some(user) = find_directory_user(id)
                    {
                        merged.push(user);
                    }
                    merged
                };
                let item_data = directory_user_items(&merged_users);
                let trimmed_query = search_value.read().trim().to_owned();
                let pending_now = *is_pending.read();
                let error_now = error_msg.read().clone();
                let results_empty = search_results.read().is_empty();
                let has_selected = selected_id.read().is_some();

                let status_text: Option<String> = if pending_now {
                    Some(String::from("Searching…"))
                } else if let Some(ref err) = error_now {
                    Some(err.clone())
                } else if trimmed_query.is_empty() {
                    if has_selected {
                        None
                    } else {
                        Some(String::from("Start typing to search people…"))
                    }
                } else if results_empty {
                    Some(format!("No matches for \"{trimmed_query}\"."))
                } else {
                    None
                };

                let empty_message: Option<&'static str> = if trimmed_query.is_empty()
                    || pending_now
                    || !results_empty
                    || error_now.is_some()
                {
                    None
                } else {
                    Some("Try a different search term.")
                };

                let ctx_open = ctx.clone();
                let ctx_val = ctx.clone();
                let ctx_input = ctx.clone();
                let ctx_err = ctx.clone();
            },
            rsx: {
                #[story(unwrap)]
                div {
                    class: STAGE_CLASS,
                    Combobox {
                        should_filter: false,
                        #[story(stage)]
                        items: item_data,
                        #[story(stage)]
                        on_open_change: move |next_open: bool| {
                            ctx_open.update_state(|s, _log| {
                                s.live_open = next_open;
                            });
                        },
                        #[story(stage)]
                        on_open_change_complete: move |next_open: bool| {
                            if !next_open {
                                let kept = selected_id
                                    .read()
                                    .as_deref()
                                    .and_then(find_directory_user)
                                    .into_iter()
                                    .collect();
                                search_results.set(kept);
                            }
                        },
                        #[story(stage)]
                        on_value_change: move |next_val: Option<String>| {
                            selected_id.set(next_val.clone());
                            search_value.set(String::new());
                            error_msg.set(None);
                            ctx_val.update_state(|s, log| {
                                let before = format_opt_inspector(&s.live_value);
                                s.live_value = next_val.unwrap_or_default();
                                s.live_error.clear();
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
                        on_input_value_change_details: move |evt: Combobox::ChangeEvent<String>| {
                            let next_query = evt.value().clone();
                            search_value.set(next_query.clone());
                            let seq = request_seq.peek().wrapping_add(1);
                            request_seq.set(seq);
                            is_pending.set(false);
                            ctx_input.update_state(|s, _log| {
                                s.live_input_value = next_query.clone();
                                s.live_pending = false;
                            });

                            if matches!(
                                evt.reason(),
                                Combobox::ChangeReason::Selection
                                    | Combobox::ChangeReason::Programmatic
                            ) {
                                return;
                            }

                            let trimmed = next_query.trim();
                            if trimmed.is_empty() {
                                search_results.set(Vec::new());
                                error_msg.set(None);
                                ctx_err.update_state(|s, _log| {
                                    s.live_pending = false;
                                    s.live_error.clear();
                                });
                                return;
                            }

                            is_pending.set(true);
                            error_msg.set(None);
                            let ctx_done = ctx_err.clone();
                            ctx_done.update_state(|s, _log| {
                                s.live_pending = true;
                                s.live_error.clear();
                            });
                            spawn(async move {
                                Delay::new(Duration::from_millis(180)).await;
                                if *request_seq.peek() != seq {
                                    return;
                                }
                                if next_query.trim() == "will_error" {
                                    let err = String::from("Failed to fetch people. Please try again.");
                                    search_results.set(Vec::new());
                                    error_msg.set(Some(err.clone()));
                                    is_pending.set(false);
                                    ctx_done.update_state(|s, _log| {
                                        s.live_pending = false;
                                        s.live_error = err;
                                    });
                                } else {
                                    let matches = filter_directory_users(&next_query, filter);
                                    search_results.set(matches);
                                    error_msg.set(None);
                                    is_pending.set(false);
                                    ctx_done.update_state(|s, _log| {
                                        s.live_pending = false;
                                        s.live_error.clear();
                                    });
                                }
                            });
                        },
                        div {
                            class: FIELD_WRAPPER_CLASS,
                            label {
                                r#for: "combobox-async-single-input",
                                "Assign reviewer"
                            }
                            Combobox::InputGroup {
                                class: INPUT_GROUP_WIDE_CLASS,
                                Combobox::Input {
                                    id: "combobox-async-single-input",
                                    placeholder: "e.g. Michael",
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
                                    "aria-busy": pending_now.then_some("true"),
                                    div {
                                        class: "max-h-[min(var(--available-height),22.5rem)] overflow-y-auto overscroll-contain p-1 scroll-py-1",
                                        Combobox::Status {
                                            #[story(stage)]
                                            if let Some(ref text) = status_text {
                                                div {
                                                    class: STATUS_CLASS,
                                                    if pending_now {
                                                        span {
                                                            "aria-hidden": "true",
                                                            class: "inline-block size-3 animate-spin rounded-full border border-current border-r-transparent",
                                                        }
                                                    }
                                                    "{text}"
                                                }
                                            }
                                        }
                                        Combobox::Empty {
                                            #[story(stage)]
                                            if let Some(msg) = empty_message {
                                                div {
                                                    class: EMPTY_CLASS,
                                                    "{msg}"
                                                }
                                            }
                                        }
                                        Combobox::List {
                                            #[story(stage)]
                                            for user in merged_users {
                                                Combobox::Item {
                                                    key: "{user.id}",
                                                    value: user.id,
                                                    label: user.name,
                                                    class: USER_ITEM_CLASS,
                                                    Combobox::ItemIndicator {
                                                        class: "col-start-1 mt-0.5 flex items-center justify-center",
                                                        Check { class: "size-3.5", "aria-hidden": "true" }
                                                    }
                                                    span {
                                                        class: "col-start-2 flex flex-col gap-0.5",
                                                        span { class: "text-sm leading-5 font-medium text-foreground", "{user.name}" }
                                                        span { class: "text-xs text-muted-foreground", "{user.email}" }
                                                        span {
                                                            class: "flex flex-wrap gap-2 text-xs text-muted-foreground",
                                                            span { "@{user.username}" }
                                                            span { "{user.title}" }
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
            (String::from("pending"), state.live_pending.to_string()),
            (String::from("error"), format_opt_inspector(&state.live_error)),
        ]
    })
    .with_runtime_reset(|state| {
        state.live_open = false;
        state.live_value.clear();
        state.live_input_value.clear();
        state.live_pending = false;
        state.live_error.clear();
    })
    .erase()
}

// ---------------------------------------------------------------------------
// 7. combobox-virtualized (Virtualized — 10,000 items fixed-row window)
// ---------------------------------------------------------------------------

const VIRTUAL_ROW_HEIGHT_PX: usize = 32;
const VIRTUAL_VIEWPORT_HEIGHT_PX: usize = 360;
const VIRTUAL_OVERSCAN: usize = 12;
const VIRTUAL_SCROLL_ID: &str = "combobox-virtualized-scroll";

#[component]
pub fn ComboboxVirtualizedList(scroll_target_index: Signal<Option<usize>>) -> Element {
    let combobox_ctx = Combobox::use_context();
    let filtered = Combobox::use_filtered_items_rc();
    let mut scroll_top_px = use_hook(|| CopyValue::new(0_usize));
    let mut first_visible_row = use_signal(|| 0_usize);
    let total_count = filtered.len();

    let ctx_effect = combobox_ctx.clone();
    use_effect(move || {
        if let Some(idx) = *scroll_target_index.read() {
            let row_top = idx.saturating_mul(VIRTUAL_ROW_HEIGHT_PX);
            let row_bottom = row_top.saturating_add(VIRTUAL_ROW_HEIGHT_PX);
            let cur_top = *scroll_top_px.read();
            let cur_bottom = cur_top.saturating_add(VIRTUAL_VIEWPORT_HEIGHT_PX);
            let next_top = if row_top < cur_top {
                Some(row_top)
            } else if row_bottom > cur_bottom {
                Some(row_bottom.saturating_sub(VIRTUAL_VIEWPORT_HEIGHT_PX))
            } else {
                None
            };
            if let Some(top) = next_top {
                scroll_top_px.set(top);
                let next_row = top / VIRTUAL_ROW_HEIGHT_PX;
                if *first_visible_row.peek() != next_row {
                    first_visible_row.set(next_row);
                }
                ctx_effect
                    .runtime
                    .scroll_element_to(VIRTUAL_SCROLL_ID, 0.0, top as f64);
            }
        }
    });

    if total_count == 0 {
        return rsx! {};
    }

    let total_height_px = total_count.saturating_mul(VIRTUAL_ROW_HEIGHT_PX);
    let visible_rows = VIRTUAL_VIEWPORT_HEIGHT_PX / VIRTUAL_ROW_HEIGHT_PX + 1;
    let first_visible = (*first_visible_row.read()).min(total_count.saturating_sub(1));
    let start_idx = first_visible.saturating_sub(VIRTUAL_OVERSCAN);
    let end_idx = (first_visible + visible_rows + VIRTUAL_OVERSCAN).min(total_count);
    let container_height = total_height_px.min(VIRTUAL_VIEWPORT_HEIGHT_PX);

    rsx! {
        div {
            id: VIRTUAL_SCROLL_ID,
            role: "presentation",
            class: "max-h-[calc(var(--available-height)-0.5rem)] overflow-auto overscroll-contain scroll-py-1",
            style: "height: {container_height}px;",
            onscroll: move |_| {
                if let Some(metrics) = combobox_ctx.runtime.element_scroll_metrics(VIRTUAL_SCROLL_ID) {
                    let next_top = metrics.scroll_top.max(0.0) as usize;
                    scroll_top_px.set(next_top);
                    let next_row = next_top / VIRTUAL_ROW_HEIGHT_PX;
                    if *first_visible_row.peek() != next_row {
                        first_visible_row.set(next_row);
                    }
                }
            },
            div {
                role: "presentation",
                class: "relative w-full",
                style: "height: {total_height_px}px;",
                for (offset, item) in filtered[start_idx..end_idx].iter().enumerate() {
                    {
                        let idx = start_idx + offset;
                        let top_px = idx * VIRTUAL_ROW_HEIGHT_PX;
                        let val = item.value.clone();
                        let lbl = item.label.clone();
                        rsx! {
                            Combobox::Item {
                                key: "{val}",
                                index: idx,
                                value: val,
                                label: lbl.clone(),
                                class: ITEM_CLASS,
                                style: "position: absolute; top: {top_px}px; left: 4px; width: calc(100% - 8px); height: {VIRTUAL_ROW_HEIGHT_PX}px;",
                                "aria-setsize": "{total_count}",
                                "aria-posinset": "{idx + 1}",
                                Combobox::ItemIndicator {
                                    class: "col-start-1 flex items-center justify-center",
                                    Check { class: "size-3.5", "aria-hidden": "true" }
                                }
                                span {
                                    class: "col-start-2 truncate",
                                    "{lbl}"
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

#[derive(Debug, Clone, PartialEq, Default, StoryControls)]
pub struct ComboboxVirtualizedStoryState {
    pub live_open: bool,
    pub live_value: String,
    pub live_input_value: String,
    pub live_highlighted: String,
}

pub fn combobox_virtualized_story() -> ErasedStory {
    TypedStory::from_view(
        StoryEntryMeta {
            slug: "combobox-virtualized",
            title: "Virtualized",
            category: STORY_CATEGORY,
            description: "Renders a 10,000-item fixed-row virtualized window using Combobox::use_filtered_items_rc(), explicit Combobox::Item index, and on_item_highlighted scroll sync.",
            component_name: "Combobox",
            source_file: "ui/monoxus/site/src/stories/combobox_story/demos.rs",
            source_line: line!(),
            substories: &[],
        },
        ComboboxVirtualizedStoryState::default(),
        story_rsx! {
            state: |_state: &ComboboxVirtualizedStoryState, ctx|
            imports: [
                "use monoxus::Combobox;",
            ],
            stage_setup: {
                let all_items = use_hook(build_virtualized_items);
                let mut scroll_target_index = use_signal(|| Option::<usize>::None);
                let ctx_open = ctx.clone();
                let ctx_val = ctx.clone();
                let ctx_input = ctx.clone();
                let ctx_hi = ctx.clone();
            },
            rsx: {
                #[story(unwrap)]
                div {
                    class: STAGE_CLASS,
                    Combobox {
                        virtualized: true,
                        #[story(stage)]
                        items: all_items,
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
                        #[story(stage)]
                        on_item_highlighted: move |(val, details): (Option<String>, Combobox::HighlightDetails)| {
                            if matches!(details.reason, Combobox::HighlightReason::Pointer) {
                                return;
                            }
                            if let Some(idx) = details.index {
                                scroll_target_index.set(Some(idx));
                            }
                            ctx_hi.update_state(|s, _log| {
                                s.live_highlighted = val.unwrap_or_default();
                            });
                        },
                        div {
                            class: FIELD_WRAPPER_CLASS,
                            label {
                                r#for: "combobox-virtualized-input",
                                "Search 10,000 items"
                            }
                            Combobox::Input {
                                id: "combobox-virtualized-input",
                                placeholder: "e.g. Item 0042",
                                class: VIRTUALIZED_INPUT_CLASS,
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
                                            "No items found."
                                        }
                                    }
                                    Combobox::List {
                                        class: "py-1 outline-none data-[empty]:p-0",
                                        #[story(stage)]
                                        ComboboxVirtualizedList {
                                            scroll_target_index: scroll_target_index,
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
            (
                String::from("highlighted"),
                format_opt_inspector(&state.live_highlighted),
            ),
        ]
    })
    .with_runtime_reset(|state| {
        state.live_open = false;
        state.live_value.clear();
        state.live_input_value.clear();
        state.live_highlighted.clear();
    })
    .erase()
}
