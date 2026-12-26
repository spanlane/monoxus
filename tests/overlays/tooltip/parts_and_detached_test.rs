#![allow(unused_imports)]

use std::{cell::RefCell, rc::Rc};

use dioxus::prelude::*;
use monoxus_dom_overlays::tooltip::{TooltipArrow, TooltipPopup, TooltipPositioner, TooltipPortal, TooltipProvider, TooltipProviderContext, TooltipRoot, TooltipRootContext, TooltipTrigger};

#[derive(Clone, Props)]
struct TooltipPositionMethodProbeProps {
    position_method: Option<monoxus::foundation::overlay::FloatingPositionMethod>,
    captured_style: Rc<RefCell<String>>,
}

impl PartialEq for TooltipPositionMethodProbeProps {
    fn eq(&self, other: &Self) -> bool {
        self.position_method == other.position_method
            && Rc::ptr_eq(&self.captured_style, &other.captured_style)
    }
}

#[component]
fn TooltipPositionMethodProbe(props: TooltipPositionMethodProbeProps) -> Element {
    let cap = props.captured_style.clone();
    rsx! {
        TooltipProvider {
            TooltipRoot {
                default_open: true,
                TooltipTrigger { "Trigger" }
                TooltipPositioner {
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
                                TooltipPopup { "Tip" }
                            }
                        }
                    }),
                }
            }
        }
    }
}

