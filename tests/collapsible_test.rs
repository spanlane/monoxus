use std::{cell::RefCell, rc::Rc};

use dioxus::prelude::*;
use monoxus::{
    collapsible::{
        COLLAPSIBLE_PARTS, Collapsible, CollapsibleContent, CollapsibleContext, CollapsiblePart,
        CollapsibleRelationships, CollapsibleRoot, CollapsibleStateRequest, CollapsibleTrigger,
    },
    foundation::state::DataState,
};

#[component]
fn CollapsibleBasicOpenSample() -> Element {
    rsx! {
        CollapsibleRoot {
            id: "basic-open",
            default_open: true,
            CollapsibleTrigger {
                id: "basic-trigger",
                "Toggle"
            }
            CollapsibleContent {
                id: "basic-content",
                "Content Body"
            }
        }
    }
}

#[component]
fn CollapsibleBasicClosedSample() -> Element {
    rsx! {
        CollapsibleRoot {
            id: "basic-closed",
            default_open: false,
            CollapsibleTrigger {
                id: "closed-trigger",
                "Toggle"
            }
            CollapsibleContent {
                id: "closed-content",
                "Content Body"
            }
        }
    }
}

#[test]
fn test_collapsible_compound_parts_render_cleanly() {
    let mut dom = VirtualDom::new(CollapsibleBasicOpenSample);
    dom.rebuild_in_place();
}

#[test]
fn test_collapsible_closed_by_default_mounts_cleanly() {
    let mut dom = VirtualDom::new(CollapsibleBasicClosedSample);
    dom.rebuild_in_place();
}

#[derive(Clone, Default, PartialEq)]
struct CollapsibleProbeResults {
    root_state: Option<String>,
    root_disabled: Option<bool>,
    trigger_expanded: Option<String>,
    trigger_controls: Option<String>,
    trigger_state: Option<String>,
    trigger_disabled: Option<bool>,
    content_state: Option<String>,
    content_hidden: Option<bool>,
    content_disabled: Option<bool>,
    content_id: Option<String>,
}

#[component]
fn CollapsibleProbe(results: Rc<RefCell<CollapsibleProbeResults>>) -> Element {
    let ctx = use_context::<CollapsibleContext>();
    let runtime = ctx.runtime.read();
    let root = runtime.root();
    let trigger = runtime.trigger();
    let content = runtime.content();

    *results.borrow_mut() = CollapsibleProbeResults {
        root_state: Some(root.data_state_str().to_string()),
        root_disabled: Some(root.is_disabled()),
        trigger_expanded: Some(trigger.aria_expanded().to_string()),
        trigger_controls: trigger.aria_controls().map(ToString::to_string),
        trigger_state: Some(trigger.data_state_str().to_string()),
        trigger_disabled: Some(trigger.is_disabled()),
        content_state: Some(content.data_state_str().to_string()),
        content_hidden: Some(content.is_hidden()),
        content_disabled: Some(content.is_disabled()),
        content_id: Some(content.id().to_string()),
    };

    rsx! {}
}

#[component]
fn CollapsibleAriaHarness(
    is_open: bool,
    disabled: bool,
    results: Rc<RefCell<CollapsibleProbeResults>>,
) -> Element {
    rsx! {
        CollapsibleRoot {
            id: "test-col",
            default_open: is_open,
            disabled: disabled,
            CollapsibleTrigger {
                "Trigger"
            }
            CollapsibleContent {
                "Content"
            }
            CollapsibleProbe {
                results,
            }
        }
    }
}

#[test]
fn test_collapsible_aria_and_data_state_when_open() {
    let probe_out = Rc::new(RefCell::new(CollapsibleProbeResults::default()));
    let mut dom = VirtualDom::new_with_props(
        CollapsibleAriaHarness,
        CollapsibleAriaHarnessProps {
            is_open: true,
            disabled: false,
            results: probe_out.clone(),
        },
    );
    dom.rebuild_in_place();

    let res = probe_out.borrow();
    assert_eq!(res.root_state.as_deref(), Some("open"));
    assert_eq!(res.root_disabled, Some(false));
    assert_eq!(res.trigger_expanded.as_deref(), Some("true"));
    assert_eq!(res.trigger_state.as_deref(), Some("open"));
    assert_eq!(res.trigger_disabled, Some(false));
    assert_eq!(res.content_state.as_deref(), Some("open"));
    assert_eq!(res.content_hidden, Some(false));
    assert_eq!(res.content_disabled, Some(false));

    // ARIA controls links trigger to content ID when open
    assert_eq!(res.trigger_controls, res.content_id);
}

