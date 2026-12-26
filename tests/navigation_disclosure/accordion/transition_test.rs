//! Headless Native Accordion Transition Lifecycle Test
//!
//! Verifies that AccordionPanel retains its DOM element in [data-state="closed"]
//! during CSS height transition, and only applies `hidden: true` when
//! Oxidase / Blitz Native dispatches the TransitionEnd event without wall-clock sleeps.

use crate::common;
use common::native_fixture::*;
use dioxus::prelude::*;
use monoxus_dom_navigation::accordion::*;

#[test]
fn test_native_accordion_height_transition_lifecycle() {
    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());

    fn accordion_scenario() -> Element {
        rsx! {
            style {
                r#"
                .accordion-content[data-state='open'] {{
                    height: 100px;
                    transition: height 200ms ease;
                }}
                .accordion-content[data-state='closed'] {{
                    height: 0px;
                    transition: height 200ms ease;
                }}
                "#
            }
            AccordionRoot {
                mode: AccordionMode::Single { collapsible: true },
                default_value: Some("item-1".to_string()),
                AccordionItem {
                    value: "item-1".to_string(),
                    AccordionHeader {
                        AccordionTrigger {
                            id: "trigger-1".to_string(),
                            "Trigger 1"
                        }
                    }
                    AccordionPanel {
                        keep_mounted: true,
                        class: "accordion-content".to_string(),
                        div {
                            id: "inner-content",
                            "Accordion Content Body"
                        }
                    }
                }
            }
        }
    }

    let mut harness = mount_native_scenario(accordion_scenario);

    // Initial state: Item 1 is open, hidden attribute is false / None
    let content_node_id = harness
        .query(".accordion-content")
        .expect("Content node must be mounted");
    {
        let base = harness.base();
        let content_node = base.get_node(content_node_id).expect("Node exists");
        assert_eq!(content_node.attr("data-state".into()), Some("open"));
        assert_eq!(
            content_node.attr(blitz_dom::local_name!("hidden")),
            None,
            "Must not be hidden when open"
        );
    }

    // Click trigger to initiate close
    click_and_pump(&mut harness, "#trigger-1");

    // Immediately after click: data-state becomes 'closed', but DOM node is STILL retained and NOT hidden!
    let content_node_id = harness
        .query(".accordion-content")
        .expect("Content node must be retained during transition");
    {
        let base = harness.base();
        let content_node = base.get_node(content_node_id).expect("Node exists");
        assert_eq!(content_node.attr("data-state".into()), Some("closed"));
        assert_eq!(
            content_node.attr(blitz_dom::local_name!("hidden")),
            None,
            "Content must NOT receive hidden attribute while height transition is running"
        );
    }

    // Advance 1 frame so symmetric 2-rAF deferred ending commits `Ending` and arms exit watcher,
    // then advance virtual monotonic animation clock by 0.25s (past the 200ms transition duration)
    advance_frame_and_pump(&mut harness, 0.016);
    advance_frame_and_pump(&mut harness, 0.25);

    // After TransitionEnd: hidden attribute is now applied!
    let content_node_id = harness
        .query(".accordion-content")
        .expect("Content node in DOM");
    {
        let base = harness.base();
        let content_node = base.get_node(content_node_id).expect("Node exists");
        assert_eq!(
            content_node.attr(blitz_dom::local_name!("hidden")),
            Some("true"),
            "Content must receive hidden attribute after TransitionEnd event completes"
        );
    }
}

fn raw_click_frame_zero(harness: &mut blitz_test_harness::Harness<dioxus_native_dom::DioxusDocument>, selector: &str) {
    let (x, y) = harness.center_of(selector);
    let event = blitz_test_harness::mouse_pointer_event(x, y);
    harness.dispatch(blitz_traits::events::UiEvent::untimed(
        blitz_traits::events::UiEventData::PointerDown(event.clone()),
    ));
    harness.dispatch(blitz_traits::events::UiEvent::untimed(
        blitz_traits::events::UiEventData::PointerUp(event),
    ));
    drain_polls_and_resolve(harness);
}

