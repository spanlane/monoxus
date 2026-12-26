#![allow(unused_imports)]

use crate::common;
use dioxus::prelude::*;
use monoxus::foundation::{compose::FloatingContentChildProps, shared::ScopeHandle};
use monoxus_dom_select::combobox::{COMBOBOX_PARTS, Combobox, ComboboxArrow, ComboboxAutoHighlight, ComboboxPopup, ComboboxPositioner, ComboboxEmpty, ComboboxFilterMode, ComboboxGroup, ComboboxGroupLabel, ComboboxInput, ComboboxInputAttrs, ComboboxItem, ComboboxItemAttrs, ComboboxItemData, ComboboxMode, ComboboxNavKey, ComboboxOptionRegistry, ComboboxPart, ComboboxPortal, ComboboxRelationships, ComboboxRoot, ComboboxScrollAlignment, ComboboxSeparator, ComboboxTrigger, ComboboxList, apply_multiple_toggle, apply_single_toggle, resolve_input_keydown};

use super::fixtures::send_backspace_and_pump;

#[cfg(feature = "native")]
#[test]
fn p1_combobox_chips_clear_boundaries_backspace_pop_and_group_filter_clear() {
    use common::native_fixture::*;
    use monoxus_dom_select::combobox::use_combobox_context;

    let _guard = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());

    #[component]
    fn ClearBoundaryRegistrar() -> Element {
        let ctx = use_combobox_context();
        ctx.runtime.set_clear_id(Some("p1-cbx-clear-btn".to_string()));
        ctx.runtime.register_dismiss_boundary("p1-filter-zzz");
        ctx.runtime.register_dismiss_boundary("p1-filter-clear");
        rsx! {
            button {
                id: "p1-cbx-clear-btn",
                r#type: "button",
                style: "width: 24px; height: 24px;",
                onclick: move |_| {
                    ctx.runtime.set_input_value(String::new(), true);
                },
                "X"
            }
        }
    }

    #[component]
    fn ChipsBackspaceAndGroupScenario() -> Element {
        let mut selected = use_signal(|| vec!["apple".to_string(), "banana".to_string()]);
        let mut query = use_signal(String::new);
        rsx! {
            div { style: "padding: 20px;",
                div { id: "p1-selected-out", "{selected():?}" }
                button {
                    id: "p1-filter-zzz",
                    r#type: "button",
                    style: "width: 80px; height: 24px;",
                    onclick: move |_| query.set("zzz".to_string()),
                    "Filter"
                }
                button {
                    id: "p1-filter-clear",
                    r#type: "button",
                    style: "width: 80px; height: 24px;",
                    onclick: move |_| query.set(String::new()),
                    "Reset"
                }
                ComboboxRoot {
                    id: Some("p1-chips-cbx".to_string()),
                    mode: ComboboxMode::Multiple,
                    values: Some(selected()),
                    on_values_change: move |next: Vec<String>| selected.set(next),
                    input_value: Some(query()),
                    on_input_value_change: move |next: String| query.set(next),
                    default_open: true,
                    div {
                        id: "p1-chips-anchor",
                        style: "display: flex; align-items: center; width: 260px; height: 36px;",
                        span {
                            id: "p1-chip-pill",
                            style: "width: 50px; height: 24px; display: inline-block;",
                            "Apple"
                        }
                        ComboboxInput {
                            id: Some("p1-chips-input".to_string()),
                            style: Some("width: 120px; height: 28px;".to_string()),
                        }
                        ClearBoundaryRegistrar {}
                    }
                    ComboboxPositioner {
                        custom_anchor: Some("p1-chips-anchor".to_string()),
    ComboboxPopup {
                        id: Some("p1-chips-content".to_string()),
                        style: Some("width: 260px; background: white;".to_string()),
                        ComboboxList {
                            ComboboxGroup {
                                id: Some("p1-fruits-group".to_string()),
                                ComboboxItem {
                                    id: Some("p1-opt-apple".to_string()),
                                    value: "apple".to_string(),
                                    label: Some("Apple".to_string()),
                                    "Apple"
                                }
                                ComboboxItem {
                                    id: Some("p1-opt-banana".to_string()),
                                    value: "banana".to_string(),
                                    label: Some("Banana".to_string()),
                                    "Banana"
                                }
                            }
                        }
                    }
}
                }
            }
        }
    }

    let mut harness = mount_native_scenario(ChipsBackspaceAndGroupScenario);
    advance_frame_and_pump(&mut harness, 0.02);

    assert!(harness.query("#p1-chips-content").is_some());

    // Clicking inside ComboboxChips (custom_anchor) must NOT outside-dismiss the popup
    click_and_pump(&mut harness, "#p1-chip-pill");
    advance_frame_and_pump(&mut harness, 0.02);
    assert!(
        harness.query("#p1-chips-content").is_some(),
        "clicking ComboboxChips (custom_anchor) must not trigger outside-dismiss"
    );

    // Clicking ComboboxClear (registered clear_id) must NOT outside-dismiss the popup
    click_and_pump(&mut harness, "#p1-cbx-clear-btn");
    advance_frame_and_pump(&mut harness, 0.02);
    assert!(
        harness.query("#p1-chips-content").is_some(),
        "clicking ComboboxClear must not trigger outside-dismiss"
    );

    // Backspace on empty input in Multiple mode pops the last selected chip ("banana")
    focus_node(&mut harness, "#p1-chips-input");
    send_key_and_pump(
        &mut harness,
        Key::Named(NamedKey::Backspace),
        Code::Backspace,
    );
    assert_eq!(harness.text_content("#p1-selected-out"), "[\"apple\"]");

    // Second Backspace pops "apple"
    send_key_and_pump(
        &mut harness,
        Key::Named(NamedKey::Backspace),
        Code::Backspace,
    );
    assert_eq!(harness.text_content("#p1-selected-out"), "[]");

    // N-P0-04: Filter hiding group sets display: none via Some("style") (inspected via live Stylo style_attribute);
    // clearing filter removes display: none cleanly without unmounting popup.
    let read_inline_css =
        |h: &blitz_test_harness::Harness<dioxus_native_dom::DioxusDocument>, selector: &str| {
            let nid = h.node(selector);
            let base = h.base();
            let node = base.get_node(nid).unwrap();
            let mut css = String::new();
            if let Some(block) = node
                .element_data()
                .and_then(|el| el.style_attribute.as_ref())
            {
                let _ = block.read_with(&node.guard().read()).to_css(&mut css);
            }
            css
        };

    click_and_pump(&mut harness, "#p1-filter-zzz");
    advance_frame_and_pump(&mut harness, 0.02);
    assert!(harness.query("#p1-chips-content").is_some());
    assert!(harness.attr("#p1-fruits-group", "hidden").is_some());
    let hidden_group_style = read_inline_css(&harness, "#p1-fruits-group");
    assert!(
        hidden_group_style.contains("display: none"),
        "empty ComboboxGroup must apply display: none via live style_attribute, got: {hidden_group_style}"
    );

    click_and_pump(&mut harness, "#p1-filter-clear");
    advance_frame_and_pump(&mut harness, 0.02);
    assert!(harness.query("#p1-chips-content").is_some());
    assert_eq!(harness.attr("#p1-fruits-group", "hidden"), None);
    let visible_group_style = read_inline_css(&harness, "#p1-fruits-group");
    assert!(
        !visible_group_style.contains("display: none"),
        "clearing filter must remove display: none from ComboboxGroup, got: {visible_group_style}"
    );
}


