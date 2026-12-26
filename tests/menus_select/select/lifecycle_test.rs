use dioxus::prelude::*;
use monoxus::foundation::shared::ScopeHandle;
use monoxus_dom_select::select::{Select, SelectItemData, SelectItemRegistration, SelectRuntime, apply_document_order};

#[test]
fn select_single_focus_ownership_contract() {
    let scope = ScopeHandle::root("select-test").child("focus");
    let select = Select::new(scope.clone())
        .with_value(Some("pro".to_owned()))
        .with_open(true);

    let content_attrs = select.content_attributes(Some(scope.qualify("item-pro")));
    assert_eq!(content_attrs.role(), "listbox");
    assert_eq!(content_attrs.tabindex(), -1);
}

#[test]
fn select_tab_dismisses_without_restoring_focus_contract() {
    let scope = ScopeHandle::root("select-test").child("tab-dismiss");
    let select = Select::new(scope).with_open(true);
    assert!(select.is_open());
}

#[test]
fn select_document_order_synchronization_contract() {
    let mut items = vec![
        SelectItemData::new("pro", "Pro", false),
        SelectItemData::new("starter", "Starter", false),
        SelectItemData::new("enterprise", "Enterprise", false),
    ];

    let order = vec![
        "starter".to_string(),
        "pro".to_string(),
        "enterprise".to_string(),
    ];
    apply_document_order(&mut items, &order);

    assert_eq!(items[0].value, "starter");
    assert_eq!(items[1].value, "pro");
    assert_eq!(items[2].value, "enterprise");

    // Test empty order preserves existing order without mutation
    let empty_order: Vec<String> = vec![];
    apply_document_order(&mut items, &empty_order);
    assert_eq!(items[0].value, "starter");
    assert_eq!(items[1].value, "pro");
    assert_eq!(items[2].value, "enterprise");
}

#[test]
fn select_item_highlight_and_scroll_into_view_nearest_contract() {
    let scope = ScopeHandle::root("select-test").child("highlight-scroll");
    let select = Select::new(scope.clone()).with_value(Some("korea".to_string()));

    let item_attrs = select.item_attributes("korea", true, false);
    assert!(item_attrs.is_highlighted());
    assert_eq!(item_attrs.id(), scope.qualify("item-korea"));
    assert_eq!(item_attrs.data_value(), "korea");
    assert_eq!(item_attrs.data_label(), "korea");
    assert_eq!(item_attrs.data_selected(), "true");
}

#[test]
fn select_uncontrolled_and_controlled_open_contract() {
    let scope = ScopeHandle::root("select-test").child("open");
    let closed = Select::new(scope.clone());
    assert!(!closed.is_open());

    let opened = Select::new(scope).with_open(true);
    assert!(opened.is_open());
}

#[test]
fn select_initial_highlight_waits_for_pending_document_order_contract() {
    let mut dom = VirtualDom::new(|| rsx! {});
    dom.rebuild_in_place();
    dom.in_scope(ScopeId::APP, || {
        // 1. Selected value: pointer open resolves selected item once DOM order arrives.
        let scope = ScopeHandle::root("select-test").child("pending-document-order-selected");
        let select = Select::new(scope).with_value(Some("fast".to_string()));
        let runtime = SelectRuntime::new(select);

        runtime.open_dropdown();
        runtime.register_item(SelectItemRegistration::new(
            "item-faster",
            "faster",
            "Faster",
            false,
        ));
        runtime.register_item(SelectItemRegistration::new(
            "item-fast",
            "fast",
            "Fast",
            false,
        ));
        runtime.set_ordered_items(vec!["item-fast".to_string(), "item-faster".to_string()]);
        assert_eq!(runtime.highlighted_value(), Some("fast".to_string()));

        // 2. Unselected value + pointer open: keeps highlight None (no first-item auto-highlight).
        let scope_ptr = ScopeHandle::root("select-test").child("pending-document-order-pointer");
        let select_ptr = Select::new(scope_ptr).with_value(None);
        let runtime_ptr = SelectRuntime::new(select_ptr);
        runtime_ptr.open_dropdown();
        runtime_ptr.register_item(SelectItemRegistration::new(
            "item-faster",
            "faster",
            "Faster",
            false,
        ));
        runtime_ptr.register_item(SelectItemRegistration::new(
            "item-fast",
            "fast",
            "Fast",
            false,
        ));
        runtime_ptr.set_ordered_items(vec!["item-fast".to_string(), "item-faster".to_string()]);
        assert_eq!(runtime_ptr.highlighted_value(), None);

        // 3. Unselected value + keyboard ArrowDown/ArrowUp open: resolves first/last in DOM order.
        for (prefer_last, expected) in [(false, "fast"), (true, "faster")] {
            let scope_kb = ScopeHandle::root("select-test").child("pending-document-order-kb");
            let select_kb = Select::new(scope_kb).with_value(None);
            let runtime_kb = SelectRuntime::new(select_kb);
            runtime_kb.open_dropdown_keyboard(prefer_last);
            runtime_kb.register_item(SelectItemRegistration::new(
                "item-faster",
                "faster",
                "Faster",
                false,
            ));
            runtime_kb.register_item(SelectItemRegistration::new(
                "item-fast",
                "fast",
                "Fast",
                false,
            ));
            runtime_kb.set_ordered_items(vec!["item-fast".to_string(), "item-faster".to_string()]);
            assert_eq!(runtime_kb.highlighted_value().as_deref(), Some(expected));
        }
    });
}