#[test]
fn test_tooltip_content_position_method_prop_and_frame0_style() {
    use monoxus::foundation::overlay::FloatingPositionMethod;

    for (label, prop_val) in [
        ("default (None)", None),
        ("Some(Absolute)", Some(FloatingPositionMethod::Absolute)),
        ("Some(Fixed)", Some(FloatingPositionMethod::Fixed)),
    ] {
        let captured_style = Rc::new(RefCell::new(String::new()));
        let mut dom = VirtualDom::new_with_props(
            TooltipPositionMethodProbe,
            TooltipPositionMethodProbeProps {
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
            "{label}: Blitz Native must coerce Tooltip::Content to position: fixed, got: {style}"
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

fn collect_tooltip_text_attrs(attrs: &[Attribute]) -> Vec<(String, String)> {
    attrs
        .iter()
        .filter_map(|attr| match &attr.value {
            dioxus::core::AttributeValue::Text(s) => Some((attr.name.to_string(), s.clone())),
            dioxus::core::AttributeValue::Bool(b) => Some((attr.name.to_string(), b.to_string())),
            _ => None,
        })
        .collect()
}

#[derive(Clone, Default)]
struct TooltipWave4cAttrsCapture {
    trigger: Vec<(String, String)>,
    positioner: Vec<(String, String)>,
    popup: Vec<(String, String)>,
    viewport: Vec<(String, String)>,
    arrow: Vec<(String, String)>,
}

#[derive(Clone, Props)]
struct TooltipWave4cCanonicalProps {
    root_disabled: bool,
    trigger_disabled: bool,
    track_cursor_axis: monoxus::Tooltip::TrackCursorAxis,
    capture: Rc<RefCell<TooltipWave4cAttrsCapture>>,
}

impl PartialEq for TooltipWave4cCanonicalProps {
    fn eq(&self, other: &Self) -> bool {
        self.root_disabled == other.root_disabled
            && self.trigger_disabled == other.trigger_disabled
            && self.track_cursor_axis == other.track_cursor_axis
            && Rc::ptr_eq(&self.capture, &other.capture)
    }
}

#[component]
fn TooltipWave4cCanonicalSample(props: TooltipWave4cCanonicalProps) -> Element {
    let cap_t = props.capture.clone();
    let cap_pos = props.capture.clone();
    let cap_pop = props.capture.clone();
    let cap_vp = props.capture.clone();
    let cap_arr = props.capture.clone();

    rsx! {
        monoxus::Tooltip::Provider {
            delay: Some(0),
            close_delay: Some(0),
            timeout: Some(300),
            monoxus::Tooltip {
                id: "w4c-canonical",
                default_open: true,
                disabled: props.root_disabled,
                track_cursor_axis: props.track_cursor_axis,
                monoxus::Tooltip::Trigger {
                    id: "w4c-trigger",
                    disabled: props.trigger_disabled,
                    child: Callback::new(move |attrs: Vec<Attribute>| {
                        cap_t.borrow_mut().trigger = collect_tooltip_text_attrs(&attrs);
                        rsx! { button { ..attrs, "Trigger" } }
                    }),
                    "Trigger"
                }
                monoxus::Tooltip::Portal {
                    disabled: true,
                    force_mount: true,
                    monoxus::Tooltip::Positioner {
                        id: "w4c-positioner",
                        force_mount: true,
                        child: Callback::new(move |attrs: Vec<Attribute>| {
                            cap_pos.borrow_mut().positioner = collect_tooltip_text_attrs(&attrs);
                            let cap_pop = cap_pop.clone();
                            let cap_arr = cap_arr.clone();
                            let cap_vp = cap_vp.clone();
                            rsx! {
                                div {
                                    ..attrs,
                                    monoxus::Tooltip::Popup {
                                        id: "w4c-popup",
                                        force_mount: true,
                                        child: Callback::new(move |p_attrs: Vec<Attribute>| {
                                            cap_pop.borrow_mut().popup = collect_tooltip_text_attrs(&p_attrs);
                                            let cap_arr = cap_arr.clone();
                                            let cap_vp = cap_vp.clone();
                                            rsx! {
                                                div {
                                                    ..p_attrs,
                                                    monoxus::Tooltip::Arrow {
                                                        id: "w4c-arrow",
                                                        child: Callback::new(move |a_attrs: Vec<Attribute>| {
                                                            cap_arr.borrow_mut().arrow = collect_tooltip_text_attrs(&a_attrs);
                                                            rsx! { div { ..a_attrs } }
                                                        }),
                                                    }
                                                    monoxus::Tooltip::Viewport {
                                                        id: "w4c-viewport",
                                                        child: Callback::new(move |v_attrs: Vec<Attribute>| {
                                                            cap_vp.borrow_mut().viewport = collect_tooltip_text_attrs(&v_attrs);
                                                            rsx! { div { ..v_attrs, "Body" } }
                                                        }),
                                                        "Body"
                                                    }
                                                }
                                            }
                                        }),
                                        "Body"
                                    }
                                }
                            }
                        }),
                        "Body"
                    }
                }
            }
        }
    }
}

#[test]
fn test_tooltip_wave4c_canonical_parts_and_disabled_split() {
    let has = |attrs: &[(String, String)], k: &str, v: &str| {
        attrs.iter().any(|(ak, av)| ak == k && av == v)
    };
    let has_key = |attrs: &[(String, String)], k: &str| attrs.iter().any(|(ak, _)| ak == k);

    // 1. Open canonical parts
    let cap_open = Rc::new(RefCell::new(TooltipWave4cAttrsCapture::default()));
    let mut dom = VirtualDom::new_with_props(
        TooltipWave4cCanonicalSample,
        TooltipWave4cCanonicalProps {
            root_disabled: false,
            trigger_disabled: false,
            track_cursor_axis: monoxus::Tooltip::TrackCursorAxis::None,
            capture: cap_open.clone(),
        },
    );
    dom.rebuild_in_place();

    let cap = cap_open.borrow();
    assert!(has(&cap.trigger, "data-monoxus-tooltip-trigger", ""));
    assert!(has(&cap.trigger, "data-open", ""));
    assert!(has(&cap.trigger, "data-popup-open", ""));
    assert!(!has_key(&cap.trigger, "disabled"));
    assert!(!has_key(&cap.trigger, "data-disabled"));
    assert!(!has_key(&cap.trigger, "data-trigger-disabled"));

    assert!(has(&cap.positioner, "data-monoxus-tooltip-positioner", ""));
    assert!(has(&cap.positioner, "data-open", ""));
    assert!(has(&cap.positioner, "data-side", "top"));
    assert!(has(&cap.positioner, "data-align", "center"));
    assert!(!has_key(&cap.positioner, "inert"));

    assert!(has(&cap.popup, "role", "tooltip"));
    assert!(has(&cap.popup, "data-monoxus-tooltip-popup", ""));
    assert!(has(&cap.popup, "data-open", ""));
    assert!(has(&cap.popup, "data-side", "top"));
    assert!(has(&cap.popup, "data-align", "center"));

    assert!(has(&cap.viewport, "data-monoxus-tooltip-viewport", ""));
    assert!(has(&cap.viewport, "data-open", ""));

    assert!(has(&cap.arrow, "aria-hidden", "true"));
    assert!(has(&cap.arrow, "data-monoxus-tooltip-arrow", ""));
    assert!(has(&cap.arrow, "data-open", ""));
    assert!(has(&cap.arrow, "data-side", "top"));

    // 2. Root disabled emits `data-trigger-disabled=""` ONLY (never HTML `disabled` or `data-disabled`)
    let cap_root_dis = Rc::new(RefCell::new(TooltipWave4cAttrsCapture::default()));
    let mut dom_rd = VirtualDom::new_with_props(
        TooltipWave4cCanonicalSample,
        TooltipWave4cCanonicalProps {
            root_disabled: true,
            trigger_disabled: false,
            track_cursor_axis: monoxus::Tooltip::TrackCursorAxis::None,
            capture: cap_root_dis.clone(),
        },
    );
    dom_rd.rebuild_in_place();
    let rd = cap_root_dis.borrow();
    assert!(!has_key(&rd.trigger, "disabled"));
    assert!(!has_key(&rd.trigger, "data-disabled"));
    assert!(has(&rd.trigger, "data-trigger-disabled", ""));
    assert!(has(&rd.trigger, "data-closed", ""));

    // 3. Trigger disabled emits HTML `disabled`, `data-disabled=""`, AND `data-trigger-disabled=""`
    let cap_trig_dis = Rc::new(RefCell::new(TooltipWave4cAttrsCapture::default()));
    let mut dom_td = VirtualDom::new_with_props(
        TooltipWave4cCanonicalSample,
        TooltipWave4cCanonicalProps {
            root_disabled: false,
            trigger_disabled: true,
            track_cursor_axis: monoxus::Tooltip::TrackCursorAxis::None,
            capture: cap_trig_dis.clone(),
        },
    );
    dom_td.rebuild_in_place();
    let td = cap_trig_dis.borrow();
    assert!(has(&td.trigger, "disabled", "true"));
    assert!(has(&td.trigger, "data-disabled", ""));
    assert!(has(&td.trigger, "data-trigger-disabled", ""));

    // 4. track_cursor_axis == Both sets `inert` on Positioner
    let cap_cursor = Rc::new(RefCell::new(TooltipWave4cAttrsCapture::default()));
    let mut dom_cur = VirtualDom::new_with_props(
        TooltipWave4cCanonicalSample,
        TooltipWave4cCanonicalProps {
            root_disabled: false,
            trigger_disabled: false,
            track_cursor_axis: monoxus::Tooltip::TrackCursorAxis::Both,
            capture: cap_cursor.clone(),
        },
    );
    dom_cur.rebuild_in_place();
    let cur = cap_cursor.borrow();
    assert!(has(&cur.positioner, "inert", "true"));
}

#[derive(Clone, Props)]
struct TooltipDetachedControlledProps {
    runtime_out: Rc<RefCell<Option<monoxus_dom_overlays::tooltip::TooltipRuntime>>>,
    handle_out: Rc<RefCell<Option<monoxus::Tooltip::AnyHandle>>>,
    payload_out: Rc<RefCell<Option<String>>>,
    trigger_a_attrs: Rc<RefCell<Vec<(String, String)>>>,
    trigger_b_attrs: Rc<RefCell<Vec<(String, String)>>>,
    open_change_log: Rc<RefCell<Vec<bool>>>,
}

impl PartialEq for TooltipDetachedControlledProps {
    fn eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.runtime_out, &other.runtime_out)
            && Rc::ptr_eq(&self.handle_out, &other.handle_out)
            && Rc::ptr_eq(&self.payload_out, &other.payload_out)
            && Rc::ptr_eq(&self.trigger_a_attrs, &other.trigger_a_attrs)
            && Rc::ptr_eq(&self.trigger_b_attrs, &other.trigger_b_attrs)
            && Rc::ptr_eq(&self.open_change_log, &other.open_change_log)
    }
}

#[derive(Clone, Props)]
struct TooltipDetachedCaptureProps {
    runtime_out: Rc<RefCell<Option<monoxus_dom_overlays::tooltip::TooltipRuntime>>>,
    handle_out: Rc<RefCell<Option<monoxus::Tooltip::AnyHandle>>>,
    payload_out: Rc<RefCell<Option<String>>>,
}

impl PartialEq for TooltipDetachedCaptureProps {
    fn eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.runtime_out, &other.runtime_out)
            && Rc::ptr_eq(&self.handle_out, &other.handle_out)
            && Rc::ptr_eq(&self.payload_out, &other.payload_out)
    }
}