#[test]
fn test_native_accordion_apm_dec_03_deferred_ending_auto_and_mid_flight_reversal() {
    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());

    const APM_ACCORDION_CSS: &str = r#"
        .apm-acc-panel {
            overflow: hidden;
            width: 320px;
            box-sizing: border-box;
            height: var(--radix-accordion-content-height);
            transition: height 200ms ease-out;
        }
        .apm-acc-panel[data-starting-style],
        .apm-acc-panel[data-ending-style] {
            height: 0;
        }
    "#;

    #[component]
    fn ApmAccordionScenario() -> Element {
        let mut item1_height = use_signal(|| 100_u32);
        rsx! {
            style { "{APM_ACCORDION_CSS}" }
            div {
                style: "width: 320px;",
                button {
                    id: "apm-grow-item1",
                    style: "width: 120px; height: 28px; display: block;",
                    onclick: move |_| item1_height.set(180),
                    "Grow Item 1"
                }
                AccordionRoot {
                    mode: AccordionMode::Multiple,
                    default_values: vec!["item-1".to_string()],
                    AccordionItem {
                        value: "item-1".to_string(),
                        AccordionHeader {
                            AccordionTrigger {
                                id: "apm-trigger-1".to_string(),
                                style: "width: 120px; height: 28px; display: block;",
                                "Trigger 1"
                            }
                        }
                        AccordionPanel {
                        keep_mounted: true,
                            class: "apm-acc-panel apm-panel-1".to_string(),
                            div {
                                style: "height: {item1_height}px; width: 320px;",
                                "Item 1 Body"
                            }
                        }
                    }
                    AccordionItem {
                        value: "item-2".to_string(),
                        AccordionHeader {
                            AccordionTrigger {
                                id: "apm-trigger-2".to_string(),
                                style: "width: 120px; height: 28px; display: block;",
                                "Trigger 2"
                            }
                        }
                        AccordionPanel {
                        keep_mounted: true,
                            class: "apm-acc-panel apm-panel-2".to_string(),
                            div {
                                style: "height: 120px; width: 320px;",
                                "Item 2 Body"
                            }
                        }
                    }
                }
            }
        }
    }

    let mut harness = mount_native_scenario(ApmAccordionScenario);

    // -------------------------------------------------------------------------
    // 1. Initial `default_values` open item: Idle, no starting/ending style,
    //    `--radix-accordion-content-height: auto`, zero mount animation, and
    //    unclipped dynamic content growth (`shadcn-ui/ui#10336`).
    // -------------------------------------------------------------------------
    assert_eq!(harness.attr(".apm-panel-1", "data-starting-style"), None);
    assert_eq!(harness.attr(".apm-panel-1", "data-ending-style"), None);
    let init_style_1 = harness.attr(".apm-panel-1", "style").unwrap_or_default();
    assert!(
        init_style_1.contains("--radix-accordion-content-height: auto"),
        "default_values initial open must emit auto height, got: {init_style_1}"
    );
    assert!(
        init_style_1.contains(monoxus::foundation::shared::MOUNT_ANIMATION_GUARD_STYLE),
        "default_values initial open must include mount animation guard, got: {init_style_1}"
    );
    assert!(
        (harness.layout_rect(".apm-panel-1").height - 100.0).abs() < 0.5,
        "initial open height must match content 100px"
    );

    // Dynamic growth while idle-open (`auto`) must expand freely to 180px without clipping.
    click_and_pump(&mut harness, "#apm-grow-item1");
    assert!(
        (harness.layout_rect(".apm-panel-1").height - 180.0).abs() < 0.5,
        "idle-open auto height must grow unclipped to 180px, got {}",
        harness.layout_rect(".apm-panel-1").height
    );

    // -------------------------------------------------------------------------
    // 2. `closed -> open` on item-2:
    //    Frame 0 mounts with `data-starting-style=""` (`height: 0`) yet measures
    //    natural `120px` via `measure_auto_height`; double-rAF removes
    //    `data-starting-style` (`0px -> 120px`); completion settles to `auto`.
    // -------------------------------------------------------------------------
    raw_click_frame_zero(&mut harness, "#apm-trigger-2");
    assert_eq!(
        harness.attr(".apm-panel-2", "data-starting-style").as_deref(),
        Some(""),
        "closed -> open Frame 0 must emit data-starting-style=\"\""
    );
    assert_eq!(harness.attr(".apm-panel-2", "data-ending-style"), None);
    let open_f0_style = harness.attr(".apm-panel-2", "style").unwrap_or_default();
    assert!(
        open_f0_style.contains("--radix-accordion-content-height: 120px"),
        "closed -> open must measure 120px despite [data-starting-style] height:0, got: {open_f0_style}"
    );
    assert!(
        harness.layout_rect(".apm-panel-2").height < 1.0,
        "Frame 0 [data-starting-style] must hold rendered height at 0px, got {}",
        harness.layout_rect(".apm-panel-2").height
    );

    // Single-rAF enter on native (enter_frame_count() == 1) transitions Starting -> Idle,
    // removing `data-starting-style` and starting the 0->120px transition.
    advance_frame_and_pump(&mut harness, 0.016);
    assert_eq!(
        harness.attr(".apm-panel-2", "data-starting-style"),
        None,
        "1st rAF removes data-starting-style on native"
    );

    // Mid-open (~80ms): interpolating 0 < h < 120, var stays 120px while transitioning.
    advance_frame_and_pump(&mut harness, 0.08);
    let h_open_mid = harness.layout_rect(".apm-panel-2").height;
    assert!(
        h_open_mid > 1.0 && h_open_mid < 119.0,
        "expected intermediate open transition height 0 < h < 120, got {h_open_mid}"
    );
    let open_mid_style = harness.attr(".apm-panel-2", "style").unwrap_or_default();
    assert!(
        open_mid_style.contains("--radix-accordion-content-height: 120px"),
        "height var must remain 120px during open transition, got: {open_mid_style}"
    );

    // Past 200ms: open transition finishes and resets height var to `auto`.
    advance_frame_and_pump(&mut harness, 0.18);
    advance_frame_and_pump(&mut harness, 0.02);
    let open_idle_style = harness.attr(".apm-panel-2", "style").unwrap_or_default();
    assert!(
        open_idle_style.contains("--radix-accordion-content-height: auto"),
        "open completion must reset height var to auto, got: {open_idle_style}"
    );
    assert!(
        (harness.layout_rect(".apm-panel-2").height - 120.0).abs() < 0.5,
        "settled idle-open height must be 120px"
    );

    // -------------------------------------------------------------------------
    // 3. `open (idle, auto) -> closed`:
    //    Frame 0 snapshots `120px` synchronously while `data-ending-style` is still
    //    absent; Frame 1 keeps `data-ending-style` absent (symmetric 2-rAF defer);
    //    Frame 2 commits `data-ending-style=""` and transitions `120px -> 0px`.
    // -------------------------------------------------------------------------
    raw_click_frame_zero(&mut harness, "#apm-trigger-2");
    assert_eq!(
        harness.attr(".apm-panel-2", "hidden"),
        None,
        "Frame 0 close must remain visible"
    );
    assert_eq!(
        harness.attr(".apm-panel-2", "data-ending-style"),
        None,
        "Frame 0 deferred close must NOT emit data-ending-style yet"
    );
    let close_f0_style = harness.attr(".apm-panel-2", "style").unwrap_or_default();
    assert!(
        close_f0_style.contains("--radix-accordion-content-height: 120px"),
        "Frame 0 close must synchronously snapshot 120px from auto, got: {close_f0_style}"
    );

    // Frame 1: symmetric 1-rAF native defer commits `data-ending-style=""` and starts 120px -> 0px transition.
    advance_frame_and_pump(&mut harness, 0.016);
    assert_eq!(
        harness.attr(".apm-panel-2", "data-ending-style").as_deref(),
        Some(""),
        "Frame 1 close must emit data-ending-style=\"\" on native"
    );
    assert_eq!(harness.attr(".apm-panel-2", "hidden"), None);

    // Mid-close (~80ms): interpolating smoothly 0 < h < 120.
    advance_frame_and_pump(&mut harness, 0.08);
    let h_close_mid = harness.layout_rect(".apm-panel-2").height;
    assert!(
        h_close_mid > 1.0 && h_close_mid < 119.0,
        "expected intermediate close height 0 < h < 120, got {h_close_mid}"
    );

    // Past 200ms: TransitionEnd applies `hidden` and clears `data-ending-style`.
    advance_frame_and_pump(&mut harness, 0.20);
    assert_eq!(
        harness.attr(".apm-panel-2", "hidden").as_deref(),
        Some("true"),
        "closed item must apply hidden after 200ms close transition completes"
    );
    assert_eq!(harness.attr(".apm-panel-2", "data-ending-style"), None);

    // -------------------------------------------------------------------------
    // 4. Mid-open close (`closed -> open -> closed` before 200ms):
    //    Preserves `120px`, commits `data-ending-style=""` without premature unmount,
    //    and reverses monotonically from `h_cur -> 0px` (no jump to 120px).
    // -------------------------------------------------------------------------
    raw_click_frame_zero(&mut harness, "#apm-trigger-2");
    advance_frame_and_pump(&mut harness, 0.016);
    advance_frame_and_pump(&mut harness, 0.016);
    advance_frame_and_pump(&mut harness, 0.07);
    let h_mid_open = harness.layout_rect(".apm-panel-2").height;
    assert!(
        h_mid_open > 1.0 && h_mid_open < 115.0,
        "expected mid-open height 0 < h < 115, got {h_mid_open}"
    );

    // Interrupt mid-open with close click.
    raw_click_frame_zero(&mut harness, "#apm-trigger-2");
    assert_eq!(harness.attr(".apm-panel-2", "data-ending-style"), None);
    let interrupt_f0_style = harness.attr(".apm-panel-2", "style").unwrap_or_default();
    assert!(
        interrupt_f0_style.contains("--radix-accordion-content-height: 120px"),
        "mid-open close Frame 0 must preserve 120px, got: {interrupt_f0_style}"
    );

    // Frame 1 commits `data-ending-style=""` on native without premature unmount.
    advance_frame_and_pump(&mut harness, 0.016);
    assert_eq!(
        harness.attr(".apm-panel-2", "data-ending-style").as_deref(),
        Some("")
    );
    assert_eq!(
        harness.attr(".apm-panel-2", "hidden"),
        None,
        "mid-open close must NOT prematurely hide on Frame 1 reversal"
    );
    let h_rev_start = harness.layout_rect(".apm-panel-2").height;
    assert!(
        h_rev_start < 119.0,
        "mid-open reversal must not jump to full 120px, got {h_rev_start}"
    );

    // Advance 50ms into reversed close: height must decrease monotonically toward 0.
    advance_frame_and_pump(&mut harness, 0.05);
    let h_rev_50 = harness.layout_rect(".apm-panel-2").height;
    assert!(
        h_rev_50 < h_rev_start,
        "reversed close height must decrease monotonically ({h_rev_50} < {h_rev_start})"
    );

    // -------------------------------------------------------------------------
    // 5. Mid-close reopen (`open -> closed -> open` mid-exit) AND Frame 0 reopen:
    //    Mid-exit reopen from `Ending` enters `Starting` (2-rAF lockstep symmetry
    //    with sibling `defer_ending`), preserves `Measured` height without a `0s`
    //    re-measure reset, transitions `Starting -> Idle` after 2 rAFs, and never
    //    fires a stale close unmount.
    // -------------------------------------------------------------------------
    raw_click_frame_zero(&mut harness, "#apm-trigger-2");
    assert_eq!(
        harness.attr(".apm-panel-2", "data-ending-style"),
        None,
        "mid-close reopen must immediately remove data-ending-style"
    );
    assert_eq!(
        harness.attr(".apm-panel-2", "data-starting-style").as_deref(),
        Some(""),
        "mid-close reopen from Ending must enter Starting (2-rAF symmetry with defer_ending)"
    );
    assert_eq!(harness.attr(".apm-panel-2", "hidden"), None);
    let reopen_f0_style = harness.attr(".apm-panel-2", "style").unwrap_or_default();
    assert!(
        reopen_f0_style.contains("--radix-accordion-content-height: 120px"),
        "mid-close reopen must preserve Measured 120px height without 0s reset, got: {reopen_f0_style}"
    );
    assert!(
        !reopen_f0_style.contains("transition-duration: 0s"),
        "mid-close reopen must not flash transition-duration: 0s, got: {reopen_f0_style}"
    );

    // Single-rAF enter on native (enter_frame_count() == 1) completes `Starting -> Idle`.
    advance_frame_and_pump(&mut harness, 0.016);
    assert_eq!(
        harness.attr(".apm-panel-2", "data-starting-style"),
        None,
        "1st rAF of mid-close reopen transitions Starting -> Idle on native"
    );

    // Advance well past 200ms: stale close must NEVER hide the reopened panel; settles to `auto` at 120px.
    advance_frame_and_pump(&mut harness, 0.25);
    advance_frame_and_pump(&mut harness, 0.05);
    assert_eq!(
        harness.attr(".apm-panel-2", "hidden"),
        None,
        "reopened panel must remain visible (no stale unmount)"
    );
    assert!(
        (harness.layout_rect(".apm-panel-2").height - 120.0).abs() < 0.5,
        "reopened panel must settle at 120px, got {}",
        harness.layout_rect(".apm-panel-2").height
    );
    let reopened_idle_style = harness.attr(".apm-panel-2", "style").unwrap_or_default();
    assert!(
        reopened_idle_style.contains("--radix-accordion-content-height: auto"),
        "reopened panel must settle back to auto, got: {reopened_idle_style}"
    );

    // Frame 0 reopen race: close -> reopen BEFORE Frame 1 fires -> deferred Ending is cancelled cleanly in Idle.
    raw_click_frame_zero(&mut harness, "#apm-trigger-2");
    assert_eq!(harness.attr(".apm-panel-2", "data-ending-style"), None);
    raw_click_frame_zero(&mut harness, "#apm-trigger-2");
    assert_eq!(
        harness.attr(".apm-panel-2", "data-starting-style"),
        None,
        "Frame 0 reopen before commit_ending_phase must stay Idle without flashing data-starting-style"
    );
    advance_frame_and_pump(&mut harness, 0.016);
    advance_frame_and_pump(&mut harness, 0.016);
    advance_frame_and_pump(&mut harness, 0.25);
    assert_eq!(
        harness.attr(".apm-panel-2", "data-ending-style"),
        None,
        "cancelled Frame 0 close must never emit stale data-ending-style"
    );
    assert_eq!(
        harness.attr(".apm-panel-2", "hidden"),
        None,
        "cancelled Frame 0 close must never unmount reopened panel"
    );

    // Frame 1 reopen race: close -> 1st rAF (Ending commits on native) -> reopen -> stays open permanently.
    raw_click_frame_zero(&mut harness, "#apm-trigger-2");
    assert_eq!(harness.attr(".apm-panel-2", "data-ending-style"), None);
    advance_frame_and_pump(&mut harness, 0.016);
    assert_eq!(
        harness.attr(".apm-panel-2", "data-ending-style").as_deref(),
        Some(""),
        "Frame 1 native deferred close must commit data-ending-style=\"\""
    );
    raw_click_frame_zero(&mut harness, "#apm-trigger-2");
    advance_frame_and_pump(&mut harness, 0.016);
    advance_frame_and_pump(&mut harness, 0.016);
    advance_frame_and_pump(&mut harness, 0.25);
    assert_eq!(
        harness.attr(".apm-panel-2", "data-ending-style"),
        None,
        "cancelled Frame 1 close must never emit stale data-ending-style"
    );
    assert_eq!(
        harness.attr(".apm-panel-2", "hidden"),
        None,
        "cancelled Frame 1 close must never unmount reopened panel"
    );
    assert!(
        (harness.layout_rect(".apm-panel-2").height - 120.0).abs() < 0.5,
        "Frame 1 reopened panel must stay open at 120px, got {}",
        harness.layout_rect(".apm-panel-2").height
    );
}

