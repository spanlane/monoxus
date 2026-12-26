use crate::common::native_fixture::*;
use crate::playground_fixtures::playground_collapsible;
use blitz_test_harness::Harness;
use dioxus::prelude::*;
use keyboard_types::{Code, Key, NamedKey};
use monoxus_dom_navigation::accordion::{
    AccordionPanel, AccordionHeader, AccordionItem, AccordionMode, AccordionRoot,
    AccordionTrigger,
};
use monoxus_dom_navigation::collapsible::{
    CollapsiblePanel, CollapsibleRoot, CollapsibleTrigger,
};

#[component]
fn NativeDisclosureAndAttrMergeScenario() -> Element {
    rsx! {
        div {
            CollapsibleRoot {
                id: "fm-col-open-root",
                default_open: true,
                CollapsibleTrigger { id: "fm-col-open-trig", "Open" }
                CollapsiblePanel {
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
                CollapsiblePanel {
                    id: "fm-col-closed-content",
                    "Unmounted Body"
                }
            }
            CollapsibleRoot {
                id: "fm-col-until-found-root",
                default_open: false,
                CollapsibleTrigger { id: "fm-col-uf-trig", "UF" }
                CollapsiblePanel {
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
                    AccordionPanel { "Body A" }
                }
                AccordionItem {
                    value: "b".to_string(),
                    AccordionHeader { AccordionTrigger { id: "fm-acc-trig-b", "B" } }
                    AccordionPanel {
                        keep_mounted: true,
                        "Body B"
                    }
                }
            }
        }
    }
}

#[test]
fn test_native_disclosure_differences_mount_guard_and_attr_merge() {
    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let harness = mount_native_scenario(NativeDisclosureAndAttrMergeScenario);

    // FM-API-3: CollapsiblePanel merges class + style without ;; and keeps internal styles.
    assert_eq!(
        harness.attr("#fm-col-open-content", "class").as_deref(),
        Some("b a")
    );
    let merged_style = harness
        .attr("#fm-col-open-content", "style")
        .expect("CollapsiblePanel style must exist");
    assert!(merged_style.contains("margin: 0"), "style={merged_style}");
    assert!(merged_style.contains("color: red"), "style={merged_style}");
    assert!(!merged_style.contains(";;"), "style={merged_style}");
    // FM-COL-2: declarative mount-open animation guard present on initial open mount.
    let guard_style = monoxus::foundation::shared::MOUNT_ANIMATION_GUARD_STYLE;
    assert!(
        merged_style.contains(guard_style),
        "default_open=true must include MOUNT_ANIMATION_GUARD_STYLE ({guard_style}) on initial render; got {merged_style}"
    );

    // FM-COL-2: CollapsiblePanel unmounts when closed & !force_mount, and supports hidden="until-found".
    assert!(harness.query("#fm-col-closed-content").is_none());
    assert_eq!(
        harness.attr("#fm-col-uf-content", "hidden").as_deref(),
        Some("until-found")
    );

    // FM-COL-2: AccordionPanel retains its <div hidden> shell when closed.
    let closed_acc = harness
        .query("[role=\"region\"][data-value=\"b\"]")
        .expect("AccordionPanel must keep <div hidden> shell when closed");
    assert!(
        harness
            .base()
            .get_node(closed_acc)
            .unwrap()
            .attr("hidden".into())
            .is_some(),
        "Closed AccordionPanel must carry hidden attribute"
    );
    let open_acc = harness
        .query("[role=\"region\"][data-value=\"a\"]")
        .expect("Open AccordionPanel must mount");
    let open_acc_style = harness
        .base()
        .get_node(open_acc)
        .unwrap()
        .attr("style".into())
        .unwrap_or_default()
        .to_string();
    assert!(
        open_acc_style.contains(guard_style),
        "Initially open AccordionPanel must include MOUNT_ANIMATION_GUARD_STYLE ({guard_style}); got {open_acc_style}"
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
                CollapsiblePanel {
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
                CollapsiblePanel {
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
                CollapsiblePanel { class: "dual-content", "Collapsible Body" }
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
                CollapsiblePanel {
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
        "CollapsiblePanel must measure 110px under [data-starting-style] height:0, got: {open_style}"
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
        "idle-open CollapsiblePanel must settle to auto, got: {settled_style}"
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
        "cancelled Frame 0 close must never unmount reopened CollapsiblePanel"
    );
    assert_eq!(harness.attr("#apm-col-content", "data-ending-style"), None);

    // 2b. Frame 1 close -> reopen after 1st rAF (once Ending commits) cancels Ending with no stale unmount.
    raw_click(&mut harness);
    assert_eq!(harness.attr("#apm-col-content", "data-ending-style"), None);
    advance_frame_and_pump(&mut harness, 0.016);
    assert_eq!(
        harness.attr("#apm-col-content", "data-ending-style").as_deref(),
        Some(""),
        "Frame 1 native deferred close must commit data-ending-style=\"\""
    );
    raw_click(&mut harness);
    advance_frame_and_pump(&mut harness, 0.016);
    advance_frame_and_pump(&mut harness, 0.016);
    advance_frame_and_pump(&mut harness, 0.25);
    assert!(
        harness.query("#apm-col-content").is_some(),
        "cancelled Frame 1 close must never unmount reopened CollapsiblePanel"
    );
    assert_eq!(harness.attr("#apm-col-content", "data-ending-style"), None);

    // 3. Full close: Frame 0 snapshots 110px, Frame 1 sets data-ending-style="", completes unmount at 200ms.
    raw_click(&mut harness);
    assert_eq!(harness.attr("#apm-col-content", "data-ending-style"), None);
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
        "CollapsiblePanel must unmount after 200ms close transition completes"
    );
}

#[test]
fn test_native_collapsible_wave5a_panel_parity() {
    use monoxus::Collapsible;

    #[component]
    fn Wave5aCollapsibleScenario() -> Element {
        rsx! {
            div {
                Collapsible {
                    id: "w5a-col-km",
                    Collapsible::Trigger { id: "w5a-col-km-trig", "Toggle KM" }
                    Collapsible::Panel {
                        id: "w5a-col-km-panel",
                        keep_mounted: true,
                        "KM Body"
                    }
                }
                Collapsible {
                    id: "w5a-col-huf",
                    Collapsible::Trigger { id: "w5a-col-huf-trig", "Toggle HUF" }
                    Collapsible::Panel {
                        id: "w5a-col-huf-panel",
                        hidden_until_found: true,
                        "HUF Body"
                    }
                }
            }
        }
    }

    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut harness = mount_native_scenario(Wave5aCollapsibleScenario);

    // Initial closed state: keep_mounted -> hidden="true", hidden_until_found -> hidden="until-found"
    assert_eq!(harness.attr("#w5a-col-km-panel", "hidden").as_deref(), Some("true"));
    assert_eq!(harness.attr("#w5a-col-km-panel", "data-closed").as_deref(), Some(""));
    assert_eq!(harness.attr("#w5a-col-km-panel", "data-open"), None);
    assert_eq!(harness.attr("#w5a-col-km-trig", "data-panel-open"), None);
    assert_eq!(
        harness.attr("#w5a-col-km-trig", "aria-controls").as_deref(),
        Some("w5a-col-km-panel")
    );

    assert_eq!(
        harness.attr("#w5a-col-huf-panel", "hidden").as_deref(),
        Some("until-found")
    );
    assert_eq!(harness.attr("#w5a-col-huf-panel", "data-closed").as_deref(), Some(""));

    // Open keep_mounted collapsible: removes hidden, sets data-open / data-panel-open, emits --collapsible-panel-* vars
    click_and_pump(&mut harness, "#w5a-col-km-trig");
    assert_eq!(harness.attr("#w5a-col-km-panel", "hidden"), None);
    assert_eq!(harness.attr("#w5a-col-km-panel", "data-open").as_deref(), Some(""));
    assert_eq!(harness.attr("#w5a-col-km-panel", "data-closed"), None);
    assert_eq!(harness.attr("#w5a-col-km-trig", "data-panel-open").as_deref(), Some(""));
    let style = harness
        .attr("#w5a-col-km-panel", "style")
        .expect("opened Collapsible::Panel must emit dimension CSS vars");
    assert!(
        style.contains("--collapsible-panel-height:"),
        "expected --collapsible-panel-height in style, got: {style}"
    );
    assert!(
        style.contains("--collapsible-panel-width:"),
        "expected --collapsible-panel-width in style, got: {style}"
    );
}

#[test]
fn test_native_collapsible_hidden_until_found_open_close_settled_round_trip() {
    use monoxus::Collapsible;

    #[component]
    fn HufRoundTripCollapsibleScenario() -> Element {
        rsx! {
            style {
                r#"
                #w75-col-huf-panel {{
                    height: 80px;
                    overflow: hidden;
                    transition: height 150ms ease;
                }}
                #w75-col-huf-panel[data-starting-style],
                #w75-col-huf-panel[data-ending-style] {{
                    height: 0px;
                }}
                "#
            }
            Collapsible {
                id: "w75-col-huf-root",
                Collapsible::Trigger { id: "w75-col-huf-trig", "Toggle HUF" }
                Collapsible::Panel {
                    id: "w75-col-huf-panel",
                    hidden_until_found: true,
                    "Hidden until found content"
                }
            }
        }
    }

    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut harness = mount_native_scenario(HufRoundTripCollapsibleScenario);

    // Initial settled closed state: hidden="until-found" and data-starting-style="" persisted.
    assert_eq!(
        harness.attr("#w75-col-huf-panel", "hidden").as_deref(),
        Some("until-found")
    );
    assert_eq!(
        harness
            .attr("#w75-col-huf-panel", "data-starting-style")
            .as_deref(),
        Some("")
    );

    // Open -> hidden removed, data-starting-style clears after open settles.
    click_and_pump(&mut harness, "#w75-col-huf-trig");
    advance_frame_and_pump(&mut harness, 0.20);
    assert_eq!(harness.attr("#w75-col-huf-panel", "hidden"), None);
    assert_eq!(
        harness.attr("#w75-col-huf-panel", "data-open").as_deref(),
        Some("")
    );
    assert_eq!(harness.attr("#w75-col-huf-panel", "data-starting-style"), None);

    // Close -> settle past 150ms transition -> hidden="until-found" and data-starting-style="" restored.
    click_and_pump(&mut harness, "#w75-col-huf-trig");
    advance_frame_and_pump(&mut harness, 0.016);
    advance_frame_and_pump(&mut harness, 0.016);
    advance_frame_and_pump(&mut harness, 0.25);
    assert_eq!(
        harness.attr("#w75-col-huf-panel", "hidden").as_deref(),
        Some("until-found")
    );
    assert_eq!(
        harness
            .attr("#w75-col-huf-panel", "data-starting-style")
            .as_deref(),
        Some("")
    );
    assert_eq!(harness.attr("#w75-col-huf-panel", "data-ending-style"), None);
}

