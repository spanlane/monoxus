#![allow(unused_imports)]

use std::{cell::RefCell, rc::Rc};

use dioxus::prelude::*;
use monoxus_dom_overlays::tooltip::{TooltipArrow, TooltipPopup, TooltipPositioner, TooltipPortal, TooltipProvider, TooltipProviderContext, TooltipRoot, TooltipRootContext, TooltipTrigger};

#[component]
fn TooltipFullCompoundSample() -> Element {
    rsx! {
        TooltipProvider {
            delay_duration: 500,
            skip_delay_duration: 200,
            TooltipRoot {
                id: "compound-tooltip",
                default_open: true,
                TooltipTrigger {
                    id: "trigger-full",
                    "Hover me"
                }
                TooltipPortal {
                    TooltipPositioner { TooltipPopup {
                        id: "content-full",
                        "Tooltip Information",
                        TooltipArrow {
                            id: "arrow-full"
                        }
                    } }
                }
            }
        }
    }
}

#[component]
fn TooltipStandaloneSample() -> Element {
    rsx! {
        TooltipRoot {
            id: "standalone-tooltip",
            default_open: true,
            TooltipTrigger {
                id: "trigger-standalone",
                "Standalone Trigger"
            }
            TooltipPortal {
                TooltipPositioner { TooltipPopup {
                    id: "content-standalone",
                    "Standalone Content",
                    TooltipArrow {}
                } }
            }
        }
    }
}

#[test]
fn test_tooltip_compound_parts_render_in_provider() {
    let mut dom = VirtualDom::new(TooltipFullCompoundSample);
    dom.rebuild_in_place();
}

#[test]
fn test_tooltip_standalone_fallback_renders() {
    let mut dom = VirtualDom::new(TooltipStandaloneSample);
    dom.rebuild_in_place();
}

#[derive(Clone, Default, PartialEq)]
struct AriaProbeResults {
    role: Option<String>,
    describedby: Option<String>,
    trigger_state: Option<String>,
    content_state: Option<String>,
    arrow_state: Option<String>,
    root_state: Option<String>,
}

#[component]
fn AriaStateProbe(results: Rc<RefCell<AriaProbeResults>>) -> Element {
    let ctx = use_context::<TooltipRootContext>();
    let runtime = ctx.runtime.read();
    let trigger = runtime.trigger();
    let content = runtime.content();
    let arrow = runtime.arrow();
    let root = runtime.root();

    *results.borrow_mut() = AriaProbeResults {
        role: Some(content.role().to_string()),
        describedby: trigger.aria_describedby().map(|s| s.to_string()),
        trigger_state: Some(trigger.data_state().as_str().to_string()),
        content_state: Some(content.data_state().as_str().to_string()),
        arrow_state: Some(arrow.data_state().as_str().to_string()),
        root_state: Some(root.data_state().as_str().to_string()),
    };

    rsx! {}
}

#[component]
fn TooltipAriaTestHarness(is_open: bool, probe_out: Rc<RefCell<AriaProbeResults>>) -> Element {
    rsx! {
        TooltipProvider {
            TooltipRoot {
                id: "aria-test",
                default_open: is_open,
                TooltipTrigger {
                    "Trigger"
                }
                TooltipPortal {
                    TooltipPositioner { TooltipPopup {
                        "Content",
                        TooltipArrow {}
                    } }
                }
                AriaStateProbe {
                    results: probe_out,
                }
            }
        }
    }
}

