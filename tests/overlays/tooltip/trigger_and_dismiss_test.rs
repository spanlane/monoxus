#![allow(unused_imports)]

use crate::common::native_fixture::*;
use crate::playground_fixtures::playground_tooltip;
use dioxus::prelude::*;
use keyboard_types::{Code, Key, NamedKey};
use monoxus::foundation::diagnostics::{DiagnosticKind, capture_diagnostics};
use monoxus_dom_overlays::tooltip::{TooltipArrow, TooltipPopup, TooltipPositioner, TooltipPortal, TooltipProvider, TooltipProviderContext, TooltipRoot, TooltipRootContext, TooltipTrigger};

#[test]
fn test_native_tooltip_trigger_and_arrow() {
    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());

    fn tooltip_test_scenario() -> Element {
        rsx! {
            playground_tooltip::TooltipPlayground {
                delay_duration_ms: 0,
                disable_hoverable_content: true,
            }
        }
    }

    let mut harness = mount_native_scenario(tooltip_test_scenario);

    // Assert trigger mounts #tooltip-trigger with valid bounds
    assert_rect_non_empty(&harness, "#tooltip-trigger");
    assert!(
        harness.query("#tooltip-content").is_none(),
        "Tooltip content should not be mounted initially"
    );

    // Trigger pointer enter / move on #tooltip-trigger with delay_duration_ms=0
    let (tx, ty) = harness.center_of("#tooltip-trigger");
    harness.move_mouse_to(tx, ty);
    // Pass 1: Trigger hover -> mounts DOM nodes in unpositioned state and registers next_frame()
    advance_frame_and_pump(&mut harness, 0.02);
    // Pass 2: next_frame() future resumes -> Floating UI calculates coordinates & arrow layout
    advance_frame_and_pump(&mut harness, 0.02);

    // Assert #tooltip-content and #tooltip-arrow mount with valid bounds
    assert!(
        harness.query("#tooltip-content").is_some(),
        "Tooltip content should mount after hover/focus and delay"
    );
    assert_rect_non_empty(&harness, "#tooltip-content");
    assert!(
        harness.query("#tooltip-arrow").is_some(),
        "Tooltip arrow should mount"
    );
    assert_rect_non_empty(&harness, "#tooltip-arrow");

    // Geometric alignment assertions:
    // 1. Tooltip is positioned above trigger (configured with PlacementSide::Top)
    assert_relative_above(&harness, "#tooltip-trigger", "#tooltip-content", 30.0);

    // 2. Tooltip arrow is contained within the horizontal bounds of the tooltip content
    let content_rect = harness.layout_rect("#tooltip-content");
    let arrow_rect = harness.layout_rect("#tooltip-arrow");
    assert!(
        arrow_rect.x >= content_rect.x - 5.0
            && arrow_rect.x + arrow_rect.width <= content_rect.x + content_rect.width + 5.0,
        "Tooltip arrow (x={}, w={}) must be horizontally within content bounds (x={}, w={})",
        arrow_rect.x,
        arrow_rect.width,
        content_rect.x,
        content_rect.width
    );

    // Interaction 2: Pointer leave dismisses tooltip
    harness.move_mouse_to(0.0, 0.0);
    harness.pump();
    harness.pump();
    // Advance past the 200ms monoxus-tooltip-content-out exit animation
    advance_frame_and_pump(&mut harness, 0.25);

    assert!(
        harness.query("#tooltip-content").is_none(),
        "Tooltip content should be unmounted after pointer leave"
    );
}

/// Test 3: Dialog and AlertDialog lifecycle
///
/// Verifies opening, overlay, focus trapping, focus restoration to trigger,
/// backdrop click dismiss (for Dialog) vs non-dismiss (for AlertDialog),
/// and Escape key handling.

