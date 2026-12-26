#![allow(unused_imports)]

use std::{cell::RefCell, rc::Rc};

use dioxus::prelude::*;
use monoxus::foundation::overlay::{OverlayBranchContext, PlacementAlign, PlacementSide};
use monoxus::foundation::state::DataState;
use monoxus_dom_overlays::preview_card::{PreviewCard, PreviewCardArrow, PreviewCardPopup, PreviewCardPositioner, PreviewCardOutsideBehavior, PreviewCardPortal, PreviewCardRoot, PreviewCardRootContext, PreviewCardTrigger};

#[derive(Clone, Default, PartialEq)]
struct PreviewCardProbeResults {
    root_state: Option<String>,
    trigger_href: Option<String>,
    trigger_state: Option<String>,
    trigger_data_disabled: Option<String>,
    content_state: Option<String>,
    content_side: Option<String>,
    content_align: Option<String>,
    content_tabindex: Option<i32>,
    arrow_state: Option<String>,
}

#[component]
fn PreviewCardProbe(results: Rc<RefCell<PreviewCardProbeResults>>) -> Element {
    let ctx = use_context::<PreviewCardRootContext>();
    let runtime = ctx.runtime.read();
    let root = runtime.root();
    let trigger = runtime.trigger(Some("https://example.com".to_string()), None, None, false);
    let content = runtime.content();
    let arrow = runtime.arrow();

    *results.borrow_mut() = PreviewCardProbeResults {
        root_state: Some(root.data_state().as_str().to_string()),
        trigger_href: trigger.href().map(str::to_string),
        trigger_state: Some(trigger.data_state().as_str().to_string()),
        trigger_data_disabled: trigger.data_disabled().map(str::to_string),
        content_state: Some(content.data_state().as_str().to_string()),
        content_side: Some(content.data_side().to_string()),
        content_align: Some(content.data_align().to_string()),
        content_tabindex: Some(content.tabindex()),
        arrow_state: Some(arrow.data_state().as_str().to_string()),
    };

    rsx! {}
}

#[component]
fn PreviewCardCompoundSample(
    is_open: bool,
    probe_out: Rc<RefCell<PreviewCardProbeResults>>,
) -> Element {
    rsx! {
        PreviewCard {
            id: "hc-sample",
            default_open: is_open,
            PreviewCardTrigger {
                id: "hc-trigger",
                href: "https://example.com",
                "@monoxus"
            }
            PreviewCardPortal {
                PreviewCardPositioner { PreviewCardPopup {
                    id: "hc-content",
                    "Preview details"
                    PreviewCardArrow {
                        id: "hc-arrow"
                    }
                } }
            }
            PreviewCardProbe { results: probe_out }
        }
    }
}

#[test]
fn test_preview_card_compound_parts_and_default_contract() {
    let probe_open = Rc::new(RefCell::new(PreviewCardProbeResults::default()));
    let mut dom_open = VirtualDom::new_with_props(
        PreviewCardCompoundSample,
        PreviewCardCompoundSampleProps {
            is_open: true,
            probe_out: probe_open.clone(),
        },
    );
    dom_open.rebuild_in_place();

    let open_res = probe_open.borrow();
    assert_eq!(open_res.root_state.as_deref(), Some("open"));
    assert_eq!(open_res.trigger_state.as_deref(), Some("open"));
    assert_eq!(
        open_res.trigger_href.as_deref(),
        Some("https://example.com")
    );
    assert_eq!(open_res.trigger_data_disabled, None);
    assert_eq!(open_res.content_state.as_deref(), Some("open"));
    assert_eq!(open_res.content_side.as_deref(), Some("bottom"));
    assert_eq!(open_res.content_align.as_deref(), Some("center"));
    assert_eq!(open_res.content_tabindex, Some(-1));
    assert_eq!(open_res.arrow_state.as_deref(), Some("open"));

    let probe_closed = Rc::new(RefCell::new(PreviewCardProbeResults::default()));
    let mut dom_closed = VirtualDom::new_with_props(
        PreviewCardCompoundSample,
        PreviewCardCompoundSampleProps {
            is_open: false,
            probe_out: probe_closed.clone(),
        },
    );
    dom_closed.rebuild_in_place();
    let closed_res = probe_closed.borrow();
    assert_eq!(closed_res.root_state.as_deref(), Some("closed"));
    assert_eq!(closed_res.trigger_state.as_deref(), Some("closed"));
}