#[test]
fn test_tooltip_aria_contract_and_describedby_linkage_when_open() {
    let probe_out = Rc::new(RefCell::new(AriaProbeResults::default()));
    let mut dom = VirtualDom::new_with_props(
        TooltipAriaTestHarness,
        TooltipAriaTestHarnessProps {
            is_open: true,
            probe_out: probe_out.clone(),
        },
    );
    dom.rebuild_in_place();

    let res = probe_out.borrow();
    // ARIA contract: role="tooltip" on content
    assert_eq!(res.role.as_deref(), Some("tooltip"));
    // aria-describedby linkage on trigger when open
    assert!(res.describedby.is_some());
    let expected_content_id = monoxus::foundation::shared::ScopeHandle::root("tooltip")
        .child("aria-test")
        .qualify("content");
    assert_eq!(
        res.describedby.as_deref(),
        Some(expected_content_id.as_str())
    );
    // data-state="open"
    assert_eq!(res.root_state.as_deref(), Some("open"));
    assert_eq!(res.trigger_state.as_deref(), Some("open"));
    assert_eq!(res.content_state.as_deref(), Some("open"));
    assert_eq!(res.arrow_state.as_deref(), Some("open"));
}

#[test]
fn test_tooltip_aria_contract_and_describedby_omitted_when_closed() {
    let probe_out = Rc::new(RefCell::new(AriaProbeResults::default()));
    let mut dom = VirtualDom::new_with_props(
        TooltipAriaTestHarness,
        TooltipAriaTestHarnessProps {
            is_open: false,
            probe_out: probe_out.clone(),
        },
    );
    dom.rebuild_in_place();

    let res = probe_out.borrow();
    // aria-describedby must be None when closed
    assert_eq!(res.describedby, None);
    // data-state="closed"
    assert_eq!(res.root_state.as_deref(), Some("closed"));
    assert_eq!(res.trigger_state.as_deref(), Some("closed"));
    assert_eq!(res.content_state.as_deref(), Some("closed"));
    assert_eq!(res.arrow_state.as_deref(), Some("closed"));
}

#[derive(Clone, Default, PartialEq)]
struct ProviderInheritanceResults {
    provider_delay: u64,
    provider_skip_delay: u64,
    provider_disable_hoverable: bool,
    root_delay: u64,
    root_skip_delay: u64,
    root_disable_hoverable: bool,
}

#[component]
fn ProviderProbe(results: Rc<RefCell<ProviderInheritanceResults>>) -> Element {
    let provider_ctx = use_context::<TooltipProviderContext>();
    let root_ctx = use_context::<TooltipRootContext>();

    let prov_runtime = provider_ctx.runtime.read();
    let root_runtime = root_ctx.runtime.read();

    *results.borrow_mut() = ProviderInheritanceResults {
        provider_delay: prov_runtime.provider().delay_duration_ms(),
        provider_skip_delay: prov_runtime.provider().skip_delay_duration_ms(),
        provider_disable_hoverable: prov_runtime.provider().disable_hoverable_content(),
        root_delay: root_runtime
            .provider()
            .map(|p| p.delay_duration_ms())
            .unwrap_or(0),
        root_skip_delay: root_runtime
            .provider()
            .map(|p| p.skip_delay_duration_ms())
            .unwrap_or(0),
        root_disable_hoverable: root_runtime
            .provider()
            .map(|p| p.disable_hoverable_content())
            .unwrap_or(false),
    };

    rsx! {}
}

#[component]
fn ProviderInheritanceSample(
    provider_delay: u64,
    root_delay_override: Option<u64>,
    results: Rc<RefCell<ProviderInheritanceResults>>,
) -> Element {
    rsx! {
        TooltipProvider {
            delay_duration: provider_delay,
            skip_delay_duration: 150,
            disable_hoverable_content: true,
            TooltipRoot {
                delay_duration: root_delay_override,
                TooltipTrigger { "Trigger" }
                TooltipPortal { TooltipPositioner { TooltipPopup { "Content" } } }
                ProviderProbe { results }
            }
        }
    }
}