#[test]
fn test_native_accordion_simultaneous_equal_height_keeps_third_item_stationary() {
    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());

    const SIM_ACCORDION_CSS: &str = r#"
        h3 {
            margin: 0;
            padding: 0;
        }
        .sim-acc-trigger {
            width: 320px;
            height: 28px;
            display: block;
            margin: 0;
            padding: 0;
            border: 0;
            box-sizing: border-box;
        }
        .sim-acc-panel {
            overflow: hidden;
            width: 320px;
            box-sizing: border-box;
            height: var(--radix-accordion-content-height);
            transition: height 200ms ease-out;
        }
        .sim-acc-panel[data-starting-style],
        .sim-acc-panel[data-ending-style] {
            height: 0;
        }
        .sim-acc-body {
            height: 120px;
            width: 320px;
        }
    "#;

    #[component]
    fn SimultaneousAccordionScenario() -> Element {
        rsx! {
            style { "{SIM_ACCORDION_CSS}" }
            div {
                style: "width: 320px;",
                AccordionRoot {
                    mode: AccordionMode::Single { collapsible: true },
                    default_value: Some("item-1".to_string()),
                    AccordionItem {
                        value: "item-1".to_string(),
                        AccordionHeader {
                            AccordionTrigger {
                                id: "sim-trigger-1".to_string(),
                                class: "sim-acc-trigger".to_string(),
                                "Trigger 1"
                            }
                        }
                        AccordionPanel {
                        keep_mounted: true,
                            class: "sim-acc-panel sim-panel-1".to_string(),
                            div { class: "sim-acc-body", "Item 1 Body" }
                        }
                    }
                    AccordionItem {
                        value: "item-2".to_string(),
                        AccordionHeader {
                            AccordionTrigger {
                                id: "sim-trigger-2".to_string(),
                                class: "sim-acc-trigger".to_string(),
                                "Trigger 2"
                            }
                        }
                        AccordionPanel {
                        keep_mounted: true,
                            class: "sim-acc-panel sim-panel-2".to_string(),
                            div { class: "sim-acc-body", "Item 2 Body" }
                        }
                    }
                    AccordionItem {
                        value: "item-3".to_string(),
                        AccordionHeader {
                            AccordionTrigger {
                                id: "sim-trigger-3".to_string(),
                                class: "sim-acc-trigger".to_string(),
                                "Trigger 3"
                            }
                        }
                        AccordionPanel {
                        keep_mounted: true,
                            class: "sim-acc-panel sim-panel-3".to_string(),
                            div { class: "sim-acc-body", "Item 3 Body" }
                        }
                    }
                }
            }
        }
    }

    let mut harness = mount_native_scenario(SimultaneousAccordionScenario);

    let item3_top_0 = harness.layout_rect("#sim-trigger-3").y;
    assert!(
        (harness.layout_rect(".sim-panel-1").height - 120.0).abs() < 0.5,
        "initial item-1 height must be 120px"
    );

    let assert_invariant = |h: &blitz_test_harness::Harness<dioxus_native_dom::DioxusDocument>,
                            label: &str| {
        let item3_top = h.layout_rect("#sim-trigger-3").y;
        let h1 = if h.attr(".sim-panel-1", "hidden").is_some() {
            0.0
        } else {
            h.layout_rect(".sim-panel-1").height
        };
        let h2 = if h.attr(".sim-panel-2", "hidden").is_some() {
            0.0
        } else {
            h.layout_rect(".sim-panel-2").height
        };
        assert!(
            (item3_top - item3_top_0).abs() < 0.5,
            "[{label}] item-3 shifted: top={item3_top} vs baseline={item3_top_0} (h1={h1}, h2={h2})"
        );
        assert!(
            ((h1 + h2) - 120.0).abs() < 0.5,
            "[{label}] h1 + h2 drifted from 120px: h1={h1}, h2={h2}, sum={}",
            h1 + h2
        );
    };

    // 1. Toggle item-1 -> item-2: verify symmetric 1-rAF native lockstep & stationary item-3 at every tick.
    raw_click_frame_zero(&mut harness, "#sim-trigger-2");
    assert_eq!(harness.attr(".sim-panel-1", "data-ending-style"), None);
    assert_eq!(
        harness.attr(".sim-panel-2", "data-starting-style").as_deref(),
        Some("")
    );
    assert_invariant(&harness, "1->2 Frame 0");

    advance_frame_and_pump(&mut harness, 0.016);
    assert_eq!(
        harness.attr(".sim-panel-1", "data-ending-style").as_deref(),
        Some("")
    );
    assert_eq!(harness.attr(".sim-panel-2", "data-starting-style"), None);
    assert_invariant(&harness, "1->2 rAF #1");

    for (dt, label) in [
        (0.02, "1->2 20ms"),
        (0.03, "1->2 50ms"),
        (0.05, "1->2 100ms"),
        (0.05, "1->2 150ms"),
        (0.07, "1->2 220ms"),
    ] {
        advance_frame_and_pump(&mut harness, dt);
        assert_invariant(&harness, label);
    }
    assert_eq!(harness.attr(".sim-panel-1", "hidden").as_deref(), Some("true"));
    assert_eq!(harness.attr(".sim-panel-2", "hidden"), None);

    // 2. Toggle item-2 -> item-1: verify reverse symmetric lockstep & stationary item-3 at every tick.
    raw_click_frame_zero(&mut harness, "#sim-trigger-1");
    assert_eq!(harness.attr(".sim-panel-2", "data-ending-style"), None);
    assert_eq!(
        harness.attr(".sim-panel-1", "data-starting-style").as_deref(),
        Some("")
    );
    assert_invariant(&harness, "2->1 Frame 0");

    advance_frame_and_pump(&mut harness, 0.016);
    assert_eq!(
        harness.attr(".sim-panel-2", "data-ending-style").as_deref(),
        Some("")
    );
    assert_eq!(harness.attr(".sim-panel-1", "data-starting-style"), None);
    assert_invariant(&harness, "2->1 rAF #1");

    for (dt, label) in [
        (0.02, "2->1 20ms"),
        (0.03, "2->1 50ms"),
        (0.05, "2->1 100ms"),
        (0.05, "2->1 150ms"),
        (0.07, "2->1 220ms"),
    ] {
        advance_frame_and_pump(&mut harness, dt);
        assert_invariant(&harness, label);
    }
    assert_eq!(harness.attr(".sim-panel-2", "hidden").as_deref(), Some("true"));
    assert_eq!(harness.attr(".sim-panel-1", "hidden"), None);

    // 3. Rapid A -> B -> C -> A switching settles cleanly with no stuck/hidden state.
    raw_click_frame_zero(&mut harness, "#sim-trigger-2");
    advance_frame_and_pump(&mut harness, 0.016);
    raw_click_frame_zero(&mut harness, "#sim-trigger-3");
    advance_frame_and_pump(&mut harness, 0.05);
    raw_click_frame_zero(&mut harness, "#sim-trigger-1");
    advance_frame_and_pump(&mut harness, 0.016);
    advance_frame_and_pump(&mut harness, 0.016);
    advance_frame_and_pump(&mut harness, 0.25);
    advance_frame_and_pump(&mut harness, 0.05);

    assert_eq!(harness.attr(".sim-panel-1", "data-state").as_deref(), Some("open"));
    assert_eq!(harness.attr(".sim-panel-1", "hidden"), None);
    assert_eq!(harness.attr(".sim-panel-1", "data-starting-style"), None);
    assert_eq!(harness.attr(".sim-panel-1", "data-ending-style"), None);
    assert!(
        (harness.layout_rect(".sim-panel-1").height - 120.0).abs() < 0.5,
        "rapid A->B->C->A must settle item-1 open at 120px, got {}",
        harness.layout_rect(".sim-panel-1").height
    );
    let settled_style = harness.attr(".sim-panel-1", "style").unwrap_or_default();
    assert!(
        settled_style.contains("--radix-accordion-content-height: auto"),
        "rapid A->B->C->A must settle item-1 height var to auto, got: {settled_style}"
    );
    assert_eq!(harness.attr(".sim-panel-2", "data-state").as_deref(), Some("closed"));
    assert_eq!(harness.attr(".sim-panel-2", "hidden").as_deref(), Some("true"));
    assert_eq!(harness.attr(".sim-panel-3", "data-state").as_deref(), Some("closed"));
    assert_eq!(harness.attr(".sim-panel-3", "hidden").as_deref(), Some("true"));
}