#[component]
fn TooltipDetachedCapture(props: TooltipDetachedCaptureProps) -> Element {
    let ctx = use_context::<TooltipRootContext>();
    *props.runtime_out.borrow_mut() = Some(ctx.runtime.read().clone());
    *props.handle_out.borrow_mut() = ctx.handle.read().clone();
    *props.payload_out.borrow_mut() = monoxus::Tooltip::use_payload::<String>();
    rsx! {}
}

#[component]
fn TooltipDetachedControlledSample(props: TooltipDetachedControlledProps) -> Element {
    let handle = monoxus::Tooltip::use_handle::<String>();
    let mut open = use_signal(|| true);
    let log = props.open_change_log.clone();
    let ta = props.trigger_a_attrs.clone();
    let tb = props.trigger_b_attrs.clone();

    rsx! {
        div {
            monoxus::Tooltip::Trigger {
                id: "det-tip-a",
                handle: handle.clone(),
                payload: monoxus::foundation::overlay::OverlayPayload::new("Bold".to_string()),
                delay: Some(0),
                child: Callback::new(move |attrs: Vec<Attribute>| {
                    *ta.borrow_mut() = collect_tooltip_text_attrs(&attrs);
                    rsx! { button { ..attrs, "B" } }
                }),
                "B"
            }
            monoxus::Tooltip::Trigger {
                id: "det-tip-b",
                handle: handle.clone(),
                payload: monoxus::foundation::overlay::OverlayPayload::new("Italic".to_string()),
                delay: Some(0),
                child: Callback::new(move |attrs: Vec<Attribute>| {
                    *tb.borrow_mut() = collect_tooltip_text_attrs(&attrs);
                    rsx! { button { ..attrs, "I" } }
                }),
                "I"
            }
            monoxus::Tooltip {
                id: "det-tip-root",
                handle: handle.clone(),
                open: Some(open()),
                default_trigger_id: "det-tip-a",
                on_open_change: move |next| {
                    log.borrow_mut().push(next);
                    open.set(next);
                },
                monoxus::Tooltip::Portal {
                    disabled: true,
                    monoxus::Tooltip::Positioner {
                        id: "det-tip-pos",
                        monoxus::Tooltip::Popup {
                            id: "det-tip-popup",
                            monoxus::Tooltip::Viewport {
                                id: "det-tip-vp",
                                "{monoxus::Tooltip::use_payload::<String>().unwrap_or_default()}"
                            }
                        }
                    }
                }
                TooltipDetachedCapture {
                    runtime_out: props.runtime_out.clone(),
                    handle_out: props.handle_out.clone(),
                    payload_out: props.payload_out.clone(),
                }
            }
        }
    }
}