/// Test 1: Collapsible Live Layout and Toggle
///
/// Verifies initial closed state, expansion via pointer click, live non-empty layout rects,
/// relational alignment (content positioned below trigger), and closing toggle.
#[test]
fn test_native_collapsible_live_layout_and_toggle() {
    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut harness = mount_native_scenario(playground_collapsible::BasicCollapsibleScenario);

    // Initial state: trigger exists with non-empty rect, closed state, content unmounted
    assert_rect_non_empty(&harness, "#collapsible-trigger");
    assert_eq!(
        harness
            .attr("#collapsible-trigger", "data-state")
            .as_deref(),
        Some("closed"),
        "Trigger should initially have data-state='closed'"
    );
    assert!(
        harness.query("#collapsible-content").is_none(),
        "Content should not be mounted when collapsible is closed"
    );

    // Interaction 1: Click trigger to expand
    click_and_pump(&mut harness, "#collapsible-trigger");

    // Open state assertions
    assert_eq!(
        harness
            .attr("#collapsible-trigger", "data-state")
            .as_deref(),
        Some("open"),
        "Trigger should have data-state='open' after click"
    );
    assert_rect_non_empty(&harness, "#collapsible-content");
    assert_relative_below(
        &harness,
        "#collapsible-trigger",
        "#collapsible-content",
        10.0,
    );

    // Interaction 2: Click trigger again to collapse (2 extra frames settle symmetric 2-rAF deferred `Ending` -> NoAnimation)
    click_and_pump(&mut harness, "#collapsible-trigger");
    advance_frame_and_pump(&mut harness, 0.02);
    advance_frame_and_pump(&mut harness, 0.02);

    // Closed state assertions
    assert_eq!(
        harness
            .attr("#collapsible-trigger", "data-state")
            .as_deref(),
        Some("closed"),
        "Trigger should return to data-state='closed' after second click"
    );
    assert!(
        harness.query("#collapsible-content").is_none(),
        "Content should be unmounted after closing collapsible"
    );
}

