use std::{cell::RefCell, rc::Rc};

use dioxus::{core::AttributeValue, prelude::*};

use crate::foundation::{compose::FloatingContentChildProps, shared::ScopeHandle};

use super::{
    components::{PopoverContent, PopoverRoot},
    runtime::{popover_document_path_is_inside, popover_document_path_is_outside},
    state::Popover,
    types::PopoverScrollLockPolicy,
};

#[test]
fn popover_document_path_detection_treats_runtime_surfaces_as_inside() {
    let scope = ScopeHandle::root("playground").child("popover-test");
    let mut popover = Popover::new(scope.clone(), true).with_modal(true);
    let branch_id = scope.qualify("branch");
    let focus_before = popover.lifecycle().focus_guards().before().clone();

    assert!(popover.lifecycle_mut().register_branch(branch_id.clone()));

    assert!(popover_document_path_is_inside(
        &popover,
        &[branch_id.clone()]
    ));
    assert!(popover_document_path_is_inside(
        &popover,
        &[popover.relationships().trigger_id().to_owned()]
    ));
    assert!(popover_document_path_is_inside(
        &popover,
        &[popover.relationships().anchor_id().to_owned()]
    ));
    assert!(popover_document_path_is_inside(
        &popover,
        &[popover.relationships().content_id().to_owned()]
    ));
    assert!(popover_document_path_is_inside(&popover, &[focus_before]));
    assert!(popover_document_path_is_outside(
        &popover,
        &[String::from("outside-target")]
    ));
}

#[component]
fn NonModalDefaultScrollLockScenario() -> Element {
    rsx! {
        PopoverRoot {
            id: "non-modal-default-sl",
            default_open: true,
            modal: false,
            PopoverContent {
                id: "non-modal-default-sl-content",
                "Default non-modal content"
            }
        }
    }
}

#[component]
fn NonModalExplicitScrollLockScenario() -> Element {
    rsx! {
        PopoverRoot {
            id: "non-modal-explicit-sl",
            default_open: true,
            modal: false,
            PopoverContent {
                id: "non-modal-explicit-sl-content",
                scroll_lock: Some(PopoverScrollLockPolicy::enabled()),
                "Scroll-locked non-modal content"
            }
        }
    }
}

#[test]
fn non_modal_popover_scroll_lock_is_opt_in_and_does_not_block_body_pointer_events() {
    assert!(!oxidase::dom::is_scroll_locked());
    assert!(!oxidase::dom::is_body_pointer_events_locked());

    // 1. Default non-modal popover must NOT lock scroll or body pointer-events.
    let mut default_dom = VirtualDom::new(NonModalDefaultScrollLockScenario);
    default_dom.rebuild_in_place();
    default_dom.render_immediate(&mut dioxus::core::NoOpMutations);
    assert!(
        !oxidase::dom::is_scroll_locked(),
        "default non-modal popover must not acquire scroll lock"
    );
    assert!(
        !oxidase::dom::is_body_pointer_events_locked(),
        "default non-modal popover must not lock body pointer-events"
    );
    drop(default_dom);

    // 2. Non-modal popover with explicit scroll_lock locks scroll WITHOUT body pointer-events lock.
    let mut locked_dom = VirtualDom::new(NonModalExplicitScrollLockScenario);
    locked_dom.rebuild_in_place();
    locked_dom.render_immediate(&mut dioxus::core::NoOpMutations);
    locked_dom.render_immediate(&mut dioxus::core::NoOpMutations);
    assert!(
        oxidase::dom::is_scroll_locked(),
        "non-modal popover with explicit scroll_lock must acquire scroll lock"
    );
    assert!(
        !oxidase::dom::is_body_pointer_events_locked(),
        "non-modal popover with explicit scroll_lock must not lock body pointer-events"
    );

    // 3. Dropping releases the scroll lock cleanly.
    drop(locked_dom);
    assert!(
        !oxidase::dom::is_scroll_locked(),
        "dropping non-modal scroll-locked popover must release scroll lock"
    );
}

#[derive(Clone, Props)]
struct MeasuringStyleProbeProps {
    captured_style: Rc<RefCell<Option<String>>>,
}

impl PartialEq for MeasuringStyleProbeProps {
    fn eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.captured_style, &other.captured_style)
    }
}

#[component]
fn MeasuringStyleProbeScenario(props: MeasuringStyleProbeProps) -> Element {
    let slot = Rc::clone(&props.captured_style);
    let child = Callback::new(move |child_props: FloatingContentChildProps| {
        let style_val = child_props.props.iter().find_map(|attr| {
            if attr.name == "style" {
                match &attr.value {
                    AttributeValue::Text(s) => Some(s.clone()),
                    _ => None,
                }
            } else {
                None
            }
        });
        *slot.borrow_mut() = style_val;
        rsx! {
            div {
                ..child_props.wrapper_props,
                div {
                    ..child_props.props,
                    "Measuring probe"
                }
            }
        }
    });

    rsx! {
        PopoverRoot {
            id: "measuring-style-probe",
            default_open: true,
            modal: false,
            PopoverContent {
                id: "measuring-style-probe-content",
                child,
                "Measuring probe"
            }
        }
    }
}

#[test]
fn popover_content_suppresses_animation_while_measuring() {
    let captured_style = Rc::new(RefCell::new(None));
    let mut dom = VirtualDom::new_with_props(
        MeasuringStyleProbeScenario,
        MeasuringStyleProbeProps {
            captured_style: Rc::clone(&captured_style),
        },
    );
    dom.rebuild_in_place();
    let style = captured_style
        .borrow()
        .clone()
        .expect("PopoverContent must emit inline style while Measuring");
    assert!(
        style.contains("animation: none; opacity: 0; pointer-events: none;"),
        "Measuring PopoverContent must suppress animation and remain invisible until positioned, got: {style}"
    );
}