#[test]
fn test_tooltip_wave4c_detached_aria_describedby_payload_and_controlled_trigger_switch() {
    let runtime_out = Rc::new(RefCell::new(None));
    let handle_out = Rc::new(RefCell::new(None));
    let payload_out = Rc::new(RefCell::new(None));
    let trigger_a_attrs = Rc::new(RefCell::new(Vec::new()));
    let trigger_b_attrs = Rc::new(RefCell::new(Vec::new()));
    let open_change_log = Rc::new(RefCell::new(Vec::new()));

    let mut dom = VirtualDom::new_with_props(
        TooltipDetachedControlledSample,
        TooltipDetachedControlledProps {
            runtime_out: runtime_out.clone(),
            handle_out: handle_out.clone(),
            payload_out: payload_out.clone(),
            trigger_a_attrs: trigger_a_attrs.clone(),
            trigger_b_attrs: trigger_b_attrs.clone(),
            open_change_log: open_change_log.clone(),
        },
    );
    dom.rebuild_in_place();
    dom.render_immediate(&mut dioxus::core::NoOpMutations);

    assert_eq!(payload_out.borrow().as_deref(), Some("Bold"));
    assert!(
        trigger_a_attrs
            .borrow()
            .iter()
            .any(|(k, v)| k == "aria-describedby" && v == "det-tip-popup"),
        "Active detached trigger must expose aria-describedby pointing to Popup ID, got: {:?}",
        trigger_a_attrs.borrow()
    );
    assert!(
        !trigger_b_attrs
            .borrow()
            .iter()
            .any(|(k, _)| k == "aria-describedby"),
        "Inactive detached trigger must not expose aria-describedby"
    );

    let rt = runtime_out.borrow().clone().expect("runtime captured");
    let any_handle = handle_out.borrow().clone().expect("handle captured");
    open_change_log.borrow_mut().clear();

    // Switching to a distinct trigger while already open must update active trigger,
    // payload, AND explicitly invoke `on_open_change(true)` for controlled parents.
    dom.in_runtime(|| {
        rt.handle_trigger_focus(Some("det-tip-b"), Some(&any_handle), false, Some(0), Some(0));
    });
    dom.render_immediate(&mut dioxus::core::NoOpMutations);

    assert_eq!(
        *open_change_log.borrow(),
        vec![true],
        "Controlled multi-trigger switch while open must explicitly fire on_open_change(true)"
    );
    assert_eq!(payload_out.borrow().as_deref(), Some("Italic"));
    assert!(
        trigger_b_attrs
            .borrow()
            .iter()
            .any(|(k, v)| k == "aria-describedby" && v == "det-tip-popup"),
        "Switched detached trigger must expose aria-describedby pointing to Popup ID, got: {:?}",
        trigger_b_attrs.borrow()
    );
}

