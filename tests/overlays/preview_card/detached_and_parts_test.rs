#![allow(unused_imports)]

use std::{cell::RefCell, rc::Rc};

use dioxus::prelude::*;
use monoxus::foundation::overlay::{OverlayBranchContext, PlacementAlign, PlacementSide};
use monoxus::foundation::state::DataState;
use monoxus_dom_overlays::preview_card::{PreviewCard, PreviewCardArrow, PreviewCardPopup, PreviewCardPositioner, PreviewCardOutsideBehavior, PreviewCardPortal, PreviewCardRoot, PreviewCardRootContext, PreviewCardTrigger};

#[derive(Clone, Default)]
struct Wave4bAttrCapture {
    trigger: Vec<(String, String)>,
    backdrop: Vec<(String, String)>,
    positioner: Vec<(String, String)>,
    popup: Vec<(String, String)>,
    viewport: Vec<(String, String)>,
    arrow: Vec<(String, String)>,
}

fn collect_text_attrs(attrs: &[Attribute]) -> Vec<(String, String)> {
    attrs
        .iter()
        .filter_map(|a| match &a.value {
            dioxus::core::AttributeValue::Text(s) => Some((a.name.to_string(), s.clone())),
            dioxus::core::AttributeValue::Bool(b) => Some((a.name.to_string(), b.to_string())),
            _ => None,
        })
        .collect()
}

#[derive(Clone, Props)]
struct PreviewCardWave4bCanonicalProps {
    capture: Rc<RefCell<Wave4bAttrCapture>>,
}

impl PartialEq for PreviewCardWave4bCanonicalProps {
    fn eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.capture, &other.capture)
    }
}

#[component]
fn PreviewCardWave4bCanonicalSample(props: PreviewCardWave4bCanonicalProps) -> Element {
    let c_trig = props.capture.clone();
    let c_back = props.capture.clone();
    let c_pos = props.capture.clone();
    let c_pop = props.capture.clone();
    let c_vp = props.capture.clone();
    let c_arr = props.capture.clone();
    rsx! {
        monoxus::PreviewCard {
            id: "w4b-canonical",
            default_open: true,
            monoxus::PreviewCard::Trigger {
                id: "w4b-trigger",
                href: "https://example.com/preview",
                child: Callback::new(move |attrs: Vec<Attribute>| {
                    c_trig.borrow_mut().trigger = collect_text_attrs(&attrs);
                    rsx! { a { ..attrs, "Hover me" } }
                }),
                "Hover me"
            }
            monoxus::PreviewCard::Portal {
                disabled: true,
                monoxus::PreviewCard::Backdrop {
                    id: "w4b-backdrop",
                    child: Callback::new(move |attrs: Vec<Attribute>| {
                        c_back.borrow_mut().backdrop = collect_text_attrs(&attrs);
                        rsx! { div { ..attrs } }
                    }),
                }
                monoxus::PreviewCard::Positioner {
                    id: "w4b-positioner",
                    child: Callback::new(move |attrs: Vec<Attribute>| {
                        c_pos.borrow_mut().positioner = collect_text_attrs(&attrs);
                        let c_pop_in = c_pop.clone();
                        let c_arr_in = c_arr.clone();
                        let c_vp_in = c_vp.clone();
                        rsx! {
                            div {
                                ..attrs,
                                monoxus::PreviewCard::Popup {
                                    id: "w4b-popup",
                                    child: Callback::new(move |p_attrs: Vec<Attribute>| {
                                        c_pop_in.borrow_mut().popup = collect_text_attrs(&p_attrs);
                                        let c_arr_leaf = c_arr_in.clone();
                                        let c_vp_leaf = c_vp_in.clone();
                                        rsx! {
                                            div {
                                                ..p_attrs,
                                                monoxus::PreviewCard::Arrow {
                                                    id: "w4b-arrow",
                                                    child: Callback::new(move |a_attrs: Vec<Attribute>| {
                                                        c_arr_leaf.borrow_mut().arrow = collect_text_attrs(&a_attrs);
                                                        rsx! { div { ..a_attrs } }
                                                    }),
                                                }
                                                monoxus::PreviewCard::Viewport {
                                                    id: "w4b-viewport",
                                                    child: Callback::new(move |v_attrs: Vec<Attribute>| {
                                                        c_vp_leaf.borrow_mut().viewport = collect_text_attrs(&v_attrs);
                                                        rsx! { div { ..v_attrs, "Canonical body" } }
                                                    }),
                                                    "Canonical body"
                                                }
                                            }
                                        }
                                    }),
                                    "Canonical body"
                                }
                            }
                        }
                    }),
                    "Fallback"
                }
            }
        }
    }
}

