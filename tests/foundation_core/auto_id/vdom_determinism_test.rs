use std::{borrow::Cow, cell::RefCell, collections::HashSet, rc::Rc};

use dioxus::{core::AttributeValue, prelude::*};
use monoxus::foundation::shared::use_stable_id;
use monoxus_dom_forms::{button::Button, toggle_group::ToggleGroupRoot};
use monoxus_dom_foundation::agent::AgentProvider;
use monoxus_dom_navigation::{
    accordion::AccordionRoot,
    collapsible::CollapsibleRoot,
    scroll_area::ScrollAreaRoot,
    tabs::TabsRoot,
};
use monoxus_dom_overlays::tooltip::{TooltipProvider, TooltipRoot};
use monoxus_dom_overlays_core::{alert_dialog::AlertDialogRoot, dialog::DialogRoot};
use monoxus_dom_select::select::SelectRoot;

use super::fixtures::*;

#[test]
fn fm_aid_1_vdom_dual_instance_unique_ids() {
    let sink = CollectedIds::default();
    let sink_for_app = sink.clone();

    let mut dom = VirtualDom::new_with_props(
        |sink: CollectedIds| {
            rsx! {
                AccordionRoot { AccordionIdProbe { label: "accordion-1".to_string(), sink: sink.clone() } }
                AccordionRoot { AccordionIdProbe { label: "accordion-2".to_string(), sink: sink.clone() } }

                AlertDialogRoot { DialogIdProbe { label: "alert-dialog-1".to_string(), sink: sink.clone() } }
                AlertDialogRoot { DialogIdProbe { label: "alert-dialog-2".to_string(), sink: sink.clone() } }

                CollapsibleRoot { CollapsibleIdProbe { label: "collapsible-1".to_string(), sink: sink.clone() } }
                CollapsibleRoot { CollapsibleIdProbe { label: "collapsible-2".to_string(), sink: sink.clone() } }

                DialogRoot { DialogIdProbe { label: "dialog-1".to_string(), sink: sink.clone() } }
                DialogRoot { DialogIdProbe { label: "dialog-2".to_string(), sink: sink.clone() } }

                ScrollAreaRoot { ScrollAreaIdProbe { label: "scroll-area-1".to_string(), sink: sink.clone() } }
                ScrollAreaRoot { ScrollAreaIdProbe { label: "scroll-area-2".to_string(), sink: sink.clone() } }

                SelectRoot { SelectIdProbe { label: "select-1".to_string(), sink: sink.clone() } }
                SelectRoot { SelectIdProbe { label: "select-2".to_string(), sink: sink.clone() } }

                TabsRoot { TabsIdProbe { label: "tabs-1".to_string(), sink: sink.clone() } }
                TabsRoot { TabsIdProbe { label: "tabs-2".to_string(), sink: sink.clone() } }

                ToggleGroupRoot { ToggleGroupIdProbe { label: "toggle-group-1".to_string(), sink: sink.clone() } }
                ToggleGroupRoot { ToggleGroupIdProbe { label: "toggle-group-2".to_string(), sink: sink.clone() } }

                TooltipRoot { TooltipRootIdProbe { label: "tooltip-root-1".to_string(), sink: sink.clone() } }
                TooltipRoot { TooltipRootIdProbe { label: "tooltip-root-2".to_string(), sink: sink.clone() } }

                TooltipProvider { TooltipProviderIdProbe { label: "tooltip-provider-1".to_string(), sink: sink.clone() } }
                TooltipProvider { TooltipProviderIdProbe { label: "tooltip-provider-2".to_string(), sink: sink.clone() } }
            }
        },
        sink_for_app,
    );
    dom.rebuild_in_place();

    let entries = sink.entries();
    assert_eq!(
        entries.len(),
        20,
        "expected 20 probed IDs across 10 dual sites"
    );

    let mut seen = HashSet::new();
    for (label, id) in &entries {
        assert!(!id.is_empty(), "{label} produced an empty ID");
        assert!(
            id.contains("monoxus-"),
            "{label} expected auto-generated monoxus-* ID, got '{id}'"
        );
        assert!(
            seen.insert(id.clone()),
            "duplicate auto-generated ID '{id}' found at {label}"
        );
    }
}