#[test]
fn test_provider_delay_configuration_and_context_inheritance() {
    let results = Rc::new(RefCell::new(ProviderInheritanceResults::default()));
    let mut dom = VirtualDom::new_with_props(
        ProviderInheritanceSample,
        ProviderInheritanceSampleProps {
            provider_delay: 450,
            root_delay_override: None,
            results: results.clone(),
        },
    );
    dom.rebuild_in_place();

    let res = results.borrow();
    assert_eq!(res.provider_delay, 450);
    assert_eq!(res.provider_skip_delay, 150);
    assert!(res.provider_disable_hoverable);
    // Root inherited provider settings
    assert_eq!(res.root_delay, 450);
    assert_eq!(res.root_skip_delay, 150);
    assert!(res.root_disable_hoverable);
}

#[test]
fn test_provider_delay_local_override_precedence() {
    let results = Rc::new(RefCell::new(ProviderInheritanceResults::default()));
    let mut dom = VirtualDom::new_with_props(
        ProviderInheritanceSample,
        ProviderInheritanceSampleProps {
            provider_delay: 600,
            root_delay_override: Some(120),
            results: results.clone(),
        },
    );
    dom.rebuild_in_place();

    let res = results.borrow();
    assert_eq!(res.provider_delay, 600);
    // Local override of 120ms applied to Root
    assert_eq!(res.root_delay, 120);
}

#[test]
fn test_provider_default_delays_match_base_ui_600_400() {
    #[component]
    fn DefaultProviderSample(results: Rc<RefCell<ProviderInheritanceResults>>) -> Element {
        rsx! {
            TooltipProvider {
                TooltipRoot {
                    TooltipTrigger { "Trigger" }
                    TooltipPortal { TooltipPositioner { TooltipPopup { "Content" } } }
                    ProviderProbe { results }
                }
            }
        }
    }

    let results = Rc::new(RefCell::new(ProviderInheritanceResults::default()));
    let mut dom = VirtualDom::new_with_props(
        DefaultProviderSample,
        DefaultProviderSampleProps {
            results: results.clone(),
        },
    );
    dom.rebuild_in_place();

    let res = results.borrow();
    assert_eq!(res.provider_delay, 600);
    assert_eq!(res.provider_skip_delay, 400);
    assert_eq!(res.root_delay, 600);
    assert_eq!(res.root_skip_delay, 400);
}

#[component]
fn EscapeDismissProbe(dismiss_result: Rc<RefCell<bool>>) -> Element {
    let ctx = use_context::<TooltipRootContext>();
    let runtime = ctx.runtime.read();

    let rt = runtime.clone();
    use_hook(move || {
        let dismissed = rt.dismiss_escape();
        *dismiss_result.borrow_mut() = dismissed;
    });

    rsx! {}
}

#[component]
fn TooltipEscapeDismissSample(
    closed_fired: Rc<RefCell<bool>>,
    dismiss_result: Rc<RefCell<bool>>,
) -> Element {
    let on_closed = closed_fired.clone();
    rsx! {
        TooltipProvider {
            TooltipRoot {
                default_open: true,
                on_open_change: move |next_open: bool| {
                    if !next_open {
                        *on_closed.borrow_mut() = true;
                    }
                },
                TooltipTrigger { "Trigger" }
                TooltipPortal { TooltipPositioner { TooltipPopup { "Content" } } }
                EscapeDismissProbe {
                    dismiss_result,
                }
            }
        }
    }
}

#[test]
fn test_escape_key_dismiss_behavior() {
    let closed_fired = Rc::new(RefCell::new(false));
    let dismiss_result = Rc::new(RefCell::new(false));

    let mut dom = VirtualDom::new_with_props(
        TooltipEscapeDismissSample,
        TooltipEscapeDismissSampleProps {
            closed_fired: closed_fired.clone(),
            dismiss_result: dismiss_result.clone(),
        },
    );
    dom.rebuild_in_place();

    // Verify escape dismissal returned true
    assert!(
        *dismiss_result.borrow(),
        "dismiss_escape() should return true when tooltip is open"
    );
}

