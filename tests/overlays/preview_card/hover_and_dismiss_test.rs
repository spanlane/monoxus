#![allow(unused_imports)]

use std::{cell::RefCell, rc::Rc};

use dioxus::prelude::*;
use monoxus::foundation::overlay::{OverlayBranchContext, PlacementAlign, PlacementSide};
use monoxus::foundation::state::DataState;
use monoxus_dom_overlays::preview_card::{PreviewCard, PreviewCardArrow, PreviewCardPopup, PreviewCardPositioner, PreviewCardOutsideBehavior, PreviewCardPortal, PreviewCardRoot, PreviewCardRootContext, PreviewCardTrigger};

use crate::common::native_fixture::*;
use blitz_traits::events::{BlitzPointerEvent, BlitzPointerId, MouseEventButton, MouseEventButtons, PointerCoords, PointerDetails, UiEvent};
use keyboard_types::{Code, Key, NamedKey};

#[component]
fn NativePreviewCardBasicScenario() -> Element {
    rsx! {
        div {
            style: "padding: 40px;",
            button {
                id: "hc-lead-btn",
                r#type: "button",
                "Lead Button"
            }
            PreviewCardRoot {
                id: "native-hc",
                open_delay: 0,
                close_delay: 0,
                PreviewCardTrigger {
                    id: "native-hc-trigger",
                    href: "https://example.com",
                    style: "display: inline-block; padding: 8px 12px;",
                    "@monoxus"
                }
                PreviewCardPortal {
                    PreviewCardPositioner { PreviewCardPopup {
                        id: "native-hc-content",
                        style: "width: 220px; padding: 12px;",
                        p { id: "native-hc-text", "Selectable hover preview text" }
                        button { id: "native-hc-inner-btn", r#type: "button", "Inside Action" }
                        a { id: "native-hc-inner-link", href: "https://example.com/a", "Inside Link" }
                        PreviewCardArrow {
                            id: "native-hc-arrow",
                            style: "width: 10px; height: 5px;",
                        }
                    } }
                }
            }
            button {
                id: "hc-after-btn",
                r#type: "button",
                "After Button"
            }
        }
    }
}

#[test]
fn native_preview_card_opens_on_hover_places_below_and_suppresses_tabbable_descendants() {
    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut harness = mount_native_scenario(NativePreviewCardBasicScenario);

    assert_rect_non_empty(&harness, "#native-hc-trigger");
    assert!(harness.query("#native-hc-content").is_none());
    assert_eq!(
        harness.attr("#native-hc-trigger", "role"),
        None,
        "D-1: PreviewCardTrigger must not emit role='button'"
    );
    assert_eq!(
        harness.attr("#native-hc-trigger", "aria-haspopup"),
        None,
        "D-1: PreviewCardTrigger must not emit aria-haspopup='dialog'"
    );

    // Hover trigger -> opens with delay 0, places below trigger (D-3), suppresses inner tabbables (HC-8)
    let (tx, ty) = harness.center_of("#native-hc-trigger");
    harness.move_mouse_to(tx, ty);
    advance_frame_and_pump(&mut harness, 0.02);
    advance_frame_and_pump(&mut harness, 0.02);

    assert!(harness.query("#native-hc-content").is_some());
    assert_rect_non_empty(&harness, "#native-hc-content");
    assert_rect_non_empty(&harness, "#native-hc-arrow");
    assert_eq!(
        harness.attr("#native-hc-content", "data-state").as_deref(),
        Some("open")
    );
    assert_eq!(
        harness.attr("#native-hc-content", "data-side").as_deref(),
        Some("bottom")
    );
    assert_relative_below(&harness, "#native-hc-trigger", "#native-hc-content", 30.0);

    // HC-8: tabbable descendants inside content must have tabindex="-1"
    assert_eq!(
        harness.attr("#native-hc-inner-btn", "tabindex").as_deref(),
        Some("-1")
    );
    assert_eq!(
        harness.attr("#native-hc-inner-link", "tabindex").as_deref(),
        Some("-1")
    );

    // Leave far away -> closes
    harness.move_mouse_to(2.0, 2.0);
    advance_frame_and_pump(&mut harness, 0.05);
    advance_frame_and_pump(&mut harness, 0.25);
    assert!(harness.query("#native-hc-content").is_none());
}

#[test]
fn native_preview_card_focus_visible_opens_and_pointer_leave_does_not_close() {
    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut harness = mount_native_scenario(NativePreviewCardBasicScenario);

    // Tab from lead button onto PreviewCardTrigger (:focus-visible = true)
    click_and_pump(&mut harness, "#hc-lead-btn");
    send_key_and_pump(&mut harness, Key::Named(NamedKey::Tab), Code::Tab);
    advance_frame_and_pump(&mut harness, 0.05);

    assert_native_focus_visible(&harness, "native-hc-trigger", true);
    assert!(
        harness.query("#native-hc-content").is_some(),
        "D-2: Keyboard focus-visible must open PreviewCard"
    );

    // Moving pointer across trigger and leaving must NOT close an opened_via_focus card
    let (tx, ty) = harness.center_of("#native-hc-trigger");
    harness.move_mouse_to(tx, ty);
    harness.pump();
    harness.move_mouse_to(2.0, 2.0);
    advance_frame_and_pump(&mut harness, 0.05);
    assert!(
        harness.query("#native-hc-content").is_some(),
        "D-2: Pointer leave must not close PreviewCard while opened_via_focus"
    );

    // Escape dismisses focus-opened PreviewCard
    send_key_and_pump(&mut harness, Key::Named(NamedKey::Escape), Code::Escape);
    advance_frame_and_pump(&mut harness, 0.25);
    assert!(harness.query("#native-hc-content").is_none());
}

#[test]
fn native_preview_card_selection_guard_keeps_card_open_while_text_is_selected() {
    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut harness = mount_native_scenario(NativePreviewCardBasicScenario);

    let (tx, ty) = harness.center_of("#native-hc-trigger");
    harness.move_mouse_to(tx, ty);
    advance_frame_and_pump(&mut harness, 0.02);
    advance_frame_and_pump(&mut harness, 0.02);
    assert!(harness.query("#native-hc-content").is_some());

    let text_rect = harness.layout_rect("#native-hc-text");
    let start_x = text_rect.x + 4.0;
    let end_x = text_rect.x + text_rect.width - 4.0;
    let mid_y = text_rect.y + text_rect.height * 0.5;

    let make_ptr = |x: f32, y: f32, buttons: MouseEventButtons| BlitzPointerEvent {
        id: BlitzPointerId::MOUSE,
        is_primary: true,
        coords: PointerCoords {
            page_x: x,
            page_y: y,
            screen_x: x,
            screen_y: y,
            client_x: x,
            client_y: y,
        },
        button: MouseEventButton::Main,
        buttons,
        mods: Default::default(),
        details: PointerDetails::default(),
        element: Default::default(),
        active_pointers: Default::default(),
    };

    // Drag across text inside PreviewCardPopup, PreviewCardPositioner and release outside
    harness.dispatch(UiEvent::untimed(blitz_traits::events::UiEventData::PointerDown(make_ptr(
        start_x,
        mid_y,
        MouseEventButtons::Primary,
    ))));
    harness.pump();
    harness.dispatch(UiEvent::untimed(blitz_traits::events::UiEventData::PointerMove(make_ptr(
        end_x,
        mid_y,
        MouseEventButtons::Primary,
    ))));
    harness.pump();
    harness.dispatch(UiEvent::untimed(blitz_traits::events::UiEventData::PointerUp(make_ptr(
        5.0,
        5.0,
        MouseEventButtons::None,
    ))));
    advance_frame_and_pump(&mut harness, 0.05);

    if harness.base().has_text_selection() {
        assert!(
            harness.query("#native-hc-content").is_some(),
            "HC-7: PreviewCard must stay open while text selection inside content is active"
        );
    }
}

#[component]
fn NativePreviewCardDelayedScenario() -> Element {
    rsx! {
        div {
            style: "padding: 40px;",
            PreviewCardRoot {
                id: "delayed-hc",
                open_delay: 200,
                close_delay: 50,
                PreviewCardTrigger {
                    id: "delayed-hc-trigger",
                    style: "display: inline-block; padding: 8px 12px;",
                    "Delayed Trigger"
                }
                PreviewCardPortal {
                    PreviewCardPositioner { PreviewCardPopup {
                        id: "delayed-hc-content",
                        "Delayed Content"
                    } }
                }
            }
        }
    }
}

#[test]
fn native_preview_card_early_leave_cancels_pending_open_delay() {
    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut harness = mount_native_scenario(NativePreviewCardDelayedScenario);

    let (tx, ty) = harness.center_of("#delayed-hc-trigger");
    harness.move_mouse_to(tx, ty);
    harness.pump();
    // Immediately leave before 200ms open_delay
    harness.move_mouse_to(2.0, 2.0);
    harness.pump();

    std::thread::sleep(std::time::Duration::from_millis(240));
    advance_frame_and_pump(&mut harness, 0.05);
    assert!(
        harness.query("#delayed-hc-content").is_none(),
        "HC-3: Leaving trigger before open_delay must cancel pending open"
    );
}

#[component]
fn NativePreviewCardFmW1Hc1Scenario() -> Element {
    rsx! {
        div {
            style: "padding: 40px;",
            button {
                id: "hc1-lead-btn",
                r#type: "button",
                "Lead"
            }
            PreviewCardRoot {
                id: "hc1-root",
                open_delay: 140,
                close_delay: 0,
                PreviewCardTrigger {
                    id: "hc1-trigger",
                    href: "#stay",
                    style: "display: inline-block; padding: 8px 16px;",
                    on_click: move |evt: MouseEvent| evt.prevent_default(),
                    "@monoxus-link"
                }
                PreviewCardPortal {
                    PreviewCardPositioner {
                        id: "hc1-positioner",
                        PreviewCardPopup {
                            id: "hc1-content",
                            style: "width: 220px; padding: 12px;",
                            "Card Body"
                        }
                    }
                }
            }
            button {
                id: "hc1-outside",
                r#type: "button",
                style: "margin-left: 40px; padding: 8px 12px;",
                "Outside"
            }
        }
    }
}

#[test]
fn fm_w1_hc1_preview_card_immediate_dismiss_on_trigger_and_outside_click_and_pointerleave_unblocked()
 {
    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut harness = mount_native_scenario(NativePreviewCardFmW1Hc1Scenario);

    // 1. Open via hover, then 1 click on trigger closes immediately and never re-opens after open_delay.
    let (tx, ty) = harness.center_of("#hc1-trigger");
    harness.move_mouse_to(tx, ty);
    harness.pump();
    std::thread::sleep(std::time::Duration::from_millis(180));
    advance_frame_and_pump(&mut harness, 0.02);
    advance_frame_and_pump(&mut harness, 0.02);
    drain_polls_and_resolve(&mut harness);
    assert!(
        harness.query("#hc1-content").is_some(),
        "PreviewCard must open after open_delay"
    );
    let pos_style = harness.attr("#hc1-positioner", "style").unwrap_or_default();
    assert!(
        pos_style.contains("--transform-origin:")
            && pos_style.contains("--anchor-width:")
            && pos_style.contains("--available-height:"),
        "PreviewCardPositioner must emit Base UI unprefixed CSS vars, got: {pos_style}"
    );
    assert!(
        !pos_style.contains("--radix-"),
        "PreviewCardPositioner must not emit --radix-*, got: {pos_style}"
    );

    // 1. Open via hover, then 1 click on trigger preserves open state (Base UI LD-3 parity;
    //    supersedes legacy Radix DEC-HC-1 trigger-click dismiss).
    click_and_pump(&mut harness, "#hc1-trigger");
    advance_frame_and_pump(&mut harness, 0.02);
    assert_eq!(
        harness.attr("#hc1-trigger", "data-state").as_deref(),
        Some("open"),
        "LD-3: Clicking PreviewCard trigger while open must preserve open state"
    );
    assert!(
        harness.query("#hc1-content").is_some(),
        "LD-3: Clicking PreviewCard trigger while open must keep PreviewCard mounted"
    );

    // Close cleanly via outside click before verifying Steps 2-4.
    click_and_pump(&mut harness, "#hc1-outside");
    advance_frame_and_pump(&mut harness, 0.02);
    assert_eq!(
        harness.attr("#hc1-trigger", "data-state").as_deref(),
        Some("closed"),
        "Outside click must dismiss PreviewCard before Step 2"
    );
    assert!(harness.query("#hc1-content").is_none());

    // 2. Hover while closed and click trigger before open_delay -> pending open cancelled, never opens.
    harness.move_mouse_to(2.0, 2.0);
    harness.pump();
    harness.move_mouse_to(tx, ty);
    harness.pump();
    click_and_pump(&mut harness, "#hc1-trigger");
    std::thread::sleep(std::time::Duration::from_millis(200));
    advance_frame_and_pump(&mut harness, 0.02);
    assert!(
        harness.query("#hc1-content").is_none(),
        "DEC-HC-1: Trigger pointerdown before open_delay must cancel pending open"
    );

    // 3. Re-open via hover (even after trigger was clicked/focused), then 1 outside click dismisses immediately.
    harness.move_mouse_to(2.0, 2.0);
    harness.pump();
    harness.move_mouse_to(tx, ty);
    harness.pump();
    std::thread::sleep(std::time::Duration::from_millis(180));
    advance_frame_and_pump(&mut harness, 0.02);
    advance_frame_and_pump(&mut harness, 0.02);
    drain_polls_and_resolve(&mut harness);
    assert!(harness.query("#hc1-content").is_some());

    click_and_pump(&mut harness, "#hc1-outside");
    advance_frame_and_pump(&mut harness, 0.02);
    assert!(
        harness.query("#hc1-content").is_none(),
        "DEC-HC-1: 1 outside click must dismiss PreviewCard immediately"
    );

    // 4. Click trigger (non-keyboard focus), re-open via hover, then pointerleave must close (not stuck on trigger_has_focus).
    click_and_pump(&mut harness, "#hc1-trigger");
    harness.move_mouse_to(2.0, 2.0);
    harness.pump();
    harness.move_mouse_to(tx, ty);
    harness.pump();
    std::thread::sleep(std::time::Duration::from_millis(180));
    advance_frame_and_pump(&mut harness, 0.02);
    advance_frame_and_pump(&mut harness, 0.02);
    drain_polls_and_resolve(&mut harness);
    assert!(harness.query("#hc1-content").is_some());

    harness.move_mouse_to(2.0, 2.0);
    advance_frame_and_pump(&mut harness, 0.05);
    advance_frame_and_pump(&mut harness, 0.05);
    assert!(
        harness.query("#hc1-content").is_none(),
        "DEC-HC-1: pointerleave after click-focus must not get stuck open"
    );

    // 5. Open via keyboard Tab focus (`opened_via_focus = true`), close via Escape (`opened_via_focus` reset),
    // then re-open via hover and verify pointerleave closes cleanly.
    click_and_pump(&mut harness, "#hc1-lead-btn");
    send_key_and_pump(&mut harness, Key::Named(NamedKey::Tab), Code::Tab);
    std::thread::sleep(std::time::Duration::from_millis(180));
    advance_frame_and_pump(&mut harness, 0.02);
    advance_frame_and_pump(&mut harness, 0.02);
    drain_polls_and_resolve(&mut harness);
    assert!(harness.query("#hc1-content").is_some());

    send_key_and_pump(&mut harness, Key::Named(NamedKey::Escape), Code::Escape);
    advance_frame_and_pump(&mut harness, 0.02);
    assert!(harness.query("#hc1-content").is_none());

    harness.move_mouse_to(2.0, 2.0);
    harness.pump();
    harness.move_mouse_to(tx, ty);
    harness.pump();
    std::thread::sleep(std::time::Duration::from_millis(180));
    advance_frame_and_pump(&mut harness, 0.02);
    advance_frame_and_pump(&mut harness, 0.02);
    drain_polls_and_resolve(&mut harness);
    assert!(harness.query("#hc1-content").is_some());

    harness.move_mouse_to(2.0, 2.0);
    advance_frame_and_pump(&mut harness, 0.05);
    advance_frame_and_pump(&mut harness, 0.05);
    assert!(
        harness.query("#hc1-content").is_none(),
        "DEC-HC-1: opened_via_focus must reset on close so subsequent hover-leave closes cleanly"
    );
}

#[component]
fn NativePreviewCardFmW1Hc2Scenario() -> Element {
    rsx! {
        div {
            style: "padding: 40px;",
            button {
                id: "hc2-lead",
                r#type: "button",
                "Lead"
            }
            PreviewCardRoot {
                id: "hc2-root",
                open_delay: 140,
                close_delay: 0,
                PreviewCardTrigger {
                    id: "hc2-trigger",
                    href: "https://example.com",
                    style: "display: inline-block; padding: 8px 16px;",
                    "Trigger"
                }
                PreviewCardPortal {
                    PreviewCardPositioner {
                        side: PlacementSide::Bottom,
                        side_offset: 24.0,
    PreviewCardPopup {
                        id: "hc2-content",
                        style: "width: 220px; height: 80px; padding: 12px;",
                        "Corridor Content"
                    }
}
                }
            }
        }
    }
}

#[test]
fn fm_w1_hc2_preview_card_focus_respects_open_delay_and_corridor_closes_on_stall() {
    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut harness = mount_native_scenario(NativePreviewCardFmW1Hc2Scenario);

    // DEC-HC-2: Keyboard focus must respect open_delay (not open immediately before 140ms).
    click_and_pump(&mut harness, "#hc2-lead");
    send_key_and_pump(&mut harness, Key::Named(NamedKey::Tab), Code::Tab);
    advance_frame_and_pump(&mut harness, 0.02);
    assert!(
        harness.query("#hc2-content").is_none(),
        "DEC-HC-2: Keyboard focus must wait for open_delay_ms before opening"
    );

    std::thread::sleep(std::time::Duration::from_millis(170));
    advance_frame_and_pump(&mut harness, 0.02);
    assert!(
        harness.query("#hc2-content").is_some(),
        "DEC-HC-2: Keyboard focus must open once open_delay_ms elapses"
    );

    send_key_and_pump(&mut harness, Key::Named(NamedKey::Escape), Code::Escape);
    advance_frame_and_pump(&mut harness, 0.02);
    assert!(harness.query("#hc2-content").is_none());

    // H-3 (LD-1): Stationary hover inside the axis-aligned trough stays open indefinitely
    // (zero stall timer in trough), while stalling outside the trough in the diagonal polygon
    // corridor closes once stall_timeout_ms (300ms) elapses.
    let (tx, ty) = harness.center_of("#hc2-trigger");
    harness.move_mouse_to(tx, ty);
    harness.pump();
    std::thread::sleep(std::time::Duration::from_millis(170));
    advance_frame_and_pump(&mut harness, 0.02);
    advance_frame_and_pump(&mut harness, 0.02);
    assert!(harness.query("#hc2-content").is_some());

    let trig_rect = harness.layout_rect("#hc2-trigger");
    let content_rect = harness.layout_rect("#hc2-content");
    let mid_x = trig_rect.x + trig_rect.width * 0.5;
    let gap_y = (trig_rect.y + trig_rect.height + content_rect.y) * 0.5;

    harness.move_mouse_to(mid_x, gap_y);
    advance_frame_and_pump(&mut harness, 0.02);
    assert!(
        harness.query("#hc2-content").is_some(),
        "PreviewCard must stay open while pointer enters axis-aligned trough"
    );

    // Stationary hover inside trough for > 300ms must stay open (zero stall timer in trough).
    std::thread::sleep(std::time::Duration::from_millis(360));
    advance_frame_and_pump(&mut harness, 0.02);
    advance_frame_and_pump(&mut harness, 0.02);
    assert!(
        harness.query("#hc2-content").is_some(),
        "LD-1: Stationary hover inside PreviewCard trough must remain open past 300ms"
    );

    // Move outside the narrower trigger trough into the non-trough diagonal polygon corridor
    // (fast enough to pass velocity check), then stall > 300ms -> closes via stall_timeout_ms.
    let diag_x = (trig_rect.x + trig_rect.width + content_rect.x + content_rect.width) * 0.5;
    let diag_y = content_rect.y - 4.0;
    harness.move_mouse_to(diag_x, diag_y);
    advance_frame_and_pump(&mut harness, 0.02);

    std::thread::sleep(std::time::Duration::from_millis(360));
    advance_frame_and_pump(&mut harness, 0.02);
    advance_frame_and_pump(&mut harness, 0.02);
    assert!(
        harness.query("#hc2-content").is_none(),
        "LD-1/H-3: Stalling outside the trough in the diagonal corridor must close after 300ms timeout"
    );
}

#[derive(Clone, Props)]
struct PreviewCardMetaProbeProps {
    arrow_padding_out: Rc<RefCell<f32>>,
    branches_out: Rc<RefCell<Vec<String>>>,
}

impl PartialEq for PreviewCardMetaProbeProps {
    fn eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.arrow_padding_out, &other.arrow_padding_out)
            && Rc::ptr_eq(&self.branches_out, &other.branches_out)
    }
}