#[test]
fn test_collapsible_aria_and_data_state_when_closed() {
    let probe_out = Rc::new(RefCell::new(CollapsibleProbeResults::default()));
    let mut dom = VirtualDom::new_with_props(
        CollapsibleAriaHarness,
        CollapsibleAriaHarnessProps {
            is_open: false,
            disabled: false,
            results: probe_out.clone(),
        },
    );
    dom.rebuild_in_place();

    let res = probe_out.borrow();
    assert_eq!(res.root_state.as_deref(), Some("closed"));
    assert_eq!(res.root_disabled, Some(false));
    assert_eq!(res.trigger_expanded.as_deref(), Some("false"));
    assert_eq!(res.trigger_state.as_deref(), Some("closed"));
    assert_eq!(res.trigger_disabled, Some(false));
    assert_eq!(res.content_state.as_deref(), Some("closed"));
    assert_eq!(res.content_hidden, Some(true));
    assert_eq!(res.content_disabled, Some(false));

    // ARIA controls is omitted when closed and unmounted
    assert_eq!(res.trigger_controls, None);
}

#[component]
fn ToggleActionProbe(toggled_out: Rc<RefCell<bool>>) -> Element {
    let ctx = use_context::<CollapsibleContext>();
    let runtime = ctx.runtime.read();
    let rt = runtime.clone();

    use_hook(move || {
        rt.toggle();
        *toggled_out.borrow_mut() = rt.is_open();
    });

    rsx! {}
}

#[component]
fn CollapsibleToggleHarness(
    open_changed: Rc<RefCell<Vec<bool>>>,
    toggled_out: Rc<RefCell<bool>>,
) -> Element {
    let on_change = open_changed.clone();
    rsx! {
        CollapsibleRoot {
            default_open: false,
            on_open_change: move |next_open: bool| {
                on_change.borrow_mut().push(next_open);
            },
            CollapsibleTrigger { "Trigger" }
            CollapsibleContent { "Content" }
            ToggleActionProbe {
                toggled_out,
            }
        }
    }
}

#[test]
fn test_collapsible_toggle_updates_state_and_fires_on_open_change() {
    let open_changed = Rc::new(RefCell::new(Vec::new()));
    let toggled_out = Rc::new(RefCell::new(false));

    let mut dom = VirtualDom::new_with_props(
        CollapsibleToggleHarness,
        CollapsibleToggleHarnessProps {
            open_changed: open_changed.clone(),
            toggled_out: toggled_out.clone(),
        },
    );
    dom.rebuild_in_place();

    assert!(
        *toggled_out.borrow(),
        "toggling closed collapsible should make it open"
    );
    assert_eq!(
        *open_changed.borrow(),
        vec![true],
        "on_open_change should be called with true"
    );
}

#[component]
fn CollapsibleDisabledToggleHarness(
    open_changed: Rc<RefCell<Vec<bool>>>,
    toggled_out: Rc<RefCell<bool>>,
) -> Element {
    let on_change = open_changed.clone();
    rsx! {
        CollapsibleRoot {
            default_open: false,
            disabled: true,
            on_open_change: move |next_open: bool| {
                on_change.borrow_mut().push(next_open);
            },
            CollapsibleTrigger { "Trigger" }
            CollapsibleContent { "Content" }
            ToggleActionProbe {
                toggled_out,
            }
        }
    }
}

#[test]
fn test_collapsible_disabled_prevents_toggle() {
    let open_changed = Rc::new(RefCell::new(Vec::new()));
    let toggled_out = Rc::new(RefCell::new(false));

    let mut dom = VirtualDom::new_with_props(
        CollapsibleDisabledToggleHarness,
        CollapsibleDisabledToggleHarnessProps {
            open_changed: open_changed.clone(),
            toggled_out: toggled_out.clone(),
        },
    );
    dom.rebuild_in_place();

    assert!(
        !*toggled_out.borrow(),
        "disabled collapsible should remain closed"
    );
    assert!(
        open_changed.borrow().is_empty(),
        "on_open_change should not be called when disabled"
    );
}

#[component]
fn ChildMountProbe(mounted: Rc<RefCell<bool>>) -> Element {
    *mounted.borrow_mut() = true;
    rsx! { div { "Mounted Child" } }
}

