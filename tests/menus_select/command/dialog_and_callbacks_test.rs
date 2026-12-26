#![allow(unused_imports)]

use crate::common::native_fixture::*;
use dioxus::prelude::*;
use keyboard_types::{Code, Key, NamedKey};
use monoxus::foundation::{compose::Slottable, shared::ScopeHandle};
use monoxus_dom_menus::command::*;

#[component]
fn NativeCommandDialogScenario() -> Element {
    let mut open = use_signal(|| false);
    rsx! {
        div {
            button {
                id: "open-cmd-dlg",
                onclick: move |_| open.set(true),
                "Open"
            }
            CommandDialog {
                id: "native-cmd-dlg",
                content_id: "native-cmd-dlg-content",
                open: Some(open()),
                on_open_change: move |next| open.set(next),
                CommandInput { id: "native-dlg-input", auto_focus: true }
                CommandList {
                    CommandViewport {
                        CommandItem { id: "native-dlg-item", value: "Action", "Action" }
                    }
                }
            }
        }
    }
}

#[test]
fn test_native_command_dialog_open_and_escape_close() {
    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut harness = mount_native_scenario(NativeCommandDialogScenario);

    assert!(harness.query("#native-cmd-dlg-content").is_none());
    click_and_pump(&mut harness, "#open-cmd-dlg");
    assert!(harness.query("#native-cmd-dlg-content").is_some());
    assert_eq!(
        harness.attr("#native-cmd-dlg-content", "role").as_deref(),
        Some("dialog")
    );
    assert_eq!(
        harness
            .attr("#native-cmd-dlg-content", "data-command-dialog")
            .as_deref(),
        Some("")
    );
    assert!(
        harness
            .query("#native-cmd-dlg-content [data-command-dialog]")
            .is_none(),
        "data-command-dialog must be attached directly on DialogPopup without a separate inner wrapper"
    );

    focus_node(&mut harness, "#native-dlg-input");
    send_key_and_pump(&mut harness, Key::Named(NamedKey::Escape), Code::Escape);
    advance_frame_and_pump(&mut harness, 0.30);
    assert!(harness.query("#native-cmd-dlg-content").is_none());
}