#[test]
fn test_preview_card_wave4b_canonical_parts_and_data_attrs() {
    let capture = Rc::new(RefCell::new(Wave4bAttrCapture::default()));
    let mut dom = VirtualDom::new_with_props(
        PreviewCardWave4bCanonicalSample,
        PreviewCardWave4bCanonicalProps {
            capture: capture.clone(),
        },
    );
    dom.rebuild_in_place();

    let cap = capture.borrow();
    let has = |list: &[(String, String)], k: &str, v: &str| {
        list.iter().any(|(ak, av)| ak == k && av == v)
    };
    let has_key = |list: &[(String, String)], k: &str| list.iter().any(|(ak, _)| ak == k);

    assert!(has(&cap.trigger, "id", "w4b-trigger"));
    assert!(has(&cap.trigger, "data-open", ""));
    assert!(has(&cap.trigger, "data-popup-open", ""));
    assert!(has(&cap.trigger, "data-state", "open"));
    assert!(has(&cap.trigger, "data-monoxus-preview-card-trigger", ""));

    assert!(has(&cap.backdrop, "id", "w4b-backdrop"));
    assert!(has(&cap.backdrop, "role", "presentation"));
    assert!(has(&cap.backdrop, "data-open", ""));
    assert!(has(&cap.backdrop, "data-monoxus-preview-card-backdrop", ""));
    assert!(
        cap.backdrop
            .iter()
            .any(|(k, v)| k == "style" && v.contains("pointer-events: none;"))
    );

    assert!(has(&cap.positioner, "id", "w4b-positioner"));
    assert!(has(&cap.positioner, "role", "presentation"));
    assert!(has(&cap.positioner, "data-open", ""));
    assert!(has(&cap.positioner, "data-side", "bottom"));
    assert!(has(&cap.positioner, "data-align", "center"));
    assert!(has(
        &cap.positioner,
        "data-monoxus-preview-card-positioner",
        ""
    ));

    assert!(has(&cap.popup, "id", "w4b-popup"));
    assert!(has(&cap.popup, "tabindex", "-1"));
    assert!(!has_key(&cap.popup, "role"), "Popup must be role-less");
    assert!(has(&cap.popup, "data-open", ""));
    assert!(has(&cap.popup, "data-side", "bottom"));
    assert!(has(&cap.popup, "data-align", "center"));
    assert!(has(&cap.popup, "data-monoxus-preview-card-popup", ""));

    assert!(has(&cap.viewport, "id", "w4b-viewport"));
    assert!(has(&cap.viewport, "data-open", ""));
    assert!(has(&cap.viewport, "data-monoxus-preview-card-viewport", ""));

    assert!(has(&cap.arrow, "id", "w4b-arrow"));
    assert!(has(&cap.arrow, "aria-hidden", "true"));
    assert!(has(&cap.arrow, "data-open", ""));
    assert!(has(&cap.arrow, "data-side", "bottom"));
    assert!(has(&cap.arrow, "data-align", "center"));
    assert!(has(&cap.arrow, "data-monoxus-preview-card-arrow", ""));
}

#[derive(Clone, Props)]
struct PreviewCardKeepMountedProbeProps {
    runtime_out: Rc<RefCell<Option<monoxus_dom_overlays::preview_card::PreviewCardRuntime>>>,
    popup_attrs_out: Rc<RefCell<Vec<(String, String)>>>,
}

impl PartialEq for PreviewCardKeepMountedProbeProps {
    fn eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.runtime_out, &other.runtime_out)
            && Rc::ptr_eq(&self.popup_attrs_out, &other.popup_attrs_out)
    }
}

#[component]
fn PreviewCardKeepMountedCapture(props: PreviewCardKeepMountedProbeProps) -> Element {
    let ctx = use_context::<PreviewCardRootContext>();
    *props.runtime_out.borrow_mut() = Some(ctx.runtime.read().clone());
    rsx! {}
}