#[component]
fn CollapsibleForceMountHarness(
    is_open: bool,
    force_mount: bool,
    child_mounted: Rc<RefCell<bool>>,
) -> Element {
    rsx! {
        CollapsibleRoot {
            default_open: is_open,
            CollapsibleTrigger { "Trigger" }
            CollapsibleContent {
                force_mount: force_mount,
                ChildMountProbe {
                    mounted: child_mounted,
                }
            }
        }
    }
}

#[test]
fn test_collapsible_force_mount_behavior() {
    // 1. Closed without force_mount: child NOT mounted
    let child_mounted_closed = Rc::new(RefCell::new(false));
    let mut dom1 = VirtualDom::new_with_props(
        CollapsibleForceMountHarness,
        CollapsibleForceMountHarnessProps {
            is_open: false,
            force_mount: false,
            child_mounted: child_mounted_closed.clone(),
        },
    );
    dom1.rebuild_in_place();
    assert!(
        !*child_mounted_closed.borrow(),
        "child must NOT be mounted when closed and force_mount is false"
    );

    // 2. Closed with force_mount: child IS mounted
    let child_mounted_forced = Rc::new(RefCell::new(false));
    let mut dom2 = VirtualDom::new_with_props(
        CollapsibleForceMountHarness,
        CollapsibleForceMountHarnessProps {
            is_open: false,
            force_mount: true,
            child_mounted: child_mounted_forced.clone(),
        },
    );
    dom2.rebuild_in_place();
    assert!(
        *child_mounted_forced.borrow(),
        "child MUST be mounted when force_mount is true even if closed"
    );

    // 3. Open without force_mount: child IS mounted
    let child_mounted_open = Rc::new(RefCell::new(false));
    let mut dom3 = VirtualDom::new_with_props(
        CollapsibleForceMountHarness,
        CollapsibleForceMountHarnessProps {
            is_open: true,
            force_mount: false,
            child_mounted: child_mounted_open.clone(),
        },
    );
    dom3.rebuild_in_place();
    assert!(
        *child_mounted_open.borrow(),
        "child MUST be mounted when open"
    );
}

#[test]
fn test_collapsible_state_request_transitions() {
    let req_open = CollapsibleStateRequest::Open;
    assert!(req_open.next_open(false));
    assert!(req_open.next_open(true));
    assert_eq!(req_open.data_state(false), DataState::Open);

    let req_close = CollapsibleStateRequest::Close;
    assert!(!req_close.next_open(true));
    assert!(!req_close.next_open(false));
    assert_eq!(req_close.data_state(true), DataState::Closed);

    let req_toggle = CollapsibleStateRequest::Toggle;
    assert!(req_toggle.next_open(false));
    assert!(!req_toggle.next_open(true));
}

#[test]
fn test_collapsible_parts_inventory() {
    assert_eq!(COLLAPSIBLE_PARTS.len(), 3);
    assert_eq!(CollapsiblePart::Root.as_str(), "root");
    assert_eq!(CollapsiblePart::Trigger.as_str(), "trigger");
    assert_eq!(CollapsiblePart::Content.as_str(), "content");
    assert_eq!(Collapsible::parts().len(), 3);
}

#[test]
fn test_collapsible_relationships_deterministic_ids() {
    let scope = monoxus::foundation::shared::ScopeHandle::root("collapsible-test").child("main");
    let relationships = CollapsibleRelationships::new(scope.clone());

    assert_eq!(relationships.scope(), &scope);
    assert_eq!(relationships.root_id(), scope.token());
    assert_eq!(relationships.trigger_id(), scope.qualify("trigger"));
    assert_eq!(relationships.content_id(), scope.qualify("content"));
}

#[component]
fn CollapsibleCallbackSample(call_count: Rc<RefCell<usize>>) -> Element {
    let call_count = call_count.clone();
    rsx! {
        CollapsibleRoot {
            id: "cb-root",
            CollapsibleTrigger {
                id: "cb-trigger",
                onclick: move |_evt: MouseEvent| {
                    *call_count.borrow_mut() += 1;
                },
                "Toggle"
            }
            CollapsibleContent {
                id: "cb-content",
                "Body"
            }
        }
    }
}

#[test]
fn test_collapsible_trigger_mouse_event_callback_contract() {
    let call_count = Rc::new(RefCell::new(0));
    let mut dom = VirtualDom::new_with_props(
        CollapsibleCallbackSample,
        CollapsibleCallbackSampleProps {
            call_count: call_count.clone(),
        },
    );
    dom.rebuild_in_place();
    assert_eq!(*call_count.borrow(), 0);
}