#[cfg(feature = "native")]
#[test]
fn wave7b_combobox_base_ui_parts_positioner_empty_clear_value_and_highlight() {
    use crate::common::native_fixture::{advance_frame_and_pump, click_and_pump, focus_node, mount_native_scenario, send_key_and_pump};
    use dioxus::prelude::keyboard_types::{Code, Key, NamedKey};

    #[component]
    fn Wave7bBaseUiScenario() -> Element {
        let mut highlighted_log = use_signal(String::new);
        let items = vec![
            monoxus::Combobox::ItemData::new("apple", "Apple", false),
            monoxus::Combobox::ItemData::new("banana", "Banana", false),
            monoxus::Combobox::ItemData::new("cherry", "Cherry", false),
        ];

        rsx! {
            div {
                style: "padding: 20px;",
                div { id: "w7b-hl-log", "{highlighted_log}" }
                monoxus::Combobox {
                    id: Some("w7b-root".to_string()),
                    items: items,
                    limit: Some(2),
                    modal: true,
                    virtualized: true,
                    on_item_highlighted: move |(val, details): (Option<String>, monoxus::Combobox::HighlightDetails)| {
                        highlighted_log.set(format!(
                            "{}:{}:{:?}",
                            val.unwrap_or_else(|| "none".to_string()),
                            details.reason.as_str(),
                            details.index
                        ));
                    },
                    monoxus::Combobox::Label {
                        id: Some("w7b-label".to_string()),
                        "Fruit"
                    }
                    monoxus::Combobox::InputGroup {
                        id: Some("w7b-input-group".to_string()),
                        monoxus::Combobox::Input {
                            id: Some("w7b-input".to_string()),
                            placeholder: Some("Pick fruit".to_string()),
                        }
                        monoxus::Combobox::Clear {
                            id: Some("w7b-clear".to_string()),
                        }
                        monoxus::Combobox::Trigger {
                            id: Some("w7b-trigger".to_string()),
                            monoxus::Combobox::Icon {
                                id: Some("w7b-icon".to_string()),
                            }
                        }
                    }
                    div {
                        id: "w7b-value-readout",
                        monoxus::Combobox::Value {
                            placeholder: Some("None selected".to_string()),
                        }
                    }
                    monoxus::Combobox::Status {
                        id: Some("w7b-status".to_string()),
                        "Ready"
                    }
                    monoxus::Combobox::Portal {
                        keep_mounted: false,
                        monoxus::Combobox::Backdrop {
                            id: Some("w7b-backdrop".to_string()),
                        }
                        monoxus::Combobox::Positioner {
                            id: Some("w7b-positioner".to_string()),
                            monoxus::Combobox::Popup {
                                id: Some("w7b-popup".to_string()),
                                monoxus::Combobox::Empty {
                                    id: Some("w7b-empty".to_string()),
                                    "No fruits found"
                                }
                                monoxus::Combobox::List {
                                    id: Some("w7b-list".to_string()),
                                    monoxus::Combobox::Collection {
                                        monoxus::Combobox::Group {
                                            id: Some("w7b-group".to_string()),
                                            monoxus::Combobox::GroupLabel {
                                                id: Some("w7b-group-label".to_string()),
                                                "Fruits"
                                            }
                                            monoxus::Combobox::Row {
                                                id: Some("w7b-row".to_string()),
                                                monoxus::Combobox::Item {
                                                    id: Some("w7b-item-apple".to_string()),
                                                    value: "apple",
                                                    label: Some("Apple".to_string()),
                                                    index: Some(0),
                                                    monoxus::Combobox::ItemIndicator {
                                                        id: Some("w7b-ind-apple".to_string()),
                                                        "✓"
                                                    }
                                                    "Apple"
                                                }
                                            }
                                            monoxus::Combobox::Separator {
                                                orientation: Some(monoxus::Combobox::Orientation::Horizontal),
                                            }
                                            monoxus::Combobox::Item {
                                                id: Some("w7b-item-banana".to_string()),
                                                value: "banana",
                                                label: Some("Banana".to_string()),
                                                index: Some(1),
                                                "Banana"
                                            }
                                            monoxus::Combobox::Item {
                                                id: Some("w7b-item-cherry".to_string()),
                                                value: "cherry",
                                                label: Some("Cherry".to_string()),
                                                index: Some(2),
                                                "Cherry"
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

    let mut harness = mount_native_scenario(Wave7bBaseUiScenario);
    advance_frame_and_pump(&mut harness, 0.02);

    // Initial state: Value shows placeholder, Clear is hidden, Status is always mounted,
    // Label wires aria-labelledby on Input.
    assert_eq!(harness.text_content("#w7b-value-readout"), "None selected");
    assert!(harness.query("#w7b-clear").is_none());
    assert_eq!(harness.attr("#w7b-status", "role").as_deref(), Some("status"));
    assert_eq!(
        harness.attr("#w7b-input", "aria-labelledby").as_deref(),
        Some("w7b-label")
    );

    // Open via Trigger -> Backdrop, Positioner, Popup, List mount; limit=2 hides 3rd item;
    // Empty stays mounted as role="status" live region with empty text while list is non-empty.
    click_and_pump(&mut harness, "#w7b-trigger");
    advance_frame_and_pump(&mut harness, 0.02);
    assert!(harness.query("#w7b-backdrop").is_some());
    assert!(harness.query("#w7b-positioner").is_some());
    assert!(harness.query("#w7b-popup").is_some());
    assert!(harness.query("#w7b-list").is_some());
    assert!(harness.query("#w7b-empty").is_some());
    assert_eq!(harness.attr("#w7b-empty", "role").as_deref(), Some("status"));
    assert_eq!(harness.text_content("#w7b-empty"), "");
    assert_eq!(
        harness.attr("#w7b-item-apple", "role").as_deref(),
        Some("gridcell")
    );
    assert!(harness.query("#w7b-item-apple").is_some());
    assert!(harness.query("#w7b-item-banana").is_some());
    assert!(harness.query("#w7b-item-cherry").is_none());

    // Keyboard ArrowDown fires on_item_highlighted with keyboard reason & explicit index 0.
    focus_node(&mut harness, "#w7b-input");
    send_key_and_pump(
        &mut harness,
        Key::Named(NamedKey::ArrowDown),
        Code::ArrowDown,
    );
    assert_eq!(harness.text_content("#w7b-hl-log"), "apple:keyboard:Some(0)");

    // Select via Space on empty input -> Value shows "Apple", Clear mounts.
    send_key_and_pump(&mut harness, Key::Character(" ".into()), Code::Space);
    assert_eq!(harness.text_content("#w7b-value-readout"), "Apple");
    assert!(harness.query("#w7b-clear").is_some());

    // Clicking Clear resets selection and hides Clear.
    click_and_pump(&mut harness, "#w7b-clear");
    assert_eq!(harness.text_content("#w7b-value-readout"), "None selected");
    assert!(harness.query("#w7b-clear").is_none());
}

#[cfg(feature = "native")]
#[test]
fn wave7b_combobox_chips_roving_read_only_inline_and_filtered_items() {
    use crate::common::native_fixture::{advance_frame_and_pump, click_and_pump, focus_node, mount_native_scenario, send_key_and_pump};
    use dioxus::prelude::keyboard_types::{Code, Key, NamedKey};

    #[component]
    fn FilteredCountProbe() -> Element {
        let filtered = monoxus::Combobox::use_filtered_items();
        rsx! {
            div { id: "w7b-filtered-count", "{filtered.len()}" }
        }
    }

    #[component]
    fn Wave7bChipsAndModesScenario() -> Element {
        let mut selected = use_signal(|| vec!["a".to_string(), "b".to_string()]);
        let mut ro_selected = use_signal(|| Some("x".to_string()));
        let items = vec![
            monoxus::Combobox::ItemData::new("a", "Alpha", false),
            monoxus::Combobox::ItemData::new("b", "Beta", false),
            monoxus::Combobox::ItemData::new("g", "Gamma", false),
        ];

        rsx! {
            div {
                style: "padding: 20px;",
                div { id: "w7b-chips-selected", "{selected():?}" }
                monoxus::Combobox {
                    id: Some("w7b-chips-root".to_string()),
                    multiple: true,
                    inline: true,
                    items: items,
                    values: Some(selected()),
                    on_values_change: move |next: Vec<String>| selected.set(next),
                    FilteredCountProbe {}
                    monoxus::Combobox::Chips {
                        id: Some("w7b-chips".to_string()),
                        for val in selected() {
                            monoxus::Combobox::Chip {
                                key: "{val}",
                                id: Some(format!("w7b-chip-{val}")),
                                value: Some(val.clone()),
                                "{val}"
                                monoxus::Combobox::ChipRemove {
                                    id: Some(format!("w7b-chip-rm-{val}")),
                                }
                            }
                        }
                        monoxus::Combobox::Input {
                            id: Some("w7b-chips-input".to_string()),
                        }
                    }
                    monoxus::Combobox::List {
                        id: Some("w7b-inline-list".to_string()),
                        monoxus::Combobox::Item { value: "a", label: Some("Alpha".to_string()), "Alpha" }
                        monoxus::Combobox::Item { value: "b", label: Some("Beta".to_string()), "Beta" }
                        monoxus::Combobox::Item { value: "g", label: Some("Gamma".to_string()), "Gamma" }
                    }
                }

                // Read-only combobox: typing / clicking must not mutate selection.
                div { id: "w7b-ro-val", "{ro_selected():?}" }
                monoxus::Combobox {
                    id: Some("w7b-ro-root".to_string()),
                    read_only: true,
                    value: Some(ro_selected()),
                    on_value_change: move |next: Option<String>| ro_selected.set(next),
                    monoxus::Combobox::Input {
                        id: Some("w7b-ro-input".to_string()),
                    }
                    monoxus::Combobox::Trigger {
                        id: Some("w7b-ro-trigger".to_string()),
                        "Open"
                    }
                }
            }
        }
    }

    let mut harness = mount_native_scenario(Wave7bChipsAndModesScenario);
    advance_frame_and_pump(&mut harness, 0.02);

    assert_eq!(harness.text_content("#w7b-filtered-count"), "3");
    assert_eq!(
        harness.attr("#w7b-chips", "role").as_deref(),
        Some("toolbar")
    );
    assert_eq!(
        harness.attr("#w7b-ro-input", "aria-readonly").as_deref(),
        Some("true")
    );

    // Read-only trigger click does not open.
    click_and_pump(&mut harness, "#w7b-ro-trigger");
    assert_eq!(
        harness.attr("#w7b-ro-input", "aria-expanded").as_deref(),
        Some("false")
    );

    // ChipRemove button removes chip "a".
    click_and_pump(&mut harness, "#w7b-chip-rm-a");
    assert_eq!(harness.text_content("#w7b-chips-selected"), "[\"b\"]");

    // ArrowLeft from empty input focuses last chip ("b"), Backspace removes it.
    focus_node(&mut harness, "#w7b-chips-input");
    send_key_and_pump(
        &mut harness,
        Key::Named(NamedKey::ArrowLeft),
        Code::ArrowLeft,
    );
    send_key_and_pump(
        &mut harness,
        Key::Named(NamedKey::Backspace),
        Code::Backspace,
    );
    assert_eq!(harness.text_content("#w7b-chips-selected"), "[]");
    assert_eq!(harness.attr("#w7b-chips", "role"), None);
}