#[component]
fn PreviewCardArrowPaddingProbe(out: Rc<RefCell<f32>>) -> Element {
    let ctx = use_context::<PreviewCardRootContext>();
    *out.borrow_mut() = ctx.runtime.read().effective_arrow_padding();
    rsx! {}
}

#[component]
fn NativePreviewCardPeAndGuardScenario(props: PreviewCardMetaProbeProps) -> Element {
    use monoxus::foundation::shared::Direction;
    use monoxus_dom_overlays_core::popover::{PopoverPopup, PopoverPositioner, PopoverPortal, PopoverRoot, PopoverTrigger};

    let branches_cb = props.branches_out.clone();
    use_context_provider(|| {
        OverlayBranchContext::new_root(Some(Rc::new(move |ids: &[String]| {
            *branches_cb.borrow_mut() = ids.to_vec();
        })))
    });

    rsx! {
        div {
            style: "padding: 40px;",
            // Closed force_mount PreviewCard must NOT register parent OverlayBranchContext (M-2).
            PreviewCardRoot {
                id: "hc-fm-closed-root",
                default_open: false,
                PreviewCardTrigger { id: "hc-fm-closed-trigger", "Closed Trigger" }
                PreviewCardPortal {
                    force_mount: true,
                    PreviewCardPositioner {
                        force_mount: true,
    PreviewCardPopup {
                        id: "hc-fm-closed-content",
                        "Closed Force Mount"
                    }
}
                }
            }
            // Modal Popover activates modal pointer lock so nested PreviewCard emits pointer-events: auto (H-5).
            // Also verifies floating PreviewCardPopup, PreviewCardPositioner keeps dir="rtl" (M-5) and forwards arrow_padding (M-4).
            PopoverRoot {
                id: "hc-modal-host",
                default_open: true,
                modal: Some(true),
                PopoverTrigger { id: "hc-modal-trigger", "Host" }
                PopoverPortal {
                    PopoverPositioner { PopoverPopup {
                        id: "hc-modal-popover-content",
                        PreviewCardRoot {
                            id: "hc-rtl-root",
                            default_open: true,
                            PreviewCardTrigger {
                                id: "hc-rtl-trigger",
                                style: "display: inline-block; padding: 6px 12px;",
                                "RTL Trigger"
                            }
                            PreviewCardPortal {
                                PreviewCardPositioner {
                                    align: PlacementAlign::Start,
                                    arrow_padding: 12.0,
    PreviewCardPopup {
                                    id: "hc-rtl-content",
                                    dir: Some(Direction::Rtl),
                                    style: "width: 180px; padding: 8px;",
                                    "RTL Modal Card"
                                    PreviewCardArrow { id: "hc-rtl-arrow" }
                                    PreviewCardArrowPaddingProbe {
                                        out: props.arrow_padding_out.clone(),
                                    }
                                }
}
                            }
                        }
                    } }
                }
            }
        }
    }
}

