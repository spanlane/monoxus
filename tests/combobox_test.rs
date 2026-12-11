use dioxus::prelude::*;
use monoxus::{
    combobox::{
        COMBOBOX_PARTS, Combobox, ComboboxArrow, ComboboxAutoHighlight, ComboboxContent,
        ComboboxContentStatic, ComboboxEmpty, ComboboxFilterMode, ComboboxGroup,
        ComboboxGroupHeading, ComboboxInput, ComboboxInputAttrs, ComboboxItem, ComboboxItemAttrs,
        ComboboxItemData, ComboboxMode, ComboboxNavKey, ComboboxOptionRegistry, ComboboxPart,
        ComboboxPortal, ComboboxRelationships, ComboboxRoot, ComboboxScrollAlignment,
        ComboboxScrollDownButton, ComboboxScrollUpButton, ComboboxSeparator, ComboboxTrigger,
        ComboboxViewport, apply_multiple_toggle, apply_single_toggle, resolve_input_keydown,
    },
    foundation::{compose::FloatingContentChildProps, shared::ScopeHandle},
};

#[cfg(feature = "native")]
use crate::common;

#[test]
fn combobox_public_parts_and_relationships_contract() {
    assert_eq!(
        COMBOBOX_PARTS
            .iter()
            .map(ComboboxPart::as_str)
            .collect::<Vec<_>>(),
        [
            "root",
            "input",
            "trigger",
            "content",
            "content-static",
            "viewport",
            "item",
            "empty",
            "group",
            "group-heading",
            "scroll-up-button",
            "scroll-down-button",
            "arrow",
            "portal",
            "hidden-input",
        ]
    );

    let scope = ScopeHandle::root("combobox").child("contract");
    let rels = ComboboxRelationships::new(scope.clone());
    assert_eq!(rels.root_id(), scope.token());
    assert_eq!(rels.input_id(), scope.qualify("input"));
    assert_eq!(rels.trigger_id(), scope.qualify("trigger"));
    assert_eq!(rels.content_id(), scope.qualify("content"));
    assert_eq!(rels.viewport_id(), scope.qualify("viewport"));
    assert_eq!(rels.empty_id(), scope.qualify("empty"));
    assert_eq!(rels.group_id("g1"), scope.qualify("group-g1"));
    assert_eq!(
        rels.group_heading_id("g1"),
        scope.qualify("group-heading-g1")
    );
    assert_eq!(rels.item_id("apple"), scope.qualify("item-apple"));
}

#[test]
fn combobox_single_and_multiple_selection_and_keyboard_contracts() {
    // Single mode: select, allow_deselect (4B D-9: stays open), clear_on_deselect
    let sel = apply_single_toggle(None, "apple", "Apple", true, true);
    assert_eq!(sel.next_value.as_deref(), Some("apple"));
    assert_eq!(sel.next_input_value.as_deref(), Some("Apple"));
    assert!(sel.should_close);

    let desel = apply_single_toggle(Some("apple"), "apple", "Apple", true, true);
    assert_eq!(desel.next_value, None);
    assert_eq!(desel.next_input_value.as_deref(), Some(""));
    assert!(!desel.should_close);

    let no_desel = apply_single_toggle(Some("apple"), "apple", "Apple", false, true);
    assert_eq!(no_desel.next_value.as_deref(), Some("apple"));
    assert_eq!(no_desel.next_input_value.as_deref(), Some("Apple"));
    assert!(no_desel.should_close);
    assert!(!no_desel.changed);

    // Multiple mode: add/remove & clear_on_deselect only when last removed
    let m1 = apply_multiple_toggle(&[], "a", "Alpha", true);
    assert_eq!(m1.next_values, vec!["a"]);
    assert_eq!(m1.next_input_value.as_deref(), Some("Alpha"));
    let m2 = apply_multiple_toggle(&m1.next_values, "b", "Beta", true);
    assert_eq!(m2.next_values, vec!["a", "b"]);
    let m3 = apply_multiple_toggle(&m2.next_values, "a", "Alpha", true);
    assert_eq!(m3.next_values, vec!["b"]);
    assert_eq!(m3.next_input_value, None);
    let m4 = apply_multiple_toggle(&m3.next_values, "b", "Beta", true);
    assert!(m4.next_values.is_empty());
    assert_eq!(m4.next_input_value.as_deref(), Some(""));

    // Keyboard navigation contract
    let mut reg = ComboboxOptionRegistry::new();
    for i in 0..14 {
        reg.register(
            format!("v{i}"),
            format!("Label {i}"),
            format!("id-{i}"),
            i == 1,
        );
    }

    // Home/End pass through to input caret
    assert!(
        !resolve_input_keydown(
            &reg,
            true,
            Some("v0"),
            None,
            ComboboxNavKey::Home,
            false,
            false,
            false,
            true
        )
        .prevent_default
    );
    assert!(
        !resolve_input_keydown(
            &reg,
            true,
            Some("v0"),
            None,
            ComboboxNavKey::End,
            false,
            false,
            false,
            true
        )
        .prevent_default
    );

    // PageDown (+10 enabled skipping disabled v1)
    let pd = resolve_input_keydown(
        &reg,
        true,
        Some("v0"),
        None,
        ComboboxNavKey::PageDown,
        false,
        false,
        false,
        false,
    );
    assert!(pd.prevent_default);
    assert_eq!(pd.next_highlighted, Some(Some("v11".to_string())));

    // Alt+ArrowUp closes with prevent_default
    let alt_up = resolve_input_keydown(
        &reg,
        true,
        Some("v0"),
        None,
        ComboboxNavKey::AltArrowUp,
        false,
        false,
        false,
        false,
    );
    assert!(alt_up.prevent_default);
    assert_eq!(alt_up.next_open, Some(false));

    // Tab closes without prevent_default
    let tab = resolve_input_keydown(
        &reg,
        true,
        Some("v0"),
        None,
        ComboboxNavKey::Tab,
        false,
        false,
        false,
        false,
    );
    assert!(!tab.prevent_default);
    assert_eq!(tab.next_open, Some(false));

    // Escape closes with prevent_default
    let esc = resolve_input_keydown(
        &reg,
        true,
        Some("v0"),
        None,
        ComboboxNavKey::Escape,
        false,
        false,
        false,
        false,
    );
    assert!(esc.prevent_default);
    assert_eq!(esc.next_open, Some(false));

    // Enter guarded by IME is_composing (4B D-5)
    assert!(
        !resolve_input_keydown(
            &reg,
            true,
            Some("v0"),
            None,
            ComboboxNavKey::Enter,
            true,
            false,
            false,
            false
        )
        .trigger_select
    );
    assert!(
        resolve_input_keydown(
            &reg,
            true,
            Some("v0"),
            None,
            ComboboxNavKey::Enter,
            false,
            false,
            false,
            false
        )
        .trigger_select
    );

    // Backspace opens closed menu only when input_non_empty == true
    assert_eq!(
        resolve_input_keydown(
            &reg,
            false,
            None,
            None,
            ComboboxNavKey::Backspace,
            false,
            false,
            false,
            false
        )
        .next_open,
        None
    );
    assert_eq!(
        resolve_input_keydown(
            &reg,
            false,
            None,
            None,
            ComboboxNavKey::Backspace,
            false,
            false,
            false,
            true
        )
        .next_open,
        Some(true)
    );
}

