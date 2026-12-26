#![allow(unused_imports)]

use std::{cell::RefCell, rc::Rc};

use crate::common::native_fixture::*;
use crate::playground_fixtures::playground_tooltip;
use dioxus::prelude::*;
use keyboard_types::{Code, Key, NamedKey};

#[test]
fn test_native_tooltip_focus_visible_gating_and_passive_grace_corridor() {
    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    use blitz_traits::events::BlitzPointerId;

    #[component]
    fn TooltipModalityScenario() -> Element {
        use monoxus_dom_overlays::tooltip::{TooltipPopup, TooltipPositioner, TooltipPortal, TooltipProvider, TooltipRoot, TooltipTrigger};
        rsx! {
            div {
                style: "width: 600px; height: 400px; padding: 40px; display: flex; gap: 24px;",
                button { id: "lead-btn", "Before" }
                TooltipProvider {
                    delay_duration: 0,
                    TooltipRoot {
                        id: "mod-tt",
                        TooltipTrigger {
                            "Hover or Tab"
                        }
                        TooltipPortal {
                            TooltipPositioner { TooltipPopup { "Keyboard Tooltip" } }
                        }
                    }
                }
                button {
                    id: "prog-focus-btn",
                    onclick: move |_| async move {
                        if let Some(doc) = oxidase::Document::current()
                            && let Some(el) = doc.element_by_id("7:tooltip|6:mod-tt|7:trigger")
                        {
                            let _ = el
                                .focus_with_options(oxidase::FocusOptions {
                                    prevent_scroll: false,
                                    focus_visible: Some(false),
                                })
                                .await;
                        }
                    },
                    "Programmatic Non-Visible Focus"
                }
            }
        }
    }

    let mut harness = mount_native_scenario(TooltipModalityScenario);
    let mod_trigger_id = "7:tooltip|6:mod-tt|7:trigger";
    let mod_trigger_sel = "[id=\"7:tooltip|6:mod-tt|7:trigger\"]";
    let mod_content_sel = "[id=\"7:tooltip|6:mod-tt|7:content\"]";

    // 1. Mouse click on trigger focuses it with pointer modality (:focus-visible=false) -> tooltip stays closed
    click_and_pump(&mut harness, mod_trigger_sel);
    advance_frame_and_pump(&mut harness, 0.05);
    assert_native_focus_visible(&harness, mod_trigger_id, false);
    assert!(
        harness.query(mod_content_sel).is_none(),
        "Mouse click focus (:focus-visible=false) must NOT spuriously open Tooltip"
    );

    // 2. Programmatic FocusOptions { focus_visible: Some(false) } moves focus onto trigger
    //    WITHOUT firing pointerdown/mouseenter on trigger -> live :focus-visible
    //    gate in TooltipRuntime::trigger_focus suppresses opening
    click_and_pump(&mut harness, "#lead-btn");
    assert_native_focus_visible(&harness, "#lead-btn", false);
    click_and_pump(&mut harness, "#prog-focus-btn");
    advance_frame_and_pump(&mut harness, 0.05);
    assert_native_focus_visible(&harness, mod_trigger_id, false);
    assert!(
        harness.query(mod_content_sel).is_none(),
        "Programmatic non-visible focus (:focus-visible=false) must NOT open Tooltip"
    );

    // 3. Focus #lead-btn, then press Tab -> focuses trigger with :focus-visible=true -> Tooltip opens
    click_and_pump(&mut harness, "#lead-btn");
    send_key_and_pump(&mut harness, Key::Named(NamedKey::Tab), Code::Tab);
    advance_frame_and_pump(&mut harness, 0.05);
    assert_native_focus_visible(&harness, mod_trigger_id, true);
    assert!(
        harness.query(mod_content_sel).is_some(),
        "Keyboard Tab focus (:focus-visible=true) must open Tooltip"
    );

    // 4. Passive observe_pointer_move grace corridor on hoverable TooltipPlayground (never acquires pointer capture)
    fn hoverable_tooltip_scenario() -> Element {
        rsx! {
            playground_tooltip::TooltipPlayground {
                delay_duration_ms: 0,
                disable_hoverable_content: false,
            }
        }
    }

    let mut grace_harness = mount_native_scenario(hoverable_tooltip_scenario);
    let trigger_nid = grace_harness.node("#tooltip-trigger");
    let trigger_rect = grace_harness.layout_rect("#tooltip-trigger");
    let (tx, ty) = grace_harness.center_of("#tooltip-trigger");
    grace_harness.move_mouse_to(tx, ty);
    advance_frame_and_pump(&mut grace_harness, 0.02);
    advance_frame_and_pump(&mut grace_harness, 0.02);

    assert!(grace_harness.query("#tooltip-content").is_some());
    assert!(
        !grace_harness
            .base()
            .has_pointer_capture(trigger_nid, BlitzPointerId::MOUSE),
        "Tooltip passive pointer stream must never acquire pointer capture"
    );

    // Leave trigger's left edge by 2px (inside 5px padded grace corridor, outside arrow/content)
    grace_harness.move_mouse_to(trigger_rect.x - 2.0, ty);
    grace_harness.pump();
    grace_harness.pump();
    assert!(
        grace_harness.query("#tooltip-content").is_some(),
        "Tooltip must remain open while pointer is inside safe polygon grace corridor"
    );
    assert!(
        !grace_harness
            .base()
            .has_pointer_capture(trigger_nid, BlitzPointerId::MOUSE),
        "Leaving trigger into grace corridor must never acquire pointer capture"
    );

    // Move far outside corridor -> passive observe_pointer_move detects ExitedCorridor and closes tooltip
    grace_harness.move_mouse_to(5.0, 550.0);
    grace_harness.pump();
    grace_harness.pump();
    advance_frame_and_pump(&mut grace_harness, 0.25);
    assert!(
        grace_harness.query("#tooltip-content").is_none(),
        "Moving pointer outside safe polygon corridor must dismiss hoverable Tooltip"
    );
}

