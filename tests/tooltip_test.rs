use std::{cell::RefCell, rc::Rc};

use dioxus::prelude::*;
use monoxus::tooltip::{
    TooltipArrow, TooltipContent, TooltipPortal, TooltipProvider, TooltipProviderContext,
    TooltipRoot, TooltipRootContext, TooltipTrigger,
};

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
                    TooltipContent {
                        id: "content-full",
                        "Tooltip Information",
                        TooltipArrow {
                            id: "arrow-full"
                        }
                    }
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
                TooltipContent {
                    id: "content-standalone",
                    "Standalone Content",
                    TooltipArrow {}
                }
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
                    TooltipContent {
                        "Content",
                        TooltipArrow {}
                    }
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
                TooltipPortal { TooltipContent { "Content" } }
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
            provider_delay: 700,
            root_delay_override: Some(120),
            results: results.clone(),
        },
    );
    dom.rebuild_in_place();

    let res = results.borrow();
    assert_eq!(res.provider_delay, 700);
    // Local override of 120ms applied to Root
    assert_eq!(res.root_delay, 120);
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
                TooltipPortal { TooltipContent { "Content" } }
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
                        TooltipPortal { TooltipContent { "Content" } }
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
    use_context_provider(|| {
        monoxus::foundation::overlay::OverlayBranchContext::new(
            move |branch: String| {
                reg_c.borrow_mut().push(branch);
            },
            move |branch: String| {
                unreg_c.borrow_mut().push(branch);
            },
        )
    });

    rsx! {
        TooltipRoot {
            default_open: true,
            TooltipTrigger { "Trigger" }
            TooltipPortal {
                TooltipContent {
                    id: "nested-tooltip-content",
                    "Tooltip info"
                }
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
                TooltipContent {
                    id: "custom-tooltip-id",
                    aria_label: "Accessible description".to_string(),
                    collision_boundary: "boundary-root".to_string(),
                    collision_padding: 8.0,
                    "Visual content"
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
struct RuntimeHandle(Rc<RefCell<Option<monoxus::tooltip::TooltipRuntime>>>);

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
                TooltipContent {
                    id: "custom-guard-content",
                    "Custom Guard Content"
                }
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

#[cfg(feature = "native")]
mod native_tooltip_suppression_tests {
    use super::*;
    use crate::common::native_fixture::*;
    use keyboard_types::{Code, Key};
    use monoxus::foundation::diagnostics::{DiagnosticKind, capture_diagnostics};

    #[component]
    fn NativeTooltipDisabledHiddenScenario() -> Element {
        let mut disabled = use_signal(|| true);
        let mut content_hidden = use_signal(|| false);
        let mut trigger_mounts = use_signal(|| 0usize);
        let mut trigger_clicks = use_signal(|| 0usize);

        rsx! {
            div { style: "padding: 40px; width: 400px; height: 300px;",
                div {
                    id: "u3-tip-probe",
                    "data-disabled": "{disabled}",
                    "data-hidden": "{content_hidden}",
                    "data-trigger-mounts": "{trigger_mounts}",
                    "data-trigger-clicks": "{trigger_clicks}",
                }
                button {
                    id: "u3-toggle-disabled",
                    r#type: "button",
                    onclick: move |_| disabled.toggle(),
                    "Toggle Disabled"
                }
                TooltipProvider {
                    delay_duration: 0,
                    skip_delay_duration: 0,
                    TooltipRoot {
                        id: "u3-tip-root",
                        disabled: disabled(),
                        ignore_non_keyboard_focus: Some(false),
                        TooltipTrigger {
                            id: "u3-tip-trigger",
                            style: "width: 120px; height: 32px;",
                            onclick: move |_| trigger_clicks += 1,
                            onkeydown: move |evt: KeyboardEvent| {
                                if matches!(evt.key(), Key::Character(ref c) if c == "d") {
                                    disabled.toggle();
                                } else if matches!(evt.key(), Key::Character(ref c) if c == "h") {
                                    content_hidden.toggle();
                                }
                            },
                            child: Callback::new(move |attrs: Vec<Attribute>| rsx! {
                                button {
                                    ..attrs,
                                    span {
                                        onmounted: move |_| trigger_mounts += 1,
                                        "Action Button"
                                    }
                                }
                            }),
                        }
                        TooltipPortal {
                            TooltipContent {
                                id: "u3-tip-content",
                                hidden: content_hidden(),
                                "Tooltip Text"
                            }
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn test_native_tooltip_disabled_toggle_and_content_hidden_preserve_trigger_and_diagnostics() {
        let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let diag_guard = capture_diagnostics();
        let mut harness = mount_native_scenario(NativeTooltipDisabledHiddenScenario);

        // Initial state: disabled=true -> trigger mounted once, NOT HTML-disabled, remains clickable
        assert_eq!(
            harness
                .attr("#u3-tip-probe", "data-trigger-mounts")
                .as_deref(),
            Some("1")
        );
        assert_eq!(harness.attr("#u3-tip-trigger", "disabled"), None);
        assert_eq!(harness.attr("#u3-tip-trigger", "data-disabled"), None);

        // Hover & focus while disabled=true must NOT open tooltip
        let tr = harness.layout_rect("#u3-tip-trigger");
        harness.move_mouse_to(tr.x + tr.width * 0.5, tr.y + tr.height * 0.5);
        drain_polls_and_resolve(&mut harness);
        assert!(harness.query("#u3-tip-content").is_none());

        focus_node(&mut harness, "#u3-tip-trigger");
        assert!(harness.query("#u3-tip-content").is_none());

        // Trigger remains clickable even while tooltip is disabled
        click_and_pump(&mut harness, "#u3-tip-trigger");
        assert_eq!(
            harness
                .attr("#u3-tip-probe", "data-trigger-clicks")
                .as_deref(),
            Some("1")
        );

        // Toggle disabled: true -> false (trigger DOM node stays mounted, count stays 1)
        click_and_pump(&mut harness, "#u3-toggle-disabled");
        assert_eq!(
            harness
                .attr("#u3-tip-probe", "data-trigger-mounts")
                .as_deref(),
            Some("1")
        );

        // Focus trigger now opens tooltip cleanly
        focus_node(&mut harness, "#u3-tip-trigger");
        drain_polls_and_resolve(&mut harness);
        assert_native_focus_id(&harness, "u3-tip-trigger");
        assert!(
            harness.query("#u3-tip-content").is_some(),
            "tooltip must open on focus once disabled=false"
        );
        assert_eq!(
            harness
                .attr("#u3-tip-trigger", "aria-describedby")
                .as_deref(),
            Some("u3-tip-content")
        );

        // Toggle TooltipContent { hidden: true } while trigger stays focused and open
        send_key_and_pump(&mut harness, Key::Character("h".into()), Code::KeyH);
        assert!(harness.query("#u3-tip-content").is_none());
        assert_eq!(harness.attr("#u3-tip-trigger", "aria-describedby"), None);
        assert_native_focus_id(&harness, "u3-tip-trigger");
        assert_eq!(
            harness
                .attr("#u3-tip-probe", "data-trigger-mounts")
                .as_deref(),
            Some("1")
        );

        // Unhide content -> content renders again while still focused & open
        send_key_and_pump(&mut harness, Key::Character("h".into()), Code::KeyH);
        assert!(harness.query("#u3-tip-content").is_some());
        assert_native_focus_id(&harness, "u3-tip-trigger");

        // Toggle disabled: false -> true directly while focused and open -> closes tooltip,
        // preserves trigger focus & DOM identity (mount count == 1), emits no HTML disabled
        send_key_and_pump(&mut harness, Key::Character("d".into()), Code::KeyD);
        assert!(harness.query("#u3-tip-content").is_none());
        assert_native_focus_id(&harness, "u3-tip-trigger");
        assert_eq!(
            harness
                .attr("#u3-tip-probe", "data-trigger-mounts")
                .as_deref(),
            Some("1")
        );
        assert_eq!(harness.attr("#u3-tip-trigger", "disabled"), None);

        // Toggle disabled: true -> false again while still focused -> stays closed until next interaction
        send_key_and_pump(&mut harness, Key::Character("d".into()), Code::KeyD);
        assert!(harness.query("#u3-tip-content").is_none());
        assert_native_focus_id(&harness, "u3-tip-trigger");

        // Hover opens cleanly again once disabled=false
        harness.move_mouse_to(1.0, 1.0);
        drain_polls_and_resolve(&mut harness);
        harness.move_mouse_to(tr.x + tr.width * 0.5, tr.y + tr.height * 0.5);
        drain_polls_and_resolve(&mut harness);
        assert!(harness.query("#u3-tip-content").is_some());

        // Zero ControlledModeSwitch diagnostics emitted across all disabled toggles
        let mode_switches: Vec<_> = diag_guard
            .diagnostics()
            .into_iter()
            .filter(|rec| rec.kind == DiagnosticKind::ControlledModeSwitch)
            .collect();
        assert!(
            mode_switches.is_empty(),
            "toggling TooltipRoot.disabled must emit zero ControlledModeSwitch diagnostics, got: {mode_switches:?}"
        );
    }
}