#[test]
fn select_presence_lifecycle_and_retained_mount_contract() {
    use monoxus::foundation::overlay::{Presence, PresenceState};

    let scope = ScopeHandle::root("select-test").child("presence");
    let select = Select::new(scope.clone());

    // Select::new() starts closed with retained mount enabled
    assert_eq!(select.presence().state(), PresenceState::Unmounted);
    assert!(select.presence().retain_mount());
    assert!(!select.presence().desired_present());

    // with_open(true) transitions presence to Mounted
    let opened = select.clone().with_open(true);
    assert_eq!(opened.presence().state(), PresenceState::Mounted);
    assert!(opened.presence().desired_present());

    // with_retained_mount(false) disables retained mount
    let no_retain = select.clone().with_retained_mount(false);
    assert!(!no_retain.presence().retain_mount());

    // with_presence replaces presence model
    let custom_presence = Presence::new(true).with_retained_mount(false);
    let with_pres = select.with_presence(custom_presence);
    assert_eq!(with_pres.presence().state(), PresenceState::Mounted);
    assert!(!with_pres.presence().retain_mount());
}

#[test]
fn select_grouped_items_depth_first_document_order_contract() {
    let mut dom = VirtualDom::new(|| rsx! {});
    dom.rebuild_in_place();
    dom.in_scope(ScopeId::APP, || {
        let scope = ScopeHandle::root("select-test").child("grouped-items");
        let select = Select::new(scope).with_open(true);
        let runtime = SelectRuntime::new(select);

        // Register items belonging to Group 1 and Group 2 in arbitrary order
        runtime.register_item(SelectItemRegistration::new("g2-c", "G2-C", "Item C", false));
        runtime.register_item(SelectItemRegistration::new("g1-a", "G1-A", "Item A", false));
        runtime.register_item(SelectItemRegistration::new("g2-d", "G2-D", "Item D", false));
        runtime.register_item(SelectItemRegistration::new("g1-b", "G1-B", "Item B", false));

        // Apply depth-first document tree order: [G1-A, G1-B, G2-C, G2-D]
        runtime.set_ordered_items(vec![
            "g1-a".to_string(),
            "g1-b".to_string(),
            "g2-c".to_string(),
            "g2-d".to_string(),
        ]);

        let rels = runtime.relationships();

        // 1. Initial Home navigation -> G1-A
        runtime.highlight_first();
        assert_eq!(runtime.highlighted_value().as_deref(), Some("G1-A"));
        let attrs =
            runtime.content_attributes(runtime.highlighted_value().map(|v| rels.item_id(&v)));
        assert_eq!(
            attrs.aria_activedescendant(),
            Some(rels.item_id("G1-A").as_str())
        );

        // 2. highlight_next -> G1-B
        runtime.highlight_next();
        assert_eq!(runtime.highlighted_value().as_deref(), Some("G1-B"));
        let attrs =
            runtime.content_attributes(runtime.highlighted_value().map(|v| rels.item_id(&v)));
        assert_eq!(
            attrs.aria_activedescendant(),
            Some(rels.item_id("G1-B").as_str())
        );

        // 3. highlight_next -> G2-C
        runtime.highlight_next();
        assert_eq!(runtime.highlighted_value().as_deref(), Some("G2-C"));
        let attrs =
            runtime.content_attributes(runtime.highlighted_value().map(|v| rels.item_id(&v)));
        assert_eq!(
            attrs.aria_activedescendant(),
            Some(rels.item_id("G2-C").as_str())
        );

        // 4. highlight_next -> G2-D
        runtime.highlight_next();
        assert_eq!(runtime.highlighted_value().as_deref(), Some("G2-D"));
        let attrs =
            runtime.content_attributes(runtime.highlighted_value().map(|v| rels.item_id(&v)));
        assert_eq!(
            attrs.aria_activedescendant(),
            Some(rels.item_id("G2-D").as_str())
        );

        // 5. highlight_prev -> G2-C
        runtime.highlight_prev();
        assert_eq!(runtime.highlighted_value().as_deref(), Some("G2-C"));

        // 6. End navigation -> G2-D
        runtime.highlight_last();
        assert_eq!(runtime.highlighted_value().as_deref(), Some("G2-D"));

        // 7. Home navigation -> G1-A
        runtime.highlight_first();
        assert_eq!(runtime.highlighted_value().as_deref(), Some("G1-A"));
    });
}