/// Test 13: Tooltip post-unmount drop safety regression test
///
/// Verifies that when a component owning TooltipProvider and Tooltip unmounts
/// while the skip_delay root timer (600ms) or other root tasks are pending,
/// the waking task aborts cleanly without panicking with ValueDroppedError.
#[test]
fn test_native_tooltip_unmount_during_skip_delay_no_panic() {
    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());

    fn unmount_tooltip_scenario() -> Element {
        let mut mounted = use_signal(|| true);

        if !mounted() {
            return rsx! {
                div {
                    id: "unmounted-placeholder",
                    "Unmounted"
                }
            };
        }

        rsx! {
            div {
                button {
                    id: "unmount-btn",
                    onclick: move |_| mounted.set(false),
                    "Unmount"
                }
                playground_tooltip::TooltipPlayground {
                    delay_duration_ms: 0,
                    disable_hoverable_content: true,
                }
            }
        }
    }

    let mut harness = mount_native_scenario(unmount_tooltip_scenario);
    assert_rect_non_empty(&harness, "#tooltip-trigger");

    // 1. Open tooltip via hover (delay=0)
    let (tx, ty) = harness.center_of("#tooltip-trigger");
    harness.move_mouse_to(tx, ty);
    advance_frame_and_pump(&mut harness, 0.02);
    advance_frame_and_pump(&mut harness, 0.02);
    assert!(
        harness.query("#tooltip-content").is_some(),
        "Tooltip must be open after hover"
    );

    // 2. Move pointer away to trigger close and start the 600ms skip_delay timer
    harness.move_mouse_to(0.0, 0.0);
    harness.pump();
    harness.pump();
    advance_frame_and_pump(&mut harness, 0.25);
    assert!(
        harness.query("#tooltip-content").is_none(),
        "Tooltip must be dismissed after leaving trigger"
    );

    // 3. Immediately unmount while the 600ms skip_delay timer is still pending
    click_and_pump(&mut harness, "#unmount-btn");
    advance_frame_and_pump(&mut harness, 0.02);
    assert!(
        harness.query("#unmounted-placeholder").is_some(),
        "Placeholder must be present after unmounting TooltipPlayground"
    );

    // 4. Sleep past the 600ms skip-delay duration and pump VirtualDom/reactor
    std::thread::sleep(std::time::Duration::from_millis(650));
    advance_frame_and_pump(&mut harness, 0.05);

    // 5. Zero panic! Re-assert placeholder is still valid and intact
    assert!(harness.query("#unmounted-placeholder").is_some());
}

/// Test 14: Tooltip with custom trigger ID and custom content ID positioning & scroll-ancestor dismissal

