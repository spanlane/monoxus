use std::cell::{Cell, RefCell};
use std::rc::Rc;

use dioxus::prelude::*;
use monoxus::foundation::overlay::{DismissCallbacks, DismissConfig, DismissEvent, DismissLayerHandle, SyntheticEscapeKey, clear_outside_press_propagating, is_overlay_escape_consumed, is_topmost_overlay_layer_for_outside_press, mark_outside_press_propagating, use_dismissable_layer_with_details};
use monoxus::kernel::ChangeEvent;

use crate::common::vdom::{clear_active_overlay_stack, flush_vdom, mount_with_props};

#[derive(Clone, Props)]
struct LayerPairProps {
    allow_propagation: bool,
    parent_closed: Rc<Cell<usize>>,
    child_closed: Rc<Cell<usize>>,
    parent_handle: Rc<RefCell<Option<DismissLayerHandle>>>,
    child_handle: Rc<RefCell<Option<DismissLayerHandle>>>,
}

impl PartialEq for LayerPairProps {
    fn eq(&self, other: &Self) -> bool {
        self.allow_propagation == other.allow_propagation
            && Rc::ptr_eq(&self.parent_closed, &other.parent_closed)
            && Rc::ptr_eq(&self.child_closed, &other.child_closed)
            && Rc::ptr_eq(&self.parent_handle, &other.parent_handle)
            && Rc::ptr_eq(&self.child_handle, &other.child_handle)
    }
}

#[component]
fn LayerPair(props: LayerPairProps) -> Element {
    let mut parent_open = use_signal(|| true);
    let mut child_open = use_signal(|| true);
    let p_closed = Rc::clone(&props.parent_closed);
    let c_closed = Rc::clone(&props.child_closed);
    let allow_prop = props.allow_propagation;

    let parent = use_dismissable_layer_with_details(
        parent_open(),
        DismissConfig::new("s25-parent-layer").with_modal(true),
        DismissCallbacks::default(),
        Some(EventHandler::new(
            move |(_evt, change): (DismissEvent, ChangeEvent<bool>)| {
                if !change.is_canceled() {
                    p_closed.set(p_closed.get() + 1);
                    parent_open.set(false);
                }
            },
        )),
    );
    let child = use_dismissable_layer_with_details(
        child_open(),
        DismissConfig::new("s25-child-layer"),
        DismissCallbacks::default(),
        Some(EventHandler::new(
            move |(_evt, change): (DismissEvent, ChangeEvent<bool>)| {
                if allow_prop {
                    change.allow_propagation();
                }
                if !change.is_canceled() {
                    c_closed.set(c_closed.get() + 1);
                    child_open.set(false);
                }
            },
        )),
    );
    *props.parent_handle.borrow_mut() = Some(parent);
    *props.child_handle.borrow_mut() = Some(child);
    rsx! {}
}

#[test]
fn nested_overlay_escape_without_allow_propagation_keeps_parent_open_headless() {
    clear_active_overlay_stack();
    let parent_closed = Rc::new(Cell::new(0));
    let child_closed = Rc::new(Cell::new(0));
    let parent_h = Rc::new(RefCell::new(None));
    let child_h = Rc::new(RefCell::new(None));
    let mut dom = mount_with_props(
        LayerPair,
        LayerPairProps {
            allow_propagation: false,
            parent_closed: Rc::clone(&parent_closed),
            child_closed: Rc::clone(&child_closed),
            parent_handle: Rc::clone(&parent_h),
            child_handle: Rc::clone(&child_h),
        },
    );
    let esc_evt: KeyboardEvent =
        dioxus::core::Event::new(Rc::new(KeyboardData::new(SyntheticEscapeKey)), true);
    let child = child_h.borrow().expect("child handle");
    let parent = parent_h.borrow().expect("parent handle");

    assert!(child.handle_keydown(&esc_evt));
    assert!(is_overlay_escape_consumed());
    flush_vdom(&mut dom);
    // Parent must NOT handle Escape on the same tick because child did not allow propagation.
    assert!(!parent.handle_keydown(&esc_evt));
    assert_eq!(child_closed.get(), 1);
    assert_eq!(parent_closed.get(), 0);
    drop(dom);
    clear_active_overlay_stack();
}