#[test]
fn test_collapsible_content_merge_global_attributes_vdom() {
    #[component]
    fn AttrsApp() -> Element {
        rsx! {
            CollapsibleRoot {
                id: "fm-api-3-col-root",
                default_open: true,
                CollapsibleTrigger { id: "fm-api-3-col-trig", "Toggle" }
                CollapsibleContent {
                    id: "fm-api-3-col-content",
                    class: "b",
                    style: "margin: 0",
                    attributes: vec![
                        Attribute::new("class", "a", None, false),
                        Attribute::new("style", "color: red", None, false),
                        Attribute {
                            name: "style",
                            value: dioxus::core::AttributeValue::None,
                            namespace: None,
                            volatile: false,
                        },
                        Attribute::new("background-color", "blue", Some("style"), false),
                    ],
                    "Body"
                }
            }
        }
    }

    let mut dom = VirtualDom::new(AttrsApp);
    dom.rebuild_in_place();
    dom.render_immediate(&mut dioxus::core::NoOpMutations);
}

#[test]
fn test_collapsible_content_id_clears_on_none_and_unmount_and_root_skips_unchanged_rerender() {
    use std::cell::Cell;

    #[derive(Clone)]
    struct RenderCounter(Rc<Cell<usize>>);
    impl PartialEq for RenderCounter {
        fn eq(&self, other: &Self) -> bool {
            Rc::ptr_eq(&self.0, &other.0)
        }
    }

    #[derive(Clone)]
    struct ContentIdSink(Rc<RefCell<Option<String>>>);
    impl PartialEq for ContentIdSink {
        fn eq(&self, other: &Self) -> bool {
            Rc::ptr_eq(&self.0, &other.0)
        }
    }

    #[component]
    fn CollapsibleRuntimeSubProbe(counter: RenderCounter) -> Element {
        let ctx = use_context::<CollapsibleContext>();
        let _rt = ctx.runtime.read();
        counter.0.set(counter.0.get() + 1);
        rsx! {}
    }

    #[component]
    fn CollapsibleContentIdProbe(sink: ContentIdSink) -> Element {
        let ctx = use_context::<CollapsibleContext>();
        *sink.0.borrow_mut() = ctx.content_id.read().clone();
        rsx! {}
    }

    #[component]
    fn CollapsibleL2Host(
        counter: RenderCounter,
        sink: ContentIdSink,
        tick_out: Rc<RefCell<Option<Signal<u32>>>>,
        id_out: Rc<RefCell<Option<Signal<Option<String>>>>>,
        mount_out: Rc<RefCell<Option<Signal<bool>>>>,
    ) -> Element {
        let tick = use_signal(|| 0_u32);
        let custom_id = use_signal(|| Some("custom-col-a".to_string()));
        let mount_content = use_signal(|| true);
        *tick_out.borrow_mut() = Some(tick);
        *id_out.borrow_mut() = Some(custom_id);
        *mount_out.borrow_mut() = Some(mount_content);
        let _ = tick();

        rsx! {
            CollapsibleRoot {
                id: "l2-col-root",
                default_open: true,
                CollapsibleTrigger { "Toggle" }
                if mount_content() {
                    CollapsibleContent {
                        id: custom_id(),
                        "Panel"
                    }
                }
                CollapsibleRuntimeSubProbe { counter }
                CollapsibleContentIdProbe { sink }
            }
        }
    }

    let counter = RenderCounter(Rc::new(Cell::new(0)));
    let sink = ContentIdSink(Rc::new(RefCell::new(None)));
    let tick_out = Rc::new(RefCell::new(None));
    let id_out = Rc::new(RefCell::new(None));
    let mount_out = Rc::new(RefCell::new(None));

    let mut dom = VirtualDom::new_with_props(
        CollapsibleL2Host,
        CollapsibleL2HostProps {
            counter: counter.clone(),
            sink: sink.clone(),
            tick_out: tick_out.clone(),
            id_out: id_out.clone(),
            mount_out: mount_out.clone(),
        },
    );
    dom.rebuild_in_place();
    dom.render_immediate(&mut dioxus::core::NoOpMutations);

    assert_eq!(counter.0.get(), 1);
    assert_eq!(sink.0.borrow().as_deref(), Some("custom-col-a"));

    // Unchanged parent re-render must not trigger redundant runtime_sig updates.
    let mut tick = tick_out.borrow().expect("tick captured");
    dom.in_scope(ScopeId::APP, || tick.set(1));
    dom.render_immediate(&mut dioxus::core::NoOpMutations);
    assert_eq!(
        counter.0.get(),
        1,
        "L-2: CollapsibleRoot unchanged parent re-render must not force child re-render"
    );

    // Changing CollapsibleContent props.id from Some -> None must clear ctx.content_id.
    let mut custom_id = id_out.borrow().expect("id signal captured");
    dom.in_scope(ScopeId::APP, || custom_id.set(None));
    dom.render_immediate(&mut dioxus::core::NoOpMutations);
    dom.render_immediate(&mut dioxus::core::NoOpMutations);
    assert_eq!(
        sink.0.borrow().as_deref(),
        None,
        "L-2: CollapsibleContent id Some->None must clear ctx.content_id"
    );

    // Setting a new custom id and unmounting CollapsibleContent must clear ctx.content_id on drop.
    dom.in_scope(ScopeId::APP, || {
        custom_id.set(Some("custom-col-b".to_string()))
    });
    dom.render_immediate(&mut dioxus::core::NoOpMutations);
    dom.render_immediate(&mut dioxus::core::NoOpMutations);
    assert_eq!(sink.0.borrow().as_deref(), Some("custom-col-b"));

    let mut mount_content = mount_out.borrow().expect("mount signal captured");
    dom.in_scope(ScopeId::APP, || mount_content.set(false));
    dom.render_immediate(&mut dioxus::core::NoOpMutations);
    dom.render_immediate(&mut dioxus::core::NoOpMutations);
    assert_eq!(
        sink.0.borrow().as_deref(),
        None,
        "L-2: unmounting CollapsibleContent must clear own ctx.content_id"
    );
}