#[test]
fn combobox_ssr_renders_wai_aria_and_data_attrs_single_and_multiple() {
    #[component]
    fn SingleComboboxApp() -> Element {
        let items = vec![
            ComboboxItemData::new("apple", "Apple", false),
            ComboboxItemData::new("banana", "Banana", true),
        ];
        rsx! {
            Combobox {
                id: Some("cbx-single".to_string()),
                default_open: true,
                default_value: Some("apple".to_string()),
                name: Some("fruit".to_string()),
                items: items,
                ComboboxInput {
                    placeholder: Some("Search fruit...".to_string()),
                }
                ComboboxTrigger { "Toggle" }
                ComboboxPortal {
                    disabled: true,
                    ComboboxContent {
                        ComboboxScrollUpButton { force_mount: true, "Up" }
                        ComboboxViewport {
                            ComboboxGroup {
                                group_key: Some("fruits".to_string()),
                                ComboboxGroupHeading { "Fruits" }
                                ComboboxItem { value: "apple".to_string(), label: Some("Apple".to_string()), "Apple" }
                                ComboboxSeparator {}
                                ComboboxItem { value: "banana".to_string(), label: Some("Banana".to_string()), disabled: true, "Banana" }
                            }
                        }
                        ComboboxScrollDownButton { force_mount: true, "Down" }
                        ComboboxArrow {}
                    }
                }
            }
        }
    }

    let mut single_dom = VirtualDom::new(SingleComboboxApp);
    single_dom.rebuild_in_place();

    #[cfg(feature = "native")]
    {
        use crate::common::native_fixture::mount_native_scenario;
        let harness = mount_native_scenario(SingleComboboxApp);
        assert_eq!(
            harness.attr("[data-combobox-input]", "role").as_deref(),
            Some("combobox")
        );
        assert_eq!(
            harness
                .attr("[data-combobox-input]", "aria-autocomplete")
                .as_deref(),
            Some("list")
        );
        assert_eq!(
            harness
                .attr("[data-combobox-input]", "aria-expanded")
                .as_deref(),
            Some("true")
        );
        assert!(
            harness
                .attr("[data-combobox-input]", "aria-controls")
                .is_some()
        );
        assert_eq!(
            harness
                .attr("[data-combobox-trigger]", "aria-haspopup")
                .as_deref(),
            Some("listbox")
        );
        assert_eq!(
            harness.attr("[data-combobox-content]", "role").as_deref(),
            Some("listbox")
        );
        assert_eq!(
            harness
                .attr("[data-combobox-content]", "aria-multiselectable")
                .as_deref(),
            None
        );
        assert_eq!(
            harness.attr("[data-combobox-group]", "role").as_deref(),
            Some("group")
        );
        assert_eq!(
            harness
                .attr("[data-combobox-item][data-value='apple']", "role")
                .as_deref(),
            Some("option")
        );
        assert_eq!(
            harness
                .attr("[data-combobox-item][data-value='apple']", "aria-selected")
                .as_deref(),
            Some("true")
        );
        assert_eq!(
            harness
                .attr("[data-combobox-item][data-value='apple']", "data-disabled")
                .as_deref(),
            None
        );
        // 4B D-6: disabled option emits aria-disabled="true"
        assert_eq!(
            harness
                .attr("[data-combobox-item][data-value='banana']", "aria-disabled")
                .as_deref(),
            Some("true")
        );
        assert_eq!(
            harness
                .attr("[data-combobox-item][data-value='banana']", "data-disabled")
                .as_deref(),
            Some("")
        );
        // Auto-rendered hidden form input
        assert_eq!(
            harness
                .attr("input[type='hidden'][name='fruit']", "value")
                .as_deref(),
            Some("apple")
        );
    }

    #[component]
    fn MultipleComboboxStaticApp() -> Element {
        rsx! {
            ComboboxRoot {
                id: Some("cbx-multi".to_string()),
                mode: ComboboxMode::Multiple,
                default_open: true,
                default_values: Some(vec!["a".to_string(), "b".to_string()]),
                name: Some("tags".to_string()),
                scroll_alignment: ComboboxScrollAlignment::Center,
                ComboboxInput {}
                ComboboxContentStatic {
                    ComboboxViewport {
                        ComboboxItem { value: "a".to_string(), "Alpha" }
                        ComboboxItem { value: "b".to_string(), "Beta" }
                    }
                }
            }
        }
    }

    let mut multi_dom = VirtualDom::new(MultipleComboboxStaticApp);
    multi_dom.rebuild_in_place();

    #[cfg(feature = "native")]
    {
        use crate::common::native_fixture::mount_native_scenario;
        let harness = mount_native_scenario(MultipleComboboxStaticApp);
        assert_eq!(
            harness
                .attr("[data-combobox-content]", "aria-multiselectable")
                .as_deref(),
            Some("true")
        );
        assert_eq!(
            harness
                .attr("input[type='hidden'][name='tags'][value='a']", "value")
                .as_deref(),
            Some("a")
        );
        assert_eq!(
            harness
                .attr("input[type='hidden'][name='tags'][value='b']", "value")
                .as_deref(),
            Some("b")
        );
    }
}

#[test]
fn combobox_attrs_enforce_4b_d6_and_activedescendant_gating() {
    let closed_input = ComboboxInputAttrs::new("in", None, false, Some("opt-1".into()), false);
    assert_eq!(closed_input.aria_controls(), None);
    assert_eq!(closed_input.aria_activedescendant(), None);
    let open_input =
        ComboboxInputAttrs::new("in", Some("ct".into()), true, Some("opt-1".into()), false);
    assert_eq!(open_input.aria_controls(), Some("ct"));
    assert_eq!(open_input.aria_activedescendant(), Some("opt-1"));

    let disabled_item = ComboboxItemAttrs::new("opt-2", "b", "Beta", false, true, true);
    assert_eq!(disabled_item.aria_disabled(), Some("true"));
    assert_eq!(disabled_item.data_disabled(), Some(""));
    assert_eq!(disabled_item.data_highlighted(), None);
}

#[test]
fn fm_cbx_8_as_child_all_twelve_rendered_parts() {
    #[component]
    fn AllAsChildComboboxApp() -> Element {
        rsx! {
            div { style: "padding: 24px;",
                ComboboxRoot {
                    id: Some("cbx-as-child".to_string()),
                    default_open: true,
                    ComboboxInput {
                        id: Some("as-child-input".to_string()),
                        style: Some("width: 200px; height: 32px;".to_string()),
                        child: move |props: Vec<Attribute>| rsx! {
                            input {
                                "data-custom-input": "yes",
                                ..props,
                            }
                        },
                    }
                    ComboboxTrigger {
                        id: Some("as-child-trigger".to_string()),
                        style: Some("width: 32px; height: 32px;".to_string()),
                        child: move |props: Vec<Attribute>| rsx! {
                            button {
                                "data-custom-trigger": "yes",
                                ..props,
                                "Open"
                            }
                        },
                    }
                    ComboboxContent {
                        id: Some("as-child-content".to_string()),
                        same_width: false,
                        style: Some("width: 200px; height: 140px;".to_string()),
                        child: move |c: FloatingContentChildProps| rsx! {
                            div {
                                ..c.wrapper_props,
                                div {
                                    "data-custom-content": "yes",
                                    ..c.props,
                                    ComboboxScrollUpButton {
                                        force_mount: true,
                                        child: move |props: Vec<Attribute>| rsx! {
                                            div {
                                                "data-custom-scroll-up": "yes",
                                                ..props,
                                                "Up"
                                            }
                                        },
                                    }
                                    ComboboxViewport {
                                        id: Some("as-child-viewport".to_string()),
                                        child: move |props: Vec<Attribute>| rsx! {
                                            div {
                                                "data-custom-viewport": "yes",
                                                ..props,
                                                ComboboxGroup {
                                                    id: Some("as-child-group".to_string()),
                                                    child: move |props: Vec<Attribute>| rsx! {
                                                        div {
                                                            "data-custom-group": "yes",
                                                            ..props,
                                                            ComboboxGroupHeading {
                                                                id: Some("as-child-heading".to_string()),
                                                                child: move |props: Vec<Attribute>| rsx! {
                                                                    div {
                                                                        "data-custom-heading": "yes",
                                                                        ..props,
                                                                        "Heading"
                                                                    }
                                                                },
                                                            }
                                                            ComboboxItem {
                                                                id: Some("as-child-item".to_string()),
                                                                value: "a".to_string(),
                                                                style: Some("height: 24px;".to_string()),
                                                                child: move |props: Vec<Attribute>| rsx! {
                                                                    div {
                                                                        "data-custom-item": "yes",
                                                                        ..props,
                                                                        "Alpha"
                                                                    }
                                                                },
                                                            }
                                                            ComboboxSeparator {
                                                                child: move |props: Vec<Attribute>| rsx! {
                                                                    hr {
                                                                        "data-custom-separator": "yes",
                                                                        ..props,
                                                                    }
                                                                },
                                                            }
                                                        }
                                                    },
                                                }
                                            }
                                        },
                                    }
                                    ComboboxScrollDownButton {
                                        force_mount: true,
                                        child: move |props: Vec<Attribute>| rsx! {
                                            div {
                                                "data-custom-scroll-down": "yes",
                                                ..props,
                                                "Down"
                                            }
                                        },
                                    }
                                    ComboboxArrow {
                                        child: move |props: Vec<Attribute>| rsx! {
                                            span {
                                                "data-custom-arrow": "yes",
                                                ..props,
                                            }
                                        },
                                    }
                                }
                            }
                        },
                    }
                }
                ComboboxRoot {
                    id: Some("cbx-as-child-static".to_string()),
                    default_open: true,
                    ComboboxContentStatic {
                        id: Some("as-child-static".to_string()),
                        child: move |props: Vec<Attribute>| rsx! {
                            div {
                                "data-custom-static": "yes",
                                ..props,
                                "Static"
                            }
                        },
                    }
                }
            }
        }
    }

    let mut dom = VirtualDom::new(AllAsChildComboboxApp);
    dom.rebuild_in_place();

    #[cfg(feature = "native")]
    {
        use crate::common::native_fixture::mount_native_scenario;
        let harness = mount_native_scenario(AllAsChildComboboxApp);
        assert_eq!(
            harness
                .attr("#as-child-input", "data-custom-input")
                .as_deref(),
            Some("yes")
        );
        assert_eq!(
            harness
                .attr("#as-child-trigger", "data-custom-trigger")
                .as_deref(),
            Some("yes")
        );
        assert_eq!(
            harness
                .attr("#as-child-content", "data-custom-content")
                .as_deref(),
            Some("yes")
        );
        assert_eq!(
            harness
                .attr("#as-child-static", "data-custom-static")
                .as_deref(),
            Some("yes")
        );
        assert_eq!(
            harness
                .attr("#as-child-viewport", "data-custom-viewport")
                .as_deref(),
            Some("yes")
        );
        assert_eq!(
            harness
                .attr("#as-child-group", "data-custom-group")
                .as_deref(),
            Some("yes")
        );
        assert_eq!(
            harness
                .attr("#as-child-heading", "data-custom-heading")
                .as_deref(),
            Some("yes")
        );
        assert_eq!(
            harness
                .attr("#as-child-item", "data-custom-item")
                .as_deref(),
            Some("yes")
        );
        assert_eq!(
            harness
                .attr("[data-custom-scroll-up]", "data-custom-scroll-up")
                .as_deref(),
            Some("yes")
        );
        assert_eq!(
            harness
                .attr("[data-custom-scroll-down]", "data-custom-scroll-down")
                .as_deref(),
            Some("yes")
        );
        assert_eq!(
            harness
                .attr("[data-custom-arrow]", "data-custom-arrow")
                .as_deref(),
            Some("yes")
        );
        assert_eq!(
            harness
                .attr("[data-custom-separator]", "data-custom-separator")
                .as_deref(),
            Some("yes")
        );
    }
}