#[derive(Clone, Props)]
struct TooltipDelayGroupProps {
    provider_rt: Rc<RefCell<Option<monoxus_dom_overlays::tooltip::TooltipProviderRuntime>>>,
    rt_a: Rc<RefCell<Option<monoxus_dom_overlays::tooltip::TooltipRuntime>>>,
    rt_b: Rc<RefCell<Option<monoxus_dom_overlays::tooltip::TooltipRuntime>>>,
}

impl PartialEq for TooltipDelayGroupProps {
    fn eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.provider_rt, &other.provider_rt)
            && Rc::ptr_eq(&self.rt_a, &other.rt_a)
            && Rc::ptr_eq(&self.rt_b, &other.rt_b)
    }
}

#[derive(Clone, Props)]
struct TooltipRuntimeGrabProps {
    slot: Rc<RefCell<Option<monoxus_dom_overlays::tooltip::TooltipRuntime>>>,
}

impl PartialEq for TooltipRuntimeGrabProps {
    fn eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.slot, &other.slot)
    }
}

#[component]
fn TooltipRuntimeGrab(props: TooltipRuntimeGrabProps) -> Element {
    let ctx = use_context::<TooltipRootContext>();
    *props.slot.borrow_mut() = Some(ctx.runtime.read().clone());
    rsx! {}
}

#[derive(Clone, Props)]
struct TooltipProviderGrabProps {
    slot: Rc<RefCell<Option<monoxus_dom_overlays::tooltip::TooltipProviderRuntime>>>,
}

impl PartialEq for TooltipProviderGrabProps {
    fn eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.slot, &other.slot)
    }
}

#[component]
fn TooltipProviderGrab(props: TooltipProviderGrabProps) -> Element {
    let ctx = use_context::<monoxus_dom_overlays::tooltip::TooltipProviderContext>();
    *props.slot.borrow_mut() = Some(ctx.runtime.read().clone());
    rsx! {}
}

#[component]
fn TooltipDelayGroupSample(props: TooltipDelayGroupProps) -> Element {
    rsx! {
        monoxus::Tooltip::Provider {
            delay: Some(600),
            close_delay: Some(0),
            timeout: Some(400),
            TooltipProviderGrab { slot: props.provider_rt.clone() }
            monoxus::Tooltip {
                id: "dg-a",
                monoxus::Tooltip::Trigger { id: "dg-trig-a", "A" }
                monoxus::Tooltip::Portal {
                    disabled: true,
                    monoxus::Tooltip::Positioner {
                        monoxus::Tooltip::Popup { id: "dg-pop-a", "Tip A" }
                    }
                }
                TooltipRuntimeGrab { slot: props.rt_a.clone() }
            }
            monoxus::Tooltip {
                id: "dg-b",
                monoxus::Tooltip::Trigger { id: "dg-trig-b", "B" }
                monoxus::Tooltip::Portal {
                    disabled: true,
                    monoxus::Tooltip::Positioner {
                        monoxus::Tooltip::Popup { id: "dg-pop-b", "Tip B" }
                    }
                }
                TooltipRuntimeGrab { slot: props.rt_b.clone() }
            }
        }
    }
}