#[cfg(feature = "native")]
mod native_tests {
    use super::*;
    use crate::common::native_fixture::*;
    use monoxus::accordion::{
        AccordionContent, AccordionHeader, AccordionItem, AccordionMode, AccordionRoot,
        AccordionTrigger,
    };

    #[component]
    fn NativeDisclosureAndAttrMergeScenario() -> Element {
        rsx! {
            div {
                CollapsibleRoot {
                    id: "fm-col-open-root",
                    default_open: true,
                    CollapsibleTrigger { id: "fm-col-open-trig", "Open" }
                    CollapsibleContent {
                        id: "fm-col-open-content",
                        class: "b",
                        style: "margin: 0",
                        attributes: vec![
                            Attribute::new("class", "a", None, false),
                            Attribute::new("style", "color: red", None, false),
                            Attribute {
                                name: "style",
                                value: dioxus::core::AttributeValue::None,
                                namespace: None,
                                volatile: false,
                            },
                            Attribute::new("padding", "4px", Some("style"), false),
                        ],
                        "Open Body"
                    }
                }
                CollapsibleRoot {
                    id: "fm-col-closed-root",
                    default_open: false,
                    CollapsibleTrigger { id: "fm-col-closed-trig", "Closed" }
                    CollapsibleContent {
                        id: "fm-col-closed-content",
                        "Unmounted Body"
                    }
                }
                CollapsibleRoot {
                    id: "fm-col-until-found-root",
                    default_open: false,
                    CollapsibleTrigger { id: "fm-col-uf-trig", "UF" }
                    CollapsibleContent {
                        id: "fm-col-uf-content",
                        force_mount: true,
                        hidden_until_found: true,
                        "Searchable Body"
                    }
                }
                AccordionRoot {
                    id: "fm-acc-root",
                    mode: AccordionMode::Single { collapsible: true },
                    default_value: "a".to_string(),
                    AccordionItem {
                        value: "a".to_string(),
                        AccordionHeader { AccordionTrigger { id: "fm-acc-trig-a", "A" } }
                        AccordionContent { "Body A" }
                    }
                    AccordionItem {
                        value: "b".to_string(),
                        AccordionHeader { AccordionTrigger { id: "fm-acc-trig-b", "B" } }
                        AccordionContent { "Body B" }
                    }
                }
            }
        }
    }