#[test]
fn test_native_tooltip_keyboard_focus_stays_open_on_pointer_leave_and_closes_on_blur_or_escape() {
    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());

    #[component]
    fn KeyboardFocusScenario() -> Element {
        use monoxus_dom_overlays::tooltip::{TooltipPopup, TooltipPositioner, TooltipPortal, TooltipRoot, TooltipTrigger};
        rsx! {
            div {
                style: "width: 600px; height: 400px; padding: 40px; display: flex; gap: 24px;",
                button { id: "lead-btn-e", "Before" }
                TooltipRoot {
                    id: "tt-e",
                    delay_duration: 0,
                    disable_hoverable_content: true,
                    TooltipTrigger {
                        id: "tt-e-trigger",
                        "Keyboard Trigger"
                    }
                    TooltipPortal {
                        TooltipPositioner { TooltipPopup {
                            id: "tt-e-content",
                            "Keyboard Tooltip"
                        } }
                    }
                }
            }
        }
    }

    let mut harness = mount_native_scenario(KeyboardFocusScenario);

    // 1. Focus #lead-btn-e and Tab into trigger -> opens via keyboard focus
    click_and_pump(&mut harness, "#lead-btn-e");
    send_key_and_pump(&mut harness, Key::Named(NamedKey::Tab), Code::Tab);
    advance_frame_and_pump(&mut harness, 0.05);
    assert_native_focus_visible(&harness, "tt-e-trigger", true);
    assert!(
        harness.query("#tt-e-content").is_some(),
        "Keyboard Tab focus must open tooltip"
    );

    // 2. Move pointer across trigger and leave -> MUST stay open while opened_via_focus == true
    let (tx, ty) = harness.center_of("#tt-e-trigger");
    harness.move_mouse_to(tx, ty);
    harness.pump();
    harness.move_mouse_to(5.0, 5.0);
    advance_frame_and_pump(&mut harness, 0.25);
    assert_eq!(
        harness.attr("#tt-e-trigger", "data-state").as_deref(),
        Some("open"),
        "pointerleave must NOT close tooltip opened via keyboard focus"
    );
    assert!(harness.query("#tt-e-content").is_some());

    // 3. Escape closes keyboard-focus-opened tooltip
    send_key_and_pump(&mut harness, Key::Named(NamedKey::Escape), Code::Escape);
    advance_frame_and_pump(&mut harness, 0.25);
    assert_eq!(
        harness.attr("#tt-e-trigger", "data-state").as_deref(),
        Some("closed")
    );
    assert!(harness.query("#tt-e-content").is_none());

    // 4. Re-open via Tab, then blur by clicking #lead-btn-e -> closes tooltip
    click_and_pump(&mut harness, "#lead-btn-e");
    send_key_and_pump(&mut harness, Key::Named(NamedKey::Tab), Code::Tab);
    advance_frame_and_pump(&mut harness, 0.05);
    assert!(harness.query("#tt-e-content").is_some());

    click_and_pump(&mut harness, "#lead-btn-e");
    advance_frame_and_pump(&mut harness, 0.25);
    assert_eq!(
        harness.attr("#tt-e-trigger", "data-state").as_deref(),
        Some("closed"),
        "Blur must close tooltip opened via keyboard focus"
    );
    assert!(harness.query("#tt-e-content").is_none());
}

