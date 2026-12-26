use std::{cell::RefCell, rc::Rc};

use dioxus::prelude::*;
use monoxus_dom_overlays_core::{alert_dialog, dialog};

use crate::common::vdom::{clear_active_overlay_stack, flush_vdom, mount_with_props};

#[allow(dead_code)]
fn poll_once<F: std::future::Future>(fut: F) {
    let waker = std::task::Waker::noop();
    let mut cx = std::task::Context::from_waker(waker);
    let mut fut = std::pin::pin!(fut);
    let _ = std::pin::Pin::as_mut(&mut fut).poll(&mut cx);
}

#[allow(dead_code)]
fn pump_vdom(dom: &mut VirtualDom) {
    for _ in 0..4 {
        poll_once(dom.wait_for_work());
        flush_vdom(dom);
    }
}

#[allow(dead_code)]
fn extract_attr(attrs: &[Attribute], name: &str) -> Option<String> {
    attrs.iter().find_map(|attr| {
        if attr.name != name {
            return None;
        }
        match &attr.value {
            dioxus::core::AttributeValue::Text(s) => Some(s.clone()),
            dioxus::core::AttributeValue::Int(i) => Some(i.to_string()),
            dioxus::core::AttributeValue::Float(f) => Some(f.to_string()),
            dioxus::core::AttributeValue::Bool(b) => Some(b.to_string()),
            _ => None,
        }
    })
}

#[allow(dead_code)]
fn has_attr(attrs: &[Attribute], name: &str) -> bool {
    attrs.iter().any(|attr| attr.name == name)
}

#[derive(Clone)]
struct PtrSlot<T>(Rc<RefCell<T>>);

impl<T> PartialEq for PtrSlot<T> {
    fn eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.0, &other.0)
    }
}

impl<T> PtrSlot<T> {
    fn new(value: T) -> Self {
        Self(Rc::new(RefCell::new(value)))
    }
}

#[component]
fn NestedOverlaySuppressionApp(rendered_overlays: PtrSlot<Vec<&'static str>>) -> Element {
    let r_outer = rendered_overlays.clone();
    let r_child_default = rendered_overlays.clone();
    let r_child_forced = rendered_overlays.clone();
    let r_alert_default = rendered_overlays.clone();
    let r_alert_forced = rendered_overlays;

    rsx! {
        dialog::DialogRoot {
            id: "outer-dlg",
            default_open: true,
            dialog::DialogBackdrop {
                id: "outer-overlay",
                child: Callback::new(move |attrs: Vec<Attribute>| {
                    r_outer.0.borrow_mut().push("outer");
                    rsx! { div { ..attrs } }
                }),
            }
            dialog::DialogPopup {
                id: "outer-content",
                dialog::DialogRoot {
                    id: "nested-dlg-default",
                    default_open: true,
                    dialog::DialogBackdrop {
                        id: "nested-dlg-default-overlay",
                        child: Callback::new(move |attrs: Vec<Attribute>| {
                            r_child_default.0.borrow_mut().push("nested-dialog-default");
                            rsx! { div { ..attrs } }
                        }),
                    }
                    dialog::DialogPopup { id: "nested-dlg-default-content", "Child" }
                }
                dialog::DialogRoot {
                    id: "nested-dlg-forced",
                    default_open: true,
                    dialog::DialogBackdrop {
                        id: "nested-dlg-forced-overlay",
                        force_render: true,
                        child: Callback::new(move |attrs: Vec<Attribute>| {
                            r_child_forced.0.borrow_mut().push("nested-dialog-forced");
                            rsx! { div { ..attrs } }
                        }),
                    }
                    dialog::DialogPopup { id: "nested-dlg-forced-content", "Child Forced" }
                }
                alert_dialog::AlertDialogRoot {
                    id: "nested-alert-default",
                    default_open: true,
                    alert_dialog::DialogBackdrop {
                        id: "nested-alert-default-overlay",
                        child: Callback::new(move |attrs: Vec<Attribute>| {
                            r_alert_default.0.borrow_mut().push("nested-alert-default");
                            rsx! { div { ..attrs } }
                        }),
                    }
                    alert_dialog::DialogPopup { id: "nested-alert-default-content", "Alert" }
                }
                alert_dialog::AlertDialogRoot {
                    id: "nested-alert-forced",
                    default_open: true,
                    alert_dialog::DialogBackdrop {
                        id: "nested-alert-forced-overlay",
                        force_render: true,
                        child: Callback::new(move |attrs: Vec<Attribute>| {
                            r_alert_forced.0.borrow_mut().push("nested-alert-forced");
                            rsx! { div { ..attrs } }
                        }),
                    }
                    alert_dialog::DialogPopup { id: "nested-alert-forced-content", "Alert Forced" }
                }
            }
        }
    }
}

