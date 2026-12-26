#![allow(unused_imports)]

use crate::common;
use dioxus::prelude::*;
use monoxus::foundation::{compose::FloatingContentChildProps, shared::ScopeHandle};
use monoxus_dom_select::combobox::{COMBOBOX_PARTS, Combobox, ComboboxArrow, ComboboxAutoHighlight, ComboboxPopup, ComboboxPositioner, ComboboxEmpty, ComboboxFilterMode, ComboboxGroup, ComboboxGroupLabel, ComboboxInput, ComboboxInputAttrs, ComboboxItem, ComboboxItemAttrs, ComboboxItemData, ComboboxMode, ComboboxNavKey, ComboboxOptionRegistry, ComboboxPart, ComboboxPortal, ComboboxRelationships, ComboboxRoot, ComboboxScrollAlignment, ComboboxSeparator, ComboboxTrigger, ComboboxList, apply_multiple_toggle, apply_single_toggle, resolve_input_keydown};

use super::fixtures::send_backspace_and_pump;

#[cfg(feature = "native")]
#[test]
fn combobox_controlled_value_and_input_value_syncs_on_initial_selection() {
    use common::native_fixture::*;

    let _guard = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());

    #[component]
    fn ControlledBothScenario() -> Element {
        let mut selected = use_signal(|| None::<String>);
        let mut input_text = use_signal(String::new);
        let mut input_events = use_signal(Vec::<String>::new);
        // Second combobox keeps controlled `value` pending (`None`) during the event turn
        // to prove `on_input_value_change` fires synchronously without waiting for parent re-render.
        let mut pending_value_requests = use_signal(Vec::<Option<String>>::new);
        let mut pending_input_text = use_signal(String::new);
        let mut pending_input_events = use_signal(Vec::<String>::new);

        rsx! {
            div { style: "padding: 24px;",
                span {
                    id: "p1-cbx-val",
                    "{selected().unwrap_or_else(|| \"none\".to_string())}"
                }
                span { id: "p1-cbx-in", "{input_text()}" }
                span { id: "p1-cbx-in-log", "{input_events().join(\",\")}" }
                ComboboxRoot {
                    id: Some("p1-cbx".to_string()),
                    value: Some(selected()),
                    on_value_change: move |v: Option<String>| selected.set(v),
                    input_value: Some(input_text()),
                    on_input_value_change: move |next: String| {
                        input_events.write().push(next.clone());
                        input_text.set(next);
                    },
                    ComboboxInput {
                        id: Some("p1-cbx-input".to_string()),
                        style: Some("width: 180px; height: 32px;".to_string()),
                    }
                    ComboboxTrigger {
                        id: Some("p1-cbx-trig".to_string()),
                        style: Some("width: 32px; height: 32px;".to_string()),
                        "v"
                    }
                    ComboboxPopup {
                        id: Some("p1-cbx-content".to_string()),
                        ComboboxList {
                            ComboboxItem {
                                id: Some("p1-cbx-opt-a".to_string()),
                                value: "a".to_string(),
                                label: Some("Alpha".to_string()),
                                style: Some("width: 180px; height: 32px;".to_string()),
                                "Alpha"
                            }
                            ComboboxItem {
                                id: Some("p1-cbx-opt-b".to_string()),
                                value: "b".to_string(),
                                label: Some("Beta".to_string()),
                                style: Some("width: 180px; height: 32px;".to_string()),
                                "Beta"
                            }
                        }
                    }
                }

                span { id: "p1-pending-val-count", "{pending_value_requests().len()}" }
                span { id: "p1-pending-in", "{pending_input_text()}" }
                span { id: "p1-pending-in-log", "{pending_input_events().join(\",\")}" }
                ComboboxRoot {
                    id: Some("p1-pending-cbx".to_string()),
                    value: Some(None::<String>),
                    on_value_change: move |v: Option<String>| pending_value_requests.write().push(v),
                    input_value: Some(pending_input_text()),
                    on_input_value_change: move |next: String| {
                        pending_input_events.write().push(next.clone());
                        pending_input_text.set(next);
                    },
                    ComboboxInput {
                        id: Some("p1-pending-input".to_string()),
                        style: Some("width: 180px; height: 32px;".to_string()),
                    }
                    ComboboxTrigger {
                        id: Some("p1-pending-trig".to_string()),
                        style: Some("width: 32px; height: 32px;".to_string()),
                        "v"
                    }
                    ComboboxPopup {
                        id: Some("p1-pending-content".to_string()),
                        ComboboxList {
                            ComboboxItem {
                                id: Some("p1-pending-opt-b".to_string()),
                                value: "b".to_string(),
                                label: Some("Beta".to_string()),
                                style: Some("width: 180px; height: 32px;".to_string()),
                                "Beta"
                            }
                        }
                    }
                }
            }
        }
    }

    let mut harness = mount_native_scenario(ControlledBothScenario);

    // Case 1: controlled value (initially None) + controlled input_value
    click_and_pump(&mut harness, "#p1-cbx-trig");
    assert_eq!(
        harness.attr("#p1-cbx-input", "aria-expanded").as_deref(),
        Some("true")
    );
    click_and_pump(&mut harness, "#p1-cbx-opt-b");
    assert_eq!(harness.text_content("#p1-cbx-val"), "b");
    assert_eq!(harness.text_content("#p1-cbx-in"), "Beta");
    assert_eq!(harness.text_content("#p1-cbx-in-log"), "Beta");
    assert_eq!(
        harness.attr("#p1-cbx-input", "aria-expanded").as_deref(),
        Some("false")
    );

    // Case 2: controlled value stays pending during the event turn -> on_input_value_change still fires
    click_and_pump(&mut harness, "#p1-pending-trig");
    assert_eq!(
        harness
            .attr("#p1-pending-input", "aria-expanded")
            .as_deref(),
        Some("true")
    );
    click_and_pump(&mut harness, "#p1-pending-opt-b");
    assert_eq!(harness.text_content("#p1-pending-val-count"), "1");
    assert_eq!(harness.text_content("#p1-pending-in"), "Beta");
    assert_eq!(harness.text_content("#p1-pending-in-log"), "Beta");
}