#[component]
fn PreviewCardKeepMountedSample(props: PreviewCardKeepMountedProbeProps) -> Element {
    let p_out = props.popup_attrs_out.clone();
    rsx! {
        monoxus::PreviewCard {
            id: "w4b-keep-mounted",
            default_open: true,
            monoxus::PreviewCard::Trigger {
                id: "w4b-km-trigger",
                "Trigger"
            }
            monoxus::PreviewCard::Portal {
                disabled: true,
                keep_mounted: true,
                monoxus::PreviewCard::Positioner {
                    id: "w4b-km-positioner",
                    monoxus::PreviewCard::Popup {
                        id: "w4b-km-popup",
                        child: Callback::new(move |attrs: Vec<Attribute>| {
                            *p_out.borrow_mut() = collect_text_attrs(&attrs);
                            rsx! { div { ..attrs, "Kept mounted popup" } }
                        }),
                        "Kept mounted popup"
                    }
                }
            }
            PreviewCardKeepMountedCapture {
                runtime_out: props.runtime_out.clone(),
                popup_attrs_out: props.popup_attrs_out.clone(),
            }
        }
    }
}

#[test]
fn test_preview_card_wave4b_portal_keep_mounted_and_close_reset() {
    let runtime_out = Rc::new(RefCell::new(None));
    let popup_attrs_out = Rc::new(RefCell::new(Vec::new()));
    let mut dom = VirtualDom::new_with_props(
        PreviewCardKeepMountedSample,
        PreviewCardKeepMountedProbeProps {
            runtime_out: runtime_out.clone(),
            popup_attrs_out: popup_attrs_out.clone(),
        },
    );
    dom.rebuild_in_place();

    let rt = runtime_out
        .borrow()
        .clone()
        .expect("runtime captured from keep_mounted sample");
    assert!(rt.is_open());

    rt.force_close();
    dom.render_immediate(&mut dioxus::core::NoOpMutations);

    let closed_attrs = popup_attrs_out.borrow().clone();
    assert!(
        closed_attrs
            .iter()
            .any(|(k, v)| k == "id" && v == "w4b-km-popup")
            && closed_attrs
                .iter()
                .any(|(k, v)| k == "data-closed" && v.is_empty()),
        "Portal keep_mounted=true must keep Popup mounted with data-closed when closed: {closed_attrs:?}"
    );
    let rt_after = runtime_out
        .borrow()
        .clone()
        .expect("runtime still captured");
    assert!(!rt_after.is_open());
    assert!(
        rt_after.placement().is_none(),
        "Cached floating placement must reset on close even under keep_mounted=true"
    );
    assert!(
        rt_after.popup_size().is_none(),
        "Cached popup_size must reset on close even under keep_mounted=true"
    );
}

#[derive(Clone, Props)]
struct PreviewCardDetachedBridgeSampleProps {
    explicit_trigger_id: Option<String>,
    default_trigger_id: Option<String>,
    runtime_out: Rc<RefCell<Option<monoxus_dom_overlays::preview_card::PreviewCardRuntime>>>,
    payload_out: Rc<RefCell<Option<String>>>,
    handle_out: Rc<RefCell<Option<monoxus::PreviewCard::AnyHandle>>>,
}

impl PartialEq for PreviewCardDetachedBridgeSampleProps {
    fn eq(&self, other: &Self) -> bool {
        self.explicit_trigger_id == other.explicit_trigger_id
            && self.default_trigger_id == other.default_trigger_id
            && Rc::ptr_eq(&self.runtime_out, &other.runtime_out)
            && Rc::ptr_eq(&self.payload_out, &other.payload_out)
            && Rc::ptr_eq(&self.handle_out, &other.handle_out)
    }
}

#[derive(Clone, Props)]
struct PreviewCardPayloadCaptureProps {
    runtime_out: Rc<RefCell<Option<monoxus_dom_overlays::preview_card::PreviewCardRuntime>>>,
    payload_out: Rc<RefCell<Option<String>>>,
    handle_out: Rc<RefCell<Option<monoxus::PreviewCard::AnyHandle>>>,
}

impl PartialEq for PreviewCardPayloadCaptureProps {
    fn eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.runtime_out, &other.runtime_out)
            && Rc::ptr_eq(&self.payload_out, &other.payload_out)
            && Rc::ptr_eq(&self.handle_out, &other.handle_out)
    }
}