#[test]
fn fm_aid_2_vdom_custom_id_precedence() {
    let sink = CollectedIds::default();
    let sink_for_app = sink.clone();

    let mut dom = VirtualDom::new_with_props(
        |sink: CollectedIds| {
            let custom = Some("custom-scope".to_string());
            rsx! {
                AccordionRoot { id: custom.clone(), AccordionIdProbe { label: "accordion".to_string(), sink: sink.clone() } }
                AlertDialogRoot { id: custom.clone(), DialogIdProbe { label: "alert-dialog".to_string(), sink: sink.clone() } }
                CollapsibleRoot { id: custom.clone(), CollapsibleIdProbe { label: "collapsible".to_string(), sink: sink.clone() } }
                DialogRoot { id: custom.clone(), DialogIdProbe { label: "dialog".to_string(), sink: sink.clone() } }
                ScrollAreaRoot { id: custom.clone(), ScrollAreaIdProbe { label: "scroll-area".to_string(), sink: sink.clone() } }
                SelectRoot { id: custom.clone(), SelectIdProbe { label: "select".to_string(), sink: sink.clone() } }
                TabsRoot { id: custom.clone(), TabsIdProbe { label: "tabs".to_string(), sink: sink.clone() } }
                ToggleGroupRoot { id: custom.clone(), ToggleGroupIdProbe { label: "toggle-group".to_string(), sink: sink.clone() } }
                TooltipRoot { id: custom.clone(), TooltipRootIdProbe { label: "tooltip-root".to_string(), sink: sink.clone() } }
                TooltipProvider { id: custom.clone(), TooltipProviderIdProbe { label: "tooltip-provider".to_string(), sink: sink.clone() } }
            }
        },
        sink_for_app,
    );
    dom.rebuild_in_place();

    let entries = sink.entries();
    assert_eq!(entries.len(), 10, "expected 10 probed custom IDs");
    for (label, id) in &entries {
        assert!(
            id.contains("custom-scope"),
            "{label} did not derive from explicit custom-scope id: got '{id}'"
        );
        assert!(
            !id.contains("monoxus-"),
            "{label} fell back to monoxus-* despite explicit id: got '{id}'"
        );
    }
}

