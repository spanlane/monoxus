use std::{cell::RefCell, rc::Rc};

use dioxus::prelude::*;
use monoxus::*;
use monoxus_dom_overlays::{preview_card, tooltip};
use monoxus_dom_overlays_core::{dialog, popover};

use crate::common::vdom::{clear_active_overlay_stack, flush_vdom, mount_vdom, mount_with_props};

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

#[derive(Clone, Debug, PartialEq, Eq)]
struct ItemPayload {
    id: u32,
    label: &'static str,
}

#[component]
fn NonGenericExistingCallsitesApp() -> Element {
    rsx! {
        div {
            dialog::DialogRoot {
                dialog::DialogTrigger { "Open Dialog" }
                dialog::DialogPopup { "Dialog Body" }
            }
            popover::PopoverRoot {
                popover::PopoverTrigger { "Open Popover" }
                popover::PopoverPositioner { popover::PopoverPopup { "Popover Body" } }
            }
            tooltip::TooltipRoot {
                tooltip::TooltipTrigger { "Hover Tooltip" }
                tooltip::TooltipPositioner { tooltip::TooltipPopup { "Tooltip Body" } }
            }
            preview_card::PreviewCardRoot {
                preview_card::PreviewCardTrigger { "Preview Card" }
                preview_card::PreviewCardPositioner { preview_card::PreviewCardPopup { "Preview Card Body" } }
            }
        }
    }
}