/// Test 20: Hoverable grace corridor leave fallback (40ms) and transit-intent timeout (180ms)
#[test]
fn test_native_tooltip_grace_corridor_leave_fallback_and_transit_intent_timeout() {
    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    use std::{cell::RefCell, rc::Rc};

    #[derive(Clone)]
    struct GraceTestRuntime(Rc<RefCell<Option<monoxus_dom_overlays::tooltip::TooltipRuntime>>>);
    impl PartialEq for GraceTestRuntime {
        fn eq(&self, other: &Self) -> bool {
            Rc::ptr_eq(&self.0, &other.0)
        }
    }

    #[component]
    fn GraceRuntimeProbe(out: GraceTestRuntime) -> Element {
        let ctx = use_context::<monoxus_dom_overlays::tooltip::TooltipRootContext>();
        *out.0.borrow_mut() = Some(ctx.runtime.read().clone());
        rsx! {}
    }

    let captured_runtime = GraceTestRuntime(Rc::new(RefCell::new(None)));
    let captured_for_app = captured_runtime.clone();

    let mut harness = mount_native_scenario_with_props(
        |out: GraceTestRuntime| {
            use monoxus_dom_overlays::tooltip::{TooltipPopup, TooltipPositioner, TooltipPortal, TooltipProvider, TooltipRoot, TooltipTrigger};
            rsx! {
                div {
                    style: "width: 600px; height: 400px; padding: 120px;",
                    TooltipProvider {
                        delay_duration: 0,
                        disable_hoverable_content: false,
                        TooltipRoot {
                            id: "tt-grace-fallback",
                            TooltipTrigger {
                                id: "tt-grace-trigger",
                                "Hoverable Trigger"
                            }
                            TooltipPortal {
                                TooltipPositioner { TooltipPopup {
                                    id: "tt-grace-content",
                                    "Hoverable Tooltip"
                                } }
                            }
                            GraceRuntimeProbe { out }
                        }
                    }
                }
            }
        },
        captured_for_app,
    );

    let trigger_rect = harness.layout_rect("#tt-grace-trigger");
    let (tx, ty) = harness.center_of("#tt-grace-trigger");

    // 1. Hover open -> click trigger to leave pointer-induced DOM focus -> re-hover ->
    //    jump straight outside (500, 350) -> closes cleanly (does not stick open)
    harness.move_mouse_to(tx, ty);
    advance_frame_and_pump(&mut harness, 0.02);
    advance_frame_and_pump(&mut harness, 0.02);
    assert!(harness.query("#tt-grace-content").is_some());

    click_and_pump(&mut harness, "#tt-grace-trigger");
    advance_frame_and_pump(&mut harness, 0.25);
    assert!(harness.query("#tt-grace-content").is_none());

    harness.move_mouse_to(5.0, 5.0);
    harness.pump();
    harness.move_mouse_to(tx, ty);
    advance_frame_and_pump(&mut harness, 0.02);
    advance_frame_and_pump(&mut harness, 0.02);
    assert!(harness.query("#tt-grace-content").is_some());

    harness.move_mouse_to(500.0, 350.0);
    harness.pump();
    std::thread::sleep(std::time::Duration::from_millis(220));
    drain_polls_and_resolve(&mut harness);
    advance_frame_and_pump(&mut harness, 0.25);
    drain_polls_and_resolve(&mut harness);
    assert_eq!(
        harness.attr("#tt-grace-trigger", "data-state").as_deref(),
        Some("closed"),
        "Hoverable tooltip must close when pointer jumps out of trigger even with pointer-induced DOM focus"
    );
    assert!(harness.query("#tt-grace-content").is_none());

    // 2. Stall-free trough (LD-1): move into axis-aligned gap between trigger and content ->
    //    stays open past 180ms without closing, then exiting outside the corridor closes cleanly.
    let runtime = captured_runtime
        .0
        .borrow()
        .as_ref()
        .expect("probe must capture TooltipRuntime")
        .clone();
    harness.move_mouse_to(tx, ty);
    advance_frame_and_pump(&mut harness, 0.02);
    advance_frame_and_pump(&mut harness, 0.02);
    assert!(harness.query("#tt-grace-content").is_some());

    let gap_y = trigger_rect.y - 2.0;
    harness.move_mouse_to(tx, gap_y);
    harness.pump();
    // Stationary hover in trough stays open past both 40ms fallback and 180ms stall timeout.
    std::thread::sleep(std::time::Duration::from_millis(220));
    drain_polls_and_resolve(&mut harness);
    advance_frame_and_pump(&mut harness, 0.02);
    assert_eq!(
        harness.attr("#tt-grace-trigger", "data-state").as_deref(),
        Some("open"),
        "LD-1: Stationary hover inside Tooltip trough must remain open past 180ms"
    );

    // Exiting outside the corridor closes cleanly after hover-transfer close delay and tears down the grace monitor.
    harness.move_mouse_to(500.0, 350.0);
    harness.pump();
    std::thread::sleep(std::time::Duration::from_millis(60));
    drain_polls_and_resolve(&mut harness);
    advance_frame_and_pump(&mut harness, 0.05);
    drain_polls_and_resolve(&mut harness);
    assert_eq!(
        harness.attr("#tt-grace-trigger", "data-state").as_deref(),
        Some("closed"),
        "Hoverable tooltip must close when pointer exits outside the trough/corridor"
    );
    assert!(harness.query("#tt-grace-content").is_none());
    assert!(
        !runtime.has_active_grace_monitor(),
        "Grace monitor must be torn down after corridor exit closes tooltip"
    );
}