    #[test]
    fn test_native_disclosure_differences_mount_guard_and_attr_merge() {
        let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let harness = mount_native_scenario(NativeDisclosureAndAttrMergeScenario);

        // FM-API-3: CollapsibleContent merges class + style without ;; and keeps internal styles.
        assert_eq!(
            harness.attr("#fm-col-open-content", "class").as_deref(),
            Some("b a")
        );
        let merged_style = harness
            .attr("#fm-col-open-content", "style")
            .expect("CollapsibleContent style must exist");
        assert!(merged_style.contains("margin: 0"), "style={merged_style}");
        assert!(merged_style.contains("color: red"), "style={merged_style}");
        assert!(!merged_style.contains(";;"), "style={merged_style}");
        // FM-COL-2: declarative mount-open animation guard present on initial open mount.
        let guard_style = monoxus::foundation::shared::MOUNT_ANIMATION_GUARD_STYLE;
        assert!(
            merged_style.contains(guard_style),
            "default_open=true must include MOUNT_ANIMATION_GUARD_STYLE ({guard_style}) on initial render; got {merged_style}"
        );

        // FM-COL-2: CollapsibleContent unmounts when closed & !force_mount, and supports hidden="until-found".
        assert!(harness.query("#fm-col-closed-content").is_none());
        assert_eq!(
            harness.attr("#fm-col-uf-content", "hidden").as_deref(),
            Some("until-found")
        );

        // FM-COL-2: AccordionContent retains its <div hidden> shell when closed.
        let closed_acc = harness
            .query("[role=\"region\"][data-value=\"b\"]")
            .expect("AccordionContent must keep <div hidden> shell when closed");
        assert!(
            harness
                .base()
                .get_node(closed_acc)
                .unwrap()
                .attr("hidden".into())
                .is_some(),
            "Closed AccordionContent must carry hidden attribute"
        );
        let open_acc = harness
            .query("[role=\"region\"][data-value=\"a\"]")
            .expect("Open AccordionContent must mount");
        let open_acc_style = harness
            .base()
            .get_node(open_acc)
            .unwrap()
            .attr("style".into())
            .unwrap_or_default()
            .to_string();
        assert!(
            open_acc_style.contains(guard_style),
            "Initially open AccordionContent must include MOUNT_ANIMATION_GUARD_STYLE ({guard_style}); got {open_acc_style}"
        );
    }

    #[component]
    fn NativeForceMountHiddenScenario() -> Element {
        rsx! {
            div {
                CollapsibleRoot {
                    id: "fm-force-visible-root",
                    default_open: false,
                    CollapsibleTrigger { id: "fm-force-visible-trig", "Toggle Visible" }
                    CollapsibleContent {
                        id: "fm-force-visible-content",
                        force_mount: true,
                        hidden_until_found: false,
                        "CSS-clipped Preview"
                    }
                }
                CollapsibleRoot {
                    id: "fm-force-uf-root",
                    default_open: false,
                    CollapsibleTrigger { id: "fm-force-uf-trig", "Toggle Searchable" }
                    CollapsibleContent {
                        id: "fm-force-uf-content",
                        force_mount: true,
                        hidden_until_found: true,
                        "Searchable Preview"
                    }
                }
            }
        }
    }

    #[test]
    fn test_native_collapsible_force_mount_hidden_contract() {
        let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let harness = mount_native_scenario(NativeForceMountHiddenScenario);

        // (a) force_mount: true, hidden_until_found: false while closed renders content
        // with data-state="closed" and NO hidden attribute.
        assert!(
            harness.query("#fm-force-visible-content").is_some(),
            "force_mount content must render in DOM while closed"
        );
        assert_eq!(
            harness
                .attr("#fm-force-visible-content", "data-state")
                .as_deref(),
            Some("closed")
        );
        assert_eq!(
            harness.attr("#fm-force-visible-content", "hidden"),
            None,
            "force_mount && !hidden_until_found must omit hidden attribute while closed"
        );

        // (b) force_mount: true, hidden_until_found: true while closed keeps hidden="until-found".
        assert!(
            harness.query("#fm-force-uf-content").is_some(),
            "force_mount + hidden_until_found content must render in DOM while closed"
        );
        assert_eq!(
            harness.attr("#fm-force-uf-content", "data-state").as_deref(),
            Some("closed")
        );
        assert_eq!(
            harness.attr("#fm-force-uf-content", "hidden").as_deref(),
            Some("until-found")
        );
    }