#[cfg(feature = "native")]
#[test]
fn combobox_value_change_details_cancel_suppresses_input_change_and_keeps_popup_open() {
    use common::native_fixture::*;
    use monoxus::kernel::ChangeEvent;

    let _guard = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());

    #[component]
    fn ControlledVetoScenario() -> Element {
        let mut selected = use_signal(|| None::<String>);
        let mut input_text = use_signal(String::new);
        let mut veto_count = use_signal(|| 0_u32);
        let mut input_change_count = use_signal(|| 0_u32);

        rsx! {
            div { style: "padding: 24px;",
                span {
                    id: "p1-veto-val",
                    "{selected().unwrap_or_else(|| \"none\".to_string())}"
                }
                span { id: "p1-veto-count", "{veto_count()}" }
                span { id: "p1-veto-in-count", "{input_change_count()}" }
                span { id: "p1-veto-in", "{input_text()}" }
                ComboboxRoot {
                    id: Some("p1-veto-cbx".to_string()),
                    value: Some(selected()),
                    on_value_change: move |v: Option<String>| selected.set(v),
                    on_value_change_details: move |ev: ChangeEvent<Option<String>>| {
                        veto_count.set(veto_count() + 1);
                        ev.cancel();
                    },
                    input_value: Some(input_text()),
                    on_input_value_change: move |next: String| {
                        input_change_count.set(input_change_count() + 1);
                        input_text.set(next);
                    },
                    ComboboxInput {
                        id: Some("p1-veto-input".to_string()),
                        style: Some("width: 180px; height: 32px;".to_string()),
                    }
                    ComboboxTrigger {
                        id: Some("p1-veto-trig".to_string()),
                        style: Some("width: 32px; height: 32px;".to_string()),
                        "v"
                    }
                    ComboboxPopup {
                        id: Some("p1-veto-content".to_string()),
                        ComboboxList {
                            ComboboxItem {
                                id: Some("p1-veto-opt-a".to_string()),
                                value: "a".to_string(),
                                label: Some("Alpha".to_string()),
                                style: Some("width: 180px; height: 32px;".to_string()),
                                "Alpha"
                            }
                        }
                    }
                }
            }
        }
    }

    let mut harness = mount_native_scenario(ControlledVetoScenario);

    click_and_pump(&mut harness, "#p1-veto-trig");
    assert_eq!(
        harness.attr("#p1-veto-input", "aria-expanded").as_deref(),
        Some("true")
    );

    click_and_pump(&mut harness, "#p1-veto-opt-a");
    assert_eq!(harness.text_content("#p1-veto-count"), "1");
    assert_eq!(harness.text_content("#p1-veto-val"), "none");
    assert_eq!(harness.text_content("#p1-veto-in-count"), "0");
    assert_eq!(harness.text_content("#p1-veto-in"), "");
    assert_eq!(
        harness.attr("#p1-veto-input", "aria-expanded").as_deref(),
        Some("true")
    );
}