#[test]
fn test_tooltip_wave4c_provider_warm_delay_group_and_sibling_handoff() {
    let provider_rt = Rc::new(RefCell::new(None));
    let rt_a = Rc::new(RefCell::new(None));
    let rt_b = Rc::new(RefCell::new(None));

    let mut dom = VirtualDom::new_with_props(
        TooltipDelayGroupSample,
        TooltipDelayGroupProps {
            provider_rt: provider_rt.clone(),
            rt_a: rt_a.clone(),
            rt_b: rt_b.clone(),
        },
    );
    dom.rebuild_in_place();

    let prov = provider_rt.borrow().clone().expect("provider runtime");
    let a = rt_a.borrow().clone().expect("runtime A");
    let b = rt_b.borrow().clone().expect("runtime B");
    let a_id = a.relationships().root_id().to_owned();
    let b_id = b.relationships().root_id().to_owned();

    // Open A immediately -> active_tooltip_id is A, group is warm (opens_instantly == true).
    dom.in_runtime(|| prov.request_open(a_id.clone(), true));
    dom.render_immediate(&mut dioxus::core::NoOpMutations);
    dom.render_immediate(&mut dioxus::core::NoOpMutations);
    assert_eq!(prov.active_tooltip_id().as_deref(), Some(a_id.as_str()));
    assert!(prov.opens_instantly());
    assert!(rt_a.borrow().as_ref().unwrap().is_open());

    // Close A while timeout=400ms > 0: active_tooltip_id MUST clear immediately (no reopen loop),
    // while the delay group stays warm (`opens_instantly() == true`).
    dom.in_runtime(|| prov.request_close(&a_id));
    dom.render_immediate(&mut dioxus::core::NoOpMutations);
    dom.render_immediate(&mut dioxus::core::NoOpMutations);
    assert_eq!(prov.active_tooltip_id(), None);
    assert!(!rt_a.borrow().as_ref().unwrap().is_open());
    assert!(
        prov.opens_instantly(),
        "Warm delay group must stay instant during timeout > 0 window after close"
    );

    // Open B during warm window (without immediate=true): opens synchronously with instant phase!
    dom.in_runtime(|| prov.request_open(b_id.clone(), false));
    dom.render_immediate(&mut dioxus::core::NoOpMutations);
    dom.render_immediate(&mut dioxus::core::NoOpMutations);
    assert_eq!(prov.active_tooltip_id().as_deref(), Some(b_id.as_str()));
    let b_after = rt_b.borrow().clone().unwrap();
    assert!(b_after.is_open());
    assert_eq!(b_after.data_instant(), Some("delay"));

    // Now open A while B is open: B is displaced with `data-instant="delay"` during close,
    // and resets cleanly once unmounted.
    dom.in_runtime(|| prov.request_open(a_id.clone(), false));
    dom.render_immediate(&mut dioxus::core::NoOpMutations);
    assert_eq!(prov.active_tooltip_id().as_deref(), Some(a_id.as_str()));
    assert_eq!(
        rt_b.borrow().as_ref().unwrap().data_instant(),
        Some("delay"),
        "Displaced sibling must receive data-instant=\"delay\" on close"
    );
    dom.render_immediate(&mut dioxus::core::NoOpMutations);
    dom.render_immediate(&mut dioxus::core::NoOpMutations);
    assert!(rt_a.borrow().as_ref().unwrap().is_open());
    assert!(!rt_b.borrow().as_ref().unwrap().is_open());
}