#[test]
fn test_native_tooltip_space_enter_dismiss() {
    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());

    fn tooltip_dismiss_scenario() -> Element {
        rsx! {
            playground_tooltip::TooltipPlayground {
                delay_duration_ms: 0,
                disable_hoverable_content: true,
            }
        }
    }

    let mut harness = mount_native_scenario(tooltip_dismiss_scenario);

    // Open tooltip via mouse hover
    let (tx, ty) = harness.center_of("#tooltip-trigger");
    harness.move_mouse_to(tx, ty);
    advance_frame_and_pump(&mut harness, 0.02);
    advance_frame_and_pump(&mut harness, 0.02);

    assert!(
        harness.query("#tooltip-content").is_some(),
        "Tooltip must be open"
    );

    // Focus trigger and press Space -> dismisses open tooltip
    focus_node(&mut harness, "#tooltip-trigger");
    send_key_and_pump(&mut harness, Key::Character(" ".into()), Code::Space);
    advance_frame_and_pump(&mut harness, 0.25);

    assert!(
        harness.query("#tooltip-content").is_none(),
        "Tooltip must close upon Space key on TooltipTrigger"
    );
    assert_native_focus_id(&harness, "tooltip-trigger");

    // Re-open tooltip
    harness.move_mouse_to(0.0, 0.0);
    advance_frame_and_pump(&mut harness, 0.25);
    harness.move_mouse_to(tx, ty);
    advance_frame_and_pump(&mut harness, 0.02);
    advance_frame_and_pump(&mut harness, 0.02);

    assert!(harness.query("#tooltip-content").is_some());

    // Press Enter on focused trigger -> dismisses open tooltip
    focus_node(&mut harness, "#tooltip-trigger");
    send_key_and_pump(&mut harness, Key::Named(NamedKey::Enter), Code::Enter);
    advance_frame_and_pump(&mut harness, 0.25);

    assert!(
        harness.query("#tooltip-content").is_none(),
        "Tooltip must close upon Enter key on TooltipTrigger"
    );
    assert_native_focus_id(&harness, "tooltip-trigger");
}

/// Test 9: Popover & Dialog :focus-visible modality and pointer-dismiss focus restoration

#[test]
fn test_native_tooltip_custom_trigger_id_positioning_and_scroll_dismiss() {
    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());

    #[component]
    fn CustomIdsTooltipScrollScenario() -> Element {
        use monoxus_dom_overlays::tooltip::{TooltipPopup, TooltipPositioner, TooltipPortal, TooltipProvider, TooltipRoot, TooltipTrigger};
        rsx! {
            div {
                id: "tooltip-scroll-container",
                style: "width: 400px; height: 220px; overflow-y: auto; padding: 24px;",
                div {
                    style: "height: 80px;",
                    "Top spacer"
                }
                TooltipProvider {
                    delay_duration: 0,
                    disable_hoverable_content: true,
                    TooltipRoot {
                        id: "custom-guard-tt",
                        TooltipTrigger {
                            id: "custom-guard-trigger",
                            "Hover Custom Trigger"
                        }
                        TooltipPortal {
                            TooltipPositioner {
                                id: "custom-guard-positioner",
                                TooltipPopup {
                                    id: "custom-guard-content",
                                    "Custom Guard Tooltip"
                                }
                            }
                        }
                    }
                }
                div {
                    style: "height: 600px;",
                    "Bottom spacer"
                }
            }
        }
    }

    let mut harness = mount_native_scenario(CustomIdsTooltipScrollScenario);

    assert_rect_non_empty(&harness, "#custom-guard-trigger");
    assert!(
        harness.query("#custom-guard-content").is_none(),
        "Tooltip content should not be mounted initially"
    );

    // 1. Hovering custom trigger opens tooltip and positions content (no longer Measuring/hidden)
    let (tx, ty) = harness.center_of("#custom-guard-trigger");
    harness.move_mouse_to(tx, ty);
    advance_frame_and_pump(&mut harness, 0.02);
    advance_frame_and_pump(&mut harness, 0.02);

    assert!(
        harness.query("#custom-guard-content").is_some(),
        "Tooltip content should mount after hovering custom trigger ID"
    );
    assert_rect_non_empty(&harness, "#custom-guard-content");
    assert_eq!(
        harness
            .attr("#custom-guard-trigger", "aria-describedby")
            .as_deref(),
        Some("custom-guard-content")
    );

    let wrapper_style = harness
        .attr("#custom-guard-positioner", "style")
        .expect("TooltipPositioner should have a style attribute");
    assert!(
        wrapper_style.contains("visibility: visible;"),
        "Positioned tooltip wrapper must transition out of Measuring to visibility: visible, got: {wrapper_style}"
    );
    assert!(
        !wrapper_style.contains("visibility: hidden;"),
        "Positioned tooltip wrapper must not remain visibility: hidden, got: {wrapper_style}"
    );
    assert_relative_above(
        &harness,
        "#custom-guard-trigger",
        "#custom-guard-content",
        30.0,
    );

    // 2. Scrolling ancestor container dismisses tooltip attached to custom trigger ID
    let container_rect = harness.layout_rect("#tooltip-scroll-container");
    wheel_at_and_pump(
        &mut harness,
        container_rect.x + container_rect.width - 20.0,
        container_rect.y + container_rect.height - 20.0,
        0.0,
        -50.0,
    );
    drain_polls_and_resolve(&mut harness);
    advance_frame_and_pump(&mut harness, 0.25);
    drain_polls_and_resolve(&mut harness);

    let container_node = harness.node("#tooltip-scroll-container");
    let container_scroll_y = harness
        .base()
        .get_node(container_node)
        .unwrap()
        .scroll_offset()
        .y;
    assert!(
        container_scroll_y > 0.0,
        "Scrollable ancestor must actually scroll for regression check (scroll_y={container_scroll_y})"
    );
    assert_eq!(
        harness
            .attr("#custom-guard-trigger", "data-state")
            .as_deref(),
        Some("closed"),
        "Tooltip trigger must transition to closed after scrollable ancestor scroll"
    );
    assert!(
        harness.query("#custom-guard-content").is_none(),
        "Tooltip content must unmount after scrollable ancestor dismisses it"
    );
}