#[test]
fn item4_non_generic_existing_callsites_compile_without_type_annotations() {
    clear_active_overlay_stack();
    let mut dom = mount_vdom(NonGenericExistingCallsitesApp);
    pump_vdom(&mut dom);
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct DetachedOverlaySnapshot {
    trig_a_expanded: Option<String>,
    trig_b_expanded: Option<String>,
    trig_a_state: Option<String>,
    trig_b_state: Option<String>,
    rendered_payload: Option<ItemPayload>,
}

#[component]
fn MultiDetachedTriggersApp(
    dialog_handle: foundation::overlay::DialogHandle<ItemPayload>,
    popover_handle: foundation::overlay::PopoverHandle<ItemPayload>,
    tooltip_handle: foundation::overlay::TooltipHandle<ItemPayload>,
    dialog_snap: PtrSlot<DetachedOverlaySnapshot>,
    popover_snap: PtrSlot<DetachedOverlaySnapshot>,
    tooltip_snap: PtrSlot<DetachedOverlaySnapshot>,
    dialog_close_count: PtrSlot<usize>,
    popover_close_count: PtrSlot<usize>,
    tooltip_close_count: PtrSlot<usize>,
) -> Element {
    let payload_a = ItemPayload {
        id: 1,
        label: "Alpha",
    };
    let payload_b = ItemPayload {
        id: 2,
        label: "Beta",
    };

    let dlg_snap_a = dialog_snap.clone();
    let dlg_snap_b = dialog_snap.clone();
    let dlg_snap_p = dialog_snap.clone();
    let dlg_close = dialog_close_count.clone();
    let dlg_h_content = dialog_handle.clone();

    let pop_snap_a = popover_snap.clone();
    let pop_snap_b = popover_snap.clone();
    let pop_snap_p = popover_snap.clone();
    let pop_close = popover_close_count.clone();
    let pop_h_content = popover_handle.clone();

    let tt_snap_a = tooltip_snap.clone();
    let tt_snap_b = tooltip_snap.clone();
    let tt_snap_p = tooltip_snap.clone();
    let tt_close = tooltip_close_count.clone();
    let tt_h_content = tooltip_handle.clone();

    let dlg_payload_now = dlg_h_content.payload();
    dlg_snap_p.0.borrow_mut().rendered_payload = dlg_payload_now;

    let pop_payload_now = pop_h_content.payload();
    pop_snap_p.0.borrow_mut().rendered_payload = pop_payload_now;

    let tt_payload_now = tt_h_content.payload();
    tt_snap_p.0.borrow_mut().rendered_payload = tt_payload_now;

    rsx! {
        div {
            // Detached Dialog triggers outside DialogRoot
            dialog::DialogTrigger {
                id: "dlg-trig-a",
                handle: dialog_handle.clone(),
                payload: Some(dialog_handle.trigger_payload(payload_a.clone())),
                child: Callback::new(move |attrs: Vec<Attribute>| {
                    let mut s = dlg_snap_a.0.borrow_mut();
                    s.trig_a_expanded = extract_attr(&attrs, "aria-expanded");
                    s.trig_a_state = extract_attr(&attrs, "data-state");
                    rsx! { button { ..attrs, "Dlg A" } }
                }),
            }
            dialog::DialogTrigger {
                id: "dlg-trig-b",
                handle: dialog_handle.clone(),
                payload: Some(dialog_handle.trigger_payload(payload_b.clone())),
                child: Callback::new(move |attrs: Vec<Attribute>| {
                    let mut s = dlg_snap_b.0.borrow_mut();
                    s.trig_b_expanded = extract_attr(&attrs, "aria-expanded");
                    s.trig_b_state = extract_attr(&attrs, "data-state");
                    rsx! { button { ..attrs, "Dlg B" } }
                }),
            }
            dialog::DialogRoot {
                id: "detached-dlg-root",
                handle: dialog_handle.clone(),
                on_open_change: move |open: bool| {
                    if !open {
                        *dlg_close.0.borrow_mut() += 1;
                    }
                },
                dialog::DialogPopup {
                    id: "detached-dlg-content",
                    "Dialog Content"
                }
            }

            // Detached Popover triggers outside PopoverRoot
            popover::PopoverTrigger {
                id: "pop-trig-a",
                handle: popover_handle.clone(),
                payload: Some(popover_handle.trigger_payload(payload_a.clone())),
                child: Callback::new(move |attrs: Vec<Attribute>| {
                    let mut s = pop_snap_a.0.borrow_mut();
                    s.trig_a_expanded = extract_attr(&attrs, "aria-expanded");
                    s.trig_a_state = extract_attr(&attrs, "data-state");
                    rsx! { button { ..attrs, "Pop A" } }
                }),
            }
            popover::PopoverTrigger {
                id: "pop-trig-b",
                handle: popover_handle.clone(),
                payload: Some(popover_handle.trigger_payload(payload_b.clone())),
                child: Callback::new(move |attrs: Vec<Attribute>| {
                    let mut s = pop_snap_b.0.borrow_mut();
                    s.trig_b_expanded = extract_attr(&attrs, "aria-expanded");
                    s.trig_b_state = extract_attr(&attrs, "data-state");
                    rsx! { button { ..attrs, "Pop B" } }
                }),
            }
            popover::PopoverRoot {
                id: "detached-pop-root",
                handle: popover_handle.clone(),
                on_open_change: move |open: bool| {
                    if !open {
                        *pop_close.0.borrow_mut() += 1;
                    }
                },
                popover::PopoverPositioner { popover::PopoverPopup {
                    id: "detached-pop-content",
                    "Popover Content"
                } }
            }

            // Detached Tooltip triggers outside TooltipRoot
            tooltip::TooltipTrigger {
                id: "tt-trig-a",
                handle: tooltip_handle.clone(),
                payload: Some(tooltip_handle.trigger_payload(payload_a)),
                child: Callback::new(move |attrs: Vec<Attribute>| {
                    let mut s = tt_snap_a.0.borrow_mut();
                    s.trig_a_state = extract_attr(&attrs, "data-state");
                    rsx! { button { ..attrs, "TT A" } }
                }),
            }
            tooltip::TooltipTrigger {
                id: "tt-trig-b",
                handle: tooltip_handle.clone(),
                payload: Some(tooltip_handle.trigger_payload(payload_b)),
                child: Callback::new(move |attrs: Vec<Attribute>| {
                    let mut s = tt_snap_b.0.borrow_mut();
                    s.trig_b_state = extract_attr(&attrs, "data-state");
                    rsx! { button { ..attrs, "TT B" } }
                }),
            }
            tooltip::TooltipRoot {
                id: "detached-tt-root",
                handle: tooltip_handle.clone(),
                on_open_change: move |open: bool| {
                    if !open {
                        *tt_close.0.borrow_mut() += 1;
                    }
                },
                tooltip::TooltipPositioner { tooltip::TooltipPopup {
                    id: "detached-tt-content",
                    "Tooltip Content"
                } }
            }
        }
    }
}

#[test]
fn item4_dialog_popover_tooltip_multi_detached_triggers_with_typed_payload() {
    clear_active_overlay_stack();

    let dialog_handle = foundation::overlay::DialogHandle::<ItemPayload>::new();
    let popover_handle = foundation::overlay::PopoverHandle::<ItemPayload>::new();
    let tooltip_handle = foundation::overlay::TooltipHandle::<ItemPayload>::new();

    let dialog_snap = PtrSlot::new(DetachedOverlaySnapshot::default());
    let popover_snap = PtrSlot::new(DetachedOverlaySnapshot::default());
    let tooltip_snap = PtrSlot::new(DetachedOverlaySnapshot::default());

    let dialog_close_count = PtrSlot::new(0usize);
    let popover_close_count = PtrSlot::new(0usize);
    let tooltip_close_count = PtrSlot::new(0usize);

    let mut dom = mount_with_props(
        MultiDetachedTriggersApp,
        MultiDetachedTriggersAppProps {
            dialog_handle: dialog_handle.clone(),
            popover_handle: popover_handle.clone(),
            tooltip_handle: tooltip_handle.clone(),
            dialog_snap: dialog_snap.clone(),
            popover_snap: popover_snap.clone(),
            tooltip_snap: tooltip_snap.clone(),
            dialog_close_count: dialog_close_count.clone(),
            popover_close_count: popover_close_count.clone(),
            tooltip_close_count: tooltip_close_count.clone(),
        },
    );
    pump_vdom(&mut dom);

    let payload_a = ItemPayload {
        id: 1,
        label: "Alpha",
    };
    let payload_b = ItemPayload {
        id: 2,
        label: "Beta",
    };

    // --- Dialog: Trigger A -> Trigger B switch without closing ---
    assert!(dialog_handle.as_any().activate_trigger("dlg-trig-a", true));
    pump_vdom(&mut dom);
    assert!(dialog_handle.is_open());
    assert_eq!(
        dialog_handle.active_trigger_id().as_deref(),
        Some("dlg-trig-a")
    );
    assert_eq!(dialog_handle.payload(), Some(payload_a.clone()));
    {
        let s = dialog_snap.0.borrow();
        assert_eq!(s.trig_a_expanded.as_deref(), Some("true"));
        assert_eq!(s.trig_b_expanded.as_deref(), Some("false"));
        assert_eq!(s.rendered_payload, Some(payload_a.clone()));
    }

    assert!(dialog_handle.as_any().activate_trigger("dlg-trig-b", true));
    pump_vdom(&mut dom);
    assert!(dialog_handle.is_open());
    assert_eq!(
        *dialog_close_count.0.borrow(),
        0,
        "switching detached triggers must not close dialog"
    );
    assert_eq!(
        dialog_handle.active_trigger_id().as_deref(),
        Some("dlg-trig-b")
    );
    assert_eq!(dialog_handle.payload(), Some(payload_b.clone()));
    {
        let s = dialog_snap.0.borrow();
        assert_eq!(s.trig_a_expanded.as_deref(), Some("false"));
        assert_eq!(s.trig_b_expanded.as_deref(), Some("true"));
        assert_eq!(s.rendered_payload, Some(payload_b.clone()));
    }

    // --- Popover: Trigger A -> Trigger B switch without closing ---
    assert!(popover_handle.as_any().activate_trigger("pop-trig-a", true));
    pump_vdom(&mut dom);
    assert!(popover_handle.is_open());
    assert_eq!(
        popover_handle.active_trigger_id().as_deref(),
        Some("pop-trig-a")
    );
    assert_eq!(popover_handle.payload(), Some(payload_a.clone()));
    {
        let s = popover_snap.0.borrow();
        assert_eq!(s.trig_a_expanded.as_deref(), Some("true"));
        assert_eq!(s.trig_b_expanded.as_deref(), Some("false"));
        assert_eq!(s.rendered_payload, Some(payload_a.clone()));
    }

    assert!(popover_handle.as_any().activate_trigger("pop-trig-b", true));
    pump_vdom(&mut dom);
    assert!(popover_handle.is_open());
    assert_eq!(
        *popover_close_count.0.borrow(),
        0,
        "switching detached triggers must not close popover"
    );
    assert_eq!(
        popover_handle.active_trigger_id().as_deref(),
        Some("pop-trig-b")
    );
    assert_eq!(popover_handle.payload(), Some(payload_b.clone()));
    {
        let s = popover_snap.0.borrow();
        assert_eq!(s.trig_a_expanded.as_deref(), Some("false"));
        assert_eq!(s.trig_b_expanded.as_deref(), Some("true"));
        assert_eq!(s.rendered_payload, Some(payload_b.clone()));
    }

    // --- Tooltip: Trigger A -> Trigger B switch without closing ---
    assert!(tooltip_handle.as_any().activate_trigger("tt-trig-a", true));
    pump_vdom(&mut dom);
    assert!(tooltip_handle.is_open());
    assert_eq!(
        tooltip_handle.active_trigger_id().as_deref(),
        Some("tt-trig-a")
    );
    assert_eq!(tooltip_handle.payload(), Some(payload_a.clone()));
    {
        let s = tooltip_snap.0.borrow();
        assert_eq!(s.trig_a_state.as_deref(), Some("open"));
        assert_eq!(s.trig_b_state.as_deref(), Some("closed"));
        assert_eq!(s.rendered_payload, Some(payload_a));
    }

    assert!(tooltip_handle.as_any().activate_trigger("tt-trig-b", true));
    pump_vdom(&mut dom);
    assert!(tooltip_handle.is_open());
    assert_eq!(
        *tooltip_close_count.0.borrow(),
        0,
        "switching detached triggers must not close tooltip"
    );
    assert_eq!(
        tooltip_handle.active_trigger_id().as_deref(),
        Some("tt-trig-b")
    );
    assert_eq!(tooltip_handle.payload(), Some(payload_b.clone()));
    {
        let s = tooltip_snap.0.borrow();
        assert_eq!(s.trig_a_state.as_deref(), Some("closed"));
        assert_eq!(s.trig_b_state.as_deref(), Some("open"));
        assert_eq!(s.rendered_payload, Some(payload_b));
    }

    // Programmatic open_with_payload opens without associating any trigger.
    let payload_c = ItemPayload {
        id: 3,
        label: "Gamma",
    };
    assert!(dialog_handle.close());
    pump_vdom(&mut dom);
    assert!(!dialog_handle.is_open());

    assert!(dialog_handle.open_with_payload(payload_c.clone()));
    pump_vdom(&mut dom);
    assert!(dialog_handle.is_open());
    assert!(dialog_handle.opened_without_trigger());
    assert_eq!(dialog_handle.active_trigger_id(), None);
    assert_eq!(dialog_handle.payload(), Some(payload_c.clone()));
    {
        let s = dialog_snap.0.borrow();
        assert_eq!(s.trig_a_expanded.as_deref(), Some("false"));
        assert_eq!(s.trig_b_expanded.as_deref(), Some("false"));
        assert_eq!(s.rendered_payload, Some(payload_c));
    }
}

#[derive(Clone, Default)]
struct RouteTransitionControl {
    show_a: Option<Signal<bool>>,
    show_b: Option<Signal<bool>>,
    a_open: bool,
    b_open: bool,
}

#[component]
fn RouteTransitionApp(
    handle: foundation::overlay::DialogHandle<ItemPayload>,
    ctl: PtrSlot<RouteTransitionControl>,
) -> Element {
    let show_a = use_signal(|| true);
    let show_b = use_signal(|| false);
    {
        let mut c = ctl.0.borrow_mut();
        c.show_a = Some(show_a);
        c.show_b = Some(show_b);
    }

    let ctl_a = ctl.clone();
    let ctl_b = ctl.clone();

    rsx! {
        div {
            div { id: "route-a-slot",
                if show_a() {
                    dialog::DialogRoot {
                        id: "route-a-root",
                        handle: handle.clone(),
                        on_open_change: move |open: bool| {
                            ctl_a.0.borrow_mut().a_open = open;
                        },
                        dialog::DialogPopup { "Route A" }
                    }
                }
            }
            div { id: "route-b-slot",
                if show_b() {
                    dialog::DialogRoot {
                        id: "route-b-root",
                        handle: handle.clone(),
                        on_open_change: move |open: bool| {
                            ctl_b.0.borrow_mut().b_open = open;
                        },
                        dialog::DialogPopup { "Route B" }
                    }
                }
            }
        }
    }
}

#[test]
fn item4_lifo_attach_stack_survives_overlapping_route_transition_mount_unmount() {
    clear_active_overlay_stack();

    let diag_guard = foundation::diagnostics::capture_diagnostics();
    let handle = foundation::overlay::DialogHandle::<ItemPayload>::new();
    let ctl = PtrSlot::new(RouteTransitionControl::default());

    let mut dom = mount_with_props(
        RouteTransitionApp,
        RouteTransitionAppProps {
            handle: handle.clone(),
            ctl: ctl.clone(),
        },
    );
    pump_vdom(&mut dom);

    assert!(handle.is_attached());
    assert!(diag_guard.diagnostics().is_empty());

    // Mount Route B BEFORE dropping Route A (overlapping route transition).
    let mut show_b = ctl.0.borrow().show_b.expect("show_b signal");
    let mut show_a = ctl.0.borrow().show_a.expect("show_a signal");
    dom.in_scope(ScopeId::ROOT, || {
        show_b.set(true);
    });
    pump_vdom(&mut dom);

    let diags = diag_guard.take();
    assert!(
        diags
            .iter()
            .any(|d| d.kind == foundation::diagnostics::DiagnosticKind::HandleOverlap),
        "expected HandleOverlap diagnostic during overlapping root mount, got {diags:?}"
    );

    // Opening targets Route B (LIFO top), leaving Route A closed.
    let payload = ItemPayload {
        id: 42,
        label: "RouteB",
    };
    assert!(handle.open_with_payload(payload.clone()));
    pump_vdom(&mut dom);
    assert!(handle.is_open());
    assert!(handle.opened_without_trigger());
    assert_eq!(handle.payload(), Some(payload));
    assert!(!ctl.0.borrow().a_open);
    assert!(ctl.0.borrow().b_open);

    // Dropping old Route A must NOT detach Route B.
    dom.in_scope(ScopeId::ROOT, || {
        show_a.set(false);
    });
    pump_vdom(&mut dom);
    assert!(handle.is_attached());
    assert!(handle.is_open());

    assert!(handle.close());
    pump_vdom(&mut dom);
    assert!(!handle.is_open());
    assert!(!ctl.0.borrow().b_open);

    // Dropping Route B empties the LIFO attach stack.
    dom.in_scope(ScopeId::ROOT, || {
        show_b.set(false);
    });
    pump_vdom(&mut dom);
    assert!(!handle.is_attached());
}