#[component]
fn PreviewCardPayloadCapture(props: PreviewCardPayloadCaptureProps) -> Element {
    let ctx = use_context::<PreviewCardRootContext>();
    *props.runtime_out.borrow_mut() = Some(ctx.runtime.read().clone());
    *props.handle_out.borrow_mut() = ctx.handle.read().clone();
    let payload = monoxus::PreviewCard::use_payload::<String>();
    *props.payload_out.borrow_mut() = payload;
    rsx! {}
}

#[component]
fn PreviewCardDetachedBridgeSample(props: PreviewCardDetachedBridgeSampleProps) -> Element {
    let handle = monoxus::PreviewCard::use_handle::<String>();
    rsx! {
        div {
            monoxus::PreviewCard::Trigger {
                id: "det-trig-a",
                handle: handle.clone(),
                payload: monoxus::foundation::overlay::OverlayPayload::new("alpha".to_string()),
                delay: Some(250),
                close_delay: Some(120),
                "Alpha"
            }
            monoxus::PreviewCard::Trigger {
                id: "det-trig-b",
                handle: handle.clone(),
                payload: monoxus::foundation::overlay::OverlayPayload::new("beta".to_string()),
                "Beta"
            }
            monoxus::PreviewCard {
                id: "w4b-det-root",
                handle: handle.clone(),
                open_delay: 700,
                close_delay: 300,
                trigger_id: props.explicit_trigger_id.clone(),
                default_trigger_id: props.default_trigger_id.clone(),
                monoxus::PreviewCard::Portal {
                    disabled: true,
                    monoxus::PreviewCard::Positioner {
                        id: "w4b-det-pos",
                        monoxus::PreviewCard::Popup {
                            id: "w4b-det-popup",
                            "Detached body"
                        }
                    }
                }
                PreviewCardPayloadCapture {
                    runtime_out: props.runtime_out.clone(),
                    payload_out: props.payload_out.clone(),
                    handle_out: props.handle_out.clone(),
                }
            }
        }
    }
}

#[test]
fn test_preview_card_wave4b_trigger_id_precedence_and_use_payload() {
    let runtime_out = Rc::new(RefCell::new(None));
    let payload_out = Rc::new(RefCell::new(None));
    let handle_out = Rc::new(RefCell::new(None));
    let mut dom = VirtualDom::new_with_props(
        PreviewCardDetachedBridgeSample,
        PreviewCardDetachedBridgeSampleProps {
            explicit_trigger_id: Some("det-trig-b".to_string()),
            default_trigger_id: Some("det-trig-a".to_string()),
            runtime_out: runtime_out.clone(),
            payload_out: payload_out.clone(),
            handle_out: handle_out.clone(),
        },
    );
    dom.rebuild_in_place();

    let rt = runtime_out.borrow().clone().expect("runtime captured");
    assert_eq!(
        rt.effective_trigger_id(),
        "det-trig-b",
        "Explicit trigger_id must take precedence over default_trigger_id and handle active trigger"
    );
    assert_eq!(
        payload_out.borrow().as_deref(),
        Some("beta"),
        "PreviewCard::use_payload must read the active trigger payload"
    );
}

#[test]
fn test_preview_card_wave4b_default_trigger_id_applies_on_init() {
    let runtime_out = Rc::new(RefCell::new(None));
    let payload_out = Rc::new(RefCell::new(None));
    let handle_out = Rc::new(RefCell::new(None));
    let mut dom = VirtualDom::new_with_props(
        PreviewCardDetachedBridgeSample,
        PreviewCardDetachedBridgeSampleProps {
            explicit_trigger_id: None,
            default_trigger_id: Some("det-trig-a".to_string()),
            runtime_out: runtime_out.clone(),
            payload_out: payload_out.clone(),
            handle_out: handle_out.clone(),
        },
    );
    dom.rebuild_in_place();

    let rt = runtime_out.borrow().clone().expect("runtime captured");
    assert_eq!(rt.effective_trigger_id(), "det-trig-a");
    assert_eq!(payload_out.borrow().as_deref(), Some("alpha"));
}