#[test]
fn test_tooltip_provider_unmount_during_skip_delay_no_panic() {
    let mounted_cell = Rc::new(RefCell::new(None));
    let open_cell = Rc::new(RefCell::new(None));

    let m_cell = mounted_cell.clone();
    let o_cell = open_cell.clone();

    let mut dom = VirtualDom::new_with_props(
        move |_: ()| {
            let mounted = use_signal(|| true);
            let open = use_signal(|| true);
            *m_cell.borrow_mut() = Some(mounted);
            *o_cell.borrow_mut() = Some(open);

            if !mounted() {
                return rsx! { div { id: "unmounted", "Unmounted" } };
            }

            rsx! {
                TooltipProvider {
                    delay_duration: 0,
                    skip_delay_duration: 50,
                    TooltipRoot {
                        default_open: open(),
                        TooltipTrigger { "Trigger" }
                        TooltipPortal { TooltipPositioner { TooltipPopup { "Content" } } }
                    }
                }
            }
        },
        (),
    );
    dom.rebuild_in_place();

    // Trigger close to start skip delay timer
    let mut open_sig = open_cell.borrow().unwrap();
    open_sig.set(false);
    dom.render_immediate(&mut dioxus::core::NoOpMutations);

    // Unmount immediately before skip delay timer (50ms) expires
    let mut mounted_sig = mounted_cell.borrow().unwrap();
    mounted_sig.set(false);
    dom.render_immediate(&mut dioxus::core::NoOpMutations);

    // Wait past the 50ms skip delay window
    std::thread::sleep(std::time::Duration::from_millis(80));

    // Pump VirtualDom work
    dom.render_immediate(&mut dioxus::core::NoOpMutations);
}

#[component]
fn TooltipBranchRegistrationSample(
    registered: Rc<RefCell<Vec<String>>>,
    unregistered: Rc<RefCell<Vec<String>>>,
) -> Element {
    let reg_c = registered.clone();
    let unreg_c = unregistered.clone();
    let branch_ctx = monoxus::foundation::overlay::use_overlay_branch_provider();
    monoxus::foundation::overlay::bind_overlay_branch_callbacks(
        &branch_ctx,
        move |branch: String| {
            reg_c.borrow_mut().push(branch);
        },
        move |branch: &str| {
            unreg_c.borrow_mut().push(branch.to_owned());
        },
    );

    rsx! {
        TooltipRoot {
            default_open: true,
            TooltipTrigger { "Trigger" }
            TooltipPortal {
                TooltipPositioner { TooltipPopup {
                    id: "nested-tooltip-content",
                    "Tooltip info"
                } }
            }
        }
    }
}

#[test]
fn test_tooltip_registers_in_overlay_branch_context() {
    let registered = Rc::new(RefCell::new(Vec::new()));
    let unregistered = Rc::new(RefCell::new(Vec::new()));

    let mut dom = VirtualDom::new_with_props(
        TooltipBranchRegistrationSample,
        TooltipBranchRegistrationSampleProps {
            registered: registered.clone(),
            unregistered: unregistered.clone(),
        },
    );
    dom.rebuild_in_place();

    assert!(
        registered
            .borrow()
            .contains(&"nested-tooltip-content".to_string())
    );
}

#[component]
fn TooltipAriaLabelSample() -> Element {
    rsx! {
        TooltipRoot {
            default_open: true,
            TooltipTrigger {
                disabled: true,
                "Trigger"
            }
            TooltipPortal {
                TooltipPositioner {
                    collision_boundary: "boundary-root".to_string(),
                    collision_padding: 8.0,
    TooltipPopup {
                    id: "custom-tooltip-id",
                    aria_label: "Accessible description".to_string(),
                    "Visual content"
                }
}
            }
        }
    }
}

#[test]
fn test_tooltip_aria_label_sample_renders() {
    let mut dom = VirtualDom::new(TooltipAriaLabelSample);
    dom.rebuild_in_place();
}