#[component]
fn PreviewCardForceMountStaticSample() -> Element {
    rsx! {
        PreviewCardRoot {
            id: "hc-static-root",
            default_open: false,
            PreviewCardTrigger {
                "Static Trigger"
            }
            PreviewCardPortal {
                force_mount: true,
                PreviewCardPopup {
                    id: "hc-static-content",
                    force_mount: true,
                    "Always mounted static content"
                }
            }
        }
    }
}

#[test]
fn test_preview_card_static_and_force_mount_renders() {
    let mut dom = VirtualDom::new(PreviewCardForceMountStaticSample);
    dom.rebuild_in_place();
}

#[component]
fn PreviewCardDismissProbe(escape_res: Rc<RefCell<bool>>, outside_res: Rc<RefCell<bool>>) -> Element {
    let ctx = use_context::<PreviewCardRootContext>();
    let runtime = ctx.runtime.read();
    let rt = runtime.clone();
    use_hook(move || {
        *escape_res.borrow_mut() = rt.dismiss_escape();
        *outside_res.borrow_mut() = rt.dismiss_outside_pointer(None);
    });
    rsx! {}
}

#[component]
fn PreviewCardDismissSample(
    escape_behavior: PreviewCardOutsideBehavior,
    interact_behavior: PreviewCardOutsideBehavior,
    escape_fired: Rc<RefCell<bool>>,
    pointer_outside_fired: Rc<RefCell<bool>>,
    interact_outside_fired: Rc<RefCell<bool>>,
    escape_res: Rc<RefCell<bool>>,
    outside_res: Rc<RefCell<bool>>,
) -> Element {
    let esc_c = escape_fired.clone();
    let ptr_c = pointer_outside_fired.clone();
    let int_c = interact_outside_fired.clone();
    rsx! {
        PreviewCardRoot {
            id: "hc-dismiss",
            default_open: true,
            PreviewCardTrigger { "Trigger" }
            PreviewCardPortal {
                PreviewCardPositioner { PreviewCardPopup {
                    id: "hc-dismiss-content",
                    escape_key_down_behavior: escape_behavior.into(),
                    interact_outside_behavior: interact_behavior.into(),
                    on_escape_key_down: move |_| *esc_c.borrow_mut() = true,
                    on_pointer_down_outside: move |_| *ptr_c.borrow_mut() = true,
                    on_interact_outside: move |_| *int_c.borrow_mut() = true,
                    "Content"
                } }
            }
            PreviewCardDismissProbe {
                escape_res,
                outside_res,
            }
        }
    }
}

#[test]
fn test_preview_card_escape_and_outside_dismiss_behaviors() {
    let esc_fired = Rc::new(RefCell::new(false));
    let ptr_fired = Rc::new(RefCell::new(false));
    let int_fired = Rc::new(RefCell::new(false));
    let esc_res = Rc::new(RefCell::new(false));
    let out_res = Rc::new(RefCell::new(false));

    let mut dom_ignore = VirtualDom::new_with_props(
        PreviewCardDismissSample,
        PreviewCardDismissSampleProps {
            escape_behavior: PreviewCardOutsideBehavior::Ignore,
            interact_behavior: PreviewCardOutsideBehavior::Ignore,
            escape_fired: esc_fired.clone(),
            pointer_outside_fired: ptr_fired.clone(),
            interact_outside_fired: int_fired.clone(),
            escape_res: esc_res.clone(),
            outside_res: out_res.clone(),
        },
    );
    dom_ignore.rebuild_in_place();

    assert!(*esc_fired.borrow());
    assert!(*ptr_fired.borrow());
    assert!(*int_fired.borrow());
    assert!(!*esc_res.borrow());
    assert!(!*out_res.borrow());

    let esc_res2 = Rc::new(RefCell::new(false));
    let out_res2 = Rc::new(RefCell::new(false));
    let mut dom_close = VirtualDom::new_with_props(
        PreviewCardDismissSample,
        PreviewCardDismissSampleProps {
            escape_behavior: PreviewCardOutsideBehavior::Close,
            interact_behavior: PreviewCardOutsideBehavior::Close,
            escape_fired: Rc::new(RefCell::new(false)),
            pointer_outside_fired: Rc::new(RefCell::new(false)),
            interact_outside_fired: Rc::new(RefCell::new(false)),
            escape_res: esc_res2.clone(),
            outside_res: out_res2.clone(),
        },
    );
    dom_close.rebuild_in_place();

    assert!(*esc_res2.borrow());
    assert!(!*out_res2.borrow());
}