#[test]
fn test_preview_card_wave4b_detached_handle_delay_and_grace_bridge() {
    let runtime_out = Rc::new(RefCell::new(None));
    let payload_out = Rc::new(RefCell::new(None));
    let handle_out = Rc::new(RefCell::new(None));
    let mut dom = VirtualDom::new_with_props(
        PreviewCardDetachedBridgeSample,
        PreviewCardDetachedBridgeSampleProps {
            explicit_trigger_id: None,
            default_trigger_id: Some("det-trig-a".to_string()),
            runtime_out: runtime_out.clone(),
            payload_out: payload_out.clone(),
            handle_out: handle_out.clone(),
        },
    );
    dom.rebuild_in_place();

    let rt = runtime_out.borrow().clone().expect("runtime captured");
    let any_handle = handle_out
        .borrow()
        .clone()
        .expect("PreviewCardRootContext::handle must be populated");
    assert!(!rt.is_open());

    // Scheduling open with non-zero delay keeps card closed synchronously (delay not bypassed).
    dom.in_runtime(|| {
        rt.schedule_open(false);
    });
    assert!(
        !rt.is_live_open(),
        "Detached preview card with open_delay=700 must not open synchronously on scheduled open"
    );

    // Immediate open (e.g. delay=0) opens the card.
    dom.in_runtime(|| {
        rt.schedule_open(true);
    });
    dom.render_immediate(&mut dioxus::core::NoOpMutations);
    let rt_open = runtime_out.borrow().clone().expect("runtime captured");
    assert!(rt_open.is_open());

    // Focus-triggered switch on detached trigger updates active trigger and payload through root runtime.
    dom.in_runtime(|| {
        rt_open.handle_trigger_focus(
            Some("det-trig-b"),
            Some(&any_handle),
            false,
            Some(0),
            Some(0),
        );
    });
    dom.render_immediate(&mut dioxus::core::NoOpMutations);
    let rt_focused = runtime_out.borrow().clone().expect("runtime captured");
    assert_eq!(rt_focused.effective_trigger_id(), "det-trig-b");
    assert_eq!(payload_out.borrow().as_deref(), Some("beta"));

    // Escape dismiss closes the card.
    assert!(dom.in_runtime(|| rt_focused.dismiss_escape()));
    dom.render_immediate(&mut dioxus::core::NoOpMutations);
    let rt_closed = runtime_out.borrow().clone().expect("runtime captured");
    assert!(!rt_closed.is_open());
}