/// Test 15: LMB pointerdown closes open tooltip immediately and cancels pending open timer
#[test]
fn test_native_tooltip_pointer_down_closes_immediately_and_cancels_pending_open() {
    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    use blitz_traits::events::UiEvent;

    #[component]
    fn PointerDownCloseScenario() -> Element {
        use monoxus_dom_overlays::tooltip::{TooltipPopup, TooltipPositioner, TooltipPortal, TooltipProvider, TooltipRoot, TooltipTrigger};
        rsx! {
            div {
                style: "width: 600px; height: 400px; padding: 40px; display: flex; gap: 32px;",
                TooltipProvider {
                    delay_duration: 0,
                    disable_hoverable_content: true,
                    TooltipRoot {
                        id: "tt-immediate",
                        TooltipTrigger {
                            id: "tt-immediate-trigger",
                            "Immediate Trigger"
                        }
                        TooltipPortal {
                            TooltipPositioner { TooltipPopup {
                                id: "tt-immediate-content",
                                "Immediate Tooltip"
                            } }
                        }
                    }
                }
                TooltipRoot {
                    id: "tt-delayed",
                    delay_duration: 180,
                    disable_hoverable_content: true,
                    TooltipTrigger {
                        id: "tt-delayed-trigger",
                        "Delayed Trigger"
                    }
                    TooltipPortal {
                        TooltipPositioner { TooltipPopup {
                            id: "tt-delayed-content",
                            "Delayed Tooltip"
                        } }
                    }
                }
            }
        }
    }

    let mut harness = mount_native_scenario(PointerDownCloseScenario);

    // Part 1: Open tooltip via hover, then press LMB down (without releasing yet)
    let (tx, ty) = harness.center_of("#tt-immediate-trigger");
    harness.move_mouse_to(tx, ty);
    advance_frame_and_pump(&mut harness, 0.02);
    advance_frame_and_pump(&mut harness, 0.02);
    assert!(
        harness.query("#tt-immediate-content").is_some(),
        "Tooltip must open on hover"
    );

    let down_event = blitz_test_harness::mouse_pointer_event(tx, ty);
    harness.dispatch(UiEvent::untimed(blitz_traits::events::UiEventData::PointerDown(down_event)));
    drain_polls_and_resolve(&mut harness);
    assert_eq!(
        harness
            .attr("#tt-immediate-trigger", "data-state")
            .as_deref(),
        Some("closed"),
        "LMB pointerdown on trigger must transition tooltip to closed immediately before pointerup/click"
    );
    advance_frame_and_pump(&mut harness, 0.25);
    assert!(
        harness.query("#tt-immediate-content").is_none(),
        "Tooltip content must unmount after pointerdown close"
    );

    // Release pointer outside to keep state clean
    harness.dispatch(UiEvent::untimed(blitz_traits::events::UiEventData::PointerUp(
        blitz_test_harness::mouse_pointer_event(5.0, 5.0),
    )));
    drain_polls_and_resolve(&mut harness);

    // Part 2: Hover delayed trigger, press LMB down before delay expires -> pending open timer cancelled
    let (dx, dy) = harness.center_of("#tt-delayed-trigger");
    harness.move_mouse_to(dx, dy);
    drain_polls_and_resolve(&mut harness);
    std::thread::sleep(std::time::Duration::from_millis(40));
    drain_polls_and_resolve(&mut harness);
    assert!(
        harness.query("#tt-delayed-content").is_none(),
        "Delayed tooltip must still be closed before delay_duration"
    );

    harness.dispatch(UiEvent::untimed(blitz_traits::events::UiEventData::PointerDown(
        blitz_test_harness::mouse_pointer_event(dx, dy),
    )));
    harness.dispatch(UiEvent::untimed(blitz_traits::events::UiEventData::PointerUp(
        blitz_test_harness::mouse_pointer_event(dx, dy),
    )));
    drain_polls_and_resolve(&mut harness);

    std::thread::sleep(std::time::Duration::from_millis(220));
    advance_frame_and_pump(&mut harness, 0.05);
    assert_eq!(
        harness.attr("#tt-delayed-trigger", "data-state").as_deref(),
        Some("closed"),
        "Pending open timer must remain cancelled after trigger pointerdown"
    );
    assert!(
        harness.query("#tt-delayed-content").is_none(),
        "Delayed tooltip must NOT open after trigger pointerdown cancelled pending timer"
    );
}