#[derive(Clone)]
struct RuntimeHandle(Rc<RefCell<Option<monoxus_dom_overlays::tooltip::TooltipRuntime>>>);

impl PartialEq for RuntimeHandle {
    fn eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.0, &other.0)
    }
}

#[component]
fn CustomTriggerIdProbe(runtime_out: RuntimeHandle) -> Element {
    let ctx = use_context::<TooltipRootContext>();
    *runtime_out.0.borrow_mut() = Some(ctx.runtime.read().clone());
    rsx! {}
}

#[component]
fn CustomTriggerIdLifecycleSample(
    trigger_id_out: Rc<RefCell<Option<Signal<Option<String>>>>>,
    show_trigger_out: Rc<RefCell<Option<Signal<bool>>>>,
    runtime_out: RuntimeHandle,
) -> Element {
    let trigger_id = use_signal(|| Some("custom-guard-trigger".to_string()));
    let show_trigger = use_signal(|| true);
    *trigger_id_out.borrow_mut() = Some(trigger_id);
    *show_trigger_out.borrow_mut() = Some(show_trigger);

    rsx! {
        TooltipRoot {
            id: "custom-guard-root",
            default_open: true,
            if show_trigger() {
                TooltipTrigger {
                    id: trigger_id(),
                    "Custom Guard Trigger"
                }
            }
            TooltipPortal {
                TooltipPositioner { TooltipPopup {
                    id: "custom-guard-content",
                    "Custom Guard Content"
                } }
            }
            CustomTriggerIdProbe {
                runtime_out,
            }
        }
    }
}

#[test]
fn test_tooltip_custom_trigger_id_registration_and_cleanup() {
    let trigger_id_out = Rc::new(RefCell::new(None));
    let show_trigger_out = Rc::new(RefCell::new(None));
    let runtime_out = RuntimeHandle(Rc::new(RefCell::new(None)));

    let mut dom = VirtualDom::new_with_props(
        CustomTriggerIdLifecycleSample,
        CustomTriggerIdLifecycleSampleProps {
            trigger_id_out: trigger_id_out.clone(),
            show_trigger_out: show_trigger_out.clone(),
            runtime_out: runtime_out.clone(),
        },
    );
    dom.rebuild_in_place();

    let runtime = runtime_out
        .0
        .borrow()
        .as_ref()
        .expect("probe must capture TooltipRuntime")
        .clone();
    let default_trigger_id = runtime.relationships().trigger_id().to_owned();
    assert_eq!(runtime.effective_trigger_id(), "custom-guard-trigger");
    assert_ne!(runtime.effective_trigger_id(), default_trigger_id);

    // Updating custom trigger ID across renders replaces registration cleanly.
    let mut trigger_id_sig = trigger_id_out.borrow().unwrap();
    trigger_id_sig.set(Some("custom-guard-trigger-v2".to_string()));
    dom.render_immediate(&mut dioxus::core::NoOpMutations);
    assert_eq!(runtime.effective_trigger_id(), "custom-guard-trigger-v2");

    // Clearing custom trigger ID falls back to the scope default.
    trigger_id_sig.set(None);
    dom.render_immediate(&mut dioxus::core::NoOpMutations);
    assert_eq!(runtime.effective_trigger_id(), default_trigger_id);

    // Re-registering and unmounting TooltipTrigger unregisters on drop.
    trigger_id_sig.set(Some("custom-guard-trigger-v3".to_string()));
    dom.render_immediate(&mut dioxus::core::NoOpMutations);
    assert_eq!(runtime.effective_trigger_id(), "custom-guard-trigger-v3");

    let mut show_trigger_sig = show_trigger_out.borrow().unwrap();
    show_trigger_sig.set(false);
    dom.render_immediate(&mut dioxus::core::NoOpMutations);
    assert_eq!(runtime.effective_trigger_id(), default_trigger_id);
}