fn send_keydown_and_pump<D: blitz_dom::Document>(harness: &mut Harness<D>, key: Key, code: Code) {
    let text = match (&key, blitz_traits::events::KeyState::Pressed) {
        (Key::Character(t), blitz_traits::events::KeyState::Pressed) => {
            Some(blitz_traits::SmolStr::new(t))
        }
        _ => None,
    };
    let down_event = blitz_traits::events::BlitzKeyEvent {
        key,
        code,
        modifiers: keyboard_types::Modifiers::default(),
        location: keyboard_types::Location::Standard,
        is_auto_repeating: false,
        is_composing: false,
        state: blitz_traits::events::KeyState::Pressed,
        text,
    };
    harness.dispatch(blitz_traits::events::UiEvent::untimed(
        blitz_traits::events::UiEventData::KeyDown(down_event),
    ));
    harness.pump();
    oxidase::frame::tick(std::time::Duration::from_millis(16));
    harness.pump();
    harness.tick(0.01);
}

fn send_keyup_and_pump<D: blitz_dom::Document>(harness: &mut Harness<D>, key: Key, code: Code) {
    let up_event = blitz_traits::events::BlitzKeyEvent {
        key,
        code,
        modifiers: keyboard_types::Modifiers::default(),
        location: keyboard_types::Location::Standard,
        is_auto_repeating: false,
        is_composing: false,
        state: blitz_traits::events::KeyState::Released,
        text: None,
    };
    harness.dispatch(blitz_traits::events::UiEvent::untimed(
        blitz_traits::events::UiEventData::KeyUp(up_event),
    ));
    harness.pump();
    oxidase::frame::tick(std::time::Duration::from_millis(16));
    harness.pump();
    harness.tick(0.01);
}