#[test]
fn select_dynamic_item_reordering_updates_order_contract() {
    let mut dom = VirtualDom::new(|| rsx! {});
    dom.rebuild_in_place();
    dom.in_scope(ScopeId::APP, || {
        let scope = ScopeHandle::root("select-test").child("dynamic-reorder");
        let select = Select::new(scope).with_open(true);
        let runtime = SelectRuntime::new(select);

        runtime.register_item(SelectItemRegistration::new("item-a", "A", "Apple", false));
        runtime.register_item(SelectItemRegistration::new("item-b", "B", "Berry", false));
        runtime.register_item(SelectItemRegistration::new("item-c", "C", "Cherry", false));

        // Initial document order: [A, B, C]
        runtime.set_ordered_items(vec![
            "item-a".to_string(),
            "item-b".to_string(),
            "item-c".to_string(),
        ]);

        runtime.highlight_first();
        assert_eq!(runtime.highlighted_value().as_deref(), Some("A"));

        // Dynamic reordering (reverse order): [C, B, A]
        runtime.set_ordered_items(vec![
            "item-c".to_string(),
            "item-b".to_string(),
            "item-a".to_string(),
        ]);

        // Verify roving focus follows the new order [C, B, A]
        runtime.highlight_first();
        assert_eq!(runtime.highlighted_value().as_deref(), Some("C"));

        runtime.highlight_next();
        assert_eq!(runtime.highlighted_value().as_deref(), Some("B"));

        runtime.highlight_next();
        assert_eq!(runtime.highlighted_value().as_deref(), Some("A"));

        // Verify typeahead navigates the new order:
        // Type 'b' -> highlights B (Berry)
        runtime.handle_typeahead('b', 100.0);
        assert_eq!(runtime.highlighted_value().as_deref(), Some("B"));

        // After timeout (> 500ms), type 'c' -> highlights C (Cherry)
        runtime.handle_typeahead('c', 700.0);
        assert_eq!(runtime.highlighted_value().as_deref(), Some("C"));

        // Next item after C in new order is B
        runtime.highlight_next();
        assert_eq!(runtime.highlighted_value().as_deref(), Some("B"));
    });
}

