use dioxus::prelude::*;
use monoxus::foundation::shared::ScopeHandle;
use monoxus_dom_select::combobox::{COMBOBOX_PARTS, Combobox, ComboboxArrow, ComboboxPopup, ComboboxPositioner, ComboboxGroup, ComboboxGroupLabel, ComboboxInput, ComboboxInputAttrs, ComboboxItem, ComboboxItemAttrs, ComboboxItemData, ComboboxMode, ComboboxNavKey, ComboboxOptionRegistry, ComboboxPart, ComboboxPortal, ComboboxRelationships, ComboboxRoot, ComboboxScrollAlignment, ComboboxSeparator, ComboboxTrigger, ComboboxList, apply_multiple_toggle, apply_single_toggle, resolve_input_keydown};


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
            "input-group",
            "trigger",
            "clear",
            "value",
            "icon",
            "label",
            "chips",
            "chip",
            "chip-remove",
            "portal",
            "backdrop",
            "positioner",
            "popup",
            "list",
            "content",
            "content-static",
            "viewport",
            "item",
            "item-indicator",
            "empty",
            "status",
            "group",
            "group-label",
            "group-heading",
            "collection",
            "row",
            "scroll-up-button",
            "scroll-down-button",
            "arrow",
            "separator",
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
    assert_eq!(m1.next_input_value, None);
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
                    ComboboxPositioner { ComboboxPopup {
                        ComboboxList {
                            ComboboxGroup {
                                group_key: Some("fruits".to_string()),
                                ComboboxGroupLabel { "Fruits" }
                                ComboboxItem { value: "apple".to_string(), label: Some("Apple".to_string()), "Apple" }
                                ComboboxSeparator {}
                                ComboboxItem { value: "banana".to_string(), label: Some("Banana".to_string()), disabled: true, "Banana" }
                            }
                        }
                        ComboboxArrow {}
                    } }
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
            harness.attr("[data-combobox-list]", "role").as_deref(),
            Some("listbox")
        );
        assert_eq!(
            harness
                .attr("[data-combobox-list]", "aria-multiselectable")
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
                ComboboxPopup {
                    ComboboxList {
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
                .attr("[data-combobox-list]", "aria-multiselectable")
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
                    ComboboxPositioner { ComboboxPopup {
                        id: Some("as-child-content".to_string()),
                        style: Some("width: 200px; height: 140px;".to_string()),
                        child: move |props: Vec<Attribute>| rsx! {
                            div {
                                "data-custom-content": "yes",
                                ..props,
                                ComboboxList {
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
                                                        ComboboxGroupLabel {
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
                                ComboboxArrow {
                                    child: move |props: Vec<Attribute>| rsx! {
                                        span {
                                            "data-custom-arrow": "yes",
                                            ..props,
                                        }
                                    },
                                }
                            }
                        },
                    } }
                }
                ComboboxRoot {
                    id: Some("cbx-as-child-static".to_string()),
                    default_open: true,
                    ComboboxPopup {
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


#[derive(Clone, Props)]
struct ComboboxPositionMethodProbeProps {
    position_method: Option<monoxus::foundation::overlay::FloatingPositionMethod>,
    captured_style: std::rc::Rc<std::cell::RefCell<String>>,
}

impl PartialEq for ComboboxPositionMethodProbeProps {
    fn eq(&self, other: &Self) -> bool {
        self.position_method == other.position_method
            && std::rc::Rc::ptr_eq(&self.captured_style, &other.captured_style)
    }
}

#[component]
fn ComboboxPositionMethodProbe(props: ComboboxPositionMethodProbeProps) -> Element {
    let cap = props.captured_style.clone();
    rsx! {
        monoxus::Combobox {
            default_open: true,
            monoxus::Combobox::Input { placeholder: "Search" }
            monoxus::Combobox::Positioner {
                position_method: props.position_method,
                child: Callback::new(move |attrs: Vec<Attribute>| {
                    let style = attrs
                        .iter()
                        .find(|a| a.name == "style")
                        .and_then(|a| match &a.value {
                            dioxus::core::AttributeValue::Text(s) => Some(s.clone()),
                            _ => None,
                        })
                        .unwrap_or_default();
                    *cap.borrow_mut() = style;
                    rsx! {
                        div {
                            ..attrs,
                            monoxus::Combobox::Popup {
                                monoxus::Combobox::Item { value: "a", "A" }
                            }
                        }
                    }
                }),
            }
        }
    }
}

#[test]
fn test_combobox_content_position_method_prop_and_frame0_style() {
    use monoxus::foundation::overlay::FloatingPositionMethod;
    use std::{cell::RefCell, rc::Rc};

    for (label, prop_val) in [
        ("default (None)", None),
        ("Some(Absolute)", Some(FloatingPositionMethod::Absolute)),
        ("Some(Fixed)", Some(FloatingPositionMethod::Fixed)),
    ] {
        let captured_style = Rc::new(RefCell::new(String::new()));
        let mut dom = VirtualDom::new_with_props(
            ComboboxPositionMethodProbe,
            ComboboxPositionMethodProbeProps {
                position_method: prop_val,
                captured_style: captured_style.clone(),
            },
        );
        dom.rebuild_in_place();

        let style = captured_style.borrow().clone();
        assert!(
            style.contains("visibility: hidden; pointer-events: none;"),
            "{label}: Frame-0 measuring style must hide wrapper, got: {style}"
        );
        #[cfg(all(not(target_arch = "wasm32"), feature = "native"))]
        assert!(
            style.starts_with("position: fixed;"),
            "{label}: Blitz Native must coerce Combobox::Content to position: fixed, got: {style}"
        );
        #[cfg(not(all(not(target_arch = "wasm32"), feature = "native")))]
        {
            let expected_prefix = match prop_val {
                Some(FloatingPositionMethod::Fixed) => "position: fixed;",
                None | Some(FloatingPositionMethod::Absolute) => "position: absolute;",
            };
            assert!(
                style.starts_with(expected_prefix),
                "{label}: expected prefix `{expected_prefix}`, got: {style}"
            );
        }
    }
}

#[test]
fn wave7b_combobox_base_ui_33_parts_filter_and_create_items_contract() {
    let filter = monoxus::Combobox::use_filter();
    assert!(filter.contains("Pineapple", "apple"));
    assert!(filter.starts_with("Pineapple", "pine"));
    assert!(filter.ends_with("Pineapple", "apple"));
    assert!(!filter.starts_with("Pineapple", "apple"));

    let items = monoxus::Combobox::create_items(
        [("fr", "France"), ("jp", "Japan")],
        |(code, _)| *code,
        |(_, name)| *name,
    );
    assert_eq!(items.len(), 2);
    assert_eq!(items[0].value, "fr");
    assert_eq!(items[0].label, "France");
    assert!(!items[0].disabled);
}

#[derive(Props, Clone)]
struct VirtualizedZeroChurnProbeProps {
    window_start: usize,
    captured_rt: std::rc::Rc<std::cell::RefCell<Option<monoxus::Combobox::Context>>>,
    captured_rc: std::rc::Rc<
        std::cell::RefCell<Option<std::rc::Rc<Vec<monoxus::Combobox::ItemData>>>>,
    >,
}

impl PartialEq for VirtualizedZeroChurnProbeProps {
    fn eq(&self, other: &Self) -> bool {
        self.window_start == other.window_start
    }
}

#[component]
fn VirtualizedWindowList(props: VirtualizedZeroChurnProbeProps) -> Element {
    let ctx = monoxus::Combobox::use_context();
    let filtered = monoxus::Combobox::use_filtered_items_rc();
    *props.captured_rt.borrow_mut() = Some(ctx);
    *props.captured_rc.borrow_mut() = Some(std::rc::Rc::clone(&filtered));
    let start = props.window_start.min(filtered.len());
    let end = (start + 10).min(filtered.len());
    rsx! {
        monoxus::Combobox::List {
            for idx in start..end {
                monoxus::Combobox::Item {
                    key: "{filtered[idx].value}",
                    value: filtered[idx].value.clone(),
                    label: filtered[idx].label.clone(),
                    index: Some(idx),
                    "{filtered[idx].label}"
                }
            }
        }
    }
}

#[component]
fn VirtualizedZeroChurnApp(props: VirtualizedZeroChurnProbeProps) -> Element {
    let items: Vec<monoxus::Combobox::ItemData> = use_hook(|| {
        (0..500)
            .map(|i| monoxus::Combobox::ItemData::new(format!("item-{i}"), format!("Item {i}"), false))
            .collect()
    });
    rsx! {
        monoxus::Combobox {
            virtualized: true,
            default_open: true,
            items,
            monoxus::Combobox::Input { placeholder: "Search" }
            monoxus::Combobox::Positioner {
                monoxus::Combobox::Popup {
                    VirtualizedWindowList {
                        window_start: props.window_start,
                        captured_rt: props.captured_rt,
                        captured_rc: props.captured_rc,
                    }
                }
            }
        }
    }
}

#[test]
fn test_combobox_virtualized_seeded_zero_registry_churn_and_filtered_items_rc() {
    use std::{cell::RefCell, rc::Rc};

    let captured_rt = Rc::new(RefCell::new(None));
    let captured_rc = Rc::new(RefCell::new(None));
    let mut dom = VirtualDom::new_with_props(
        VirtualizedZeroChurnApp,
        VirtualizedZeroChurnProbeProps {
            window_start: 0,
            captured_rt: Rc::clone(&captured_rt),
            captured_rc: Rc::clone(&captured_rc),
        },
    );
    dom.rebuild_in_place();

    let ctx = captured_rt.borrow().clone().expect("combobox context");
    let rc_initial = captured_rc.borrow().clone().expect("filtered_items_rc");
    assert_eq!(rc_initial.len(), 500);
    assert!(ctx.runtime.is_virtualized_seeded_untracked());
    assert_eq!(
        *ctx.runtime.state.registry_version.peek(),
        0,
        "virtualized seeded ComboboxItem mount must not bump registry_version"
    );
    assert!(
        ctx.runtime.state.item_indices.peek().is_empty(),
        "virtualized seeded ComboboxItem mount must skip register_item_index"
    );

    // Drive a real stateful window shift inside a single VirtualDom root.
    let state_rt = Rc::new(RefCell::new(None::<monoxus::Combobox::Context>));
    let state_rc = Rc::new(RefCell::new(
        None::<Rc<Vec<monoxus::Combobox::ItemData>>>,
    ));
    let state_hl = Rc::new(RefCell::new(
        None::<(Option<String>, monoxus::Combobox::HighlightDetails)>,
    ));
    let shift_signal = Rc::new(RefCell::new(None::<Signal<usize>>));

    #[derive(Props, Clone)]
    struct StatefulShiftProps {
        state_rt: Rc<RefCell<Option<monoxus::Combobox::Context>>>,
        state_rc: Rc<RefCell<Option<Rc<Vec<monoxus::Combobox::ItemData>>>>>,
        state_hl: Rc<RefCell<Option<(Option<String>, monoxus::Combobox::HighlightDetails)>>>,
        shift_signal: Rc<RefCell<Option<Signal<usize>>>>,
    }
    impl PartialEq for StatefulShiftProps {
        fn eq(&self, _: &Self) -> bool {
            true
        }
    }

    #[component]
    fn StatefulShiftRoot(props: StatefulShiftProps) -> Element {
        let win = use_signal(|| 0usize);
        *props.shift_signal.borrow_mut() = Some(win);
        let items: Vec<monoxus::Combobox::ItemData> = use_hook(|| {
            (0..500)
                .map(|i| {
                    monoxus::Combobox::ItemData::new(
                        format!("item-{i}"),
                        format!("Item {i}"),
                        false,
                    )
                })
                .collect()
        });
        let hl_cb = Rc::clone(&props.state_hl);
        rsx! {
            monoxus::Combobox {
                virtualized: true,
                default_open: true,
                items,
                on_item_highlighted: move |ev| {
                    *hl_cb.borrow_mut() = Some(ev);
                },
                monoxus::Combobox::Input { placeholder: "Search" }
                monoxus::Combobox::Positioner {
                    monoxus::Combobox::Popup {
                        VirtualizedWindowList {
                            window_start: *win.read(),
                            captured_rt: props.state_rt,
                            captured_rc: props.state_rc,
                        }
                    }
                }
            }
        }
    }

    let mut shift_dom = VirtualDom::new_with_props(
        StatefulShiftRoot,
        StatefulShiftProps {
            state_rt: Rc::clone(&state_rt),
            state_rc: Rc::clone(&state_rc),
            state_hl: Rc::clone(&state_hl),
            shift_signal: Rc::clone(&shift_signal),
        },
    );
    shift_dom.rebuild_in_place();

    let rc_before = state_rc.borrow().clone().expect("rc before shift");
    let rt = state_rt.borrow().clone().expect("rt before shift").runtime;
    assert_eq!(*rt.state.registry_version.peek(), 0);
    assert!(rt.state.item_indices.peek().is_empty());

    // Shift window 0..10 -> 20..30 (unmounts 10 old ComboboxItems, mounts 10 new ComboboxItems).
    {
        let mut sig = shift_signal.borrow().expect("shift signal");
        shift_dom.in_scope(ScopeId::APP, || sig.set(20));
    }
    shift_dom.render_immediate(&mut dioxus::core::NoOpMutations);

    let rc_after = state_rc.borrow().clone().expect("rc after shift");
    assert!(
        Rc::ptr_eq(&rc_before, &rc_after),
        "shifting virtualized window must reuse memoized filtered_items_rc without re-filtering"
    );
    assert_eq!(
        *rt.state.registry_version.peek(),
        0,
        "unmounting & mounting virtualized ComboboxItems must cause zero registry writes"
    );
    assert!(
        rt.state.item_indices.peek().is_empty(),
        "virtualized ComboboxItems must not populate item_indices"
    );

    // O(1) index-hinted highlight resolves cleanly.
    shift_dom.in_scope(ScopeId::APP, || {
        rt.set_highlighted_with_reason_and_index(
            Some("item-25".into()),
            false,
            monoxus::Combobox::HighlightReason::Pointer,
            Some(25),
        );
    });
    let (hl_val, hl_details) = state_hl.borrow().clone().expect("highlight event");
    assert_eq!(hl_val.as_deref(), Some("item-25"));
    assert_eq!(hl_details.index, Some(25));
}