#[test]
fn nested_overlay_escape_and_outside_press_allow_propagation_headless() {
    // 1. Escape WITH allow_propagation(): child closes AND leaves Escape unconsumed so parent closes too.
    {
        clear_active_overlay_stack();
        let parent_closed = Rc::new(Cell::new(0));
        let child_closed = Rc::new(Cell::new(0));
        let parent_h = Rc::new(RefCell::new(None));
        let child_h = Rc::new(RefCell::new(None));
        let mut dom = mount_with_props(
            LayerPair,
            LayerPairProps {
                allow_propagation: true,
                parent_closed: Rc::clone(&parent_closed),
                child_closed: Rc::clone(&child_closed),
                parent_handle: Rc::clone(&parent_h),
                child_handle: Rc::clone(&child_h),
            },
        );
        let esc_evt: KeyboardEvent =
            dioxus::core::Event::new(Rc::new(KeyboardData::new(SyntheticEscapeKey)), true);
        let child = child_h.borrow().expect("child handle");
        let parent = parent_h.borrow().expect("parent handle");

        assert!(child.handle_keydown(&esc_evt));
        assert!(
            !is_overlay_escape_consumed(),
            "child calling allow_propagation() must not mark Escape consumed"
        );
        flush_vdom(&mut dom);
        assert!(parent.handle_keydown(&esc_evt));
        flush_vdom(&mut dom);
        assert_eq!(child_closed.get(), 1);
        assert_eq!(parent_closed.get(), 1);
        drop(dom);
        clear_active_overlay_stack();
    }

    // 3. Outside-press allow_propagation(): child marks propagating -> parent becomes topmost on same tick.
    {
        clear_active_overlay_stack();
        let parent_closed = Rc::new(Cell::new(0));
        let child_closed = Rc::new(Cell::new(0));
        let parent_h = Rc::new(RefCell::new(None));
        let child_h = Rc::new(RefCell::new(None));
        let dom = mount_with_props(
            LayerPair,
            LayerPairProps {
                allow_propagation: true,
                parent_closed,
                child_closed,
                parent_handle: Rc::clone(&parent_h),
                child_handle: Rc::clone(&child_h),
            },
        );
        let parent = parent_h.borrow().expect("parent handle");
        let child = child_h.borrow().expect("child handle");

        assert!(child.is_topmost_for_outside_press());
        assert!(!parent.is_topmost_for_outside_press());
        assert!(!is_topmost_overlay_layer_for_outside_press(
            "s25-parent-layer"
        ));

        mark_outside_press_propagating("s25-child-layer");
        assert!(parent.is_topmost_for_outside_press());
        assert!(is_topmost_overlay_layer_for_outside_press(
            "s25-parent-layer"
        ));

        clear_outside_press_propagating();
        assert!(!parent.is_topmost_for_outside_press());
        drop(dom);
        clear_active_overlay_stack();
    }
}

// ============================================================================
// 2. Agent Runtime, <AgentBoundary>, 33-Primitive Coverage & WebMCP
// ============================================================================



#[cfg(feature = "native")]
mod native_tests {
    use std::cell::Cell;
    use std::rc::Rc;

    use dioxus::prelude::keyboard_types::{Code, Key, NamedKey};
    use dioxus::prelude::*;
    use monoxus::kernel::ChangeEvent;
    use monoxus_dom_overlays::tooltip::{TooltipPopup, TooltipPositioner, TooltipPortal, TooltipProvider, TooltipRoot};
    use monoxus_dom_overlays_core::dialog::{DialogPopup, DialogPortal, DialogRoot};
    use monoxus_dom_overlays_core::popover::{PopoverPopup, PopoverPositioner, PopoverPortal, PopoverRoot};

    use crate::common::native_fixture::{NATIVE_TEST_LOCK, mount_native_scenario_with_props, send_key_and_pump};
    use crate::common::vdom::clear_active_overlay_stack;

    #[test]
    fn native_nested_escape_popover_inside_dialog_respects_allow_propagation() {
        let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());

        #[component]
        fn PopoverInDialog(
            allow_propagation: bool,
            dialog_open_out: Rc<Cell<bool>>,
            popover_open_out: Rc<Cell<bool>>,
        ) -> Element {
            let mut dialog_open = use_signal(|| true);
            let mut popover_open = use_signal(|| true);
            dialog_open_out.set(dialog_open());
            popover_open_out.set(popover_open());

            rsx! {
                DialogRoot {
                    id: "esc-parent-dialog",
                    open: Some(dialog_open()),
                    on_open_change: move |next| dialog_open.set(next),
                    DialogPortal {
                        DialogPopup {
                            PopoverRoot {
                                id: "esc-child-popover",
                                open: Some(popover_open()),
                                on_open_change: move |next| popover_open.set(next),
                                on_open_change_details: move |ev: ChangeEvent<bool>| {
                                    if allow_propagation {
                                        ev.allow_propagation();
                                    }
                                },
                                PopoverPortal {
                                    PopoverPositioner { PopoverPopup { "Child Popover" } }
                                }
                            }
                        }
                    }
                }
            }
        }