/// Test 16: LMB pointerdown does NOT close tooltip when close_on_trigger_click == false
#[test]
fn test_native_tooltip_pointer_down_respects_close_on_trigger_click_false() {
    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    use blitz_traits::events::UiEvent;

    #[component]
    fn KeepOpenOnClickScenario() -> Element {
        use monoxus_dom_overlays::tooltip::{TooltipPopup, TooltipPositioner, TooltipPortal, TooltipProvider, TooltipRoot, TooltipTrigger};
        rsx! {
            div {
                style: "width: 400px; height: 300px; padding: 40px;",
                TooltipProvider {
                    delay_duration: 0,
                    close_on_trigger_click: false,
                    disable_hoverable_content: true,
                    TooltipRoot {
                        id: "tt-keep-open",
                        TooltipTrigger {
                            id: "tt-keep-open-trigger",
                            "Keep Open Trigger"
                        }
                        TooltipPortal {
                            TooltipPositioner { TooltipPopup {
                                id: "tt-keep-open-content",
                                "Stays Open"
                            } }
                        }
                    }
                }
            }
        }
    }

    let mut harness = mount_native_scenario(KeepOpenOnClickScenario);
    let (tx, ty) = harness.center_of("#tt-keep-open-trigger");
    harness.move_mouse_to(tx, ty);
    advance_frame_and_pump(&mut harness, 0.02);
    advance_frame_and_pump(&mut harness, 0.02);
    assert!(harness.query("#tt-keep-open-content").is_some());

    harness.dispatch(UiEvent::untimed(blitz_traits::events::UiEventData::PointerDown(
        blitz_test_harness::mouse_pointer_event(tx, ty),
    )));
    advance_frame_and_pump(&mut harness, 0.05);
    assert_eq!(
        harness
            .attr("#tt-keep-open-trigger", "data-state")
            .as_deref(),
        Some("open"),
        "LMB pointerdown must NOT close tooltip when close_on_trigger_click is false"
    );
    assert!(harness.query("#tt-keep-open-content").is_some());

    harness.dispatch(UiEvent::untimed(blitz_traits::events::UiEventData::PointerUp(
        blitz_test_harness::mouse_pointer_event(tx, ty),
    )));
    advance_frame_and_pump(&mut harness, 0.05);
    assert_eq!(
        harness
            .attr("#tt-keep-open-trigger", "data-state")
            .as_deref(),
        Some("open"),
        "Click release must NOT close tooltip when close_on_trigger_click is false"
    );
    assert!(harness.query("#tt-keep-open-content").is_some());
}