#[test]
fn fm_w1_pe_and_guard_preview_card_modal_pointer_events_rtl_dir_arrow_padding_and_force_mount_branch()
 {
    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let arrow_padding_out = Rc::new(RefCell::new(0.0_f32));
    let branches_out = Rc::new(RefCell::new(Vec::<String>::new()));

    let mut harness = mount_native_scenario_with_props(
        NativePreviewCardPeAndGuardScenario,
        PreviewCardMetaProbeProps {
            arrow_padding_out: arrow_padding_out.clone(),
            branches_out: branches_out.clone(),
        },
    );
    advance_frame_and_pump(&mut harness, 0.02);

    // M-2: Closed force_mount PreviewCardPopup, PreviewCardPositioner must NOT register into parent OverlayBranchContext.
    assert!(
        !branches_out
            .borrow()
            .iter()
            .any(|b| b == "hc-fm-closed-content"),
        "M-2: Closed force_mount PreviewCardPopup, PreviewCardPositioner must not register in parent OverlayBranchContext, got {:?}",
        *branches_out.borrow()
    );

    // H-5: Open PreviewCardPopup, PreviewCardPositioner under active modal pointer lock must emit `pointer-events: auto;`
    // via namespaced `Some("style")` (reflected in Blitz live `style_attribute`).
    let style = {
        let nid = harness.node("#hc-rtl-content");
        let base = harness.base();
        let node = base.get_node(nid).unwrap();
        let mut css = String::new();
        if let Some(block) = node
            .element_data()
            .and_then(|el| el.style_attribute.as_ref())
        {
            let _ = block.read_with(&node.guard().read()).to_css(&mut css);
        }
        css
    };
    assert!(
        style.contains("pointer-events: auto;"),
        "H-5: PreviewCardPopup, PreviewCardPositioner must emit `pointer-events: auto;` under modal pointer lock, got: {style}"
    );

    // M-5: Floating PreviewCardPopup, PreviewCardPositioner must preserve `dir="rtl"` attribute for Floating UI `is_rtl`.
    assert_eq!(
        harness.attr("#hc-rtl-content", "dir").as_deref(),
        Some("rtl"),
        "M-5: Floating PreviewCardPopup, PreviewCardPositioner must preserve dir='rtl'"
    );

    // M-4: PreviewCardPopup, PreviewCardPositioner's `arrow_padding` override must flow to PreviewCardRuntime / PreviewCardArrow.
    assert!(
        (*arrow_padding_out.borrow() - 12.0).abs() < 1e-4,
        "M-4: Expected effective arrow_padding 12.0, got {}",
        *arrow_padding_out.borrow()
    );
}