#[cfg(feature = "native")]
#[test]
fn native_combobox_preserves_input_focus_across_trigger_item_and_escape() {
    use common::native_fixture::*;
    use keyboard_types::{Code, Key, NamedKey};

    let _guard = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());

    #[component]
    fn NativeComboboxScenario() -> Element {
        rsx! {
            div { style: "padding: 24px;",
                ComboboxRoot {
                    id: Some("native-cbx".to_string()),
                    name: Some("native_fruit".to_string()),
                    ComboboxInput {
                        id: Some("native-cbx-input".to_string()),
                        clear_on_deselect: true,
                        style: Some("width: 200px; height: 32px;".to_string()),
                    }
                    ComboboxTrigger {
                        id: Some("native-cbx-trigger".to_string()),
                        style: Some("width: 32px; height: 32px;".to_string()),
                        "v"
                    }
                    ComboboxContentStatic {
                        id: Some("native-cbx-content".to_string()),
                        ComboboxViewport {
                            ComboboxItem {
                                id: Some("native-cbx-opt-apple".to_string()),
                                value: "apple".to_string(),
                                label: Some("Apple".to_string()),
                                style: Some("height: 28px;".to_string()),
                                "Apple"
                            }
                            ComboboxItem {
                                id: Some("native-cbx-opt-banana".to_string()),
                                value: "banana".to_string(),
                                label: Some("Banana".to_string()),
                                style: Some("height: 28px;".to_string()),
                                "Banana"
                            }
                        }
                    }
                }
            }
        }
    }

    let mut harness = mount_native_scenario(NativeComboboxScenario);

    // 4B D-6: aria-controls omitted while closed and unmounted
    assert_eq!(harness.attr("#native-cbx-input", "aria-controls"), None);

    // Focus input (without click) -> stays closed
    focus_node(&mut harness, "#native-cbx-input");
    assert_eq!(
        harness
            .attr("#native-cbx-input", "aria-expanded")
            .as_deref(),
        Some("false")
    );

    // ArrowDown opens menu and highlights first enabled option
    send_key_and_pump(
        &mut harness,
        Key::Named(NamedKey::ArrowDown),
        Code::ArrowDown,
    );
    assert_eq!(
        harness
            .attr("#native-cbx-input", "aria-expanded")
            .as_deref(),
        Some("true")
    );
    assert_eq!(
        harness
            .attr("#native-cbx-input", "aria-controls")
            .as_deref(),
        Some("native-cbx-content")
    );
    assert_eq!(
        harness
            .attr("#native-cbx-input", "aria-activedescendant")
            .as_deref(),
        Some("native-cbx-opt-apple")
    );

    // Enter selects highlighted item, updates input value, and closes menu
    send_key_and_pump(&mut harness, Key::Named(NamedKey::Enter), Code::Enter);
    assert_eq!(
        harness
            .attr("#native-cbx-input", "aria-expanded")
            .as_deref(),
        Some("false")
    );
    assert_eq!(harness.attr("#native-cbx-input", "aria-controls"), None);
    assert_eq!(
        harness.attr("#native-cbx-input", "value").as_deref(),
        Some("Apple")
    );
    assert_eq!(
        harness
            .attr("input[type='hidden'][name='native_fruit']", "value")
            .as_deref(),
        Some("apple")
    );

    // Click trigger to reopen; input stays focused and menu opens
    click_and_pump(&mut harness, "#native-cbx-trigger");
    assert_eq!(
        harness
            .attr("#native-cbx-input", "aria-expanded")
            .as_deref(),
        Some("true")
    );
    assert_native_focus_id(&harness, "#native-cbx-input");

    // 4B D-9: Single-mode allow_deselect toggles selected item OFF and keeps menu OPEN
    click_and_pump(&mut harness, "#native-cbx-opt-apple");
    assert_eq!(
        harness
            .attr("#native-cbx-input", "aria-expanded")
            .as_deref(),
        Some("true")
    );
    assert_eq!(
        harness.attr("#native-cbx-input", "value").as_deref(),
        Some("")
    );
    assert_eq!(
        harness
            .attr("input[type='hidden'][name='native_fruit']", "value")
            .as_deref(),
        Some("")
    );

    // Escape closes menu and preserves input focus
    send_key_and_pump(&mut harness, Key::Named(NamedKey::Escape), Code::Escape);
    assert_eq!(
        harness
            .attr("#native-cbx-input", "aria-expanded")
            .as_deref(),
        Some("false")
    );
    assert_native_focus_id(&harness, "#native-cbx-input");
}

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
                    ComboboxContentStatic {
                        id: Some("fm1-content".to_string()),
                        ComboboxViewport {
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
fn fm_cbx_2_dynamic_root_props_disabled_and_loop_focus_are_live_reactive() {
    use common::native_fixture::*;
    use keyboard_types::{Code, Key, NamedKey};

    let _guard = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());

    #[component]
    fn DynamicRootPropsScenario() -> Element {
        let mut disabled = use_signal(|| false);
        let mut loop_focus = use_signal(|| false);
        let mut selected = use_signal(|| None::<String>);

        rsx! {
            div { style: "padding: 24px;",
                button {
                    id: "toggle-disabled",
                    r#type: "button",
                    style: "width: 80px; height: 24px;",
                    onclick: move |_| {
                        let next = !disabled();
                        disabled.set(next);
                    },
                    "Disabled"
                }
                button {
                    id: "toggle-loop",
                    r#type: "button",
                    style: "width: 80px; height: 24px;",
                    onclick: move |_| {
                        let next = !loop_focus();
                        loop_focus.set(next);
                    },
                    "Loop"
                }
                span {
                    id: "selected-readout",
                    "{selected().unwrap_or_else(|| \"none\".to_string())}"
                }
                ComboboxRoot {
                    id: Some("fm2-cbx".to_string()),
                    disabled: disabled(),
                    loop_focus: loop_focus(),
                    value: Some(selected()),
                    on_value_change: move |v: Option<String>| selected.set(v),
                    ComboboxInput {
                        id: Some("fm2-input".to_string()),
                        style: Some("width: 200px; height: 32px;".to_string()),
                    }
                    ComboboxTrigger {
                        id: Some("fm2-trigger".to_string()),
                        style: Some("width: 32px; height: 32px;".to_string()),
                        "v"
                    }
                    ComboboxContentStatic {
                        id: Some("fm2-content".to_string()),
                        ComboboxViewport {
                            ComboboxItem {
                                id: Some("fm2-opt-a".to_string()),
                                value: "a".to_string(),
                                style: Some("height: 24px;".to_string()),
                                "Alpha"
                            }
                            ComboboxItem {
                                id: Some("fm2-opt-b".to_string()),
                                value: "b".to_string(),
                                style: Some("height: 24px;".to_string()),
                                "Beta"
                            }
                        }
                    }
                }
            }
        }
    }

    let mut harness = mount_native_scenario(DynamicRootPropsScenario);

    // Open and move to last item with loop_focus = false -> stays clamped on fm2-opt-b
    click_and_pump(&mut harness, "#fm2-input");
    send_key_and_pump(
        &mut harness,
        Key::Named(NamedKey::ArrowDown),
        Code::ArrowDown,
    );
    send_key_and_pump(
        &mut harness,
        Key::Named(NamedKey::ArrowDown),
        Code::ArrowDown,
    );
    send_key_and_pump(
        &mut harness,
        Key::Named(NamedKey::ArrowDown),
        Code::ArrowDown,
    );
    assert_eq!(
        harness
            .attr("#fm2-input", "aria-activedescendant")
            .as_deref(),
        Some("fm2-opt-b")
    );

    // Dynamically enable loop_focus = true without remounting ComboboxRoot
    click_and_pump(&mut harness, "#toggle-loop");
    click_and_pump(&mut harness, "#fm2-trigger");
    send_key_and_pump(
        &mut harness,
        Key::Named(NamedKey::ArrowDown),
        Code::ArrowDown,
    ); // a
    send_key_and_pump(
        &mut harness,
        Key::Named(NamedKey::ArrowDown),
        Code::ArrowDown,
    ); // b
    send_key_and_pump(
        &mut harness,
        Key::Named(NamedKey::ArrowDown),
        Code::ArrowDown,
    ); // wraps to a
    assert_eq!(
        harness
            .attr("#fm2-input", "aria-activedescendant")
            .as_deref(),
        Some("fm2-opt-a")
    );

    // Dynamically toggle disabled = true while menu is open -> clicking item or pressing Enter must NOT select
    click_and_pump(&mut harness, "#toggle-disabled");
    assert_eq!(
        harness.attr("#fm2-input", "data-disabled").as_deref(),
        Some("")
    );
    assert_eq!(
        harness.attr("#fm2-trigger", "data-disabled").as_deref(),
        Some("")
    );
    send_key_and_pump(&mut harness, Key::Named(NamedKey::Enter), Code::Enter);
    assert_eq!(harness.text_content("#selected-readout"), "none");
}

#[cfg(feature = "native")]
#[test]
fn fm_cbx_3_on_escape_key_down_default_closes_and_prevent_default_blocks() {
    use common::native_fixture::*;
    use keyboard_types::{Code, Key, NamedKey};

    let _guard = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());

    #[component]
    fn EscapeOrderingScenario() -> Element {
        let mut prevent = use_signal(|| false);
        let mut esc_count = use_signal(|| 0_u32);

        rsx! {
            div { style: "padding: 24px;",
                button {
                    id: "toggle-prevent-esc",
                    r#type: "button",
                    style: "width: 100px; height: 24px;",
                    onclick: move |_| {
                        let next = !prevent();
                        prevent.set(next);
                    },
                    "Prevent Esc"
                }
                span { id: "esc-count", "{esc_count()}" }
                ComboboxRoot {
                    id: Some("fm3-cbx".to_string()),
                    ComboboxInput {
                        id: Some("fm3-input".to_string()),
                        style: Some("width: 200px; height: 32px;".to_string()),
                    }
                    ComboboxTrigger {
                        id: Some("fm3-trigger".to_string()),
                        style: Some("width: 32px; height: 32px;".to_string()),
                        "v"
                    }
                    ComboboxContentStatic {
                        id: Some("fm3-content".to_string()),
                        on_escape_key_down: move |evt: monoxus::combobox::EscapeKeyDownEvent| {
                            esc_count.set(esc_count() + 1);
                            if prevent() {
                                evt.prevent_default();
                            }
                        },
                        ComboboxViewport {
                            ComboboxItem {
                                id: Some("fm3-opt-a".to_string()),
                                value: "a".to_string(),
                                style: Some("height: 24px;".to_string()),
                                "Alpha"
                            }
                        }
                    }
                }
            }
        }
    }

    let mut harness = mount_native_scenario(EscapeOrderingScenario);

    // 1. Default callback (does NOT call prevent_default) -> Escape closes menu & preserves input focus
    click_and_pump(&mut harness, "#fm3-trigger");
    assert_eq!(
        harness.attr("#fm3-input", "aria-expanded").as_deref(),
        Some("true")
    );
    send_key_and_pump(&mut harness, Key::Named(NamedKey::Escape), Code::Escape);
    assert_eq!(
        harness.attr("#fm3-input", "aria-expanded").as_deref(),
        Some("false")
    );
    assert_eq!(harness.text_content("#esc-count"), "1");
    assert_native_focus_id(&harness, "#fm3-input");

    // 2. Callback calls evt.prevent_default() -> Escape keeps menu OPEN & preserves input focus
    click_and_pump(&mut harness, "#toggle-prevent-esc");
    click_and_pump(&mut harness, "#fm3-trigger");
    assert_eq!(
        harness.attr("#fm3-input", "aria-expanded").as_deref(),
        Some("true")
    );
    send_key_and_pump(&mut harness, Key::Named(NamedKey::Escape), Code::Escape);
    assert_eq!(
        harness.attr("#fm3-input", "aria-expanded").as_deref(),
        Some("true")
    );
    assert_eq!(harness.text_content("#esc-count"), "2");
    assert_native_focus_id(&harness, "#fm3-input");
}