#[test]
fn item6_nested_dialog_and_alert_dialog_overlay_suppression_and_force_render() {
    clear_active_overlay_stack();
    let rendered = PtrSlot::new(Vec::new());
    let mut dom = mount_with_props(
        NestedOverlaySuppressionApp,
        NestedOverlaySuppressionAppProps {
            rendered_overlays: rendered.clone(),
        },
    );
    pump_vdom(&mut dom);

    let list = rendered.0.borrow();
    assert!(list.contains(&"outer"), "root DialogBackdrop must render");
    assert!(
        !list.contains(&"nested-dialog-default"),
        "nested DialogBackdrop with default force_render=false must be suppressed"
    );
    assert!(
        list.contains(&"nested-dialog-forced"),
        "nested DialogBackdrop with force_render=true must render"
    );
    assert!(
        !list.contains(&"nested-alert-default"),
        "nested AlertDialog DialogBackdrop with default force_render=false must be suppressed"
    );
    assert!(
        list.contains(&"nested-alert-forced"),
        "nested AlertDialog DialogBackdrop with force_render=true must render"
    );
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct DialogContentAttrsSnap {
    style: Option<String>,
    has_nested: bool,
    has_nested_open: bool,
}

#[component]
fn DeepNestingC(snap_c: PtrSlot<DialogContentAttrsSnap>) -> Element {
    rsx! {
        dialog::DialogRoot {
            id: "deep-c",
            default_open: true,
            dialog::DialogPopup {
                id: "deep-c-content",
                child: Callback::new(move |c_attrs: Vec<Attribute>| {
                    *snap_c.0.borrow_mut() = DialogContentAttrsSnap {
                        style: extract_attr(&c_attrs, "style"),
                        has_nested: has_attr(&c_attrs, "data-nested"),
                        has_nested_open: has_attr(&c_attrs, "data-nested-dialog-open"),
                    };
                    rsx! { div { ..c_attrs, "C" } }
                }),
            }
        }
    }
}

#[component]
fn DeepNestingB(
    snap_b: PtrSlot<DialogContentAttrsSnap>,
    snap_c: PtrSlot<DialogContentAttrsSnap>,
) -> Element {
    rsx! {
        dialog::DialogRoot {
            id: "deep-b",
            default_open: true,
            dialog::DialogPopup {
                id: "deep-b-content",
                child: Callback::new(move |b_attrs: Vec<Attribute>| {
                    *snap_b.0.borrow_mut() = DialogContentAttrsSnap {
                        style: extract_attr(&b_attrs, "style"),
                        has_nested: has_attr(&b_attrs, "data-nested"),
                        has_nested_open: has_attr(&b_attrs, "data-nested-dialog-open"),
                    };
                    let snap_c = snap_c.clone();
                    rsx! {
                        div { ..b_attrs,
                            DeepNestingC { snap_c }
                        }
                    }
                }),
            }
        }
    }
}

#[component]
fn DeepNestingApp(
    snap_a: PtrSlot<DialogContentAttrsSnap>,
    snap_b: PtrSlot<DialogContentAttrsSnap>,
    snap_c: PtrSlot<DialogContentAttrsSnap>,
) -> Element {
    rsx! {
        dialog::DialogRoot {
            id: "deep-a",
            default_open: true,
            dialog::DialogPopup {
                id: "deep-a-content",
                child: Callback::new(move |attrs: Vec<Attribute>| {
                    *snap_a.0.borrow_mut() = DialogContentAttrsSnap {
                        style: extract_attr(&attrs, "style"),
                        has_nested: has_attr(&attrs, "data-nested"),
                        has_nested_open: has_attr(&attrs, "data-nested-dialog-open"),
                    };
                    let snap_b = snap_b.clone();
                    let snap_c = snap_c.clone();
                    rsx! {
                        div { ..attrs,
                            DeepNestingB { snap_b, snap_c }
                        }
                    }
                }),
            }
        }
    }
}

#[derive(Clone, Default)]
struct SiblingDialogsControl {
    b_open: Option<Signal<bool>>,
    c_open: Option<Signal<bool>>,
    mount_b: Option<Signal<bool>>,
    mount_c: Option<Signal<bool>>,
}

#[component]
fn SiblingChildren(ctl: PtrSlot<SiblingDialogsControl>) -> Element {
    let b_open = use_signal(|| true);
    let c_open = use_signal(|| true);
    let mount_b = use_signal(|| true);
    let mount_c = use_signal(|| true);
    {
        let mut c = ctl.0.borrow_mut();
        c.b_open = Some(b_open);
        c.c_open = Some(c_open);
        c.mount_b = Some(mount_b);
        c.mount_c = Some(mount_c);
    }

    rsx! {
        div { id: "sib-b-slot",
            if mount_b() {
                dialog::DialogRoot {
                    id: "sib-b",
                    open: Some(b_open()),
                    dialog::DialogPopup { id: "sib-b-content", "Sibling B" }
                }
            }
        }
        div { id: "sib-c-slot",
            if mount_c() {
                dialog::DialogRoot {
                    id: "sib-c",
                    open: Some(c_open()),
                    dialog::DialogPopup { id: "sib-c-content", "Sibling C" }
                }
            }
        }
    }
}

#[component]
fn SimultaneousSiblingsApp(
    snap_a: PtrSlot<DialogContentAttrsSnap>,
    ctl: PtrSlot<SiblingDialogsControl>,
) -> Element {
    rsx! {
        dialog::DialogRoot {
            id: "sib-a",
            default_open: true,
            dialog::DialogPopup {
                id: "sib-a-content",
                child: Callback::new(move |attrs: Vec<Attribute>| {
                    *snap_a.0.borrow_mut() = DialogContentAttrsSnap {
                        style: extract_attr(&attrs, "style"),
                        has_nested: has_attr(&attrs, "data-nested"),
                        has_nested_open: has_attr(&attrs, "data-nested-dialog-open"),
                    };
                    let ctl = ctl.clone();
                    rsx! {
                        div { ..attrs,
                            SiblingChildren { ctl }
                        }
                    }
                }),
            }
        }
    }
}

#[test]
fn item6_deep_nesting_and_simultaneous_siblings_nested_counters_and_unmount() {
    clear_active_overlay_stack();

    // 1. Deep nesting: A -> B -> C
    let snap_a = PtrSlot::new(DialogContentAttrsSnap::default());
    let snap_b = PtrSlot::new(DialogContentAttrsSnap::default());
    let snap_c = PtrSlot::new(DialogContentAttrsSnap::default());

    let mut deep_dom = mount_with_props(
        DeepNestingApp,
        DeepNestingAppProps {
            snap_a: snap_a.clone(),
            snap_b: snap_b.clone(),
            snap_c: snap_c.clone(),
        },
    );
    pump_vdom(&mut deep_dom);

    {
        let a = snap_a.0.borrow();
        let b = snap_b.0.borrow();
        let c = snap_c.0.borrow();
        assert!(
            a.style
                .as_deref()
                .is_some_and(|s| s.contains("--nested-dialogs: 2;")),
            "A must emit --nested-dialogs: 2, got {:?}",
            a.style
        );
        assert!(!a.has_nested, "A is root and must not have data-nested");
        assert!(a.has_nested_open, "A must have data-nested-dialog-open");

        assert!(
            b.style
                .as_deref()
                .is_some_and(|s| s.contains("--nested-dialogs: 1;")),
            "B must emit --nested-dialogs: 1, got {:?}",
            b.style
        );
        assert!(b.has_nested, "B must have data-nested");
        assert!(b.has_nested_open, "B must have data-nested-dialog-open");

        assert!(
            c.style
                .as_deref()
                .is_some_and(|s| s.contains("--nested-dialogs: 0;")),
            "C must emit --nested-dialogs: 0, got {:?}",
            c.style
        );
        assert!(c.has_nested, "C must have data-nested");
        assert!(
            !c.has_nested_open,
            "C must not have data-nested-dialog-open"
        );
    }
    drop(deep_dom);

    // 2. Simultaneous siblings: A -> {B, C}, close B, unmount closed B, unmount open C.
    clear_active_overlay_stack();
    let sib_a = PtrSlot::new(DialogContentAttrsSnap::default());
    let ctl = PtrSlot::new(SiblingDialogsControl::default());

    let mut sib_dom = mount_with_props(
        SimultaneousSiblingsApp,
        SimultaneousSiblingsAppProps {
            snap_a: sib_a.clone(),
            ctl: ctl.clone(),
        },
    );
    pump_vdom(&mut sib_dom);

    assert!(
        sib_a
            .0
            .borrow()
            .style
            .as_deref()
            .is_some_and(|s| s.contains("--nested-dialogs: 2;")),
        "A with two open siblings must emit --nested-dialogs: 2, got {:?}",
        sib_a.0.borrow().style
    );
    assert!(sib_a.0.borrow().has_nested_open);

    let mut b_open = ctl.0.borrow().b_open.expect("b_open");
    let mut mount_b = ctl.0.borrow().mount_b.expect("mount_b");
    let mut mount_c = ctl.0.borrow().mount_c.expect("mount_c");

    // Closing B decrements count from 2 -> 1.
    sib_dom.in_scope(ScopeId::ROOT, || {
        b_open.set(false);
    });
    pump_vdom(&mut sib_dom);
    assert!(
        sib_a
            .0
            .borrow()
            .style
            .as_deref()
            .is_some_and(|s| s.contains("--nested-dialogs: 1;")),
        "closing B must decrement A to --nested-dialogs: 1, got {:?}",
        sib_a.0.borrow().style
    );
    assert!(sib_a.0.borrow().has_nested_open);

    // Unmounting ALREADY-CLOSED B must NOT decrement again (stays 1).
    sib_dom.in_scope(ScopeId::ROOT, || {
        mount_b.set(false);
    });
    pump_vdom(&mut sib_dom);
    assert!(
        sib_a
            .0
            .borrow()
            .style
            .as_deref()
            .is_some_and(|s| s.contains("--nested-dialogs: 1;")),
        "unmounting a closed child must not double-decrement, got {:?}",
        sib_a.0.borrow().style
    );
    assert!(sib_a.0.borrow().has_nested_open);

    // Unmounting STILL-OPEN C decrements count from 1 -> 0 and clears data-nested-dialog-open.
    sib_dom.in_scope(ScopeId::ROOT, || {
        mount_c.set(false);
    });
    pump_vdom(&mut sib_dom);
    assert!(
        sib_a
            .0
            .borrow()
            .style
            .as_deref()
            .is_some_and(|s| s.contains("--nested-dialogs: 0;")),
        "unmounting open C must decrement A to --nested-dialogs: 0, got {:?}",
        sib_a.0.borrow().style
    );
    assert!(!sib_a.0.borrow().has_nested_open);
}

#[cfg(feature = "native")]
mod native_tests {
    use dioxus::prelude::*;
    use monoxus_dom_overlays_core::dialog;

    use crate::common::native_fixture::*;
    use crate::common::vdom::clear_active_overlay_stack;

    #[component]
    fn NativeNestedDialogOverlayGuardApp() -> Element {
        rsx! {
            div {
                style: "width: 600px; height: 600px; position: relative;",
                dialog::DialogRoot {
                    id: "native-outer-dlg",
                    default_open: true,
                    dialog::DialogBackdrop {
                        id: "native-outer-overlay",
                        style: "position: fixed; left: 0px; top: 0px; width: 600px; height: 600px;",
                    }
                    dialog::DialogPopup {
                        id: "native-outer-content",
                        style: "position: fixed; left: 220px; top: 220px; width: 200px; height: 200px;",
                        "Outer Content"
                        dialog::DialogRoot {
                            id: "native-inner-dlg",
                            default_open: true,
                            dialog::DialogBackdrop {
                                id: "native-inner-overlay",
                                style: "position: fixed; left: 0px; top: 0px; width: 600px; height: 600px;",
                            }
                            dialog::DialogPopup {
                                id: "native-inner-content",
                                style: "position: fixed; left: 260px; top: 260px; width: 120px; height: 120px;",
                                "Inner Content"
                            }
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn native_nested_dialog_root_overlay_click_does_not_close_parent() {
        let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        clear_active_overlay_stack();

        let mut harness = mount_native_scenario(NativeNestedDialogOverlayGuardApp);

        assert!(harness.query("#native-outer-overlay").is_some());
        assert!(harness.query("#native-outer-content").is_some());
        assert!(
            harness.query("#native-inner-overlay").is_none(),
            "nested child DialogBackdrop must be suppressed by default"
        );
        assert!(harness.query("#native-inner-content").is_some());

        // Real click on the visible root DialogBackdrop at (12, 12) while nested child is open.
        click_at_and_pump(&mut harness, 12.0, 12.0);
        advance_frame_and_pump(&mut harness, 0.35);

        assert!(
            harness.query("#native-outer-content").is_some(),
            "clicking root DialogBackdrop while a nested child dialog is open must NOT close parent"
        );
    }

}