#[cfg(feature = "native")]
#[test]
fn native_w75_tooltip_animating_hover_switch_clears_focus_instant_and_resizes_popup() {
    use crate::common::native_fixture::*;
    use monoxus::Tooltip;
    use monoxus::foundation::overlay::use_tooltip_handle;

    #[component]
    fn AnimatingTooltipScenario() -> Element {
        let handle = use_tooltip_handle::<&'static str>();
        let payload = handle.payload().unwrap_or("short");

        rsx! {
            style {
                r#"
                #w75-anim-tt-pos {{
                    width: var(--positioner-width);
                    height: var(--positioner-height);
                }}
                #w75-anim-tt-popup {{
                    width: var(--popup-width, auto);
                    height: var(--popup-height, auto);
                }}
                "#
            }
            div { style: "width: 700px; height: 400px; padding: 120px 24px 24px 24px; display: flex; gap: 80px;",
                Tooltip::Trigger {
                    id: "w75-anim-tt-t1",
                    style: "width: 80px; height: 32px;",
                    handle: handle.clone(),
                    payload: handle.trigger_payload("short"),
                    "T1"
                }
                Tooltip::Trigger {
                    id: "w75-anim-tt-t2",
                    style: "width: 80px; height: 32px;",
                    handle: handle.clone(),
                    payload: handle.trigger_payload("long"),
                    "T2"
                }
                Tooltip {
                    handle: handle.clone(),
                    delay_duration: 0,
                    ignore_non_keyboard_focus: false,
                    Tooltip::Portal {
                        Tooltip::Positioner {
                            id: "w75-anim-tt-pos",
                            Tooltip::Popup {
                                id: "w75-anim-tt-popup",
                                Tooltip::Viewport {
                                    id: "w75-anim-tt-vp",
                                    if payload == "short" {
                                        div { style: "width: 100px; height: 28px;", "Short" }
                                    } else {
                                        div { style: "width: 240px; height: 52px;", "Long Tooltip Body" }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut harness = mount_native_scenario(AnimatingTooltipScenario);

    // 1. Focus-open Trigger 1 -> sets data-instant="focus", side="top" anchoring style, --positioner-width: 100px.
    focus_node(&mut harness, "#w75-anim-tt-t1");
    advance_frame_and_pump(&mut harness, 0.02);
    advance_frame_and_pump(&mut harness, 0.02);
    assert!(harness.query("#w75-anim-tt-popup").is_some());
    assert_eq!(
        harness.attr("#w75-anim-tt-popup", "data-instant").as_deref(),
        Some("focus")
    );
    let pop_style_1 = harness.attr("#w75-anim-tt-popup", "style").unwrap_or_default();
    assert!(
        pop_style_1.contains("position: absolute; bottom: 0; left: 0;"),
        "expected side=\"top\" popup anchoring style when Viewport is mounted, got: {pop_style_1}"
    );
    let pos_style_1 = harness.attr("#w75-anim-tt-pos", "style").unwrap_or_default();
    assert!(
        pos_style_1.contains("--positioner-width: 100px;"),
        "expected initial --positioner-width: 100px, got: {pos_style_1}"
    );
    assert!(
        !pos_style_1.contains("visibility: hidden;"),
        "Positioner must reach Ready (not deadlocked in Measuring/visibility: hidden), got: {pos_style_1}"
    );
    assert!(
        !pos_style_1.contains("transition: none"),
        "TooltipPositioner must never emit inline transition: none, got: {pos_style_1}"
    );
    assert!(
        !pos_style_1.contains("width: max-content") && !pos_style_1.contains("min-width: max-content"),
        "TooltipPositioner must never emit width: max-content, got: {pos_style_1}"
    );
    let pos_rect_1 = harness.layout_rect("#w75-anim-tt-pos");
    assert!(
        pos_rect_1.width > 0.0 && pos_rect_1.height > 0.0,
        "expected positive Positioner rect after initial open, got: {pos_rect_1:?}"
    );

    // 2. Hover Trigger 2 while open -> clears stale data-instant="focus", moves Positioner, and resizes to 240px.
    let (x2, y2) = harness.center_of("#w75-anim-tt-t2");
    harness.move_mouse_to(x2, y2);
    advance_frame_and_pump(&mut harness, 0.02);
    advance_frame_and_pump(&mut harness, 0.02);
    assert_eq!(
        harness.attr("#w75-anim-tt-popup", "data-instant"),
        None,
        "hover switch after focus-open must clear stale data-instant=\"focus\""
    );
    let pos_style_2 = harness.attr("#w75-anim-tt-pos", "style").unwrap_or_default();
    assert!(
        pos_style_2.contains("--positioner-width: 240px;"),
        "expected switched --positioner-width: 240px (not frozen at 100px), got: {pos_style_2}"
    );
    assert!(
        !pos_style_2.contains("visibility: hidden;"),
        "Positioner must stay Ready/visible across trigger switch, got: {pos_style_2}"
    );
    let pos_rect_2 = harness.layout_rect("#w75-anim-tt-pos");
    assert!(
        (pos_rect_2.x - pos_rect_1.x).abs() > 1.0,
        "expected Positioner x to move from Trigger 1 ({pos_rect_1:?}) to Trigger 2 ({pos_rect_2:?})"
    );
}