#[cfg(feature = "native")]
#[test]
fn p4_dec_04_combobox_reselect_and_partial_typing_close_reconcile_shows_all_items() {
    use common::native_fixture::*;
    use keyboard_types::{Code, Key, NamedKey};

    let _guard = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());

    #[component]
    fn ReselectNoDeselectScenario() -> Element {
        rsx! {
            div { style: "padding: 24px;",
                ComboboxRoot {
                    id: Some("p4-cbx".to_string()),
                    allow_deselect: false,
                    ComboboxInput {
                        id: Some("p4-cbx-input".to_string()),
                        style: Some("width: 200px; height: 32px;".to_string()),
                    }
                    ComboboxTrigger {
                        id: Some("p4-cbx-trigger".to_string()),
                        style: Some("width: 32px; height: 32px;".to_string()),
                        "v"
                    }
                    ComboboxPopup {
                        id: Some("p4-cbx-content".to_string()),
                        ComboboxList {
                            ComboboxItem {
                                id: Some("p4-cbx-opt-dioxus".to_string()),
                                value: "dioxus".to_string(),
                                label: Some("Dioxus".to_string()),
                                style: Some("width: 200px; height: 28px;".to_string()),
                                "Dioxus"
                            }
                            ComboboxItem {
                                id: Some("p4-cbx-opt-leptos".to_string()),
                                value: "leptos".to_string(),
                                label: Some("Leptos".to_string()),
                                style: Some("width: 200px; height: 28px;".to_string()),
                                "Leptos"
                            }
                            ComboboxItem {
                                id: Some("p4-cbx-opt-yew".to_string()),
                                value: "yew".to_string(),
                                label: Some("Yew".to_string()),
                                style: Some("width: 200px; height: 28px;".to_string()),
                                "Yew"
                            }
                        }
                    }
                }
            }
        }
    }

    let mut harness = mount_native_scenario(ReselectNoDeselectScenario);

    // 1. Open and select "Dioxus"
    click_and_pump(&mut harness, "#p4-cbx-trigger");
    assert!(harness.query("#p4-cbx-opt-dioxus").is_some());
    assert!(harness.query("#p4-cbx-opt-leptos").is_some());
    assert!(harness.query("#p4-cbx-opt-yew").is_some());

    click_and_pump(&mut harness, "#p4-cbx-opt-dioxus");
    advance_frame_and_pump(&mut harness, 0.05);
    assert!(harness.query("#p4-cbx-content").is_none());
    assert_eq!(
        harness.attr("#p4-cbx-input", "value").as_deref(),
        Some("Dioxus")
    );

    // 2. Reopen -> all 3 items visible, then re-select the already-selected item ("Dioxus")
    click_and_pump(&mut harness, "#p4-cbx-trigger");
    assert!(harness.query("#p4-cbx-opt-dioxus").is_some());
    assert!(harness.query("#p4-cbx-opt-leptos").is_some());
    assert!(harness.query("#p4-cbx-opt-yew").is_some());

    click_and_pump(&mut harness, "#p4-cbx-opt-dioxus");
    advance_frame_and_pump(&mut harness, 0.05);
    assert!(harness.query("#p4-cbx-content").is_none());
    assert_eq!(
        harness.attr("#p4-cbx-input", "value").as_deref(),
        Some("Dioxus")
    );

    // 3. Reopen after re-selecting -> all 3 items MUST still be visible (not filtered to 1!)
    click_and_pump(&mut harness, "#p4-cbx-trigger");
    assert!(
        harness.query("#p4-cbx-opt-dioxus").is_some()
            && harness.query("#p4-cbx-opt-leptos").is_some()
            && harness.query("#p4-cbx-opt-yew").is_some(),
        "reopening after re-selecting currently selected item must show all items"
    );

    // 4. Partially edit input ("Dioxus" -> "Dio") so list filters to 1 item, then re-select "Dioxus"
    send_backspace_and_pump(&mut harness);
    send_backspace_and_pump(&mut harness);
    send_backspace_and_pump(&mut harness);
    assert!(harness.query("#p4-cbx-opt-dioxus").is_some());
    assert!(harness.query("#p4-cbx-opt-leptos").is_none());
    assert!(harness.query("#p4-cbx-opt-yew").is_none());

    click_and_pump(&mut harness, "#p4-cbx-opt-dioxus");
    advance_frame_and_pump(&mut harness, 0.05);
    assert!(harness.query("#p4-cbx-content").is_none());
    assert_eq!(
        harness.attr("#p4-cbx-input", "value").as_deref(),
        Some("Dioxus"),
        "re-selecting already-selected item after partial typing must restore full selected label"
    );

    // 5. Reopen -> all 3 items MUST be visible
    click_and_pump(&mut harness, "#p4-cbx-trigger");
    assert!(
        harness.query("#p4-cbx-opt-dioxus").is_some()
            && harness.query("#p4-cbx-opt-leptos").is_some()
            && harness.query("#p4-cbx-opt-yew").is_some(),
        "reopening after partial typing + re-select must show all items"
    );

    // 6. Partially edit input ("Dioxus" -> "Dio") and press Escape without selecting ->
    //    exit completion reconciles input_value back to "Dioxus" and next open shows all items.
    send_backspace_and_pump(&mut harness);
    send_backspace_and_pump(&mut harness);
    send_backspace_and_pump(&mut harness);
    assert!(harness.query("#p4-cbx-opt-leptos").is_none());

    send_key_and_pump(&mut harness, Key::Named(NamedKey::Escape), Code::Escape);
    advance_frame_and_pump(&mut harness, 0.05);
    assert!(harness.query("#p4-cbx-content").is_none());
    assert_eq!(
        harness.attr("#p4-cbx-input", "value").as_deref(),
        Some("Dioxus"),
        "closing single-mode combobox after partial typing must reconcile input_value to selected label"
    );

    click_and_pump(&mut harness, "#p4-cbx-trigger");
    assert!(
        harness.query("#p4-cbx-opt-dioxus").is_some()
            && harness.query("#p4-cbx-opt-leptos").is_some()
            && harness.query("#p4-cbx-opt-yew").is_some(),
        "reopening after Escape close must show all items"
    );

    // 7. allow_deselect = true + clear_on_deselect = false: deselecting and closing reconciles
    //    uncontrolled input_value to "" so subsequent opens show all items instead of 1.
    #[component]
    fn DeselectCloseReconcileScenario() -> Element {
        rsx! {
            div { style: "padding: 24px;",
                ComboboxRoot {
                    id: Some("p4-desel-cbx".to_string()),
                    allow_deselect: true,
                    default_value: Some("dioxus".to_string()),
                    default_input_value: Some("Dioxus".to_string()),
                    ComboboxInput {
                        id: Some("p4-desel-input".to_string()),
                        style: Some("width: 200px; height: 32px;".to_string()),
                    }
                    ComboboxTrigger {
                        id: Some("p4-desel-trigger".to_string()),
                        style: Some("width: 32px; height: 32px;".to_string()),
                        "v"
                    }
                    ComboboxPopup {
                        id: Some("p4-desel-content".to_string()),
                        ComboboxList {
                            ComboboxItem {
                                id: Some("p4-desel-opt-dioxus".to_string()),
                                value: "dioxus".to_string(),
                                label: Some("Dioxus".to_string()),
                                style: Some("width: 200px; height: 28px;".to_string()),
                                "Dioxus"
                            }
                            ComboboxItem {
                                id: Some("p4-desel-opt-leptos".to_string()),
                                value: "leptos".to_string(),
                                label: Some("Leptos".to_string()),
                                style: Some("width: 200px; height: 28px;".to_string()),
                                "Leptos"
                            }
                        }
                    }
                }
            }
        }
    }

    let mut desel_harness = mount_native_scenario(DeselectCloseReconcileScenario);
    click_and_pump(&mut desel_harness, "#p4-desel-trigger");
    click_and_pump(&mut desel_harness, "#p4-desel-opt-dioxus");
    send_key_and_pump(
        &mut desel_harness,
        Key::Named(NamedKey::Escape),
        Code::Escape,
    );
    advance_frame_and_pump(&mut desel_harness, 0.05);
    assert!(desel_harness.query("#p4-desel-content").is_none());
    assert_eq!(
        desel_harness.attr("#p4-desel-input", "value").as_deref(),
        Some(""),
        "closing single-mode combobox with value=None must reconcile input_value to empty string"
    );

    click_and_pump(&mut desel_harness, "#p4-desel-trigger");
    assert!(
        desel_harness.query("#p4-desel-opt-dioxus").is_some()
            && desel_harness.query("#p4-desel-opt-leptos").is_some(),
        "reopening after deselect + close must show all items"
    );
}