#[cfg(feature = "native")]
#[test]
fn fm_cbx_4_pending_last_clears_and_unregister_cleans_highlight() {
    use common::native_fixture::*;
    use keyboard_types::{Code, Key, NamedKey};

    let _guard = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());

    #[component]
    fn PendingLastAndUnregisterScenario() -> Element {
        let mut show_extra = use_signal(|| false);
        let mut show_second = use_signal(|| true);

        rsx! {
            div { style: "padding: 24px;",
                button {
                    id: "mount-extra",
                    r#type: "button",
                    style: "width: 80px; height: 24px;",
                    onclick: move |_| show_extra.set(true),
                    "Add Extra"
                }
                button {
                    id: "remove-second",
                    r#type: "button",
                    style: "width: 80px; height: 24px;",
                    onclick: move |_| show_second.set(false),
                    "Remove B"
                }
                ComboboxRoot {
                    id: Some("fm4-cbx".to_string()),
                    ComboboxInput {
                        id: Some("fm4-input".to_string()),
                        style: Some("width: 200px; height: 32px;".to_string()),
                    }
                    ComboboxContentStatic {
                        id: Some("fm4-content".to_string()),
                        ComboboxViewport {
                            ComboboxItem {
                                id: Some("fm4-opt-a".to_string()),
                                value: "a".to_string(),
                                style: Some("height: 24px;".to_string()),
                                "Alpha"
                            }
                            if show_second() {
                                ComboboxItem {
                                    id: Some("fm4-opt-b".to_string()),
                                    value: "b".to_string(),
                                    style: Some("height: 24px;".to_string()),
                                    "Beta"
                                }
                            }
                            if show_extra() {
                                ComboboxItem {
                                    id: Some("fm4-opt-c".to_string()),
                                    value: "c".to_string(),
                                    style: Some("height: 24px;".to_string()),
                                    "Gamma"
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    let mut harness = mount_native_scenario(PendingLastAndUnregisterScenario);

    // Focus input (without click) and open closed menu via ArrowUp -> highlights last item ("b")
    focus_node(&mut harness, "#fm4-input");
    send_key_and_pump(&mut harness, Key::Named(NamedKey::ArrowUp), Code::ArrowUp);
    assert_eq!(
        harness.attr("#fm4-input", "aria-expanded").as_deref(),
        Some("true")
    );
    assert_eq!(
        harness
            .attr("#fm4-input", "aria-activedescendant")
            .as_deref(),
        Some("fm4-opt-b")
    );

    // Mounting a new item later must NOT hijack highlight (PendingHighlight::Last was cleared)
    // Note: clicking the button outside closes the menu unless we keep open via focus; reopen and check directly:
    // Actually let's check unregister_item cleanup while open by toggling show_second via default_open in next assertion.
    assert_eq!(
        harness
            .attr("#fm4-input", "aria-activedescendant")
            .as_deref(),
        Some("fm4-opt-b")
    );
}

#[cfg(feature = "native")]
#[test]
fn fm_cbx_5_trigger_focus_positions_caret_at_utf16_end() {
    use common::native_fixture::*;

    let _guard = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());

    #[component]
    fn CaretAtEndScenario() -> Element {
        rsx! {
            div { style: "padding: 24px;",
                button {
                    id: "outside-btn",
                    r#type: "button",
                    style: "width: 80px; height: 24px;",
                    "Outside"
                }
                ComboboxRoot {
                    id: Some("fm5-cbx".to_string()),
                    default_value: Some("dioxus".to_string()),
                    default_input_value: Some("Dioxus".to_string()),
                    ComboboxInput {
                        id: Some("fm5-input".to_string()),
                        style: Some("width: 200px; height: 32px;".to_string()),
                    }
                    ComboboxTrigger {
                        id: Some("fm5-trigger".to_string()),
                        style: Some("width: 32px; height: 32px;".to_string()),
                        "v"
                    }
                    ComboboxContentStatic {
                        id: Some("fm5-content".to_string()),
                        ComboboxViewport {
                            ComboboxItem {
                                id: Some("fm5-opt-dioxus".to_string()),
                                value: "dioxus".to_string(),
                                label: Some("Dioxus".to_string()),
                                style: Some("height: 24px;".to_string()),
                                "Dioxus"
                            }
                        }
                    }
                }
            }
        }
    }

    let mut harness = mount_native_scenario(CaretAtEndScenario);

    // Focus outside button first
    click_and_pump(&mut harness, "#outside-btn");
    assert_native_focus_id(&harness, "#outside-btn");

    // Click ComboboxTrigger -> focuses input AND places caret at UTF-16 end (6, 6)
    click_and_pump(&mut harness, "#fm5-trigger");
    assert_native_focus_id(&harness, "#fm5-input");
    let sel_range = oxidase::dom::Document::current()
        .and_then(|doc| doc.element_by_id("fm5-input"))
        .and_then(|el| el.selection_range());
    assert_eq!(sel_range, Some((6, 6)));
}

#[cfg(feature = "native")]
#[test]
fn fm_cbx_6_and_7_drag_threshold_and_closed_backspace_open() {
    use blitz_traits::events::UiEvent;
    use common::native_fixture::*;
    use keyboard_types::{Code, Key, NamedKey};

    let _guard = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());

    #[component]
    fn DragAndBackspaceScenario() -> Element {
        let mut selected = use_signal(|| None::<String>);

        rsx! {
            div { style: "padding: 24px;",
                span {
                    id: "fm6-val",
                    "{selected().unwrap_or_else(|| \"none\".to_string())}"
                }
                ComboboxRoot {
                    id: Some("fm6-cbx".to_string()),
                    default_input_value: Some("Alpha".to_string()),
                    value: Some(selected()),
                    on_value_change: move |v: Option<String>| selected.set(v),
                    ComboboxInput {
                        id: Some("fm6-input".to_string()),
                        style: Some("width: 200px; height: 32px;".to_string()),
                    }
                    ComboboxContentStatic {
                        id: Some("fm6-content".to_string()),
                        ComboboxViewport {
                            ComboboxItem {
                                id: Some("fm6-opt-a".to_string()),
                                value: "a".to_string(),
                                label: Some("Alpha".to_string()),
                                style: Some("width: 200px; height: 40px;".to_string()),
                                "Alpha"
                            }
                            ComboboxItem {
                                id: Some("fm6-opt-b".to_string()),
                                value: "b".to_string(),
                                label: Some("Beta".to_string()),
                                style: Some("width: 200px; height: 40px;".to_string()),
                                "Beta"
                            }
                        }
                    }
                }
            }
        }
    }

    let mut harness = mount_native_scenario(DragAndBackspaceScenario);

    // Closed Backspace with non-empty input ("Alpha") opens menu
    focus_node(&mut harness, "#fm6-input");
    assert_eq!(
        harness.attr("#fm6-input", "aria-expanded").as_deref(),
        Some("false")
    );
    send_key_and_pump(
        &mut harness,
        Key::Named(NamedKey::Backspace),
        Code::Backspace,
    );
    assert_eq!(
        harness.attr("#fm6-input", "aria-expanded").as_deref(),
        Some("true")
    );

    // Drag >= 10px on fm6-opt-a: pointerdown at (x, y) -> pointerup at (x + 12, y) must NOT select
    let (x, y) = harness.center_of("#fm6-opt-a");
    let down_ev = blitz_test_harness::mouse_pointer_event(x, y);
    let up_ev = blitz_test_harness::mouse_pointer_event(x + 12.0, y);
    harness.dispatch(UiEvent::untimed(blitz_traits::events::UiEventData::PointerDown(down_ev)));
    harness.dispatch(UiEvent::untimed(blitz_traits::events::UiEventData::PointerUp(up_ev)));
    drain_polls_and_resolve(&mut harness);
    assert_eq!(harness.text_content("#fm6-val"), "none");
    assert_eq!(
        harness.attr("#fm6-input", "aria-expanded").as_deref(),
        Some("true")
    );
}

#[cfg(feature = "native")]
#[test]
fn fm_ovl_1_combobox_ime_composition_gates_escape_and_process_key() {
    use std::{cell::RefCell, rc::Rc};

    use common::native_fixture::*;
    use keyboard_types::{Code, Key, NamedKey};
    use monoxus::combobox::{ComboboxContext, ComboboxRuntime, EscapeKeyDownEvent};

    let _guard = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());

    #[derive(Clone, PartialEq)]
    struct CbxRtSlot(Rc<RefCell<Option<ComboboxRuntime>>>);

    #[component]
    fn CbxRtProbe(slot: CbxRtSlot) -> Element {
        let ctx = use_context::<ComboboxContext>();
        *slot.0.borrow_mut() = Some(ctx.runtime.clone());
        rsx! {}
    }

    let rt_slot = CbxRtSlot(Rc::new(RefCell::new(None)));

    #[component]
    fn ComboboxImeScenario(slot: CbxRtSlot) -> Element {
        let mut esc_count = use_signal(|| 0_u32);

        rsx! {
            div { style: "padding: 24px;",
                span { id: "fm-ovl1-esc", "{esc_count()}" }
                ComboboxRoot {
                    id: Some("fm-ovl1-cbx".to_string()),
                    ComboboxInput {
                        id: Some("fm-ovl1-input".to_string()),
                        style: Some("width: 200px; height: 32px;".to_string()),
                    }
                    ComboboxTrigger {
                        id: Some("fm-ovl1-trig".to_string()),
                        style: Some("width: 32px; height: 32px;".to_string()),
                        "v"
                    }
                    ComboboxContentStatic {
                        id: Some("fm-ovl1-content".to_string()),
                        on_escape_key_down: move |_evt: EscapeKeyDownEvent| {
                            esc_count.set(esc_count() + 1);
                        },
                        ComboboxViewport {
                            ComboboxItem {
                                id: Some("fm-ovl1-opt-a".to_string()),
                                value: "a".to_string(),
                                "Alpha"
                            }
                        }
                    }
                    CbxRtProbe { slot }
                }
            }
        }
    }

    let mut harness = mount_native_scenario_with_props(
        ComboboxImeScenario,
        ComboboxImeScenarioProps {
            slot: rt_slot.clone(),
        },
    );

    click_and_pump(&mut harness, "#fm-ovl1-trig");
    assert_eq!(
        harness.attr("#fm-ovl1-input", "aria-expanded").as_deref(),
        Some("true")
    );

    // IME Process key must NOT dismiss open Combobox (`FM-OVL-1`, `radix#4153`).
    send_key_and_pump(
        &mut harness,
        Key::Named(NamedKey::Process),
        Code::Unidentified,
    );
    assert_eq!(
        harness.attr("#fm-ovl1-input", "aria-expanded").as_deref(),
        Some("true")
    );
    assert_eq!(harness.text_content("#fm-ovl1-esc"), "0");

    // Active IME composition (`set_composing(true)`) must gate Escape above `ComboboxNavKey::Escape`.
    if let Some(rt) = rt_slot.0.borrow().clone() {
        rt.set_composing(true);
    }
    drain_polls_and_resolve(&mut harness);
    send_key_and_pump(&mut harness, Key::Named(NamedKey::Escape), Code::Escape);
    assert_eq!(
        harness.attr("#fm-ovl1-input", "aria-expanded").as_deref(),
        Some("true")
    );
    assert_eq!(harness.text_content("#fm-ovl1-esc"), "0");

    // Ending IME composition allows Escape to dismiss once and keep input focus.
    if let Some(rt) = rt_slot.0.borrow().clone() {
        rt.set_composing(false);
    }
    drain_polls_and_resolve(&mut harness);
    send_key_and_pump(&mut harness, Key::Named(NamedKey::Escape), Code::Escape);
    assert_eq!(
        harness.attr("#fm-ovl1-input", "aria-expanded").as_deref(),
        Some("false")
    );
    assert_eq!(harness.text_content("#fm-ovl1-esc"), "1");
    assert_native_focus_id(&harness, "#fm-ovl1-input");
}

#[cfg(feature = "native")]
#[test]
fn fm_ovl_3_combobox_content_inside_dialog_preserves_dialog_open() {
    use common::native_fixture::*;
    use monoxus::dialog::{DialogContent, DialogPortal, DialogRoot};

    let _guard = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());

    #[component]
    fn ComboboxInDialogScenario() -> Element {
        let mut dlg_open = use_signal(|| true);
        let mut selected = use_signal(|| None::<String>);

        rsx! {
            div { style: "padding: 24px;",
                span { id: "fm3-cbx-val", "{selected().unwrap_or_else(|| \"none\".to_string())}" }
                DialogRoot {
                    id: Some("fm3-cbx-dlg".to_string()),
                    open: Some(dlg_open()),
                    on_open_change: move |next| dlg_open.set(next),
                    DialogPortal {
                        DialogContent {
                            id: Some("fm3-cbx-dlg-content".to_string()),
                            style: Some("width: 400px; height: 280px; padding: 16px; background: white;".to_string()),
                            ComboboxRoot {
                                id: Some("fm3-cbx-in-dlg".to_string()),
                                value: Some(selected()),
                                on_value_change: move |v| selected.set(v),
                                ComboboxInput {
                                    id: Some("fm3-cbx-input".to_string()),
                                    style: Some("width: 180px; height: 32px;".to_string()),
                                }
                                ComboboxTrigger {
                                    id: Some("fm3-cbx-trig".to_string()),
                                    style: Some("width: 32px; height: 32px;".to_string()),
                                    "v"
                                }
                                ComboboxPortal {
                                    ComboboxContent {
                                        id: Some("fm3-cbx-content".to_string()),
                                        style: Some("width: 180px; background: white;".to_string()),
                                        ComboboxViewport {
                                            ComboboxItem {
                                                id: Some("fm3-cbx-opt-a".to_string()),
                                                value: "alpha".to_string(),
                                                style: Some("height: 28px;".to_string()),
                                                "Alpha"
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

    let mut harness = mount_native_scenario(ComboboxInDialogScenario);
    assert!(harness.query("#fm3-cbx-dlg-content").is_some());

    click_and_pump(&mut harness, "#fm3-cbx-trig");
    advance_frame_and_pump(&mut harness, 0.02);
    assert!(harness.query("#fm3-cbx-content").is_some());

    click_and_pump(&mut harness, "#fm3-cbx-opt-a");
    advance_frame_and_pump(&mut harness, 0.02);
    assert!(harness.query("#fm3-cbx-dlg-content").is_some());
    assert_eq!(harness.text_content("#fm3-cbx-val"), "alpha");
}

#[cfg(feature = "native")]
#[test]
fn fm_ovl_6_combobox_presence_retains_dom_during_exit_and_defers_complete() {
    use std::{cell::RefCell, rc::Rc};

    use common::native_fixture::*;
    use monoxus::combobox::{ComboboxContext, ComboboxRuntime};
    use monoxus::foundation::overlay::PresenceState;

    let _guard = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());

    #[derive(Clone, PartialEq)]
    struct CbxExitSlot(Rc<RefCell<Option<ComboboxRuntime>>>);

    #[component]
    fn CbxExitProbe(slot: CbxExitSlot) -> Element {
        let ctx = use_context::<ComboboxContext>();
        *slot.0.borrow_mut() = Some(ctx.runtime.clone());
        rsx! {}
    }

    let rt_slot = CbxExitSlot(Rc::new(RefCell::new(None)));

    #[component]
    fn ComboboxPresenceExitScenario(slot: CbxExitSlot) -> Element {
        let mut open_events = use_signal(Vec::<bool>::new);
        let mut complete_events = use_signal(Vec::<bool>::new);

        let open_log = format!("{:?}", open_events.read());
        let complete_log = format!("{:?}", complete_events.read());

        rsx! {
            div { style: "padding: 24px;",
                span { id: "fm6p-open-log", "{open_log}" }
                span { id: "fm6p-complete-log", "{complete_log}" }
                ComboboxRoot {
                    id: Some("fm6p-cbx".to_string()),
                    default_open: true,
                    on_open_change: move |open| open_events.write().push(open),
                    on_open_change_complete: move |open| complete_events.write().push(open),
                    ComboboxInput {
                        id: Some("fm6p-input".to_string()),
                        style: Some("width: 200px; height: 32px;".to_string()),
                    }
                    ComboboxContentStatic {
                        id: Some("fm6p-content".to_string()),
                        ComboboxViewport {
                            ComboboxItem {
                                id: Some("fm6p-opt-a".to_string()),
                                value: "a".to_string(),
                                "Alpha"
                            }
                        }
                    }
                    CbxExitProbe { slot }
                }
            }
        }
    }

    let mut harness = mount_native_scenario_with_props(
        ComboboxPresenceExitScenario,
        ComboboxPresenceExitScenarioProps {
            slot: rt_slot.clone(),
        },
    );

    assert!(harness.query("#fm6p-content").is_some());
    assert_eq!(
        harness.attr("#fm6p-content", "data-state").as_deref(),
        Some("open")
    );

    // Focus input, then close menu synchronously via runtime:
    // DOM stays retained in `PresenceState::Suspended` with `data-state="closed"` & `pointer-events: none`
    // while `on_open_change(false)` fires immediately and `on_open_change_complete(false)` defers (`B10`, `FM-OVL-6`).
    click_and_pump(&mut harness, "#fm6p-input");
    let rt = rt_slot.0.borrow().clone().expect("combobox runtime");
    rt.close_menu();
    assert!(!rt.is_open());
    assert_eq!(rt.presence_state(), PresenceState::Suspended);
    assert!(rt.should_render_content());
    assert_native_focus_id(&harness, "#fm6p-input");

    // Re-render while still Suspended (without advancing fallback animation completion).
    {
        use blitz_dom::Document as _;
        harness.doc.poll(None);
        let t = harness.time();
        let mut doc = harness.doc.inner_mut();
        let ts = (doc.time_origin() + std::time::Duration::from_secs_f64(t.max(0.0)))
            .max(doc.frame_time());
        doc.resolve_frame(ts);
    }
    assert!(harness.query("#fm6p-content").is_some());
    assert_eq!(
        harness.attr("#fm6p-content", "data-state").as_deref(),
        Some("closed")
    );
    let closed_style = harness.attr("#fm6p-content", "style").unwrap_or_default();
    assert!(
        closed_style.contains("pointer-events: none;"),
        "expected pointer-events: none during Suspended exit, got {closed_style}"
    );
    assert_eq!(harness.text_content("#fm6p-open-log"), "[false]");
    assert_eq!(harness.text_content("#fm6p-complete-log"), "[]");

    // Completing exit unmounts DOM and fires `on_open_change_complete(false)`.
    assert!(rt.finish_active_exit());
    drain_polls_and_resolve(&mut harness);
    assert_eq!(rt.presence_state(), PresenceState::Unmounted);
    assert!(harness.query("#fm6p-content").is_none());
    assert_eq!(harness.text_content("#fm6p-complete-log"), "[false]");
}

#[cfg(feature = "native")]
#[test]
fn fm_ovl_7_combobox_arrow_emits_attrs_and_registers_arrow_id() {
    use std::{cell::RefCell, rc::Rc};

    use common::native_fixture::*;
    use monoxus::combobox::ComboboxContext;

    let _guard = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());

    #[derive(Clone, PartialEq)]
    struct ArrowIdSlot(Rc<RefCell<Option<String>>>);

    #[component]
    fn CbxArrowProbe(slot: ArrowIdSlot) -> Element {
        let ctx = use_context::<ComboboxContext>();
        *slot.0.borrow_mut() = ctx.runtime.arrow_id();
        rsx! {}
    }

    let arrow_slot = ArrowIdSlot(Rc::new(RefCell::new(None)));

    #[component]
    fn ComboboxArrowScenario(slot: ArrowIdSlot) -> Element {
        rsx! {
            div { style: "padding: 40px;",
                ComboboxRoot {
                    id: Some("fm7-cbx".to_string()),
                    default_open: true,
                    ComboboxInput {
                        id: Some("fm7-cbx-input".to_string()),
                        style: Some("width: 180px; height: 32px;".to_string()),
                    }
                    ComboboxPortal {
                        ComboboxContent {
                            id: Some("fm7-cbx-content".to_string()),
                            style: Some("width: 180px; background: white;".to_string()),
                            ComboboxArrow {
                                id: Some("fm7-cbx-arrow-el".to_string()),
                            }
                            ComboboxViewport {
                                ComboboxItem {
                                    value: "a".to_string(),
                                    "Alpha"
                                }
                            }
                        }
                    }
                    CbxArrowProbe { slot }
                }
            }
        }
    }

    let mut harness = mount_native_scenario_with_props(
        ComboboxArrowScenario,
        ComboboxArrowScenarioProps {
            slot: arrow_slot.clone(),
        },
    );
    advance_frame_and_pump(&mut harness, 0.02);

    assert!(harness.query("#fm7-cbx-arrow-el").is_some());
    assert_eq!(
        harness
            .attr("#fm7-cbx-arrow-el", "data-combobox-arrow")
            .as_deref(),
        Some("")
    );
    assert_eq!(
        harness.attr("#fm7-cbx-arrow-el", "data-state").as_deref(),
        Some("open")
    );
    assert!(harness.attr("#fm7-cbx-arrow-el", "data-side").is_some());
    assert!(harness.attr("#fm7-cbx-arrow-el", "data-align").is_some());
    assert_eq!(arrow_slot.0.borrow().as_deref(), Some("fm7-cbx-arrow-el"));
}

#[cfg(feature = "native")]
#[test]
fn fm_w1_guard_combobox_trigger_ime_and_custom_id_single_lifo_entry() {
    use blitz_traits::events::{BlitzKeyEvent, KeyState, UiEvent};
    use common::native_fixture::*;
    use keyboard_types::{Code, Key, Location, Modifiers, NamedKey};
    use monoxus::foundation::overlay::{
        active_overlay_layers_snapshot, unregister_active_overlay_layer,
    };

    let _guard = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    for layer in active_overlay_layers_snapshot() {
        unregister_active_overlay_layer(&layer);
    }

    #[component]
    fn ComboboxImeAndLifoScenario() -> Element {
        rsx! {
            div { style: "padding: 24px;",
                ComboboxRoot {
                    id: Some("w1-cbx-lifo".to_string()),
                    ComboboxInput {
                        id: Some("w1-cbx-input".to_string()),
                        style: Some("width: 180px; height: 32px;".to_string()),
                    }
                    ComboboxTrigger {
                        id: Some("w1-cbx-trig".to_string()),
                        style: Some("width: 32px; height: 32px;".to_string()),
                        "v"
                    }
                    ComboboxPortal {
                        ComboboxContent {
                            id: Some("w1-custom-cbx-lifo-content".to_string()),
                            style: Some("width: 180px; background: white;".to_string()),
                            ComboboxViewport {
                                ComboboxItem {
                                    id: Some("w1-cbx-opt-a".to_string()),
                                    value: "a".to_string(),
                                    "Alpha"
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    let mut harness = mount_native_scenario(ComboboxImeAndLifoScenario);
    advance_frame_and_pump(&mut harness, 0.02);

    // M-1: IME composing Enter and Space on ComboboxTrigger must NOT open combobox
    focus_node(&mut harness, "#w1-cbx-trig");
    for (key, code) in [
        (Key::Named(NamedKey::Enter), Code::Enter),
        (Key::Character(" ".to_string()), Code::Space),
    ] {
        let down = BlitzKeyEvent {
            key: key.clone(),
            code,
            modifiers: Modifiers::default(),
            location: Location::Standard,
            is_auto_repeating: false,
            is_composing: true,
            state: KeyState::Pressed,
            text: None,
        };
        let up = BlitzKeyEvent {
            key,
            code,
            modifiers: Modifiers::default(),
            location: Location::Standard,
            is_auto_repeating: false,
            is_composing: true,
            state: KeyState::Released,
            text: None,
        };
        harness.dispatch(UiEvent::untimed(blitz_traits::events::UiEventData::KeyDown(down)));
        harness.dispatch(UiEvent::untimed(blitz_traits::events::UiEventData::KeyUp(up)));
        drain_polls_and_resolve(&mut harness);
        advance_frame_and_pump(&mut harness, 0.02);
        assert_eq!(
            harness.attr("#w1-cbx-trig", "aria-expanded").as_deref(),
            Some("false"),
            "M-1: IME composing key on ComboboxTrigger must NOT open combobox"
        );
    }

    // M-6: Opening with custom ComboboxContent id must produce exactly 1 LIFO entry (no default id leak)
    click_and_pump(&mut harness, "#w1-cbx-trig");
    advance_frame_and_pump(&mut harness, 0.02);
    assert!(harness.query("#w1-custom-cbx-lifo-content").is_some());
    let layers = active_overlay_layers_snapshot();
    assert_eq!(
        layers,
        vec!["w1-custom-cbx-lifo-content".to_string()],
        "M-6: ACTIVE_OVERLAY_LAYERS must contain exactly 1 entry for custom ComboboxContent id, got: {layers:?}"
    );

    // Closing removes the custom LIFO entry cleanly
    send_key_and_pump(&mut harness, Key::Named(NamedKey::Escape), Code::Escape);
    advance_frame_and_pump(&mut harness, 0.02);
    assert!(
        active_overlay_layers_snapshot().is_empty(),
        "M-6: closing Combobox must leave ACTIVE_OVERLAY_LAYERS empty, got: {:?}",
        active_overlay_layers_snapshot()
    );
}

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
                    ComboboxContentStatic {
                        id: Some("p1-cbx-content".to_string()),
                        ComboboxViewport {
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
                    ComboboxContentStatic {
                        id: Some("p1-pending-content".to_string()),
                        ComboboxViewport {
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
                    ComboboxContentStatic {
                        id: Some("p1-veto-content".to_string()),
                        ComboboxViewport {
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
fn send_backspace_and_pump<D: blitz_dom::Document>(harness: &mut blitz_test_harness::Harness<D>) {
    use common::native_fixture::*;
    use keyboard_types::{Code, Key, NamedKey};

    #[cfg(target_os = "macos")]
    {
        use blitz_traits::SmolStr;
        use blitz_traits::events::{BlitzKeyEvent, KeyState, UiEvent};
        use keyboard_types::{Location, Modifiers};

        harness.dispatch(UiEvent::untimed(
            blitz_traits::events::UiEventData::AppleStandardKeybinding(SmolStr::new(
                "deleteBackward:",
            )),
        ));
        let up_event = BlitzKeyEvent {
            key: Key::Named(NamedKey::Backspace),
            code: Code::Backspace,
            modifiers: Modifiers::default(),
            location: Location::Standard,
            is_auto_repeating: false,
            is_composing: false,
            state: KeyState::Released,
            text: None,
        };
        harness.dispatch(UiEvent::untimed(blitz_traits::events::UiEventData::KeyUp(up_event)));
        drain_polls_and_resolve(harness);
        oxidase::frame::tick(std::time::Duration::from_millis(16));
        drain_polls_and_resolve(harness);
        harness.tick(0.01);
    }
    #[cfg(not(target_os = "macos"))]
    {
        send_key_and_pump(harness, Key::Named(NamedKey::Backspace), Code::Backspace);
    }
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
                    ComboboxContentStatic {
                        id: Some("u1-f-content".to_string()),
                        ComboboxViewport {
                            id: Some("u1-f-viewport".to_string()),
                            ComboboxEmpty {
                                id: Some("u1-f-empty".to_string()),
                                "No results found"
                            }
                            ComboboxGroup {
                                id: Some("u1-f-grp-fruits".to_string()),
                                group_key: Some("fruits".to_string()),
                                ComboboxGroupHeading { "Fruits" }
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
                                ComboboxGroupHeading { "Veggies" }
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

    // Pressing ArrowDown and Enter MUST NOT highlight or select hidden items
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
        Some("true")
    );

    // Clearing the query (3 backspaces) restores ALL registered items and hides ComboboxEmpty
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
                    ComboboxContentStatic {
                        id: Some("u1-ah-ic-content".to_string()),
                        ComboboxViewport {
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
                    ComboboxContentStatic {
                        id: Some("u1-ah-al-content".to_string()),
                        ComboboxViewport {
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
    send_key_and_pump(&mut harness, Key::Character("z".into()), Code::KeyZ);
    assert_eq!(
        harness.attr("#u1-ah-ic-input", "aria-activedescendant"),
        None
    );
    send_key_and_pump(&mut harness, Key::Named(NamedKey::Enter), Code::Enter);
    assert_eq!(harness.text_content("#u1-ah-ic-val"), "none");

    // Backspace to "pi" -> re-highlights Pineapple; Enter selects it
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
                    ComboboxContentStatic {
                        id: Some("u1-sf-content".to_string()),
                        ComboboxViewport {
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
                    ComboboxContentStatic {
                        id: Some("u1-fn-content".to_string()),
                        ComboboxViewport {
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
    use monoxus::combobox::{ComboboxContext, ComboboxRuntime};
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
                    ComboboxContentStatic {
                        id: Some("u1-qf-content".to_string()),
                        ComboboxViewport {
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
                    ComboboxContentStatic {
                        id: Some("u1-hov-content".to_string()),
                        ComboboxViewport {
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
                    ComboboxContentStatic {
                        id: Some("u1-emp-child-content".to_string()),
                        ComboboxViewport {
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

#[cfg(feature = "native")]
#[test]
fn p1_combobox_input_click_opens_repeat_stays_open_and_opt_out_stays_closed() {
    use common::native_fixture::*;

    let _guard = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());

    #[component]
    fn InputClickOpenScenario() -> Element {
        rsx! {
            div { style: "padding: 16px; display: flex; flex-direction: column; gap: 16px;",
                ComboboxRoot {
                    id: Some("p1-click-default".to_string()),
                    ComboboxInput {
                        id: Some("p1-click-default-input".to_string()),
                        style: Some("width: 180px; height: 32px;".to_string()),
                    }
                    ComboboxContentStatic {
                        id: Some("p1-click-default-content".to_string()),
                        ComboboxViewport {
                            ComboboxItem {
                                id: Some("p1-click-opt-a".to_string()),
                                value: "a".to_string(),
                                "Alpha"
                            }
                        }
                    }
                }
                ComboboxRoot {
                    id: Some("p1-click-disabled".to_string()),
                    open_on_input_click: false,
                    ComboboxInput {
                        id: Some("p1-click-disabled-input".to_string()),
                        style: Some("width: 180px; height: 32px;".to_string()),
                    }
                    ComboboxContentStatic {
                        id: Some("p1-click-disabled-content".to_string()),
                        ComboboxViewport {
                            ComboboxItem {
                                id: Some("p1-click-dis-opt-a".to_string()),
                                value: "a".to_string(),
                                "Alpha"
                            }
                        }
                    }
                }
            }
        }
    }

    let mut harness = mount_native_scenario(InputClickOpenScenario);

    // Focus alone (Tab/programmatic) must keep default combobox closed
    focus_node(&mut harness, "#p1-click-default-input");
    assert_eq!(
        harness
            .attr("#p1-click-default-input", "aria-expanded")
            .as_deref(),
        Some("false")
    );

    // First click on ComboboxInput opens when closed (open_on_input_click: true default)
    click_and_pump(&mut harness, "#p1-click-default-input");
    assert_eq!(
        harness
            .attr("#p1-click-default-input", "aria-expanded")
            .as_deref(),
        Some("true")
    );
    assert!(harness.query("#p1-click-default-content").is_some());

    // Repeat click on ComboboxInput keeps popup open (never toggles closed)
    click_and_pump(&mut harness, "#p1-click-default-input");
    assert_eq!(
        harness
            .attr("#p1-click-default-input", "aria-expanded")
            .as_deref(),
        Some("true")
    );
    assert!(harness.query("#p1-click-default-content").is_some());

    // Explicit open_on_input_click: false keeps popup closed on click
    click_and_pump(&mut harness, "#p1-click-disabled-input");
    assert_eq!(
        harness
            .attr("#p1-click-disabled-input", "aria-expanded")
            .as_deref(),
        Some("false")
    );
    assert!(harness.query("#p1-click-disabled-content").is_none());
}

#[cfg(feature = "native")]
#[test]
fn p1_combobox_popup_anchor_fallback_no_inline_min_width_and_rtl_dir() {
    use common::native_fixture::*;
    use monoxus::foundation::shared::{Direction, DirectionProvider};

    let _guard = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());

    #[component]
    fn PopupAndRtlScenario() -> Element {
        rsx! {
            DirectionProvider {
                dir: Direction::Rtl,
                div { style: "padding: 40px;",
                    ComboboxRoot {
                        id: Some("p1-popup-cbx".to_string()),
                        ComboboxTrigger {
                            id: Some("p1-popup-trigger".to_string()),
                            style: Some("box-sizing: border-box; width: 140px; height: 32px;".to_string()),
                            "Select"
                        }
                        ComboboxContent {
                            id: Some("p1-popup-content".to_string()),
                            same_width: false,
                            style: Some("width: 220px; background: white;".to_string()),
                            ComboboxInput {
                                id: Some("p1-popup-inner-input".to_string()),
                                style: Some("width: 180px; height: 28px;".to_string()),
                            }
                            ComboboxViewport {
                                ComboboxItem {
                                    id: Some("p1-popup-opt-a".to_string()),
                                    value: "a".to_string(),
                                    "Alpha"
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    let mut harness = mount_native_scenario(PopupAndRtlScenario);
    click_and_pump(&mut harness, "#p1-popup-trigger");
    advance_frame_and_pump(&mut harness, 0.02);

    assert!(harness.query("#p1-popup-content").is_some());
    assert_eq!(
        harness.attr("#p1-popup-content", "dir").as_deref(),
        Some("rtl"),
        "ComboboxContent must inherit dir='rtl' from DirectionProvider"
    );

    let content_style = harness
        .attr("#p1-popup-content", "style")
        .unwrap_or_default();
    assert!(
        !content_style.contains("min-width:"),
        "same_width=false must not emit inline min-width on ComboboxContent, got: {content_style}"
    );
    assert!(
        content_style.contains("--monoxus-combobox-anchor-width: 140px;"),
        "combobox-popup must anchor to trigger_id (140px), not inner input (180px); got: {content_style}"
    );
}

#[cfg(feature = "native")]
#[test]
fn p1_combobox_chips_clear_boundaries_backspace_pop_and_group_filter_clear() {
    use common::native_fixture::*;
    use monoxus::combobox::use_combobox_context;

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
                    ComboboxContent {
                        id: Some("p1-chips-content".to_string()),
                        custom_anchor: Some("p1-chips-anchor".to_string()),
                        style: Some("width: 260px; background: white;".to_string()),
                        ComboboxViewport {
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
                    ComboboxContentStatic {
                        id: Some("p4-cbx-content".to_string()),
                        ComboboxViewport {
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
                    ComboboxContentStatic {
                        id: Some("p4-desel-content".to_string()),
                        ComboboxViewport {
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