        // Case 1: Without allow_propagation() -> Escape closes Popover, parent Dialog stays open.
        clear_active_overlay_stack();
        let d_open = Rc::new(Cell::new(true));
        let p_open = Rc::new(Cell::new(true));
        let mut harness = mount_native_scenario_with_props(
            PopoverInDialog,
            PopoverInDialogProps {
                allow_propagation: false,
                dialog_open_out: Rc::clone(&d_open),
                popover_open_out: Rc::clone(&p_open),
            },
        );
        send_key_and_pump(&mut harness, Key::Named(NamedKey::Escape), Code::Escape);
        assert!(!p_open.get(), "child Popover must close on Escape");
        assert!(
            d_open.get(),
            "parent Dialog must stay open when child does not call allow_propagation()"
        );
        drop(harness);

        // Case 2: With allow_propagation() -> Escape closes Popover AND parent Dialog.
        clear_active_overlay_stack();
        let d_open2 = Rc::new(Cell::new(true));
        let p_open2 = Rc::new(Cell::new(true));
        let mut harness2 = mount_native_scenario_with_props(
            PopoverInDialog,
            PopoverInDialogProps {
                allow_propagation: true,
                dialog_open_out: Rc::clone(&d_open2),
                popover_open_out: Rc::clone(&p_open2),
            },
        );
        send_key_and_pump(&mut harness2, Key::Named(NamedKey::Escape), Code::Escape);
        assert!(!p_open2.get(), "child Popover must close on Escape");
        assert!(
            !d_open2.get(),
            "parent Dialog must also close when child calls allow_propagation()"
        );
        drop(harness2);
        clear_active_overlay_stack();
    }

    #[test]
    fn native_nested_escape_tooltip_inside_dialog_respects_allow_propagation() {
        let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());

        #[component]
        fn TooltipInDialog(
            allow_propagation: bool,
            dialog_open_out: Rc<Cell<bool>>,
            tooltip_open_out: Rc<Cell<bool>>,
        ) -> Element {
            let mut dialog_open = use_signal(|| true);
            let mut tooltip_open = use_signal(|| true);
            dialog_open_out.set(dialog_open());
            tooltip_open_out.set(tooltip_open());

            rsx! {
                TooltipProvider {
                    DialogRoot {
                        id: "esc-tt-parent-dialog",
                        open: Some(dialog_open()),
                        on_open_change: move |next| dialog_open.set(next),
                        DialogPortal {
                            DialogPopup {
                                TooltipRoot {
                                    id: "esc-child-tooltip",
                                    open: Some(tooltip_open()),
                                    on_open_change: move |next| tooltip_open.set(next),
                                    on_open_change_details: move |ev: ChangeEvent<bool>| {
                                        if allow_propagation {
                                            ev.allow_propagation();
                                        }
                                    },
                                    TooltipPortal {
                                        TooltipPositioner { TooltipPopup { "Child Tooltip" } }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }

        clear_active_overlay_stack();
        let d_open = Rc::new(Cell::new(true));
        let t_open = Rc::new(Cell::new(true));
        let mut harness = mount_native_scenario_with_props(
            TooltipInDialog,
            TooltipInDialogProps {
                allow_propagation: false,
                dialog_open_out: Rc::clone(&d_open),
                tooltip_open_out: Rc::clone(&t_open),
            },
        );
        send_key_and_pump(&mut harness, Key::Named(NamedKey::Escape), Code::Escape);
        assert!(!t_open.get(), "child Tooltip must close on Escape");
        assert!(
            d_open.get(),
            "parent Dialog must stay open when Tooltip does not call allow_propagation()"
        );
        drop(harness);

        clear_active_overlay_stack();
        let d_open2 = Rc::new(Cell::new(true));
        let t_open2 = Rc::new(Cell::new(true));
        let mut harness2 = mount_native_scenario_with_props(
            TooltipInDialog,
            TooltipInDialogProps {
                allow_propagation: true,
                dialog_open_out: Rc::clone(&d_open2),
                tooltip_open_out: Rc::clone(&t_open2),
            },
        );
        send_key_and_pump(&mut harness2, Key::Named(NamedKey::Escape), Code::Escape);
        assert!(!t_open2.get(), "child Tooltip must close on Escape");
        assert!(
            !d_open2.get(),
            "parent Dialog must close when Tooltip calls allow_propagation()"
        );
        drop(harness2);
        clear_active_overlay_stack();
    }

}
