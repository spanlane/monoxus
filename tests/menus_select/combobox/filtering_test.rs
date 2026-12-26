#![allow(unused_imports)]

use crate::common;
use dioxus::prelude::*;
use monoxus::foundation::{compose::FloatingContentChildProps, shared::ScopeHandle};
use monoxus_dom_select::combobox::{COMBOBOX_PARTS, Combobox, ComboboxArrow, ComboboxAutoHighlight, ComboboxPopup, ComboboxPositioner, ComboboxEmpty, ComboboxFilterMode, ComboboxGroup, ComboboxGroupLabel, ComboboxInput, ComboboxInputAttrs, ComboboxItem, ComboboxItemAttrs, ComboboxItemData, ComboboxMode, ComboboxNavKey, ComboboxOptionRegistry, ComboboxPart, ComboboxPortal, ComboboxRelationships, ComboboxRoot, ComboboxScrollAlignment, ComboboxSeparator, ComboboxTrigger, ComboboxList, apply_multiple_toggle, apply_single_toggle, resolve_input_keydown};

use super::fixtures::send_backspace_and_pump;

#[cfg(feature = "native")]
#[test]
fn fm_cbx_1_filter_clear_reopen_preserves_exact_visual_dom_order() {
    use common::native_fixture::*;
    use keyboard_types::{Code, Key, NamedKey};

    let _guard = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());

    #[component]
    fn FilterOrderScenario() -> Element {
        let all = [
            ("dioxus", "Dioxus"),
            ("leptos", "Leptos"),
            ("yew", "Yew"),
            ("egui", "egui"),
            ("iced", "Iced"),
            ("slint", "Slint"),
        ];
        let mut filter_text = use_signal(String::new);
        let q = filter_text().to_lowercase();
        let filtered: Vec<(&str, &str)> = all
            .iter()
            .copied()
            .filter(|(v, l)| q.is_empty() || l.to_lowercase().contains(&q) || v.contains(&q))
            .collect();

        rsx! {
            div { style: "padding: 24px;",
                button {
                    id: "set-filter-le",
                    r#type: "button",
                    style: "width: 80px; height: 24px;",
                    onclick: move |_| filter_text.set("le".to_string()),
                    "Filter le"
                }
                button {
                    id: "clear-filter",
                    r#type: "button",
                    style: "width: 80px; height: 24px;",
                    onclick: move |_| filter_text.set(String::new()),
                    "Clear"
                }
                ComboboxRoot {
                    id: Some("fm1-cbx".to_string()),
                    input_value: Some(filter_text()),
                    on_input_value_change: move |v: String| filter_text.set(v),
                    ComboboxInput {
                        id: Some("fm1-input".to_string()),
                        style: Some("width: 200px; height: 32px;".to_string()),
                    }
                    ComboboxTrigger {
                        id: Some("fm1-trigger".to_string()),
                        style: Some("width: 32px; height: 32px;".to_string()),
                        "v"
                    }
                    ComboboxPopup {
                        id: Some("fm1-content".to_string()),
                        ComboboxList {
                            for (val, label) in filtered {
                                ComboboxItem {
                                    key: "{val}",
                                    id: Some(format!("fm1-item-{val}")),
                                    value: val.to_string(),
                                    label: Some(label.to_string()),
                                    style: Some("height: 24px;".to_string()),
                                    "{label}"
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    let mut harness = mount_native_scenario(FilterOrderScenario);

    // Open menu, filter to single item ("leptos"), then clear so all 6 remount with recycled ScopeIds
    click_and_pump(&mut harness, "#fm1-trigger");
    assert_eq!(
        harness.attr("#fm1-input", "aria-expanded").as_deref(),
        Some("true")
    );

    click_and_pump(&mut harness, "#set-filter-le");
    click_and_pump(&mut harness, "#clear-filter");

    // Reopen via trigger and step ArrowDown through all 6 items in exact visual DOM order
    click_and_pump(&mut harness, "#fm1-trigger");
    if harness.attr("#fm1-input", "aria-expanded").as_deref() != Some("true") {
        click_and_pump(&mut harness, "#fm1-trigger");
    }
    assert_eq!(
        harness.attr("#fm1-input", "aria-expanded").as_deref(),
        Some("true")
    );

    let expected_order = [
        "fm1-item-dioxus",
        "fm1-item-leptos",
        "fm1-item-yew",
        "fm1-item-egui",
        "fm1-item-iced",
        "fm1-item-slint",
    ];
    for expected in expected_order {
        send_key_and_pump(
            &mut harness,
            Key::Named(NamedKey::ArrowDown),
            Code::ArrowDown,
        );
        assert_eq!(
            harness
                .attr("#fm1-input", "aria-activedescendant")
                .as_deref(),
            Some(expected),
            "ArrowDown order diverged from visual DOM order"
        );
    }
    // ArrowUp returns in exact reverse DOM order
    send_key_and_pump(&mut harness, Key::Named(NamedKey::ArrowUp), Code::ArrowUp);
    assert_eq!(
        harness
            .attr("#fm1-input", "aria-activedescendant")
            .as_deref(),
        Some("fm1-item-iced")
    );
}


#[cfg(feature = "native")]
#[test]
fn fm_cbx_u1_builtin_filtering_empty_state_clear_restore_and_hidden_nav_guard() {
    use common::native_fixture::*;
    use keyboard_types::{Code, Key, NamedKey};

    let _guard = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());

    #[component]
    fn BuiltinFilterScenario() -> Element {
        let mut selected = use_signal(|| None::<String>);

        rsx! {
            div { style: "padding: 24px;",
                span {
                    id: "u1-f-selected",
                    "{selected().unwrap_or_else(|| \"none\".to_string())}"
                }
                ComboboxRoot {
                    id: Some("u1-f-cbx".to_string()),
                    value: Some(selected()),
                    on_value_change: move |v| selected.set(v),
                    ComboboxInput {
                        id: Some("u1-f-input".to_string()),
                        style: Some("width: 200px; height: 32px;".to_string()),
                    }
                    ComboboxTrigger {
                        id: Some("u1-f-trigger".to_string()),
                        style: Some("width: 32px; height: 32px;".to_string()),
                        "v"
                    }
                    ComboboxPopup {
                        id: Some("u1-f-content".to_string()),
                        ComboboxList {
                            id: Some("u1-f-viewport".to_string()),
                            ComboboxEmpty {
                                id: Some("u1-f-empty".to_string()),
                                "No results found"
                            }
                            ComboboxGroup {
                                id: Some("u1-f-grp-fruits".to_string()),
                                group_key: Some("fruits".to_string()),
                                ComboboxGroupLabel { "Fruits" }
                                ComboboxItem {
                                    id: Some("u1-f-opt-apple".to_string()),
                                    value: "apple".to_string(),
                                    label: Some("Apple".to_string()),
                                    style: Some("height: 24px;".to_string()),
                                    "Apple"
                                }
                                ComboboxItem {
                                    id: Some("u1-f-opt-banana".to_string()),
                                    value: "banana".to_string(),
                                    label: Some("Banana".to_string()),
                                    style: Some("height: 24px;".to_string()),
                                    "Banana"
                                }
                                ComboboxItem {
                                    id: Some("u1-f-opt-pineapple".to_string()),
                                    value: "pineapple".to_string(),
                                    label: Some("Pineapple".to_string()),
                                    style: Some("height: 24px;".to_string()),
                                    "Pineapple"
                                }
                            }
                            ComboboxGroup {
                                id: Some("u1-f-grp-veggies".to_string()),
                                group_key: Some("veggies".to_string()),
                                ComboboxGroupLabel { "Veggies" }
                                ComboboxItem {
                                    id: Some("u1-f-opt-carrot".to_string()),
                                    value: "carrot".to_string(),
                                    label: Some("Carrot".to_string()),
                                    style: Some("height: 24px;".to_string()),
                                    "Carrot"
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    let mut harness = mount_native_scenario(BuiltinFilterScenario);

    // Open menu: all 4 items visible, ComboboxEmpty absent, data-empty absent
    click_and_pump(&mut harness, "#u1-f-trigger");
    assert_eq!(
        harness.attr("#u1-f-input", "aria-expanded").as_deref(),
        Some("true")
    );
    assert!(harness.query("#u1-f-opt-apple").is_some());
    assert!(harness.query("#u1-f-opt-banana").is_some());
    assert!(harness.query("#u1-f-opt-pineapple").is_some());
    assert!(harness.query("#u1-f-opt-carrot").is_some());
    assert!(harness.query("#u1-f-empty").is_none());
    assert_eq!(harness.attr("#u1-f-content", "data-empty"), None);
    assert_eq!(harness.attr("#u1-f-viewport", "data-empty"), None);

    // Type non-matching query "zzz" directly into the focused input
    for _ in 0..3 {
        send_key_and_pump(&mut harness, Key::Character("z".into()), Code::KeyZ);
    }
    assert!(harness.query("#u1-f-opt-apple").is_none());
    assert!(harness.query("#u1-f-opt-banana").is_none());
    assert!(harness.query("#u1-f-opt-pineapple").is_none());
    assert!(harness.query("#u1-f-opt-carrot").is_none());
    assert_eq!(
        harness.attr("#u1-f-content", "data-empty").as_deref(),
        Some("")
    );
    assert_eq!(
        harness.attr("#u1-f-viewport", "data-empty").as_deref(),
        Some("")
    );
    assert_eq!(
        harness.attr("#u1-f-grp-fruits", "data-empty").as_deref(),
        Some("")
    );
    assert_eq!(
        harness.attr("#u1-f-grp-veggies", "data-empty").as_deref(),
        Some("")
    );
    assert!(harness.query("#u1-f-empty").is_some());
    assert_eq!(
        harness.attr("#u1-f-empty", "data-combobox-empty").as_deref(),
        Some("")
    );
    assert_eq!(
        harness.attr("#u1-f-empty", "data-empty").as_deref(),
        Some("")
    );

    // Pressing ArrowDown and Enter MUST NOT highlight or select hidden items;
    // unhighlighted Enter closes the popup (Base UI form-submit passthrough).
    send_key_and_pump(
        &mut harness,
        Key::Named(NamedKey::ArrowDown),
        Code::ArrowDown,
    );
    assert_eq!(harness.attr("#u1-f-input", "aria-activedescendant"), None);
    send_key_and_pump(&mut harness, Key::Named(NamedKey::Enter), Code::Enter);
    assert_eq!(harness.text_content("#u1-f-selected"), "none");
    assert_eq!(
        harness.attr("#u1-f-input", "aria-expanded").as_deref(),
        Some("false")
    );

    // Clearing the query (3 backspaces) reopens, restores ALL registered items and hides ComboboxEmpty
    for _ in 0..3 {
        send_backspace_and_pump(&mut harness);
    }
    assert!(harness.query("#u1-f-opt-apple").is_some());
    assert!(harness.query("#u1-f-opt-banana").is_some());
    assert!(harness.query("#u1-f-opt-pineapple").is_some());
    assert!(harness.query("#u1-f-opt-carrot").is_some());
    assert!(harness.query("#u1-f-empty").is_none());
    assert_eq!(harness.attr("#u1-f-content", "data-empty"), None);
    assert_eq!(harness.attr("#u1-f-viewport", "data-empty"), None);
    assert_eq!(harness.attr("#u1-f-grp-fruits", "data-empty"), None);
    assert_eq!(harness.attr("#u1-f-grp-veggies", "data-empty"), None);

    // Filter to "car" -> only Carrot visible; Fruits group empty, Veggies group visible
    send_key_and_pump(&mut harness, Key::Character("c".into()), Code::KeyC);
    send_key_and_pump(&mut harness, Key::Character("a".into()), Code::KeyA);
    send_key_and_pump(&mut harness, Key::Character("r".into()), Code::KeyR);
    assert!(harness.query("#u1-f-opt-carrot").is_some());
    assert!(harness.query("#u1-f-opt-apple").is_none());
    assert_eq!(
        harness.attr("#u1-f-grp-fruits", "data-empty").as_deref(),
        Some("")
    );
    assert_eq!(harness.attr("#u1-f-grp-veggies", "data-empty"), None);

    // ArrowDown + Enter selects visible Carrot, closes menu, sets input value to "Carrot"
    send_key_and_pump(
        &mut harness,
        Key::Named(NamedKey::ArrowDown),
        Code::ArrowDown,
    );
    assert_eq!(
        harness
            .attr("#u1-f-input", "aria-activedescendant")
            .as_deref(),
        Some("u1-f-opt-carrot")
    );
    send_key_and_pump(&mut harness, Key::Named(NamedKey::Enter), Code::Enter);
    assert_eq!(harness.text_content("#u1-f-selected"), "carrot");
    assert_eq!(
        harness.attr("#u1-f-input", "value").as_deref(),
        Some("Carrot")
    );

    // Reopening single-select with input matching selected label bypasses filtering
    click_and_pump(&mut harness, "#u1-f-trigger");
    assert!(harness.query("#u1-f-opt-apple").is_some());
    assert!(harness.query("#u1-f-opt-banana").is_some());
    assert!(harness.query("#u1-f-opt-pineapple").is_some());
    assert!(harness.query("#u1-f-opt-carrot").is_some());
}

#[cfg(feature = "native")]
#[test]
fn fm_cbx_u1_auto_highlight_input_change_and_always_never_jump_hidden() {
    use common::native_fixture::*;
    use keyboard_types::{Code, Key, NamedKey};

    let _guard = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());

    #[component]
    fn AutoHighlightScenario() -> Element {
        let mut selected_ic = use_signal(|| None::<String>);
        let mut selected_al = use_signal(|| None::<String>);

        rsx! {
            div { style: "padding: 24px;",
                span {
                    id: "u1-ah-ic-val",
                    "{selected_ic().unwrap_or_else(|| \"none\".to_string())}"
                }
                ComboboxRoot {
                    id: Some("u1-ah-ic".to_string()),
                    auto_highlight: ComboboxAutoHighlight::InputChange,
                    value: Some(selected_ic()),
                    on_value_change: move |v| selected_ic.set(v),
                    ComboboxInput {
                        id: Some("u1-ah-ic-input".to_string()),
                        style: Some("width: 180px; height: 32px;".to_string()),
                    }
                    ComboboxTrigger {
                        id: Some("u1-ah-ic-trig".to_string()),
                        style: Some("width: 32px; height: 32px;".to_string()),
                        "v"
                    }
                    ComboboxPopup {
                        id: Some("u1-ah-ic-content".to_string()),
                        ComboboxList {
                            ComboboxItem {
                                id: Some("u1-ah-ic-apricot".to_string()),
                                value: "apricot".to_string(),
                                label: Some("Apricot".to_string()),
                                disabled: true,
                                "Apricot"
                            }
                            ComboboxItem {
                                id: Some("u1-ah-ic-apple".to_string()),
                                value: "apple".to_string(),
                                label: Some("Apple".to_string()),
                                "Apple"
                            }
                            ComboboxItem {
                                id: Some("u1-ah-ic-pineapple".to_string()),
                                value: "pineapple".to_string(),
                                label: Some("Pineapple".to_string()),
                                "Pineapple"
                            }
                        }
                    }
                }

                span {
                    id: "u1-ah-al-val",
                    "{selected_al().unwrap_or_else(|| \"none\".to_string())}"
                }
                ComboboxRoot {
                    id: Some("u1-ah-al".to_string()),
                    auto_highlight: ComboboxAutoHighlight::Always,
                    value: Some(selected_al()),
                    on_value_change: move |v| selected_al.set(v),
                    ComboboxInput {
                        id: Some("u1-ah-al-input".to_string()),
                        style: Some("width: 180px; height: 32px;".to_string()),
                    }
                    ComboboxTrigger {
                        id: Some("u1-ah-al-trig".to_string()),
                        style: Some("width: 32px; height: 32px;".to_string()),
                        "v"
                    }
                    ComboboxPopup {
                        id: Some("u1-ah-al-content".to_string()),
                        ComboboxList {
                            ComboboxItem {
                                id: Some("u1-ah-al-apricot".to_string()),
                                value: "apricot".to_string(),
                                label: Some("Apricot".to_string()),
                                disabled: true,
                                "Apricot"
                            }
                            ComboboxItem {
                                id: Some("u1-ah-al-apple".to_string()),
                                value: "apple".to_string(),
                                label: Some("Apple".to_string()),
                                "Apple"
                            }
                            ComboboxItem {
                                id: Some("u1-ah-al-banana".to_string()),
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

    let mut harness = mount_native_scenario(AutoHighlightScenario);

    // 1. InputChange: open without typing -> no initial highlight
    click_and_pump(&mut harness, "#u1-ah-ic-trig");
    assert_eq!(
        harness.attr("#u1-ah-ic-input", "aria-activedescendant"),
        None
    );

    // Type "pi" -> auto-highlights first matching enabled item ("Pineapple")
    send_key_and_pump(&mut harness, Key::Character("p".into()), Code::KeyP);
    send_key_and_pump(&mut harness, Key::Character("i".into()), Code::KeyI);
    assert_eq!(
        harness
            .attr("#u1-ah-ic-input", "aria-activedescendant")
            .as_deref(),
        Some("u1-ah-ic-pineapple")
    );

    // Type "z" ("piz" -> 0 matches) -> clears highlight, Enter does NOT select hidden item
    // and closes popup (resetting uncommitted single-mode input).
    send_key_and_pump(&mut harness, Key::Character("z".into()), Code::KeyZ);
    assert_eq!(
        harness.attr("#u1-ah-ic-input", "aria-activedescendant"),
        None
    );
    send_key_and_pump(&mut harness, Key::Named(NamedKey::Enter), Code::Enter);
    assert_eq!(harness.text_content("#u1-ah-ic-val"), "none");
    assert_eq!(
        harness.attr("#u1-ah-ic-input", "aria-expanded").as_deref(),
        Some("false")
    );

    // Reopen with "piz" (0 matches), then Backspace to "pi" -> re-highlights Pineapple; Enter selects it
    send_key_and_pump(&mut harness, Key::Character("p".into()), Code::KeyP);
    send_key_and_pump(&mut harness, Key::Character("i".into()), Code::KeyI);
    send_key_and_pump(&mut harness, Key::Character("z".into()), Code::KeyZ);
    assert_eq!(
        harness.attr("#u1-ah-ic-input", "aria-activedescendant"),
        None
    );
    send_backspace_and_pump(&mut harness);
    assert_eq!(
        harness
            .attr("#u1-ah-ic-input", "aria-activedescendant")
            .as_deref(),
        Some("u1-ah-ic-pineapple")
    );
    send_key_and_pump(&mut harness, Key::Named(NamedKey::Enter), Code::Enter);
    assert_eq!(harness.text_content("#u1-ah-ic-val"), "pineapple");

    // 2. Always: opening immediately highlights first enabled ("Apple", skipping disabled "Apricot")
    click_and_pump(&mut harness, "#u1-ah-al-trig");
    assert_eq!(
        harness
            .attr("#u1-ah-al-input", "aria-activedescendant")
            .as_deref(),
        Some("u1-ah-al-apple")
    );

    // Type "ban" -> auto-highlights "Banana"
    send_key_and_pump(&mut harness, Key::Character("b".into()), Code::KeyB);
    send_key_and_pump(&mut harness, Key::Character("a".into()), Code::KeyA);
    send_key_and_pump(&mut harness, Key::Character("n".into()), Code::KeyN);
    assert_eq!(
        harness
            .attr("#u1-ah-al-input", "aria-activedescendant")
            .as_deref(),
        Some("u1-ah-al-banana")
    );

    // Clear input -> Always re-highlights first enabled ("Apple")
    for _ in 0..3 {
        send_backspace_and_pump(&mut harness);
    }
    assert_eq!(
        harness
            .attr("#u1-ah-al-input", "aria-activedescendant")
            .as_deref(),
        Some("u1-ah-al-apple")
    );
}

#[cfg(feature = "native")]
#[test]
fn fm_cbx_u1_should_filter_false_and_filter_mode_none_disable_filtering() {
    use common::native_fixture::*;
    use keyboard_types::{Code, Key, NamedKey};

    let _guard = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());

    #[component]
    fn DisableFilterScenario() -> Element {
        let mut selected_sf = use_signal(|| None::<String>);

        rsx! {
            div { style: "padding: 24px;",
                span {
                    id: "u1-sf-val",
                    "{selected_sf().unwrap_or_else(|| \"none\".to_string())}"
                }
                ComboboxRoot {
                    id: Some("u1-sf-cbx".to_string()),
                    should_filter: false,
                    value: Some(selected_sf()),
                    on_value_change: move |v| selected_sf.set(v),
                    ComboboxInput {
                        id: Some("u1-sf-input".to_string()),
                        style: Some("width: 180px; height: 32px;".to_string()),
                    }
                    ComboboxTrigger {
                        id: Some("u1-sf-trig".to_string()),
                        style: Some("width: 32px; height: 32px;".to_string()),
                        "v"
                    }
                    ComboboxPopup {
                        id: Some("u1-sf-content".to_string()),
                        ComboboxList {
                            ComboboxEmpty {
                                id: Some("u1-sf-empty".to_string()),
                                "No matches"
                            }
                            ComboboxItem {
                                id: Some("u1-sf-opt-apple".to_string()),
                                value: "apple".to_string(),
                                label: Some("Apple".to_string()),
                                "Apple"
                            }
                            ComboboxItem {
                                id: Some("u1-sf-opt-banana".to_string()),
                                value: "banana".to_string(),
                                label: Some("Banana".to_string()),
                                "Banana"
                            }
                        }
                    }
                }

                ComboboxRoot {
                    id: Some("u1-fn-cbx".to_string()),
                    filter_mode: ComboboxFilterMode::None,
                    ComboboxInput {
                        id: Some("u1-fn-input".to_string()),
                        style: Some("width: 180px; height: 32px;".to_string()),
                    }
                    ComboboxTrigger {
                        id: Some("u1-fn-trig".to_string()),
                        style: Some("width: 32px; height: 32px;".to_string()),
                        "v"
                    }
                    ComboboxPopup {
                        id: Some("u1-fn-content".to_string()),
                        ComboboxList {
                            ComboboxEmpty {
                                id: Some("u1-fn-empty".to_string()),
                                "No matches"
                            }
                            ComboboxItem {
                                id: Some("u1-fn-opt-apple".to_string()),
                                value: "apple".to_string(),
                                label: Some("Apple".to_string()),
                                "Apple"
                            }
                        }
                    }
                }
            }
        }
    }

    let mut harness = mount_native_scenario(DisableFilterScenario);

    // should_filter: false keeps all items visible even for non-matching "zzz"
    click_and_pump(&mut harness, "#u1-sf-trig");
    for _ in 0..3 {
        send_key_and_pump(&mut harness, Key::Character("z".into()), Code::KeyZ);
    }
    assert!(harness.query("#u1-sf-opt-apple").is_some());
    assert!(harness.query("#u1-sf-opt-banana").is_some());
    assert!(harness.query("#u1-sf-empty").is_none());
    assert_eq!(harness.attr("#u1-sf-content", "data-empty"), None);
    send_key_and_pump(
        &mut harness,
        Key::Named(NamedKey::ArrowDown),
        Code::ArrowDown,
    );
    send_key_and_pump(&mut harness, Key::Named(NamedKey::Enter), Code::Enter);
    assert_eq!(harness.text_content("#u1-sf-val"), "apple");

    // filter_mode: ComboboxFilterMode::None also disables built-in filtering
    click_and_pump(&mut harness, "#u1-fn-trig");
    for _ in 0..3 {
        send_key_and_pump(&mut harness, Key::Character("z".into()), Code::KeyZ);
    }
    assert!(harness.query("#u1-fn-opt-apple").is_some());
    assert!(harness.query("#u1-fn-empty").is_none());
    assert_eq!(harness.attr("#u1-fn-content", "data-empty"), None);
}

#[cfg(feature = "native")]
#[test]
fn fm_cbx_u1_query_freeze_preserves_filtered_items_during_presence_exit() {
    use std::{cell::RefCell, rc::Rc};

    use common::native_fixture::*;
    use keyboard_types::{Code, Key};
    use monoxus_dom_select::combobox::{ComboboxContext, ComboboxRuntime};
    use monoxus::foundation::overlay::PresenceState;

    let _guard = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());

    #[derive(Clone, PartialEq)]
    struct FreezeRtSlot(Rc<RefCell<Option<ComboboxRuntime>>>);

    #[component]
    fn FreezeRtProbe(slot: FreezeRtSlot) -> Element {
        let ctx = use_context::<ComboboxContext>();
        *slot.0.borrow_mut() = Some(ctx.runtime.clone());
        rsx! {}
    }

    let rt_slot = FreezeRtSlot(Rc::new(RefCell::new(None)));

    #[component]
    fn QueryFreezeScenario(slot: FreezeRtSlot) -> Element {
        rsx! {
            div { style: "padding: 24px;",
                ComboboxRoot {
                    id: Some("u1-qf-cbx".to_string()),
                    default_open: true,
                    ComboboxInput {
                        id: Some("u1-qf-input".to_string()),
                        style: Some("width: 180px; height: 32px;".to_string()),
                    }
                    ComboboxPopup {
                        id: Some("u1-qf-content".to_string()),
                        ComboboxList {
                            ComboboxItem {
                                id: Some("u1-qf-opt-apple".to_string()),
                                value: "apple".to_string(),
                                label: Some("Apple".to_string()),
                                "Apple"
                            }
                            ComboboxItem {
                                id: Some("u1-qf-opt-banana".to_string()),
                                value: "banana".to_string(),
                                label: Some("Banana".to_string()),
                                "Banana"
                            }
                        }
                    }
                    FreezeRtProbe { slot }
                }
            }
        }
    }

    let mut harness = mount_native_scenario_with_props(
        QueryFreezeScenario,
        QueryFreezeScenarioProps {
            slot: rt_slot.clone(),
        },
    );

    click_and_pump(&mut harness, "#u1-qf-input");
    send_key_and_pump(&mut harness, Key::Character("b".into()), Code::KeyB);
    send_key_and_pump(&mut harness, Key::Character("a".into()), Code::KeyA);
    assert!(harness.query("#u1-qf-opt-apple").is_none());
    assert!(harness.query("#u1-qf-opt-banana").is_some());

    // Close menu and clear input during PresenceState::Suspended exit animation:
    // QueryFreeze must keep "ba" active so Apple does NOT flash back into the exiting popup.
    let rt = rt_slot.0.borrow().clone().expect("combobox runtime");
    rt.close_menu();
    rt.set_input_value(String::new(), false);
    assert_eq!(rt.presence_state(), PresenceState::Suspended);
    assert!(rt.query_freeze().is_frozen());
    assert_eq!(rt.query_freeze().frozen_query(), Some("ba"));

    {
        use blitz_dom::Document as _;
        harness.doc.poll(None);
        let t = harness.time();
        let mut doc = harness.doc.inner_mut();
        let ts = (doc.time_origin() + std::time::Duration::from_secs_f64(t.max(0.0)))
            .max(doc.frame_time());
        doc.resolve_frame(ts);
    }
    assert!(harness.query("#u1-qf-content").is_some());
    assert!(harness.query("#u1-qf-opt-apple").is_none());
    assert!(harness.query("#u1-qf-opt-banana").is_some());

    // Completing exit unmounts popup and releases frozen query
    assert!(rt.finish_active_exit());
    drain_polls_and_resolve(&mut harness);
    assert_eq!(rt.presence_state(), PresenceState::Unmounted);
    assert!(!rt.query_freeze().is_frozen());
}

#[cfg(feature = "native")]
#[test]
fn fm_cbx_u1_highlight_item_on_hover_false_and_empty_as_child() {
    use blitz_traits::events::UiEvent;
    use common::native_fixture::*;

    let _guard = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());

    #[component]
    fn HoverAndEmptyChildScenario() -> Element {
        rsx! {
            div { style: "padding: 24px;",
                ComboboxRoot {
                    id: Some("u1-hov-cbx".to_string()),
                    default_open: true,
                    highlight_item_on_hover: false,
                    ComboboxInput {
                        id: Some("u1-hov-input".to_string()),
                        style: Some("width: 180px; height: 32px;".to_string()),
                    }
                    ComboboxPopup {
                        id: Some("u1-hov-content".to_string()),
                        ComboboxList {
                            ComboboxItem {
                                id: Some("u1-hov-opt-a".to_string()),
                                value: "a".to_string(),
                                style: Some("width: 180px; height: 32px;".to_string()),
                                "Alpha"
                            }
                        }
                    }
                }
                ComboboxRoot {
                    id: Some("u1-emp-child-cbx".to_string()),
                    default_open: true,
                    ComboboxInput {
                        id: Some("u1-emp-child-input".to_string()),
                        style: Some("width: 180px; height: 32px;".to_string()),
                    }
                    ComboboxPopup {
                        id: Some("u1-emp-child-content".to_string()),
                        ComboboxList {
                            ComboboxEmpty {
                                id: Some("u1-emp-child-node".to_string()),
                                child: move |props: Vec<Attribute>| rsx! {
                                    p {
                                        "data-custom-empty": "yes",
                                        ..props,
                                        "Custom empty"
                                    }
                                },
                            }
                        }
                    }
                }
            }
        }
    }

    let mut harness = mount_native_scenario(HoverAndEmptyChildScenario);

    // Moving pointer over item with highlight_item_on_hover = false must NOT highlight it
    let (x, y) = harness.center_of("#u1-hov-opt-a");
    let move_ev = blitz_test_harness::mouse_pointer_event(x, y);
    harness.dispatch(UiEvent::untimed(blitz_traits::events::UiEventData::PointerMove(move_ev)));
    drain_polls_and_resolve(&mut harness);
    assert_eq!(harness.attr("#u1-hov-opt-a", "data-highlighted"), None);
    assert_eq!(
        harness.attr("#u1-hov-input", "aria-activedescendant"),
        None
    );

    // ComboboxEmpty `child` composition renders custom element with expected attrs
    assert_eq!(
        harness
            .attr("#u1-emp-child-node", "data-custom-empty")
            .as_deref(),
        Some("yes")
    );
    assert_eq!(
        harness
            .attr("#u1-emp-child-node", "data-combobox-empty")
            .as_deref(),
        Some("")
    );
    assert_eq!(
        harness.attr("#u1-emp-child-node", "data-empty").as_deref(),
        Some("")
    );
}