#[cfg(feature = "native")]
#[test]
fn combobox_reopen_scrolls_selected_into_view_and_guards_no_selection_typing_and_arrow_open() {
    use common::native_fixture::*;
    use keyboard_types::{Code, Key, NamedKey};

    let _guard = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());

    #[component]
    fn ReopenScrollScenario() -> Element {
        let items: Vec<String> = (0..15).map(|i| format!("item-{i:02}")).collect();
        rsx! {
            div { style: "padding: 24px;",
                ComboboxRoot {
                    id: Some("b6-reopen-cbx".to_string()),
                    ComboboxInput {
                        id: Some("b6-reopen-input".to_string()),
                        style: Some("width: 200px; height: 32px;".to_string()),
                    }
                    ComboboxTrigger {
                        id: Some("b6-reopen-trigger".to_string()),
                        style: Some("width: 32px; height: 32px;".to_string()),
                        "v"
                    }
                    ComboboxPositioner {
                        id: Some("b6-reopen-pos".to_string()),
                        ComboboxPopup {
                            id: Some("b6-reopen-popup".to_string()),
                            style: Some("width: 220px; height: 120px;".to_string()),
                            ComboboxList {
                                id: Some("b6-reopen-list".to_string()),
                                style: Some("height: 120px; overflow-y: auto;".to_string()),
                                for val in items {
                                    ComboboxItem {
                                        key: "{val}",
                                        id: Some(format!("b6-reopen-opt-{val}")),
                                        value: val.clone(),
                                        label: Some(val.clone()),
                                        style: Some("height: 32px; width: 200px;".to_string()),
                                        "{val}"
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    let mut harness = mount_native_scenario(ReopenScrollScenario);

    // 1. Opening with no selection keeps aria-activedescendant unset.
    click_and_pump(&mut harness, "#b6-reopen-trigger");
    for _ in 0..4 {
        advance_frame_and_pump(&mut harness, 0.02);
    }
    assert_eq!(
        harness.attr("#b6-reopen-input", "aria-expanded").as_deref(),
        Some("true")
    );
    assert_eq!(
        harness.attr("#b6-reopen-input", "aria-activedescendant"),
        None,
        "opening with no selection and default auto_highlight must keep aria-activedescendant unset"
    );

    // 2. Select lower-list item (`item-12`) via keyboard (`End` + `ArrowUp` x2 + `Enter`) so it
    //    is genuinely selected inside the 120px scrollable list, then verify closed state.
    focus_node(&mut harness, "#b6-reopen-input");
    send_key_and_pump(&mut harness, Key::Named(NamedKey::End), Code::End);
    send_key_and_pump(&mut harness, Key::Named(NamedKey::ArrowUp), Code::ArrowUp);
    send_key_and_pump(&mut harness, Key::Named(NamedKey::ArrowUp), Code::ArrowUp);
    send_key_and_pump(&mut harness, Key::Named(NamedKey::Enter), Code::Enter);
    for _ in 0..4 {
        advance_frame_and_pump(&mut harness, 0.02);
    }
    assert_eq!(
        harness.attr("#b6-reopen-input", "aria-expanded").as_deref(),
        Some("false")
    );
    assert_eq!(
        harness.attr("#b6-reopen-input", "value").as_deref(),
        Some("item-13"),
        "item-13 must be committed before testing reopen scroll"
    );

    // 3. Reopen via trigger -> highlights `item-13` and scrolls it into the 120px viewport.
    click_and_pump(&mut harness, "#b6-reopen-trigger");
    for _ in 0..6 {
        advance_frame_and_pump(&mut harness, 0.02);
    }
    assert_eq!(
        harness
            .attr("#b6-reopen-input", "aria-activedescendant")
            .as_deref(),
        Some("b6-reopen-opt-item-13")
    );
    let list_node = harness.node("#b6-reopen-list");
    let scroll_y = harness
        .base()
        .get_node(list_node)
        .expect("list node")
        .scroll_offset()
        .y;
    assert!(
        scroll_y > 100.0,
        "reopening with item-13 selected must scroll list viewport down, got scroll_y={scroll_y}"
    );
    let list_rect = harness.layout_rect("#b6-reopen-list");
    let item_rect = harness.layout_rect("#b6-reopen-opt-item-13");
    assert!(
        item_rect.y >= list_rect.y - 1.0
            && item_rect.y + item_rect.height <= list_rect.y + list_rect.height + 1.0,
        "selected item rect {item_rect:?} must be inside list viewport {list_rect:?}"
    );

    // 4. Close and press Backspace while closed -> typing/editing while closed cancels `Selected`.
    send_key_and_pump(&mut harness, Key::Named(NamedKey::Escape), Code::Escape);
    for _ in 0..4 {
        advance_frame_and_pump(&mut harness, 0.02);
    }
    assert_eq!(
        harness.attr("#b6-reopen-input", "aria-expanded").as_deref(),
        Some("false")
    );
    focus_node(&mut harness, "#b6-reopen-input");
    send_backspace_and_pump(&mut harness);
    for _ in 0..4 {
        advance_frame_and_pump(&mut harness, 0.02);
    }
    assert_eq!(
        harness.attr("#b6-reopen-input", "aria-expanded").as_deref(),
        Some("true")
    );
    assert_eq!(
        harness.attr("#b6-reopen-input", "aria-activedescendant"),
        None,
        "editing while closed with auto_highlight=None must cancel pending Selected highlight"
    );

    // 5. Close (restores input to selected label) and open via closed ArrowDown -> scrolls into view.
    send_key_and_pump(&mut harness, Key::Named(NamedKey::Escape), Code::Escape);
    for _ in 0..4 {
        advance_frame_and_pump(&mut harness, 0.02);
    }
    focus_node(&mut harness, "#b6-reopen-input");
    send_key_and_pump(&mut harness, Key::Named(NamedKey::ArrowDown), Code::ArrowDown);
    for _ in 0..6 {
        advance_frame_and_pump(&mut harness, 0.02);
    }
    assert_eq!(
        harness.attr("#b6-reopen-input", "aria-expanded").as_deref(),
        Some("true")
    );
    let arrow_list_node = harness.node("#b6-reopen-list");
    let arrow_scroll_y = harness
        .base()
        .get_node(arrow_list_node)
        .expect("list node")
        .scroll_offset()
        .y;
    assert!(
        arrow_scroll_y > 100.0,
        "opening with closed ArrowDown when item-12 is selected must scroll viewport once ready, got {arrow_scroll_y}"
    );
}

#[cfg(feature = "native")]
#[test]
fn combobox_multiple_reopen_anchors_to_first_rendered_selected_item() {
    use common::native_fixture::*;
    use keyboard_types::{Code, Key, NamedKey};

    let _guard = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());

    #[component]
    fn MultipleOrderScenario() -> Element {
        rsx! {
            div { style: "padding: 24px;",
                ComboboxRoot {
                    id: Some("b6-multi-cbx".to_string()),
                    mode: ComboboxMode::Multiple,
                    ComboboxInput {
                        id: Some("b6-multi-input".to_string()),
                        style: Some("width: 200px; height: 32px;".to_string()),
                    }
                    ComboboxTrigger {
                        id: Some("b6-multi-trigger".to_string()),
                        style: Some("width: 32px; height: 32px;".to_string()),
                        "v"
                    }
                    ComboboxPopup {
                        id: Some("b6-multi-popup".to_string()),
                        ComboboxList {
                            id: Some("b6-multi-list".to_string()),
                            ComboboxItem {
                                id: Some("b6-multi-opt-a".to_string()),
                                value: "a".to_string(),
                                label: Some("Alpha".to_string()),
                                style: Some("height: 28px;".to_string()),
                                "Alpha"
                            }
                            ComboboxItem {
                                id: Some("b6-multi-opt-b".to_string()),
                                value: "b".to_string(),
                                label: Some("Beta".to_string()),
                                style: Some("height: 28px;".to_string()),
                                "Beta"
                            }
                            ComboboxItem {
                                id: Some("b6-multi-opt-c".to_string()),
                                value: "c".to_string(),
                                label: Some("Gamma".to_string()),
                                style: Some("height: 28px;".to_string()),
                                "Gamma"
                            }
                            ComboboxItem {
                                id: Some("b6-multi-opt-d".to_string()),
                                value: "d".to_string(),
                                label: Some("Delta".to_string()),
                                style: Some("height: 28px;".to_string()),
                                "Delta"
                            }
                        }
                    }
                }
            }
        }
    }

    let mut harness = mount_native_scenario(MultipleOrderScenario);
    click_and_pump(&mut harness, "#b6-multi-trigger");
    // Select `d` first, then `b` (insertion order = ["d", "b"], rendered order = b before d).
    click_and_pump(&mut harness, "#b6-multi-opt-d");
    assert_eq!(
        harness.attr("#b6-multi-opt-d", "aria-selected").as_deref(),
        Some("true")
    );
    click_and_pump(&mut harness, "#b6-multi-opt-b");
    assert_eq!(
        harness.attr("#b6-multi-opt-b", "aria-selected").as_deref(),
        Some("true")
    );

    send_key_and_pump(&mut harness, Key::Named(NamedKey::Escape), Code::Escape);
    for _ in 0..4 {
        advance_frame_and_pump(&mut harness, 0.02);
    }
    assert_eq!(
        harness.attr("#b6-multi-input", "aria-expanded").as_deref(),
        Some("false"),
        "Escape must close multiple-select popup before reopen"
    );

    // Reopen -> must highlight `b` (first in rendered order), not `d`.
    click_and_pump(&mut harness, "#b6-multi-trigger");
    for _ in 0..4 {
        advance_frame_and_pump(&mut harness, 0.02);
    }
    assert_eq!(
        harness.attr("#b6-multi-opt-b", "aria-selected").as_deref(),
        Some("true")
    );
    assert_eq!(
        harness.attr("#b6-multi-opt-d", "aria-selected").as_deref(),
        Some("true")
    );
    assert_eq!(
        harness
            .attr("#b6-multi-input", "aria-activedescendant")
            .as_deref(),
        Some("b6-multi-opt-b"),
        "multiple-select reopen must highlight first selected item in rendered order"
    );
}

#[cfg(feature = "native")]
#[test]
fn combobox_reopen_under_scale_preserves_scroll_padding_bottom_inset() {
    use common::native_fixture::*;

    let _guard = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());

    #[component]
    fn ScaledScrollPaddingScenario() -> Element {
        let items: Vec<(String, String)> = (0..12)
            .map(|i| (format!("fruit-{i:02}"), format!("Fruit {i:02}")))
            .collect();
        rsx! {
            div { style: "padding: 24px;",
                ComboboxRoot {
                    id: Some("scale-sp-cbx".to_string()),
                    default_value: Some("fruit-09".to_string()),
                    ComboboxInput {
                        id: Some("scale-sp-input".to_string()),
                        style: Some("width: 180px; height: 32px;".to_string()),
                    }
                    ComboboxTrigger {
                        id: Some("scale-sp-trigger".to_string()),
                        style: Some("width: 32px; height: 32px;".to_string()),
                        "v"
                    }
                    ComboboxPopup {
                        id: Some("scale-sp-popup".to_string()),
                        style: Some("width: 180px; scale: 0.98;".to_string()),
                        ComboboxList {
                            id: Some("scale-sp-list".to_string()),
                            style: Some(
                                "height: 160px; overflow-y: auto; padding: 4px; scroll-padding-block: 4px; box-sizing: border-box;"
                                    .to_string(),
                            ),
                            for (val, lbl) in items {
                                ComboboxItem {
                                    key: "{val}",
                                    id: Some(format!("scale-sp-{val}")),
                                    value: val,
                                    label: Some(lbl.clone()),
                                    style: Some("height: 32px; box-sizing: border-box;".to_string()),
                                    "{lbl}"
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    let mut harness = mount_native_scenario(ScaledScrollPaddingScenario);

    // Open, close, and reopen to exercise the full reopen scroll path under `scale: 0.98`.
    click_and_pump(&mut harness, "#scale-sp-trigger");
    for _ in 0..4 {
        advance_frame_and_pump(&mut harness, 0.02);
    }
    send_key_and_pump(&mut harness, Key::Named(NamedKey::Escape), Code::Escape);
    for _ in 0..4 {
        advance_frame_and_pump(&mut harness, 0.02);
    }
    click_and_pump(&mut harness, "#scale-sp-trigger");
    for _ in 0..6 {
        advance_frame_and_pump(&mut harness, 0.02);
    }

    let list_node = harness.node("#scale-sp-list");
    let scroll_y = harness
        .base()
        .get_node(list_node)
        .expect("combobox list node should exist")
        .scroll_offset()
        .y;
    // Unscaled geometry: padding-top(4) + 9 * 32 = 292..324, client_height = 160,
    // scroll-padding-bottom = 4 -> visible_bottom = 156 -> exact scroll_top = 324 - 156 = 168.0.
    assert!(
        (scroll_y - 168.0).abs() <= 0.5,
        "reopened combobox under scale(0.98) + scroll-padding-block(4px) must land at unscaled scroll_top 168.0, got {scroll_y}"
    );
}