#[component]
fn PreviewCardBranchSample(
    registered: Rc<RefCell<Vec<String>>>,
    unregistered: Rc<RefCell<Vec<String>>>,
) -> Element {
    let reg_c = registered.clone();
    let unreg_c = unregistered.clone();
    let branch_ctx = monoxus::foundation::overlay::use_overlay_branch_provider();
    monoxus::foundation::overlay::bind_overlay_branch_callbacks(
        &branch_ctx,
        move |branch: String| reg_c.borrow_mut().push(branch),
        move |branch: &str| unreg_c.borrow_mut().push(branch.to_owned()),
    );

    rsx! {
        PreviewCardRoot {
            default_open: true,
            PreviewCardTrigger { "Trigger" }
            PreviewCardPortal {
                PreviewCardPositioner { PreviewCardPopup {
                    id: "nested-hc-content",
                    "Nested preview"
                } }
            }
        }
    }
}

#[test]
fn test_preview_card_registers_in_overlay_branch_context() {
    let registered = Rc::new(RefCell::new(Vec::new()));
    let unregistered = Rc::new(RefCell::new(Vec::new()));

    let mut dom = VirtualDom::new_with_props(
        PreviewCardBranchSample,
        PreviewCardBranchSampleProps {
            registered: registered.clone(),
            unregistered: unregistered.clone(),
        },
    );
    dom.rebuild_in_place();
    assert!(
        registered
            .borrow()
            .contains(&"nested-hc-content".to_string())
    );
}

#[test]
fn test_preview_card_unmount_during_delay_no_panic() {
    let mounted_cell = Rc::new(RefCell::new(None::<Signal<bool>>));
    let m_cell = mounted_cell.clone();

    let mut dom = VirtualDom::new_with_props(
        move |_: ()| {
            let mounted = use_signal(|| true);
            *m_cell.borrow_mut() = Some(mounted);

            if !mounted() {
                return rsx! { div { id: "unmounted", "Unmounted" } };
            }

            rsx! {
                PreviewCardRoot {
                    open_delay: 50,
                    close_delay: 50,
                    default_open: true,
                    PreviewCardTrigger { "Trigger" }
                    PreviewCardPortal {
                        PreviewCardPositioner { PreviewCardPopup { "Content" } }
                    }
                }
            }
        },
        (),
    );
    dom.rebuild_in_place();

    let mut mounted_sig = mounted_cell.borrow().unwrap();
    mounted_sig.set(false);
    dom.render_immediate(&mut dioxus::core::NoOpMutations);
    std::thread::sleep(std::time::Duration::from_millis(70));
    dom.render_immediate(&mut dioxus::core::NoOpMutations);
}

#[test]
fn test_preview_card_data_state_enum_values() {
    assert_eq!(DataState::Open.as_str(), "open");
    assert_eq!(DataState::Closed.as_str(), "closed");
}


#[derive(Clone, Props)]
struct PreviewCardPositionMethodProbeProps {
    position_method: Option<monoxus::foundation::overlay::FloatingPositionMethod>,
    captured_style: std::rc::Rc<std::cell::RefCell<String>>,
}

impl PartialEq for PreviewCardPositionMethodProbeProps {
    fn eq(&self, other: &Self) -> bool {
        self.position_method == other.position_method
            && std::rc::Rc::ptr_eq(&self.captured_style, &other.captured_style)
    }
}

#[component]
fn PreviewCardPositionMethodProbe(props: PreviewCardPositionMethodProbeProps) -> Element {
    let cap = props.captured_style.clone();
    rsx! {
        monoxus::PreviewCard {
            default_open: true,
            monoxus::PreviewCard::Trigger { "Trigger" }
            monoxus::PreviewCard::Positioner {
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
                            monoxus::PreviewCard::Popup { "Card" }
                        }
                    }
                }),
            }
        }
    }
}

#[test]
fn test_preview_card_content_position_method_prop_and_frame0_style() {
    use monoxus::foundation::overlay::FloatingPositionMethod;
    use std::{cell::RefCell, rc::Rc};

    for (label, prop_val) in [
        ("default (None)", None),
        ("Some(Absolute)", Some(FloatingPositionMethod::Absolute)),
        ("Some(Fixed)", Some(FloatingPositionMethod::Fixed)),
    ] {
        let captured_style = Rc::new(RefCell::new(String::new()));
        let mut dom = VirtualDom::new_with_props(
            PreviewCardPositionMethodProbe,
            PreviewCardPositionMethodProbeProps {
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
            "{label}: Blitz Native must coerce PreviewCard::Content to position: fixed, got: {style}"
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