/// Test 17: Hover open -> LMB down -> native DOM focus on trigger -> pointer leave closes instead of sticking open
#[test]
fn test_native_tooltip_outside_pointer_up_does_not_stick_open_on_native_focus() {
    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    use blitz_traits::events::UiEvent;

    #[component]
    fn HoverPressLeaveScenario() -> Element {
        use monoxus_dom_overlays::tooltip::{TooltipPopup, TooltipPositioner, TooltipPortal, TooltipRoot, TooltipTrigger};
        rsx! {
            div {
                style: "width: 600px; height: 400px; padding: 40px; display: flex; gap: 32px;",
                TooltipRoot {
                    id: "tt-c1",
                    delay_duration: 0,
                    disable_hoverable_content: true,
                    close_on_trigger_click: true,
                    TooltipTrigger {
                        id: "tt-c1-trigger",
                        "Default Close Trigger"
                    }
                    TooltipPortal {
                        TooltipPositioner { TooltipPopup {
                            id: "tt-c1-content",
                            "Tooltip C1"
                        } }
                    }
                }
                TooltipRoot {
                    id: "tt-c2",
                    delay_duration: 0,
                    disable_hoverable_content: true,
                    close_on_trigger_click: false,
                    TooltipTrigger {
                        id: "tt-c2-trigger",
                        "Opt-out Trigger"
                    }
                    TooltipPortal {
                        TooltipPositioner { TooltipPopup {
                            id: "tt-c2-content",
                            "Tooltip C2"
                        } }
                    }
                }
            }
        }
    }

    let mut harness = mount_native_scenario(HoverPressLeaveScenario);

    // Part 1 (close_on_trigger_click: true):
    // Hover open -> LMB down -> native focus on button -> drag outside -> LMB up outside -> re-hover -> leave closes
    let (tx1, ty1) = harness.center_of("#tt-c1-trigger");
    harness.move_mouse_to(tx1, ty1);
    advance_frame_and_pump(&mut harness, 0.02);
    advance_frame_and_pump(&mut harness, 0.02);
    assert!(harness.query("#tt-c1-content").is_some());

    harness.dispatch(UiEvent::untimed(blitz_traits::events::UiEventData::PointerDown(
        blitz_test_harness::mouse_pointer_event(tx1, ty1),
    )));
    drain_polls_and_resolve(&mut harness);
    assert_eq!(
        harness.attr("#tt-c1-trigger", "data-state").as_deref(),
        Some("closed")
    );
    // Ensure native DOM focus is on trigger (non-focus-visible pointer focus)
    if let Some(doc) = oxidase::Document::current()
        && let Some(el) = doc.element_by_id("tt-c1-trigger")
        && !el.has_focus()
    {
        focus_node(&mut harness, "#tt-c1-trigger");
    }
    assert_native_focus_id(&harness, "tt-c1-trigger");

    harness.move_mouse_to(5.0, 5.0);
    harness.dispatch(UiEvent::untimed(blitz_traits::events::UiEventData::PointerUp(
        blitz_test_harness::mouse_pointer_event(5.0, 5.0),
    )));
    advance_frame_and_pump(&mut harness, 0.25);
    assert!(
        harness.query("#tt-c1-content").is_none(),
        "Tooltip must stay closed after LMB down + drag outside + LMB up outside"
    );

    // Re-hover while button STILL has raw DOM focus, then leave -> must close, NOT stick open
    harness.move_mouse_to(tx1, ty1);
    advance_frame_and_pump(&mut harness, 0.02);
    advance_frame_and_pump(&mut harness, 0.02);
    assert!(harness.query("#tt-c1-content").is_some());
    assert_native_focus_id(&harness, "tt-c1-trigger");

    harness.move_mouse_to(5.0, 5.0);
    advance_frame_and_pump(&mut harness, 0.25);
    assert!(
        harness.query("#tt-c1-content").is_none(),
        "Raw DOM focus from pointer click must NOT block hover-leave dismissal"
    );

    // Part 2 (close_on_trigger_click: false):
    // Hover open -> LMB down -> native focus on button (opened_via_focus == false) -> leave + LMB up outside -> closes
    let (tx2, ty2) = harness.center_of("#tt-c2-trigger");
    harness.move_mouse_to(tx2, ty2);
    advance_frame_and_pump(&mut harness, 0.02);
    advance_frame_and_pump(&mut harness, 0.02);
    assert!(harness.query("#tt-c2-content").is_some());

    harness.dispatch(UiEvent::untimed(blitz_traits::events::UiEventData::PointerDown(
        blitz_test_harness::mouse_pointer_event(tx2, ty2),
    )));
    drain_polls_and_resolve(&mut harness);
    if let Some(doc) = oxidase::Document::current()
        && let Some(el) = doc.element_by_id("tt-c2-trigger")
        && !el.has_focus()
    {
        focus_node(&mut harness, "#tt-c2-trigger");
    }
    assert_native_focus_id(&harness, "tt-c2-trigger");
    assert_eq!(
        harness.attr("#tt-c2-trigger", "data-state").as_deref(),
        Some("open")
    );

    harness.move_mouse_to(5.0, 5.0);
    harness.dispatch(UiEvent::untimed(blitz_traits::events::UiEventData::PointerUp(
        blitz_test_harness::mouse_pointer_event(5.0, 5.0),
    )));
    advance_frame_and_pump(&mut harness, 0.25);
    assert_eq!(
        harness.attr("#tt-c2-trigger", "data-state").as_deref(),
        Some("closed"),
        "Pointer leave must close hover-opened tooltip even when trigger has raw DOM focus"
    );
    assert!(
        harness.query("#tt-c2-content").is_none(),
        "Tooltip C2 must not stick open after pointer leave while button has raw DOM focus"
    );
}

