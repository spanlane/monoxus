use std::{cell::RefCell, rc::Rc};

use dioxus::{core::AttributeValue, prelude::*};

use monoxus_dom_foundation::foundation::{compose::FloatingContentChildProps, shared::ScopeHandle};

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
        std::slice::from_ref(&branch_id)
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

type CapturedAttrs = Rc<RefCell<Vec<(Option<&'static str>, &'static str, Option<String>)>>>;

#[derive(Clone, Props)]
struct MeasuringStyleProbeProps {
    captured_attrs: CapturedAttrs,
}

impl PartialEq for MeasuringStyleProbeProps {
    fn eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.captured_attrs, &other.captured_attrs)
    }
}

#[component]
fn MeasuringStyleProbeScenario(props: MeasuringStyleProbeProps) -> Element {
    let slot = Rc::clone(&props.captured_attrs);
    let child = Callback::new(move |child_props: FloatingContentChildProps| {
        let recorded = child_props
            .props
            .iter()
            .map(|attr| {
                let text = match &attr.value {
                    AttributeValue::Text(s) => Some(s.clone()),
                    _ => None,
                };
                (attr.namespace, attr.name, text)
            })
            .collect();
        *slot.borrow_mut() = recorded;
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
                style: "color: red;",
                child,
                "Measuring probe"
            }
        }
    }
}

#[test]
fn popover_content_suppresses_animation_while_measuring() {
    let captured_attrs = Rc::new(RefCell::new(Vec::new()));
    let mut dom = VirtualDom::new_with_props(
        MeasuringStyleProbeScenario,
        MeasuringStyleProbeProps {
            captured_attrs: Rc::clone(&captured_attrs),
        },
    );
    dom.rebuild_in_place();
    let attrs = captured_attrs.borrow();
    let style_idx = attrs
        .iter()
        .position(|(ns, name, _)| ns.is_none() && *name == "style")
        .expect("PopoverContent must emit un-namespaced user style attribute");
    let raw_style = attrs[style_idx].2.as_deref().unwrap_or_default();
    assert!(
        raw_style.contains("pointer-events: none;"),
        "Measuring PopoverContent must emit explicit pointer-events: none; in un-namespaced style (flipped to auto on Ready), got: {raw_style}"
    );
    #[cfg(target_arch = "wasm32")]
    {
        assert!(
            !raw_style.contains("opacity: 0") && !raw_style.contains("animation-name: none"),
            "Measuring opacity/animation-name must not be concatenated into un-namespaced style attribute on wasm32 (Web sticky-style bug), got: {raw_style}"
        );
        for (prop, expected) in [("animation-name", "none"), ("opacity", "0")] {
            let idx = attrs
                .iter()
                .position(|(ns, name, val)| {
                    *ns == Some("style") && *name == prop && val.as_deref() == Some(expected)
                })
                .unwrap_or_else(|| {
                    panic!("Measuring PopoverContent must emit namespaced Some(\"style\") {prop}={expected}, got: {attrs:?}")
                });
            assert!(
                idx > style_idx,
                "Namespaced Some(\"style\") {prop} must be emitted after un-namespaced style ({idx} <= {style_idx})"
            );
        }
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        assert!(
            raw_style.contains("animation-name: none;") && raw_style.contains("opacity: 0;"),
            "Measuring PopoverContent on Native must emit animation-name: none; and opacity: 0; in un-namespaced style so Blitz flush_style_attribute preserves them on Frame 0 and clears them on Frame 1, got: {raw_style}"
        );
    }
}