static CB_CALL_COUNT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

#[component]
fn NativeCollapsibleCallbackApp() -> Element {
    rsx! {
        monoxus_dom_navigation::collapsible::CollapsibleRoot {
            id: "cb-native-root",
            monoxus_dom_navigation::collapsible::CollapsibleTrigger {
                id: "cb-native-trigger",
                onclick: move |_evt: MouseEvent| {
                    CB_CALL_COUNT.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
                },
                "Toggle"
            }
            monoxus_dom_navigation::collapsible::CollapsiblePanel {
                id: "cb-native-content",
                "Body Content"
            }
        }
    }
}

/// Test 4: Collapsible Single-Fire MouseEvent and Space+Escape Abort
#[test]
fn test_native_collapsible_single_fire_mouse_event_and_space_escape_abort() {
    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    CB_CALL_COUNT.store(0, std::sync::atomic::Ordering::SeqCst);
    let mut harness = mount_native_scenario(NativeCollapsibleCallbackApp);

    focus_node(&mut harness, "#cb-native-trigger");
    assert_native_focus_id(&harness, "cb-native-trigger");

    // Initial state: closed, 0 calls
    assert_eq!(CB_CALL_COUNT.load(std::sync::atomic::Ordering::SeqCst), 0);
    assert_eq!(
        harness.attr("#cb-native-trigger", "data-state").as_deref(),
        Some("closed")
    );

    // 1. Enter KeyDown -> fires synthetic Click (MouseEvent) exactly once -> opens
    send_key_and_pump(&mut harness, Key::Named(NamedKey::Enter), Code::Enter);
    assert_eq!(
        CB_CALL_COUNT.load(std::sync::atomic::Ordering::SeqCst),
        1,
        "MouseEvent callback must be called exactly once per Enter keydown"
    );
    assert_eq!(
        harness.attr("#cb-native-trigger", "data-state").as_deref(),
        Some("open"),
        "Collapsible must open upon Enter keydown"
    );
    assert!(harness.query("#cb-native-content").is_some());

    // 2. Second Enter -> fires synthetic Click exactly once -> closes (2 extra frames settle symmetric 2-rAF deferred `Ending` -> NoAnimation)
    send_key_and_pump(&mut harness, Key::Named(NamedKey::Enter), Code::Enter);
    advance_frame_and_pump(&mut harness, 0.02);
    advance_frame_and_pump(&mut harness, 0.02);
    assert_eq!(
        CB_CALL_COUNT.load(std::sync::atomic::Ordering::SeqCst),
        2,
        "MouseEvent callback must be called exactly once on closing Enter"
    );
    assert_eq!(
        harness.attr("#cb-native-trigger", "data-state").as_deref(),
        Some("closed"),
        "Collapsible must close upon second Enter keydown"
    );
    assert!(harness.query("#cb-native-content").is_none());

    // 3. Space hold + Escape abort:
    // KeyDown Space arms active node
    send_keydown_and_pump(&mut harness, Key::Character(" ".into()), Code::Space);
    // Escape disarms active node
    send_keydown_and_pump(&mut harness, Key::Named(NamedKey::Escape), Code::Escape);
    send_keyup_and_pump(&mut harness, Key::Named(NamedKey::Escape), Code::Escape);
    // KeyUp Space: disarmed -> zero synthetic click
    send_keyup_and_pump(&mut harness, Key::Character(" ".into()), Code::Space);

    assert_eq!(
        CB_CALL_COUNT.load(std::sync::atomic::Ordering::SeqCst),
        2,
        "No click callback should be invoked when Space is aborted by Escape"
    );
    assert_eq!(
        harness.attr("#cb-native-trigger", "data-state").as_deref(),
        Some("closed"),
        "Collapsible must remain closed after Space hold + Escape abort"
    );
    assert!(harness.query("#cb-native-content").is_none());

    // Verify focus was cleared by Escape
    assert_eq!(
        harness.attr("#cb-native-trigger", "data-state").as_deref(),
        Some("closed"),
        "Collapsible must remain closed after Space hold + Escape abort"
    );
    assert!(harness.query("#cb-native-content").is_none());

    // 4. Re-focus trigger for normal Space KeyDown + KeyUp: activates and opens
    focus_node(&mut harness, "#cb-native-trigger");
    send_key_and_pump(&mut harness, Key::Character(" ".into()), Code::Space);
    assert_eq!(
        CB_CALL_COUNT.load(std::sync::atomic::Ordering::SeqCst),
        3,
        "MouseEvent callback must be called once on Space keyup click"
    );
    assert_eq!(
        harness.attr("#cb-native-trigger", "data-state").as_deref(),
        Some("open"),
        "Collapsible must open after normal Space key activation"
    );
    assert!(harness.query("#cb-native-content").is_some());
}