    #[component]
    fn NativeDualTriggerReactiveScenario() -> Element {
        let mut scope_id = use_signal(|| "dual-initial".to_string());
        rsx! {
            div {
                button {
                    id: "switch-dual-scope",
                    onclick: move |_| scope_id.set("dual-updated".to_string()),
                    "Switch Scope"
                }
                CollapsibleRoot {
                    id: scope_id(),
                    default_open: true,
                    CollapsibleTrigger { class: "dual-trig-a", "Top Trigger" }
                    CollapsibleContent { class: "dual-content", "Collapsible Body" }
                    CollapsibleTrigger { class: "dual-trig-b", "Bottom Trigger" }
                }
            }
        }
    }

    #[test]
    fn test_native_collapsible_dual_triggers_distinct_reactive_ids() {
        let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let mut harness = mount_native_scenario(NativeDualTriggerReactiveScenario);

        let initial_scope =
            monoxus::foundation::shared::ScopeHandle::root("collapsible").child("dual-initial");
        let trig_a_initial = harness
            .attr(".dual-trig-a", "id")
            .expect("first trigger must have an id");
        let trig_b_initial = harness
            .attr(".dual-trig-b", "id")
            .expect("second trigger must have an id");
        let content_initial = harness
            .attr(".dual-content", "id")
            .expect("content must have an id");

        assert_eq!(trig_a_initial, initial_scope.qualify("trigger"));
        assert_eq!(trig_b_initial, initial_scope.qualify("trigger-1"));
        assert_ne!(trig_a_initial, trig_b_initial);
        assert_eq!(content_initial, initial_scope.qualify("content"));
        assert_eq!(
            harness.attr(".dual-trig-a", "aria-controls").as_deref(),
            Some(content_initial.as_str())
        );
        assert_eq!(
            harness.attr(".dual-trig-b", "aria-controls").as_deref(),
            Some(content_initial.as_str())
        );

        // Reactively update CollapsibleRoot.id and confirm both triggers + aria-controls update.
        click_and_pump(&mut harness, "#switch-dual-scope");

        let updated_scope =
            monoxus::foundation::shared::ScopeHandle::root("collapsible").child("dual-updated");
        let trig_a_updated = harness
            .attr(".dual-trig-a", "id")
            .expect("first trigger must keep an id after root id update");
        let trig_b_updated = harness
            .attr(".dual-trig-b", "id")
            .expect("second trigger must keep an id after root id update");
        let content_updated = harness
            .attr(".dual-content", "id")
            .expect("content must keep an id after root id update");

        assert_eq!(trig_a_updated, updated_scope.qualify("trigger"));
        assert_eq!(trig_b_updated, updated_scope.qualify("trigger-1"));
        assert_ne!(trig_a_updated, trig_b_updated);
        assert_eq!(content_updated, updated_scope.qualify("content"));
        assert_eq!(
            harness.attr(".dual-trig-a", "aria-controls").as_deref(),
            Some(content_updated.as_str())
        );
        assert_eq!(
            harness.attr(".dual-trig-b", "aria-controls").as_deref(),
            Some(content_updated.as_str())
        );
    }

    #[test]
    fn test_native_collapsible_apm_dec_03_transition_lifecycle_and_reopen_guard() {
        let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());

        const APM_COLLAPSIBLE_CSS: &str = r#"
            .apm-col-panel {
                overflow: hidden;
                width: 300px;
                box-sizing: border-box;
                height: var(--radix-collapsible-content-height);
                transition: height 200ms ease-out;
            }
            .apm-col-panel[data-starting-style],
            .apm-col-panel[data-ending-style] {
                height: 0;
            }
        "#;

        #[component]
        fn ApmCollapsibleScenario() -> Element {
            rsx! {
                style { "{APM_COLLAPSIBLE_CSS}" }
                CollapsibleRoot {
                    id: "apm-col-root".to_string(),
                    default_open: false,
                    CollapsibleTrigger {
                        id: "apm-col-trig".to_string(),
                        style: "width: 120px; height: 28px; display: block;",
                        "Toggle"
                    }
                    CollapsibleContent {
                        id: "apm-col-content".to_string(),
                        class: "apm-col-panel".to_string(),
                        div {
                            style: "height: 110px; width: 300px;",
                            "Collapsible Body"
                        }
                    }
                }
            }
        }

        let raw_click = |harness: &mut blitz_test_harness::Harness<dioxus_native_dom::DioxusDocument>| {
            let (x, y) = harness.center_of("#apm-col-trig");
            let event = blitz_test_harness::mouse_pointer_event(x, y);
            harness.dispatch(blitz_traits::events::UiEvent::untimed(
                blitz_traits::events::UiEventData::PointerDown(event.clone()),
            ));
            harness.dispatch(blitz_traits::events::UiEvent::untimed(
                blitz_traits::events::UiEventData::PointerUp(event),
            ));
            drain_polls_and_resolve(harness);
        };