#[test]
fn controlled_multi_trigger_preview_card_switches_on_hover_and_focus_without_snapping_back() {
    use monoxus::PreviewCard as PreviewCardNs;
    use monoxus::foundation::overlay::{AnyPreviewCardHandle, use_preview_card_handle};
    use monoxus_dom_overlays::preview_card::{PreviewCardRootContext, PreviewCardRuntime};

    #[derive(Clone)]
    struct RuntimeSink(Rc<RefCell<Option<PreviewCardRuntime>>>);
    impl PartialEq for RuntimeSink {
        fn eq(&self, other: &Self) -> bool {
            Rc::ptr_eq(&self.0, &other.0)
        }
    }

    #[derive(Clone)]
    struct HandleSink(Rc<RefCell<Option<AnyPreviewCardHandle>>>);
    impl PartialEq for HandleSink {
        fn eq(&self, other: &Self) -> bool {
            Rc::ptr_eq(&self.0, &other.0)
        }
    }

    #[component]
    fn ControlledPreviewCardSwitchSample(
        runtime_out: RuntimeSink,
        handle_out: HandleSink,
        active_tid_out: Rc<RefCell<Option<String>>>,
        open_true_count_out: Rc<RefCell<usize>>,
    ) -> Element {
        let handle = use_preview_card_handle::<&'static str>();
        let mut open = use_signal(|| false);
        let mut trigger_id = use_signal(|| Option::<String>::None);
        let h_cb = handle.clone();
        let active_tid_cb = active_tid_out.clone();
        let count_cb = open_true_count_out.clone();
        let rt_sink = runtime_out.clone();
        let h_sink = handle_out.clone();

        *active_tid_out.borrow_mut() = trigger_id();

        #[component]
        fn CaptureProbe(rt_sink: RuntimeSink, h_sink: HandleSink) -> Element {
            let ctx = use_context::<PreviewCardRootContext>();
            *rt_sink.0.borrow_mut() = Some(ctx.runtime.read().clone());
            *h_sink.0.borrow_mut() = ctx.handle.read().clone();
            rsx! {}
        }

        rsx! {
            PreviewCardNs::Trigger {
                id: "w75-pc-trig-1",
                handle: handle.clone(),
                payload: handle.trigger_payload("Typography"),
                "Typography"
            }
            PreviewCardNs::Trigger {
                id: "w75-pc-trig-2",
                handle: handle.clone(),
                payload: handle.trigger_payload("Design"),
                "Design"
            }
            PreviewCardNs::Trigger {
                id: "w75-pc-trig-3",
                handle: handle.clone(),
                payload: handle.trigger_payload("Art"),
                "Art"
            }
            PreviewCardNs {
                handle: handle.clone(),
                open: Some(open()),
                trigger_id: trigger_id(),
                open_delay: 0,
                close_delay: 0,
                ignore_non_keyboard_focus: false,
                on_open_change: move |next| {
                    open.set(next);
                    if next {
                        let next_tid = h_cb.active_trigger_id();
                        *count_cb.borrow_mut() += 1;
                        *active_tid_cb.borrow_mut() = next_tid.clone();
                        trigger_id.set(next_tid);
                    }
                },
                CaptureProbe { rt_sink, h_sink }
                PreviewCardNs::Portal {
                    PreviewCardNs::Positioner {
                        PreviewCardNs::Popup {
                            "Card body"
                        }
                    }
                }
            }
        }
    }

    let runtime_out = Rc::new(RefCell::new(None));
    let handle_out = Rc::new(RefCell::new(None));
    let active_tid_out = Rc::new(RefCell::new(None));
    let open_true_count_out = Rc::new(RefCell::new(0usize));

    let mut dom = VirtualDom::new_with_props(
        ControlledPreviewCardSwitchSample,
        ControlledPreviewCardSwitchSampleProps {
            runtime_out: RuntimeSink(runtime_out.clone()),
            handle_out: HandleSink(handle_out.clone()),
            active_tid_out: active_tid_out.clone(),
            open_true_count_out: open_true_count_out.clone(),
        },
    );
    dom.rebuild_in_place();

    let rt = runtime_out.borrow().clone().expect("runtime captured");
    let any_handle = handle_out.borrow().clone().expect("handle captured");

    // 1. Open on Trigger 1 via focus (delay=0).
    dom.in_runtime(|| {
        rt.handle_trigger_focus(
            Some("w75-pc-trig-1"),
            Some(&any_handle),
            false,
            Some(0),
            Some(0),
        );
    });
    dom.render_immediate(&mut dioxus::core::NoOpMutations);
    let rt1 = runtime_out.borrow().clone().expect("runtime after open");
    assert!(rt1.is_open());
    assert_eq!(active_tid_out.borrow().as_deref(), Some("w75-pc-trig-1"));
    assert_eq!(any_handle.active_trigger_id().as_deref(), Some("w75-pc-trig-1"));
    assert_eq!(*open_true_count_out.borrow(), 1);

    // 2. Switch to Trigger 2 while already open via focus -> must fire on_open_change(true) and NOT snap back to Trigger 1.
    dom.in_runtime(|| {
        rt1.handle_trigger_focus(
            Some("w75-pc-trig-2"),
            Some(&any_handle),
            false,
            Some(0),
            Some(0),
        );
    });
    dom.render_immediate(&mut dioxus::core::NoOpMutations);
    let rt2 = runtime_out.borrow().clone().expect("runtime after focus switch");
    assert!(rt2.is_open());
    assert_eq!(active_tid_out.borrow().as_deref(), Some("w75-pc-trig-2"));
    assert_eq!(any_handle.active_trigger_id().as_deref(), Some("w75-pc-trig-2"));
    assert_eq!(rt2.effective_trigger_id(), "w75-pc-trig-2");
    assert_eq!(*open_true_count_out.borrow(), 2);

    // 3. Switch to Trigger 3 while already open via handle.activate_trigger(..., true) -> must also fire on_open_change(true) and stay on Trigger 3.
    dom.in_runtime(|| {
        any_handle.activate_trigger("w75-pc-trig-3", true);
    });
    dom.render_immediate(&mut dioxus::core::NoOpMutations);
    let rt3 = runtime_out.borrow().clone().expect("runtime after handle switch");
    assert!(rt3.is_open());
    assert_eq!(active_tid_out.borrow().as_deref(), Some("w75-pc-trig-3"));
    assert_eq!(any_handle.active_trigger_id().as_deref(), Some("w75-pc-trig-3"));
    assert_eq!(rt3.effective_trigger_id(), "w75-pc-trig-3");
    assert_eq!(*open_true_count_out.borrow(), 3);
}