/// Test 18: pointer_down_inside suppresses trigger_focus even when ignore_non_keyboard_focus == false, and resets cleanly
#[test]
fn test_native_tooltip_pointer_down_inside_suppresses_focus_even_when_ignore_non_keyboard_focus_false()
 {
    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    use blitz_traits::events::UiEvent;

    #[component]
    fn IgnoreNonKeyboardFalseScenario() -> Element {
        use monoxus_dom_overlays::tooltip::{TooltipPopup, TooltipPositioner, TooltipPortal, TooltipRoot, TooltipTrigger};
        rsx! {
            div {
                style: "width: 600px; height: 400px; padding: 40px; display: flex; gap: 24px;",
                button { id: "lead-btn-d", "Before" }
                TooltipRoot {
                    id: "tt-d",
                    delay_duration: 0,
                    ignore_non_keyboard_focus: false,
                    TooltipTrigger {
                        id: "tt-d-trigger",
                        "Focus Guard Trigger"
                    }
                    TooltipPortal {
                        TooltipPositioner { TooltipPopup {
                            id: "tt-d-content",
                            "Tooltip D"
                        } }
                    }
                }
            }
        }
    }

    let mut harness = mount_native_scenario(IgnoreNonKeyboardFalseScenario);
    let (tx, ty) = harness.center_of("#tt-d-trigger");

    // 1. LMB down on trigger sets pointer_down_inside = true; native focus during pointerdown MUST be suppressed
    //    even though ignore_non_keyboard_focus == false
    harness.dispatch(UiEvent::untimed(blitz_traits::events::UiEventData::PointerDown(
        blitz_test_harness::mouse_pointer_event(tx, ty),
    )));
    drain_polls_and_resolve(&mut harness);
    // Explicitly drive focus while pointer is still down if Blitz defers focus to pointerup/click
    focus_node(&mut harness, "#tt-d-trigger");
    advance_frame_and_pump(&mut harness, 0.05);
    assert_eq!(
        harness.attr("#tt-d-trigger", "data-state").as_deref(),
        Some("closed"),
        "pointer_down_inside must suppress trigger_focus even when ignore_non_keyboard_focus == false"
    );
    assert!(harness.query("#tt-d-content").is_none());

    // 2. Release LMB outside trigger -> document pointerup observer resets pointer_down_inside cleanly
    harness.dispatch(UiEvent::untimed(blitz_traits::events::UiEventData::PointerUp(
        blitz_test_harness::mouse_pointer_event(5.0, 5.0),
    )));
    drain_polls_and_resolve(&mut harness);
    advance_frame_and_pump(&mut harness, 0.02);

    // 3. Move focus to #lead-btn-d and Tab back to trigger -> pointer_down_inside is false, so focus opens tooltip
    click_and_pump(&mut harness, "#lead-btn-d");
    send_key_and_pump(&mut harness, Key::Named(NamedKey::Tab), Code::Tab);
    advance_frame_and_pump(&mut harness, 0.05);
    assert_eq!(
        harness.attr("#tt-d-trigger", "data-state").as_deref(),
        Some("open"),
        "After outside pointerup resets pointer_down_inside, subsequent focus must open tooltip"
    );
    assert!(harness.query("#tt-d-content").is_some());
}

/// Test 19: Keyboard focus (opened_via_focus == true) stays open on pointerleave and closes on blur / Escape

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
                        if !content_hidden() {
                            TooltipPositioner {
                                TooltipPopup {
                                    id: "u3-tip-content",
                                    "Tooltip Text"
                                }
                            }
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

    // Conditionally unmount TooltipPositioner/TooltipPopup while trigger stays focused and open
    send_key_and_pump(&mut harness, Key::Character("h".into()), Code::KeyH);
    assert!(harness.query("#u3-tip-content").is_none());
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