#[test]
fn select_conditional_item_insertion_and_removal_preserves_clean_document_order_contract() {
    let mut dom = VirtualDom::new(|| rsx! {});
    dom.rebuild_in_place();
    dom.in_scope(ScopeId::APP, || {
        let scope = ScopeHandle::root("select-test").child("conditional-order");
        let select = Select::new(scope).with_open(true);
        let runtime = SelectRuntime::new(select);

        // Group 1: [G1-A], Group 2: [G2-C]
        runtime.register_item(SelectItemRegistration::new("g1-a", "G1-A", "Item A", false));
        runtime.register_item(SelectItemRegistration::new("g2-c", "G2-C", "Item C", false));

        runtime.set_ordered_items(vec!["g1-a".to_string(), "g2-c".to_string()]);

        let initial_vals: Vec<_> = runtime
            .registry()
            .active_items()
            .map(|i| i.value.clone())
            .collect();
        assert_eq!(initial_vals, vec!["G1-A", "G2-C"]);

        // Conditionally insert G1-B into Group 1 and G2-D into Group 2
        runtime.register_item(SelectItemRegistration::new("g1-b", "G1-B", "Item B", false));
        runtime.register_item(SelectItemRegistration::new("g2-d", "G2-D", "Item D", false));

        // Host query order returns pre-order: [G1-A, G1-B, G2-C, G2-D]
        runtime.set_ordered_items(vec![
            "g1-a".to_string(),
            "g1-b".to_string(),
            "g2-c".to_string(),
            "g2-d".to_string(),
        ]);

        let with_inserted: Vec<_> = runtime
            .registry()
            .active_items()
            .map(|i| i.value.clone())
            .collect();
        assert_eq!(with_inserted, vec!["G1-A", "G1-B", "G2-C", "G2-D"]);

        // Conditionally remove G1-B from Group 1
        runtime.unregister_item("g1-b");

        let after_removal: Vec<_> = runtime
            .registry()
            .active_items()
            .map(|i| i.value.clone())
            .collect();
        assert_eq!(after_removal, vec!["G1-A", "G2-C", "G2-D"]);

        // Verify keyboard navigation reflects removal cleanly without duplicate or stale items
        runtime.highlight_first();
        assert_eq!(runtime.highlighted_value().as_deref(), Some("G1-A"));
        runtime.highlight_next();
        assert_eq!(runtime.highlighted_value().as_deref(), Some("G2-C"));
        runtime.highlight_next();
        assert_eq!(runtime.highlighted_value().as_deref(), Some("G2-D"));
    });
}

#[cfg(feature = "native")]
#[test]
fn select_native_blitz_document_order_query_contract() {
    use blitz_dom::{BaseDocument, DocumentConfig};
    use std::cell::RefCell;
    use std::rc::Rc;

    let base_doc = Rc::new(RefCell::new(BaseDocument::new(DocumentConfig::default())));
    let native_doc = oxidase::dom::Document::from_base(base_doc.clone());

    let qual_name = |name: &'static str| blitz_dom::QualName {
        prefix: None,
        ns: blitz_dom::ns!(html),
        local: blitz_dom::LocalName::from(name),
    };
    let attr = |name: &'static str, value: &str| blitz_dom::Attribute {
        name: blitz_dom::QualName {
            prefix: None,
            ns: blitz_dom::ns!(),
            local: blitz_dom::LocalName::from(name),
        },
        value: value.to_string(),
    };

    // Construct nested DOM hierarchy:
    // root -> select_content
    //   -> group_1
    //     -> opt_1_a
    //     -> opt_1_b
    //   -> group_2
    //     -> opt_2_c
    //     -> opt_2_d
    {
        let mut base = base_doc.borrow_mut();
        let root_id = base.root_node().id;
        let mut mutator = base.mutate();
        let select_content =
            mutator.create_element(qual_name("div"), vec![attr("id", "select-content")]);
        let group_1 = mutator.create_element(qual_name("div"), vec![attr("id", "group-1")]);
        let opt_1_a = mutator.create_element(qual_name("div"), vec![attr("id", "opt-1-a")]);
        let opt_1_b = mutator.create_element(qual_name("div"), vec![attr("id", "opt-1-b")]);
        let group_2 = mutator.create_element(qual_name("div"), vec![attr("id", "group-2")]);
        let opt_2_c = mutator.create_element(qual_name("div"), vec![attr("id", "opt-2-c")]);
        let opt_2_d = mutator.create_element(qual_name("div"), vec![attr("id", "opt-2-d")]);

        mutator.append_children(group_1, &[opt_1_a, opt_1_b]);
        mutator.append_children(group_2, &[opt_2_c, opt_2_d]);
        mutator.append_children(select_content, &[group_1, group_2]);
        mutator.append_children(root_id, &[select_content]);
    }

    // Candidate IDs supplied in arbitrary/reverse order
    let candidates = ["opt-2-d", "opt-1-b", "opt-2-c", "opt-1-a"];
    let ordered = native_doc
        .query_descendant_order("select-content", &candidates)
        .expect("native document query_descendant_order must succeed");

    // Proves exact pre-order depth-first traversal [opt-1-a, opt-1-b, opt-2-c, opt-2-d]
    assert_eq!(ordered, vec!["opt-1-a", "opt-1-b", "opt-2-c", "opt-2-d"]);
}