#[component]
fn NativeCommandFocusOwnershipScenario() -> Element {
    let mut selected = use_signal(String::new);
    rsx! {
        div {
            button { id: "outside-btn", r#type: "button", "Outside" }
            div { id: "focus-log", "data-val": "{selected}", "{selected}" }
            CommandRoot {
                id: "fm-cmd-focus",
                label: "Focus Test",
                loop_focus: true,
                CommandInput { id: "fm-cmd-focus-input" }
                CommandList {
                    CommandViewport {
                        CommandItem {
                            id: "focus-item-1",
                            value: "item-1",
                            on_select: move |_| selected.set("item-1".to_string()),
                            "Item 1"
                        }
                        CommandItem {
                            id: "focus-item-2",
                            value: "item-2",
                            on_select: move |_| selected.set("item-2".to_string()),
                            "Item 2"
                        }
                        CommandItem {
                            id: "focus-item-3",
                            value: "item-3",
                            on_select: move |_| selected.set("item-3".to_string()),
                            "Item 3"
                        }
                    }
                }
            }
        }
    }
}

#[test]
fn test_native_command_outside_click_and_inside_input_focus_ownership() {
    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut harness = mount_native_scenario(NativeCommandFocusOwnershipScenario);

    // FM-CMD-1: Outside focus -> click item #2 -> CommandRoot gains focus -> ArrowDown moves to item #3
    focus_node(&mut harness, "#outside-btn");
    assert_native_focus_id(&harness, "outside-btn");

    click_and_pump(&mut harness, "#focus-item-2");
    assert_native_focus_id(&harness, "fm-cmd-focus");
    assert_eq!(
        harness
            .attr("#fm-cmd-focus-input", "aria-activedescendant")
            .as_deref(),
        Some("focus-item-2")
    );

    send_key_and_pump(
        &mut harness,
        Key::Named(NamedKey::ArrowDown),
        Code::ArrowDown,
    );
    assert_eq!(
        harness
            .attr("#fm-cmd-focus-input", "aria-activedescendant")
            .as_deref(),
        Some("focus-item-3")
    );
    send_key_and_pump(&mut harness, Key::Named(NamedKey::ArrowUp), Code::ArrowUp);
    assert_eq!(
        harness
            .attr("#fm-cmd-focus-input", "aria-activedescendant")
            .as_deref(),
        Some("focus-item-2")
    );

    // FM-CMD-2: Focus inside CommandInput -> click item #3 -> focus stays on CommandInput
    focus_node(&mut harness, "#fm-cmd-focus-input");
    assert_native_focus_id(&harness, "fm-cmd-focus-input");

    click_and_pump(&mut harness, "#focus-item-3");
    assert_native_focus_id(&harness, "fm-cmd-focus-input");
    assert_eq!(
        harness
            .attr("#fm-cmd-focus-input", "aria-activedescendant")
            .as_deref(),
        Some("focus-item-3")
    );
}

#[component]
fn NativeCommandDialogCenteredScenario() -> Element {
    let mut open = use_signal(|| false);
    rsx! {
        div {
            style {
                "@keyframes dialog-scale-in {{ from {{ transform: scale(0.95); opacity: 0; }} to {{ transform: scale(1); opacity: 1; }} }}
                 [role='dialog'][data-state='open'] {{ animation: dialog-scale-in 200ms cubic-bezier(0.16, 1, 0.3, 1); }}"
            }
            button {
                id: "open-centered-dlg",
                onclick: move |_| open.set(true),
                "Open"
            }
            CommandDialog {
                id: "fm-centered-dlg",
                content_id: "fm-centered-dlg-content",
                content_style: "width: 400px; height: 240px; background-color: #ffffff;",
                open: Some(open()),
                on_open_change: move |next| open.set(next),
                // No autofocus prop: proves library-owned CommandDialog auto_focus_input
                CommandInput { id: "fm-centered-dlg-input" }
                CommandList {
                    CommandViewport {
                        CommandItem { id: "fm-centered-dlg-item", value: "Run", "Run" }
                    }
                }
            }
        }
    }
}

#[test]
fn test_native_command_dialog_viewport_center_and_auto_focus() {
    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut harness = mount_native_scenario(NativeCommandDialogCenteredScenario);

    click_and_pump(&mut harness, "#open-centered-dlg");
    advance_frame_and_pump(&mut harness, 0.30);

    // FM-CMD-7: Auto-focused CommandInput without consumer autofocus prop
    assert_native_focus_id(&harness, "fm-centered-dlg-input");

    // DEF-CMD-04 / 4B D-3: DialogPopup itself carries both role="dialog" and data-command-dialog=""
    assert_eq!(
        harness.attr("#fm-centered-dlg-content", "role").as_deref(),
        Some("dialog")
    );
    assert_eq!(
        harness
            .attr("#fm-centered-dlg-content", "data-command-dialog")
            .as_deref(),
        Some("")
    );
    assert!(
        harness
            .query("#fm-centered-dlg-content [data-command-dialog]")
            .is_none(),
        "data-command-dialog must be attached directly on DialogPopup without a separate inner wrapper"
    );

    let pos_rect = harness.layout_rect("[data-command-dialog-positioner]");
    let dlg_rect = harness.layout_rect("#fm-centered-dlg-content");
    let pos_cx = pos_rect.x + pos_rect.width * 0.5;
    let pos_cy = pos_rect.y + pos_rect.height * 0.5;
    let dlg_cx = dlg_rect.x + dlg_rect.width * 0.5;
    let dlg_cy = dlg_rect.y + dlg_rect.height * 0.5;
    assert!(
        (dlg_cx - pos_cx).abs() <= 2.0,
        "Dialog X center {dlg_cx} diverged from positioner center {pos_cx}"
    );
    assert!(
        (dlg_cy - pos_cy).abs() <= 2.0,
        "Dialog Y center {dlg_cy} diverged from positioner center {pos_cy}"
    );
}

#[component]
fn NativeCommandItemHandlerToggleScenario() -> Element {
    let mut step = use_signal(|| 0u8);
    let mut cb1_hits = use_signal(|| 0usize);
    let mut cb2_hits = use_signal(|| 0usize);
    let on_select: Option<EventHandler<()>> = match step() {
        0 => None,
        1 => Some(EventHandler::new(move |()| cb1_hits += 1)),
        _ => Some(EventHandler::new(move |()| cb2_hits += 1)),
    };
    let on_pointer_move: Option<EventHandler<PointerEvent>> = match step() {
        0 => None,
        1 => Some(EventHandler::new(move |_| {})),
        _ => Some(EventHandler::new(move |_| {})),
    };

    rsx! {
        div {
            button {
                id: "fm-cmd-advance",
                onclick: move |_| step += 1,
                "Advance"
            }
            div {
                id: "fm-cmd-log",
                "data-cb1": "{cb1_hits}",
                "data-cb2": "{cb2_hits}",
            }
            CommandRoot {
                id: "fm-cmd-toggle-root",
                CommandInput { id: "fm-cmd-toggle-input" }
                CommandList {
                    CommandViewport {
                        CommandItem {
                            id: "fm-cmd-toggle-item",
                            value: "ToggleItem",
                            on_select: on_select,
                            on_pointer_move: on_pointer_move,
                            "ToggleItem"
                        }
                    }
                }
            }
        }
    }
}

#[test]
fn test_native_command_item_handler_toggle_invokes_latest_cb() {
    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut harness = mount_native_scenario(NativeCommandItemHandlerToggleScenario);

    // FM-API-4: None -> Some(cb1) -> Some(cb2) across 3 renders without ValueDroppedError.
    click_and_pump(&mut harness, "#fm-cmd-advance");
    click_and_pump(&mut harness, "#fm-cmd-advance");
    click_and_pump(&mut harness, "#fm-cmd-toggle-item");

    assert_eq!(
        harness.attr("#fm-cmd-log", "data-cb1").as_deref(),
        Some("0")
    );
    assert_eq!(
        harness.attr("#fm-cmd-log", "data-cb2").as_deref(),
        Some("1")
    );
}

#[derive(Clone, Default, PartialEq)]
struct DialogCallbackToggleHits {
    open_cb1: std::rc::Rc<std::cell::Cell<usize>>,
    open_cb2: std::rc::Rc<std::cell::Cell<usize>>,
    value_cb1: std::rc::Rc<std::cell::Cell<usize>>,
    value_cb2: std::rc::Rc<std::cell::Cell<usize>>,
    state_cb1: std::rc::Rc<std::cell::Cell<usize>>,
    state_cb2: std::rc::Rc<std::cell::Cell<usize>>,
    filter_cb1: std::rc::Rc<std::cell::Cell<usize>>,
    filter_cb2: std::rc::Rc<std::cell::Cell<usize>>,
}

#[derive(Clone, PartialEq, Props)]
struct NativeCommandDialogCallbackToggleProps {
    hits: DialogCallbackToggleHits,
}

#[component]
fn NativeCommandDialogCallbackToggleScenario(
    props: NativeCommandDialogCallbackToggleProps,
) -> Element {
    let mut step = use_signal(|| 0u8);
    let mut open = use_signal(|| true);
    let mut search_val = use_signal(String::new);
    let hits = props.hits;

    let on_open_change: Option<EventHandler<bool>> = match step() {
        0 => None,
        1 => {
            let c = hits.open_cb1.clone();
            Some(EventHandler::new(move |next: bool| {
                c.set(c.get() + 1);
                open.set(next);
            }))
        }
        _ => {
            let c = hits.open_cb2.clone();
            Some(EventHandler::new(move |next: bool| {
                c.set(c.get() + 1);
                open.set(next);
            }))
        }
    };

    let on_value_change: Option<EventHandler<String>> = match step() {
        0 => None,
        1 => {
            let c = hits.value_cb1.clone();
            Some(EventHandler::new(move |_: String| {
                c.set(c.get() + 1);
            }))
        }
        _ => {
            let c = hits.value_cb2.clone();
            Some(EventHandler::new(move |_: String| {
                c.set(c.get() + 1);
            }))
        }
    };

    let on_state_change: Option<EventHandler<CommandStateSnapshot>> = match step() {
        0 => None,
        1 => {
            let c = hits.state_cb1.clone();
            Some(EventHandler::new(move |_: CommandStateSnapshot| {
                c.set(c.get() + 1);
            }))
        }
        _ => {
            let c = hits.state_cb2.clone();
            Some(EventHandler::new(move |_: CommandStateSnapshot| {
                c.set(c.get() + 1);
            }))
        }
    };

    let filter: Option<CommandFilterCallback> = match step() {
        0 => None,
        1 => {
            let c = hits.filter_cb1.clone();
            Some(Callback::new(
                move |(_, _, _): (String, String, Vec<String>)| {
                    c.set(c.get() + 1);
                    1.0
                },
            ))
        }
        _ => {
            let c = hits.filter_cb2.clone();
            Some(Callback::new(
                move |(val, _, _): (String, String, Vec<String>)| {
                    c.set(c.get() + 1);
                    if val == "Beta" { 1.0 } else { 0.0 }
                },
            ))
        }
    };

    rsx! {
        CommandDialog {
            id: "l3-cmd-dlg",
            content_id: "l3-dlg-content",
            open: Some(open()),
            on_open_change: on_open_change,
            on_value_change: on_value_change,
            on_state_change: on_state_change,
            filter: filter,
            button {
                id: "l3-advance",
                r#type: "button",
                onclick: move |_| step += 1,
                "Advance"
            }
            button {
                id: "l3-apply-search",
                r#type: "button",
                onclick: move |_| search_val.set("query".to_string()),
                "Search"
            }
            CommandInput {
                id: "l3-dlg-input",
                value: Some(search_val()),
                on_value_change: move |v: String| search_val.set(v),
            }
            CommandList {
                CommandViewport {
                    CommandItem { id: "l3-item-alpha", value: "Alpha", "Alpha" }
                    CommandItem { id: "l3-item-beta", value: "Beta", "Beta" }
                }
            }
        }
    }
}

#[test]
fn test_native_command_dialog_callback_toggles_invoke_latest_without_panic() {
    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let hits = DialogCallbackToggleHits::default();
    let mut harness = mount_native_scenario_with_props(
        NativeCommandDialogCallbackToggleScenario,
        NativeCommandDialogCallbackToggleProps { hits: hits.clone() },
    );

    assert!(harness.query("#l3-dlg-content").is_some());

    // Step 0 -> 1 (None -> Some(cb1)) and Step 1 -> 2 (Some(cb1) -> Some(cb2)) with zero panic
    click_and_pump(&mut harness, "#l3-advance");
    click_and_pump(&mut harness, "#l3-advance");

    let state_cb1_before = hits.state_cb1.get();
    let value_cb1_before = hits.value_cb1.get();
    let filter_cb1_before = hits.filter_cb1.get();

    // Trigger filtering + selection change -> must invoke cb2 (not cb1)
    click_and_pump(&mut harness, "#l3-apply-search");
    assert!(
        hits.filter_cb2.get() > 0,
        "FM-W2-FRM: CommandDialog latest filter cb2 must be invoked"
    );
    assert_eq!(hits.filter_cb1.get(), filter_cb1_before);
    assert!(
        hits.value_cb2.get() > 0,
        "FM-W2-FRM: CommandDialog latest on_value_change cb2 must be invoked"
    );
    assert_eq!(hits.value_cb1.get(), value_cb1_before);
    assert!(
        hits.state_cb2.get() > 0,
        "FM-W2-FRM: CommandDialog latest on_state_change cb2 must be invoked"
    );
    assert_eq!(hits.state_cb1.get(), state_cb1_before);
    assert!(harness.query("#l3-item-beta").is_some());
    assert!(harness.query("#l3-item-alpha").is_none());

    // Escape closes dialog -> must invoke latest on_open_change cb2 (not cb1)
    focus_node(&mut harness, "#l3-dlg-input");
    send_key_and_pump(&mut harness, Key::Named(NamedKey::Escape), Code::Escape);
    advance_frame_and_pump(&mut harness, 0.30);
    assert_eq!(hits.open_cb1.get(), 0);
    assert_eq!(
        hits.open_cb2.get(),
        1,
        "FM-W2-FRM: CommandDialog latest on_open_change cb2 must be invoked on Escape"
    );
    assert!(harness.query("#l3-dlg-content").is_none());
}

#[derive(Clone, Props)]
struct CommandDialogCloseFocusProps {
    close_focus_events: std::rc::Rc<std::cell::Cell<usize>>,
}

impl PartialEq for CommandDialogCloseFocusProps {
    fn eq(&self, other: &Self) -> bool {
        std::rc::Rc::ptr_eq(&self.close_focus_events, &other.close_focus_events)
    }
}

#[component]
fn NativeCommandDialogCloseFocusScenario(props: CommandDialogCloseFocusProps) -> Element {
    let mut open = use_signal(|| false);
    let hits = props.close_focus_events.clone();
    rsx! {
        div {
            button {
                id: "cmd-close-open-btn",
                r#type: "button",
                onclick: move |_| open.set(true),
                "Open"
            }
            button {
                id: "cmd-close-target-btn",
                r#type: "button",
                "Target"
            }
            CommandDialog {
                id: "cmd-close-dlg",
                content_id: "cmd-close-dlg-content",
                open: Some(open()),
                on_open_change: move |next| open.set(next),
                close_focus: Some(monoxus::Dialog::CloseFocusPolicy::Target(
                    "cmd-close-target-btn".to_string(),
                )),
                on_close_auto_focus: move |_evt: monoxus::Dialog::CloseAutoFocusEvent| {
                    hits.set(hits.get() + 1);
                },
                CommandInput { id: "cmd-close-dlg-input" }
                CommandList {
                    CommandViewport {
                        CommandItem { id: "cmd-close-item", value: "Run", "Run" }
                    }
                }
            }
        }
    }
}

#[test]
fn test_native_command_dialog_close_focus_and_on_close_auto_focus_parity() {
    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let hits = std::rc::Rc::new(std::cell::Cell::new(0usize));
    let mut harness = mount_native_scenario_with_props(
        NativeCommandDialogCloseFocusScenario,
        CommandDialogCloseFocusProps {
            close_focus_events: hits.clone(),
        },
    );

    click_and_pump(&mut harness, "#cmd-close-open-btn");
    assert!(harness.query("#cmd-close-dlg-content").is_some());

    focus_node(&mut harness, "#cmd-close-dlg-input");
    send_key_and_pump(&mut harness, Key::Named(NamedKey::Escape), Code::Escape);
    advance_frame_and_pump(&mut harness, 0.30);

    assert!(harness.query("#cmd-close-dlg-content").is_none());
    assert_eq!(
        hits.get(),
        1,
        "W11-2: CommandDialog must forward on_close_auto_focus to DialogPopup"
    );
    assert_native_focus_id(&harness, "#cmd-close-target-btn");
}

#[component]
fn NativeCommandDialogFocusVisibleModalityScenario() -> Element {
    let mut open = use_signal(|| false);
    let mut last_selected = use_signal(String::new);
    rsx! {
        div { style: "padding: 24px;",
            button {
                id: "d3-cmd-trigger",
                r#type: "button",
                style: "width: 140px; height: 36px;",
                onclick: move |_| open.set(true),
                "Open Command"
            }
            div { id: "d3-cmd-selected", "{last_selected}" }
            CommandDialog {
                id: "d3-cmd-dlg",
                content_id: "d3-cmd-content",
                content_style: "width: 360px; background: white;",
                open: Some(open()),
                on_open_change: move |next| open.set(next),
                CommandInput { id: "d3-cmd-input" }
                CommandList {
                    CommandViewport {
                        CommandItem {
                            id: "d3-cmd-item-alpha",
                            value: "Alpha",
                            style: "height: 32px;",
                            on_select: move |_| {
                                last_selected.set("Alpha".to_string());
                                open.set(false);
                            },
                            "Alpha"
                        }
                        CommandItem {
                            id: "d3-cmd-item-beta",
                            value: "Beta",
                            style: "height: 32px;",
                            on_select: move |_| {
                                last_selected.set("Beta".to_string());
                                open.set(false);
                            },
                            "Beta"
                        }
                    }
                }
            }
        }
    }
}

#[test]
fn test_native_command_dialog_restore_focus_visible_modality_matrix() {
    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut harness = mount_native_scenario(NativeCommandDialogFocusVisibleModalityScenario);

    // Case (a): mouse-open -> mouse-click item -> trigger focused with :focus-visible == false
    click_and_pump(&mut harness, "#d3-cmd-trigger");
    advance_frame_and_pump(&mut harness, 0.05);
    assert!(harness.query("#d3-cmd-content").is_some());
    assert_native_focus_id(&harness, "#d3-cmd-input");

    click_and_pump(&mut harness, "#d3-cmd-item-alpha");
    advance_frame_and_pump(&mut harness, 0.05);
    assert!(harness.query("#d3-cmd-content").is_none());
    assert_eq!(harness.text_content("#d3-cmd-selected"), "Alpha");
    assert_native_focus_visible(&harness, "#d3-cmd-trigger", false);

    // Case (b): mouse-open -> type filter in Command::Input -> mouse-click item
    // (CommandItem onmousedown calls prevent_default()) -> trigger focused with :focus-visible == false
    click_and_pump(&mut harness, "#d3-cmd-trigger");
    advance_frame_and_pump(&mut harness, 0.05);
    assert!(harness.query("#d3-cmd-content").is_some());
    assert_native_focus_id(&harness, "#d3-cmd-input");

    send_key_and_pump(&mut harness, Key::Character("b".to_string()), Code::KeyB);
    advance_frame_and_pump(&mut harness, 0.02);
    assert!(harness.query("#d3-cmd-item-beta").is_some());

    click_and_pump(&mut harness, "#d3-cmd-item-beta");
    advance_frame_and_pump(&mut harness, 0.05);
    assert!(harness.query("#d3-cmd-content").is_none());
    assert_eq!(harness.text_content("#d3-cmd-selected"), "Beta");
    assert_native_focus_visible(&harness, "#d3-cmd-trigger", false);

    // Case (c-1): open -> Escape -> trigger focused with :focus-visible == true
    click_and_pump(&mut harness, "#d3-cmd-trigger");
    advance_frame_and_pump(&mut harness, 0.05);
    assert!(harness.query("#d3-cmd-content").is_some());

    send_key_and_pump(&mut harness, Key::Named(NamedKey::Escape), Code::Escape);
    advance_frame_and_pump(&mut harness, 0.05);
    assert!(harness.query("#d3-cmd-content").is_none());
    assert_native_focus_visible(&harness, "#d3-cmd-trigger", true);

    // Case (c-2): open -> Enter selects highlighted item & closes -> trigger focused with :focus-visible == true
    click_and_pump(&mut harness, "#d3-cmd-trigger");
    advance_frame_and_pump(&mut harness, 0.05);
    assert!(harness.query("#d3-cmd-content").is_some());

    send_key_and_pump(&mut harness, Key::Named(NamedKey::Enter), Code::Enter);
    advance_frame_and_pump(&mut harness, 0.05);
    assert!(harness.query("#d3-cmd-content").is_none());
    assert_native_focus_visible(&harness, "#d3-cmd-trigger", true);
}