        let mut harness = mount_native_scenario(ApmCollapsibleScenario);
        assert!(harness.query("#apm-col-content").is_none());

        // 1. Open from closed: Frame 0 has data-starting-style="" and measures 110px via measure_auto_height.
        raw_click(&mut harness);
        assert_eq!(
            harness.attr("#apm-col-content", "data-starting-style").as_deref(),
            Some("")
        );
        let open_style = harness.attr("#apm-col-content", "style").unwrap_or_default();
        assert!(
            open_style.contains("--radix-collapsible-content-height: 110px"),
            "CollapsibleContent must measure 110px under [data-starting-style] height:0, got: {open_style}"
        );

        // Settle past double-rAF + 200ms open transition -> `auto`.
        advance_frame_and_pump(&mut harness, 0.016);
        advance_frame_and_pump(&mut harness, 0.016);
        assert_eq!(harness.attr("#apm-col-content", "data-starting-style"), None);
        advance_frame_and_pump(&mut harness, 0.25);
        advance_frame_and_pump(&mut harness, 0.02);
        let settled_style = harness.attr("#apm-col-content", "style").unwrap_or_default();
        assert!(
            settled_style.contains("--radix-collapsible-content-height: auto"),
            "idle-open CollapsibleContent must settle to auto, got: {settled_style}"
        );

        // 2. Frame 0 close -> immediate reopen cancels deferred Ending with no stale unmount.
        raw_click(&mut harness);
        assert_eq!(harness.attr("#apm-col-content", "data-ending-style"), None);
        let snap_style = harness.attr("#apm-col-content", "style").unwrap_or_default();
        assert!(
            snap_style.contains("--radix-collapsible-content-height: 110px"),
            "Frame 0 close must snapshot 110px from auto, got: {snap_style}"
        );
        raw_click(&mut harness);
        advance_frame_and_pump(&mut harness, 0.016);
        advance_frame_and_pump(&mut harness, 0.016);
        advance_frame_and_pump(&mut harness, 0.25);
        assert!(
            harness.query("#apm-col-content").is_some(),
            "cancelled Frame 0 close must never unmount reopened CollapsibleContent"
        );
        assert_eq!(harness.attr("#apm-col-content", "data-ending-style"), None);

        // 2b. Frame 1 close -> reopen before 2nd rAF cancels deferred Ending with no stale unmount.
        raw_click(&mut harness);
        assert_eq!(harness.attr("#apm-col-content", "data-ending-style"), None);
        advance_frame_and_pump(&mut harness, 0.016);
        assert_eq!(
            harness.attr("#apm-col-content", "data-ending-style"),
            None,
            "Frame 1 deferred close must still hold data-ending-style absent"
        );
        raw_click(&mut harness);
        advance_frame_and_pump(&mut harness, 0.016);
        advance_frame_and_pump(&mut harness, 0.016);
        advance_frame_and_pump(&mut harness, 0.25);
        assert!(
            harness.query("#apm-col-content").is_some(),
            "cancelled Frame 1 close must never unmount reopened CollapsibleContent"
        );
        assert_eq!(harness.attr("#apm-col-content", "data-ending-style"), None);

        // 3. Full close: Frame 0 snapshots 110px, Frame 1 holds absent, Frame 2 sets data-ending-style="", completes unmount at 200ms.
        raw_click(&mut harness);
        assert_eq!(harness.attr("#apm-col-content", "data-ending-style"), None);
        advance_frame_and_pump(&mut harness, 0.016);
        assert_eq!(
            harness.attr("#apm-col-content", "data-ending-style"),
            None,
            "1st rAF keeps data-ending-style absent"
        );
        advance_frame_and_pump(&mut harness, 0.016);
        assert_eq!(
            harness.attr("#apm-col-content", "data-ending-style").as_deref(),
            Some("")
        );
        advance_frame_and_pump(&mut harness, 0.08);
        let h_mid = harness.layout_rect("#apm-col-content").height;
        assert!(
            h_mid > 1.0 && h_mid < 109.0,
            "expected intermediate close height 0 < h < 110, got {h_mid}"
        );
        advance_frame_and_pump(&mut harness, 0.20);
        assert!(
            harness.query("#apm-col-content").is_none(),
            "CollapsibleContent must unmount after 200ms close transition completes"
        );
    }
}