#[test]
fn fm_aid_4_per_vdom_stable_id_sequence_determinism() {
    #[component]
    fn StableIdSequenceProbe(sink: CollectedIds) -> Element {
        let a = use_stable_id(None);
        let b = use_stable_id(None);
        let c = use_stable_id(None);
        sink.record("id-0", a.as_ref());
        sink.record("id-1", b.as_ref());
        sink.record("id-2", c.as_ref());
        rsx! {
            AccordionRoot { AccordionIdProbe { label: "accordion".to_string(), sink: sink.clone() } }
            DialogRoot { DialogIdProbe { label: "dialog".to_string(), sink } }
        }
    }

    fn render_fresh_vdom() -> Vec<(String, String)> {
        let sink = CollectedIds::default();
        let mut dom = VirtualDom::new_with_props(
            |sink: CollectedIds| rsx! { StableIdSequenceProbe { sink } },
            sink.clone(),
        );
        dom.rebuild_in_place();
        sink.entries()
    }

    let first_run = render_fresh_vdom();
    let second_run = render_fresh_vdom();

    assert_eq!(
        first_run, second_run,
        "separate VirtualDom instances must emit identical monoxus-* ID sequences"
    );
    assert_eq!(first_run[0], ("id-0".to_string(), "monoxus-0".to_string()));
    assert_eq!(first_run[1], ("id-1".to_string(), "monoxus-1".to_string()));
    assert_eq!(first_run[2], ("id-2".to_string(), "monoxus-2".to_string()));

    type OptionalIdSignalSlot = Rc<RefCell<Option<Signal<Option<Cow<'static, str>>>>>>;

    // Verify `Some` <-> `None` prop transitions keep the initial fallback ID stable.
    #[derive(Clone, PartialEq, Props)]
    struct ToggleProbeProps {
        signal_slot: OptionalIdSignalSlot,
        observed: Rc<RefCell<Vec<String>>>,
    }

    #[component]
    fn StableIdToggleProbe(props: ToggleProbeProps) -> Element {
        let custom = use_signal(|| Option::<Cow<'static, str>>::None);
        *props.signal_slot.borrow_mut() = Some(custom);
        let resolved = use_stable_id(custom());
        props.observed.borrow_mut().push(resolved.into_owned());
        rsx! {}
    }

    let signal_slot = Rc::new(RefCell::new(None));
    let observed = Rc::new(RefCell::new(Vec::new()));
    let mut toggle_dom = VirtualDom::new_with_props(
        StableIdToggleProbe,
        ToggleProbeProps {
            signal_slot: Rc::clone(&signal_slot),
            observed: Rc::clone(&observed),
        },
    );
    toggle_dom.rebuild_in_place();

    let mut sig = signal_slot
        .borrow()
        .expect("StableIdToggleProbe should expose signal");
    sig.set(Some(Cow::Borrowed("custom")));
    toggle_dom.render_immediate(&mut dioxus::core::NoOpMutations);
    sig.set(None);
    toggle_dom.render_immediate(&mut dioxus::core::NoOpMutations);

    assert_eq!(
        *observed.borrow(),
        vec![
            "monoxus-0".to_string(),
            "custom".to_string(),
            "monoxus-0".to_string(),
        ]
    );
}

#[test]
fn fm_aid_5_button_agent_id_determinism_and_prop_toggle_hook_safety() {
    fn extract_id_attr(attrs: &[Attribute]) -> Option<String> {
        attrs.iter().find_map(|attr| {
            if attr.name == "id" {
                match &attr.value {
                    AttributeValue::Text(s) => Some(s.clone()),
                    _ => None,
                }
            } else {
                None
            }
        })
    }

    fn render_agent_buttons() -> Vec<Option<String>> {
        let captured = Rc::new(RefCell::new(Vec::<Option<String>>::new()));
        let mut dom = VirtualDom::new_with_props(
            |captured: Rc<RefCell<Vec<Option<String>>>>| {
                let first_capture = Rc::clone(&captured);
                let second_capture = Rc::clone(&captured);
                rsx! {
                    AgentProvider {
                        Button {
                            child: Callback::new(move |attrs: Vec<Attribute>| {
                                first_capture.borrow_mut().push(extract_id_attr(&attrs));
                                rsx! { button { ..attrs, "First" } }
                            }),
                            "First"
                        }
                        Button {
                            child: Callback::new(move |attrs: Vec<Attribute>| {
                                second_capture.borrow_mut().push(extract_id_attr(&attrs));
                                rsx! { button { ..attrs, "Second" } }
                            }),
                            "Second"
                        }
                    }
                }
            },
            Rc::clone(&captured),
        );
        dom.rebuild_in_place();
        captured.borrow().clone()
    }

    let first_vdom_ids = render_agent_buttons();
    let second_vdom_ids = render_agent_buttons();

    assert_eq!(
        first_vdom_ids,
        vec![
            Some("monoxus-button-0".to_string()),
            Some("monoxus-button-1".to_string()),
        ]
    );
    assert_eq!(
        first_vdom_ids, second_vdom_ids,
        "Button agent IDs must reset cleanly across separate VirtualDom instances"
    );

    // Toggling `props.id` across `None -> Some("custom") -> None` inside `<AgentProvider>`
    // must not violate Rules of Hooks and must preserve the initial fallback ID.
    #[derive(Clone, PartialEq, Props)]
    struct ButtonToggleProps {
        id_signal: Rc<RefCell<Option<Signal<Option<String>>>>>,
        observed_ids: Rc<RefCell<Vec<Option<String>>>>,
    }

    #[component]
    fn ButtonIdToggleHarness(props: ButtonToggleProps) -> Element {
        let custom_id = use_signal(|| Option::<String>::None);
        *props.id_signal.borrow_mut() = Some(custom_id);
        let observed = Rc::clone(&props.observed_ids);
        rsx! {
            AgentProvider {
                Button {
                    id: custom_id(),
                    child: Callback::new(move |attrs: Vec<Attribute>| {
                        observed.borrow_mut().push(extract_id_attr(&attrs));
                        rsx! { button { ..attrs, "Toggle" } }
                    }),
                    "Toggle"
                }
            }
        }
    }

    let id_signal = Rc::new(RefCell::new(None));
    let observed_ids = Rc::new(RefCell::new(Vec::new()));
    let mut dom = VirtualDom::new_with_props(
        ButtonIdToggleHarness,
        ButtonToggleProps {
            id_signal: Rc::clone(&id_signal),
            observed_ids: Rc::clone(&observed_ids),
        },
    );
    dom.rebuild_in_place();

    let mut sig = id_signal
        .borrow()
        .expect("ButtonIdToggleHarness should expose id signal");
    sig.set(Some("custom".to_string()));
    dom.render_immediate(&mut dioxus::core::NoOpMutations);
    sig.set(None);
    dom.render_immediate(&mut dioxus::core::NoOpMutations);

    assert_eq!(
        *observed_ids.borrow(),
        vec![
            Some("monoxus-button-0".to_string()),
            Some("custom".to_string()),
            Some("monoxus-button-0".to_string()),
        ]
    );
}