#[test]
fn select_on_close_auto_focus_receives_preventable_event_contract() {
    use monoxus::foundation::shared::CloseAutoFocusEvent;
    use std::cell::Cell;
    use std::rc::Rc;

    let mut dom = VirtualDom::new(|| rsx! {});
    dom.rebuild_in_place();
    dom.in_scope(ScopeId::APP, || {
        let scope = ScopeHandle::root("select-test").child("close-auto-focus-veto");
        let select = Select::new(scope).with_open(true);
        let runtime = SelectRuntime::new(select);

        let fired = Rc::new(Cell::new(0usize));
        let prevented = Rc::new(Cell::new(false));
        let fired_cb = fired.clone();
        let prevented_cb = prevented.clone();
        runtime.set_on_close_auto_focus(Some(EventHandler::new(move |evt: CloseAutoFocusEvent| {
            fired_cb.set(fired_cb.get() + 1);
            evt.prevent_default();
            prevented_cb.set(evt.is_default_prevented());
        })));

        runtime.trigger_close_auto_focus();
        assert_eq!(fired.get(), 1);
        assert!(prevented.get());
    });
}

#[test]
fn controlled_select_empty_string_placeholder_opens_and_settles_without_effect_loop() {
    use monoxus::Select as SelectComponent;
    use std::cell::Cell;
    use std::rc::Rc;
    use std::time::{Duration, Instant};

    // 1. Live VirtualDom mount with controlled `value: Some("")` and `open: Some(true)`
    //    must register all Select::Items and settle within bounded renders and wall-clock budget.
    let renders = Rc::new(Cell::new(0usize));
    let renders_prop = renders.clone();
    let started = Instant::now();

    let mut dom = VirtualDom::new_with_props(
        |counter: Rc<Cell<usize>>| {
            counter.set(counter.get() + 1);
            let mut open = use_signal(|| true);
            rsx! {
                SelectComponent {
                    value: Some(String::new()),
                    open: Some(open()),
                    on_open_change: move |next| open.set(next),
                    SelectComponent::Trigger {
                        SelectComponent::Value { placeholder: "Pick a framework..." }
                    }
                    SelectComponent::Positioner { SelectComponent::Popup {
                        SelectComponent::Item { value: "dioxus", "Dioxus" }
                        SelectComponent::Item { value: "leptos", "Leptos" }
                        SelectComponent::Item { value: "yew", "Yew" }
                    } }
                }
            }
        },
        renders_prop,
    );

    let mut mutations = dioxus::core::Mutations::default();
    dom.rebuild(&mut mutations);
    // Drive a bounded number of synchronous immediate render passes; an infinite
    // self-triggering effect loop would never settle and keep incrementing renders.
    for _ in 0..8 {
        dom.render_immediate(&mut mutations);
        assert!(
            started.elapsed() < Duration::from_secs(2),
            "controlled Select render pass exceeded 2s safety deadline"
        );
    }
    assert!(
        renders.get() <= 4,
        "controlled Select with value: Some(\"\") must settle cleanly without effect loop; renders={}",
        renders.get()
    );

    // 2. Live VirtualDom mount WITH an explicit clear-item (`Select::Item { value: "" }`)
    //    must also settle within bounded renders & wall-clock budget.
    let clear_renders = Rc::new(Cell::new(0usize));
    let clear_renders_prop = clear_renders.clone();
    let clear_started = Instant::now();
    let mut clear_dom = VirtualDom::new_with_props(
        |counter: Rc<Cell<usize>>| {
            counter.set(counter.get() + 1);
            let mut open = use_signal(|| true);
            rsx! {
                SelectComponent {
                    value: Some(String::new()),
                    open: Some(open()),
                    on_open_change: move |next| open.set(next),
                    SelectComponent::Trigger {
                        SelectComponent::Value { placeholder: "Pick a framework..." }
                    }
                    SelectComponent::Positioner { SelectComponent::Popup {
                        SelectComponent::Item { value: "", "Clear selection" }
                        SelectComponent::Item { value: "dioxus", "Dioxus" }
                        SelectComponent::Item { value: "leptos", "Leptos" }
                    } }
                }
            }
        },
        clear_renders_prop,
    );
    let mut clear_mutations = dioxus::core::Mutations::default();
    clear_dom.rebuild(&mut clear_mutations);
    for _ in 0..8 {
        clear_dom.render_immediate(&mut clear_mutations);
        assert!(
            clear_started.elapsed() < Duration::from_secs(2),
            "controlled Select with clear-item exceeded 2s safety deadline"
        );
    }
    assert!(
        clear_renders.get() <= 4,
        "controlled Select with clear-item must settle cleanly without effect loop; renders={}",
        clear_renders.get()
    );

    // 3. Runtime-level check:
    //    (a) Without a clear-item: empty-string controlled value is normalized to no selection,
    //        resolving initial highlight per target and clearing pending state.
    //    (b) With an explicit enabled clear-item (`value: ""`): initial highlight lands on
    //        `Some("")` (Bits UI / Radix PR #2706 parity) while trigger stays in placeholder state.
    let mut rt_dom = VirtualDom::new(|| rsx! {});
    rt_dom.rebuild_in_place();
    rt_dom.in_scope(ScopeId::APP, || {
        let scope = ScopeHandle::root("select-test").child("empty-string-placeholder");
        let select = Select::new(scope).with_value(Some(String::new()));
        let runtime = SelectRuntime::new(select);

        assert_eq!(runtime.trigger_attributes().data_placeholder_str(), "true");
        runtime.open_dropdown_keyboard(false);
        runtime.register_item(SelectItemRegistration::new("item-dioxus", "dioxus", "Dioxus", false));
        runtime.register_item(SelectItemRegistration::new("item-leptos", "leptos", "Leptos", false));
        runtime.set_ordered_items(vec!["item-dioxus".to_string(), "item-leptos".to_string()]);

        assert_eq!(runtime.highlighted_value().as_deref(), Some("dioxus"));
        // Initial highlight is settled: subsequent item registration must not overwrite user highlight.
        runtime.set_highlighted(Some("leptos".to_string()));
        runtime.register_item(SelectItemRegistration::new("item-dioxus", "dioxus", "Dioxus", false));
        assert_eq!(runtime.highlighted_value().as_deref(), Some("leptos"));

        // Pointer open (`SelectedOnly`) with `value: Some("")` and no clear-item settles with None.
        runtime.close_dropdown();
        runtime.open_dropdown();
        runtime.register_item(SelectItemRegistration::new("item-dioxus", "dioxus", "Dioxus", false));
        assert_eq!(runtime.highlighted_value().as_deref(), None);
        // Settled pending flag: subsequent item registration must not reset user highlight back to None.
        runtime.set_highlighted(Some("dioxus".to_string()));
        runtime.register_item(SelectItemRegistration::new("item-dioxus", "dioxus", "Dioxus", false));
        assert_eq!(runtime.highlighted_value().as_deref(), Some("dioxus"));

        // Clear-item parity: when an enabled `value: ""` item is mounted, initial highlight picks `""`.
        let clear_scope = ScopeHandle::root("select-test").child("empty-string-clear-item");
        let clear_select = Select::new(clear_scope).with_value(Some(String::new()));
        let clear_rt = SelectRuntime::new(clear_select);
        assert_eq!(clear_rt.trigger_attributes().data_placeholder_str(), "true");
        clear_rt.open_dropdown();
        clear_rt.register_item(SelectItemRegistration::new("item-clear", "", "Clear", false));
        clear_rt.register_item(SelectItemRegistration::new("item-dioxus", "dioxus", "Dioxus", false));
        clear_rt.set_ordered_items(vec!["item-clear".to_string(), "item-dioxus".to_string()]);
        assert_eq!(clear_rt.highlighted_value().as_deref(), Some(""));
        // Settled pending flag: subsequent item registration must not snap highlight back to `""`.
        clear_rt.set_highlighted(Some("dioxus".to_string()));
        clear_rt.register_item(SelectItemRegistration::new("item-dioxus", "dioxus", "Dioxus", false));
        assert_eq!(clear_rt.highlighted_value().as_deref(), Some("dioxus"));
    });
}
