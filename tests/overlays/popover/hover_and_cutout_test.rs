#![allow(unused_imports)]

use std::{cell::RefCell, rc::Rc};

use dioxus::prelude::*;
use monoxus_dom_overlays_core::popover::{PopoverAnchor, PopoverArrow, PopoverClose, PopoverPopup, PopoverPositioner, PopoverContext, PopoverDescription, PopoverPortal, PopoverRoot, PopoverTitle, PopoverTrigger};

#[cfg(feature = "native")]
#[test]
fn native_w75_popover_animating_trigger_switch_viewport_auto_resize_and_instant() {
    use crate::common::native_fixture::*;
    use dioxus::prelude::keyboard_types::{Code, Key, NamedKey};
    use monoxus::Popover;
    use monoxus::foundation::overlay::use_popover_handle;

    #[component]
    fn AnimatingPopoverScenario() -> Element {
        let handle = use_popover_handle::<&'static str>();
        let payload = handle.payload().unwrap_or("narrow");

        rsx! {
            style {
                r#"
                #w75-anim-pop-pos {{
                    width: var(--positioner-width);
                    height: var(--positioner-height);
                    transition: left 180ms ease, top 180ms ease;
                }}
                #w75-anim-pop-popup {{
                    width: var(--popup-width, auto);
                    height: var(--popup-height, auto);
                    transition: width 180ms ease, height 180ms ease;
                }}
                #w75-anim-pop-vp [data-current] {{
                    transition: opacity 180ms ease;
                }}
                "#
            }
            div { style: "width: 700px; height: 400px; padding: 24px; display: flex; gap: 120px;",
                Popover::Trigger {
                    id: "w75-anim-pop-t1",
                    style: "width: 90px; height: 32px;",
                    handle: handle.clone(),
                    payload: handle.trigger_payload("narrow"),
                    "Trigger 1"
                }
                Popover::Trigger {
                    id: "w75-anim-pop-t2",
                    style: "width: 90px; height: 32px;",
                    handle: handle.clone(),
                    payload: handle.trigger_payload("wide"),
                    "Trigger 2"
                }
                Popover {
                    handle: handle.clone(),
                    Popover::Portal {
                        Popover::Positioner {
                            id: "w75-anim-pop-pos",
                            Popover::Popup {
                                id: "w75-anim-pop-popup",
                                Popover::Viewport {
                                    id: "w75-anim-pop-vp",
                                    if payload == "narrow" {
                                        div {
                                            id: "w75-pop-inner-id",
                                            style: "width: 120px; height: 40px;",
                                            "Narrow Body"
                                        }
                                    } else {
                                        div {
                                            id: "w75-pop-inner-id",
                                            style: "width: 260px; height: 90px;",
                                            "Wide Body"
                                        }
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
    let mut harness = mount_native_scenario(AnimatingPopoverScenario);

    // 1. Open on Trigger 1 -> initial measurement sets --positioner-width (~120px) and leaves --popup-width: auto.
    click_and_pump(&mut harness, "#w75-anim-pop-t1");
    advance_frame_and_pump(&mut harness, 0.02);
    advance_frame_and_pump(&mut harness, 0.02);
    let pos_style_1 = harness.attr("#w75-anim-pop-pos", "style").unwrap_or_default();
    let pop_style_1 = harness.attr("#w75-anim-pop-popup", "style").unwrap_or_default();
    assert!(
        pos_style_1.contains("--positioner-width: 120px;"),
        "expected initial --positioner-width: 120px, got: {pos_style_1}"
    );
    assert!(
        pop_style_1.contains("--popup-width: auto;"),
        "expected initial idle --popup-width: auto, got: {pop_style_1}"
    );
    assert!(
        !pos_style_1.contains("transition: none"),
        "Positioner must never emit inline transition: none, got: {pos_style_1}"
    );
    assert!(
        !pos_style_1.contains("width: max-content") && !pos_style_1.contains("min-width: max-content"),
        "Positioner must never emit width: max-content, got: {pos_style_1}"
    );
    assert_eq!(harness.attr("#w75-anim-pop-pos", "data-instant"), None);

    // 2. Switch to Trigger 2 while open -> data-instant must stay None during move, [data-previous] mounts ID-stripped clone with inert + position: absolute, and size updates to 260px.
    click_and_pump(&mut harness, "#w75-anim-pop-t2");
    assert_eq!(
        harness.attr("#w75-anim-pop-pos", "data-instant"),
        None,
        "data-instant must be None during active trigger switch move"
    );
    assert!(
        harness.query("#w75-anim-pop-vp-previous").is_some(),
        "[data-previous] must mount during trigger switch"
    );
    let prev_style = harness
        .attr("#w75-anim-pop-vp-previous", "style")
        .unwrap_or_default();
    assert!(
        prev_style.contains("position: absolute;"),
        "expected [data-previous] position: absolute, got: {prev_style}"
    );
    assert!(
        harness.attr("#w75-anim-pop-vp-previous", "inert").is_some(),
        "[data-previous] must carry inert attribute"
    );
    assert_eq!(
        harness.text_content("#w75-anim-pop-vp-previous").trim(),
        "Narrow Body",
        "[data-previous] must contain cloned previous content"
    );
    // Cloned element must have `id` stripped so `#w75-pop-inner-id` resolves to the new [data-current] body.
    assert_eq!(
        harness.text_content("#w75-pop-inner-id").trim(),
        "Wide Body",
        "cloned [data-previous] children must strip duplicate id attributes"
    );

    // Advance 1 frame -> [data-previous] gains data-ending-style="" and --positioner-width targets 260px.
    advance_frame_and_pump(&mut harness, 0.016);
    assert_eq!(
        harness
            .attr("#w75-anim-pop-vp-previous", "data-ending-style")
            .as_deref(),
        Some("")
    );
    let pos_style_2 = harness.attr("#w75-anim-pop-pos", "style").unwrap_or_default();
    assert!(
        pos_style_2.contains("--positioner-width: 260px;"),
        "expected switched --positioner-width: 260px (not frozen at 120px), got: {pos_style_2}"
    );

    // Advance past 180ms transition -> [data-previous] cleans up, --popup-width resets to auto.
    advance_frame_and_pump(&mut harness, 0.016);
    advance_frame_and_pump(&mut harness, 0.25);
    assert!(
        harness.query("#w75-anim-pop-vp-previous").is_none(),
        "[data-previous] must clean up once viewport transition finishes"
    );
    let pop_style_settled = harness
        .attr("#w75-anim-pop-popup", "style")
        .unwrap_or_default();
    assert!(
        pop_style_settled.contains("--popup-width: auto;"),
        "expected settled --popup-width: auto after switch finishes, got: {pop_style_settled}"
    );

    // Close via Escape -> TriggerChange must be cleared on close.
    send_key_and_pump(&mut harness, Key::Named(NamedKey::Escape), Code::Escape);
    advance_frame_and_pump(&mut harness, 0.30);
    assert!(harness.query("#w75-anim-pop-popup").is_none());
}

#[cfg(feature = "native")]
#[test]
fn native_w76_popover_modal_cutout_outside_click_and_hover_leave() {
    use crate::common::native_fixture::*;
    use dioxus::prelude::keyboard_types::{Code, Key, NamedKey};
    use monoxus::Popover;

    #[component]
    fn W76PopoverScenario() -> Element {
        rsx! {
            div { style: "width: 700px; height: 500px; padding: 40px; display: flex; gap: 32px; align-items: flex-start;",
                div {
                    id: "w76-pop-bg",
                    style: "width: 40px; height: 40px;",
                    "bg"
                }
                button {
                    id: "w76-pop-other",
                    style: "width: 80px; height: 32px;",
                    "Other"
                }
                Popover {
                    modal: true,
                    Popover::Trigger {
                        id: "w76-modal-pop-trig",
                        style: "width: 90px; height: 32px;",
                        "ModalPop"
                    }
                    Popover::Portal {
                        Popover::Positioner {
                            Popover::Popup {
                                id: "w76-modal-pop-popup",
                                style: "width: 140px; height: 60px; background: white;",
                                button { id: "w76-modal-pop-inner", "Inner" }
                            }
                        }
                    }
                }
                Popover {
                    modal: false,
                    Popover::Trigger {
                        id: "w76-nm-pop-trig",
                        style: "width: 90px; height: 32px;",
                        "NonModalPop"
                    }
                    Popover::Portal {
                        Popover::Positioner {
                            Popover::Popup {
                                id: "w76-nm-pop-popup",
                                style: "width: 140px; height: 60px; background: white;",
                                button { id: "w76-nm-pop-inner", "Inner" }
                            }
                        }
                    }
                }
                Popover {
                    modal: false,
                    Popover::Trigger {
                        id: "w76-hover-pop-trig",
                        style: "width: 90px; height: 32px;",
                        open_on_hover: true,
                        delay: 0,
                        close_delay: 0,
                        "HoverPop"
                    }
                    Popover::Portal {
                        Popover::Positioner {
                            Popover::Popup {
                                id: "w76-hover-pop-popup",
                                style: "width: 140px; height: 60px; background: white;",
                                button { id: "w76-hover-pop-inner", "Inner" }
                            }
                        }
                    }
                }
            }
        }
    }

    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut harness = mount_native_scenario(W76PopoverScenario);
    advance_frame_and_pump(&mut harness, 0.02);

    // 1. Modal Popover trigger cutout: emits `pointer-events: auto;` and is not `inert`.
    click_and_pump(&mut harness, "#w76-modal-pop-trig");
    advance_frame_and_pump(&mut harness, 0.02);
    assert!(harness.query("#w76-modal-pop-popup").is_some());
    let trig_style = harness
        .attr("#w76-modal-pop-trig", "style")
        .unwrap_or_default();
    assert!(
        trig_style.contains("pointer-events: auto;"),
        "Modal PopoverTrigger must emit pointer-events: auto while open, got: {trig_style}"
    );
    assert_eq!(
        harness.attr("#w76-modal-pop-trig", "inert"),
        None,
        "Modal PopoverTrigger must be in modal_keep_ids and not inert"
    );
    send_key_and_pump(&mut harness, Key::Named(NamedKey::Escape), Code::Escape);
    advance_frame_and_pump(&mut harness, 0.02);
    assert!(harness.query("#w76-modal-pop-popup").is_none());

    // 2. Non-modal non-focusable outside click restores trigger focus.
    click_and_pump(&mut harness, "#w76-nm-pop-trig");
    advance_frame_and_pump(&mut harness, 0.02);
    assert!(harness.query("#w76-nm-pop-popup").is_some());
    click_and_pump(&mut harness, "#w76-pop-bg");
    advance_frame_and_pump(&mut harness, 0.02);
    assert!(harness.query("#w76-nm-pop-popup").is_none());
    assert_native_focus_id(&harness, "w76-nm-pop-trig");

    // 3. Hover-leave suppresses focus theft while hover-open + Escape still restores focus if entered.
    focus_node(&mut harness, "#w76-pop-other");
    assert_native_focus_id(&harness, "w76-pop-other");
    let (hx, hy) = harness.center_of("#w76-hover-pop-trig");
    harness.move_mouse_to(hx, hy);
    advance_frame_and_pump(&mut harness, 0.03);
    assert!(harness.query("#w76-hover-pop-popup").is_some());
    assert_native_focus_id(&harness, "w76-pop-other");

    harness.move_mouse_to(5.0, 5.0);
    advance_frame_and_pump(&mut harness, 0.05);
    advance_frame_and_pump(&mut harness, 0.05);
    assert!(harness.query("#w76-hover-pop-popup").is_none());
    assert_native_focus_id(&harness, "w76-pop-other");

    // Hover open again, move focus into popup, then press Escape -> restores pre-open focus (`#w76-pop-other`).
    harness.move_mouse_to(hx, hy);
    advance_frame_and_pump(&mut harness, 0.03);
    assert!(harness.query("#w76-hover-pop-popup").is_some());
    focus_node(&mut harness, "#w76-hover-pop-inner");
    assert_native_focus_id(&harness, "w76-hover-pop-inner");
    send_key_and_pump(&mut harness, Key::Named(NamedKey::Escape), Code::Escape);
    advance_frame_and_pump(&mut harness, 0.03);
    assert!(harness.query("#w76-hover-pop-popup").is_none());
    assert_native_focus_id(&harness, "w76-pop-other");
}

#[cfg(feature = "native")]
#[test]
fn native_popover_wave77_modal_single_trigger_cutout_and_non_modal_switch_focus_return() {
    use crate::common::native_fixture::*;
    use monoxus::Popover;

    #[component]
    fn W77PopoverScenario() -> Element {
        let modal_handle = Popover::use_handle::<&'static str>();
        let nm_handle = Popover::use_handle::<&'static str>();
        rsx! {
            div {
                id: "w77-pop-stage",
                style: "width: 720px; height: 420px; padding: 24px; display: flex; flex-direction: column; gap: 20px;",
                div { style: "display: flex; gap: 16px;",
                    Popover::Trigger {
                        id: "w77-modal-pop-t1",
                        handle: modal_handle.clone(),
                        payload: modal_handle.trigger_payload("one"),
                        style: "width: 90px; height: 32px;",
                        "Modal 1"
                    }
                    Popover::Trigger {
                        id: "w77-modal-pop-t2",
                        handle: modal_handle.clone(),
                        payload: modal_handle.trigger_payload("two"),
                        style: "width: 90px; height: 32px;",
                        "Modal 2"
                    }
                    Popover {
                        handle: modal_handle.clone(),
                        modal: true,
                        Popover::Portal {
                            Popover::Positioner {
                                Popover::Popup {
                                    id: "w77-modal-pop-popup",
                                    style: "width: 140px; height: 60px; background: white;",
                                    button { id: "w77-modal-pop-inner", "Modal Inner" }
                                }
                            }
                        }
                    }
                }
                div { style: "display: flex; gap: 16px;",
                    Popover::Trigger {
                        id: "w77-nm-det-pop-t1",
                        handle: nm_handle.clone(),
                        payload: nm_handle.trigger_payload("one"),
                        style: "width: 90px; height: 32px;",
                        "Det 1"
                    }
                    Popover::Trigger {
                        id: "w77-nm-det-pop-t2",
                        handle: nm_handle.clone(),
                        payload: nm_handle.trigger_payload("two"),
                        style: "width: 90px; height: 32px;",
                        "Det 2"
                    }
                    Popover {
                        handle: nm_handle.clone(),
                        modal: false,
                        Popover::Portal {
                            Popover::Positioner {
                                Popover::Popup {
                                    id: "w77-nm-det-pop-popup",
                                    style: "width: 140px; height: 60px; background: white;",
                                    button { id: "w77-nm-det-pop-inner", "Det Inner" }
                                }
                            }
                        }
                    }
                }
                div { style: "display: flex; gap: 16px;",
                    Popover {
                        modal: false,
                        Popover::Trigger {
                            id: "w77-nm-inl-pop-t1",
                            style: "width: 90px; height: 32px;",
                            "Inl 1"
                        }
                        Popover::Trigger {
                            id: "w77-nm-inl-pop-t2",
                            style: "width: 90px; height: 32px;",
                            "Inl 2"
                        }
                        Popover::Portal {
                            Popover::Positioner {
                                Popover::Popup {
                                    id: "w77-nm-inl-pop-popup",
                                    style: "width: 140px; height: 60px; background: white;",
                                    button { id: "w77-nm-inl-pop-inner", "Inl Inner" }
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut harness = mount_native_scenario(W77PopoverScenario);
    advance_frame_and_pump(&mut harness, 0.02);

    // (a) Modal multi-trigger popover keeps pointer-events: auto ONLY on active Trigger 1,
    // and clicking inactive Trigger 2 dismisses back to Trigger 1 instead of switching.
    click_and_pump(&mut harness, "#w77-modal-pop-t1");
    advance_frame_and_pump(&mut harness, 0.02);
    assert!(harness.query("#w77-modal-pop-popup").is_some());
    let t1_style = harness.attr("#w77-modal-pop-t1", "style").unwrap_or_default();
    let t2_style = harness.attr("#w77-modal-pop-t2", "style").unwrap_or_default();
    assert!(
        t1_style.contains("pointer-events: auto;"),
        "Active modal PopoverTrigger 1 must emit pointer-events: auto;, got: {t1_style}"
    );
    assert!(
        !t2_style.contains("pointer-events: auto;"),
        "Inactive modal PopoverTrigger 2 must NOT emit pointer-events: auto;, got: {t2_style}"
    );
    assert_eq!(harness.attr("#w77-modal-pop-t1", "inert"), None);
    click_and_pump(&mut harness, "#w77-modal-pop-t2");
    advance_frame_and_pump(&mut harness, 0.03);
    assert!(
        harness.query("#w77-modal-pop-popup").is_none(),
        "Clicking inactive Trigger 2 while modal Popover is open must dismiss instead of switching"
    );
    assert_native_focus_id(&harness, "w77-modal-pop-t1");

    // (b) Non-modal detached multi-trigger Popover switching T1 -> T2 -> Escape restores focus to T2.
    click_and_pump(&mut harness, "#w77-nm-det-pop-t1");
    advance_frame_and_pump(&mut harness, 0.02);
    assert!(harness.query("#w77-nm-det-pop-popup").is_some());
    click_and_pump(&mut harness, "#w77-nm-det-pop-t2");
    advance_frame_and_pump(&mut harness, 0.02);
    assert!(harness.query("#w77-nm-det-pop-popup").is_some());
    assert_eq!(
        harness.attr("#w77-nm-det-pop-t2", "data-popup-open").as_deref(),
        Some("")
    );
    send_key_and_pump(&mut harness, Key::Named(NamedKey::Escape), Code::Escape);
    advance_frame_and_pump(&mut harness, 0.03);
    assert!(harness.query("#w77-nm-det-pop-popup").is_none());
    assert_native_focus_id(&harness, "w77-nm-det-pop-t2");

    // (c) Non-modal inline multi-trigger Popover switching T1 -> T2 -> Escape restores focus to T2.
    click_and_pump(&mut harness, "#w77-nm-inl-pop-t1");
    advance_frame_and_pump(&mut harness, 0.02);
    assert!(harness.query("#w77-nm-inl-pop-popup").is_some());
    click_and_pump(&mut harness, "#w77-nm-inl-pop-t2");
    advance_frame_and_pump(&mut harness, 0.02);
    assert!(harness.query("#w77-nm-inl-pop-popup").is_some());
    assert_eq!(
        harness.attr("#w77-nm-inl-pop-t2", "data-popup-open").as_deref(),
        Some("")
    );
    send_key_and_pump(&mut harness, Key::Named(NamedKey::Escape), Code::Escape);
    advance_frame_and_pump(&mut harness, 0.03);
    assert!(harness.query("#w77-nm-inl-pop-popup").is_none());
    assert_native_focus_id(&harness, "w77-nm-inl-pop-t2");
}

#[cfg(feature = "native")]
#[test]
fn w78_popover_hover_bridge_stick_and_data_pressed() {
    use crate::common::native_fixture::{NATIVE_TEST_LOCK, advance_frame_and_pump, click_and_pump, mount_native_scenario};
    use monoxus::Popover;
    use monoxus::foundation::overlay::PlacementSide;

    #[component]
    fn W78PopoverScenario() -> Element {
        let detached_handle = Popover::use_handle::<()>();
        rsx! {
            div {
                style: "width: 900px; height: 600px; padding: 60px; display: flex; gap: 80px; align-items: flex-start;",

                // (a) Inline open_on_hover Popover
                Popover {
                    Popover::Trigger {
                        id: "w78-pop-trigger",
                        open_on_hover: true,
                        delay: 0,
                        close_delay: 0,
                        style: "width: 100px; height: 32px;",
                        "Hover Popover"
                    }
                    Popover::Portal {
                        Popover::Positioner {
                            side: PlacementSide::Bottom,
                            side_offset: 16.0,
                            Popover::Popup {
                                id: "w78-pop-popup",
                                style: "width: 180px; height: 80px; background: white;",
                                "Popover Body"
                            }
                        }
                    }
                }

                // (b) Detached handle open_on_hover Popover
                Popover::Trigger {
                    id: "w78-det-pop-trigger",
                    handle: detached_handle.clone(),
                    open_on_hover: true,
                    delay: 0,
                    close_delay: 0,
                    style: "width: 120px; height: 32px;",
                    "Detached Hover"
                }
                Popover {
                    handle: detached_handle,
                    Popover::Portal {
                        Popover::Positioner {
                            side: PlacementSide::Bottom,
                            side_offset: 16.0,
                            Popover::Popup {
                                id: "w78-det-pop-popup",
                                style: "width: 180px; height: 80px; background: white;",
                                "Detached Body"
                            }
                        }
                    }
                }
            }
        }
    }

    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut harness = mount_native_scenario(W78PopoverScenario);
    advance_frame_and_pump(&mut harness, 0.02);

    // (a) Inline open_on_hover Popover:
    let (tx, ty) = harness.center_of("#w78-pop-trigger");
    harness.move_mouse_to(tx, ty);
    advance_frame_and_pump(&mut harness, 0.02);
    advance_frame_and_pump(&mut harness, 0.02);
    assert!(harness.query("#w78-pop-popup").is_some());
    assert_eq!(
        harness.attr("#w78-pop-trigger", "data-pressed"),
        None,
        "LD-2: Hover-opened PopoverTrigger must not emit data-pressed before click promotion"
    );

    // Stationary hover in trigger<->popup trough stays open past 300ms.
    let trig_rect = harness.layout_rect("#w78-pop-trigger");
    let popup_rect = harness.layout_rect("#w78-pop-popup");
    let gap_x = trig_rect.x + trig_rect.width * 0.5;
    let gap_y = (trig_rect.y + trig_rect.height + popup_rect.y) * 0.5;
    harness.move_mouse_to(gap_x, gap_y);
    advance_frame_and_pump(&mut harness, 0.02);
    std::thread::sleep(std::time::Duration::from_millis(340));
    advance_frame_and_pump(&mut harness, 0.02);
    assert!(
        harness.query("#w78-pop-popup").is_some(),
        "LD-1: Stationary hover in Popover trough must remain open"
    );

    // Exit cleanly, re-hover, and click within < 500ms -> sticks open & emits data-pressed.
    harness.move_mouse_to(5.0, 5.0);
    advance_frame_and_pump(&mut harness, 0.03);
    advance_frame_and_pump(&mut harness, 0.03);
    assert!(harness.query("#w78-pop-popup").is_none());

    harness.move_mouse_to(tx, ty);
    advance_frame_and_pump(&mut harness, 0.02);
    assert!(harness.query("#w78-pop-popup").is_some());

    click_and_pump(&mut harness, "#w78-pop-trigger");
    advance_frame_and_pump(&mut harness, 0.02);
    assert!(
        harness.query("#w78-pop-popup").is_some(),
        "LD-2: Impatient click (< 500ms) on hover-opened Popover trigger must stick open"
    );
    assert_eq!(
        harness.attr("#w78-pop-trigger", "data-pressed").as_deref(),
        Some(""),
        "LD-2: Click-promoted PopoverTrigger must emit data-pressed"
    );
    harness.move_mouse_to(5.0, 5.0);
    advance_frame_and_pump(&mut harness, 0.03);
    advance_frame_and_pump(&mut harness, 0.03);
    assert!(
        harness.query("#w78-pop-popup").is_some(),
        "LD-2: Click-promoted Popover must ignore hover-leave"
    );
    click_and_pump(&mut harness, "#w78-pop-trigger");
    advance_frame_and_pump(&mut harness, 0.03);
    assert!(harness.query("#w78-pop-popup").is_none());

    // Patient click (>= 500ms) closes the Popover.
    harness.move_mouse_to(5.0, 5.0);
    advance_frame_and_pump(&mut harness, 0.02);
    harness.move_mouse_to(tx, ty);
    advance_frame_and_pump(&mut harness, 0.02);
    assert!(harness.query("#w78-pop-popup").is_some());
    std::thread::sleep(std::time::Duration::from_millis(530));
    advance_frame_and_pump(&mut harness, 0.02);
    click_and_pump(&mut harness, "#w78-pop-trigger");
    advance_frame_and_pump(&mut harness, 0.03);
    assert!(
        harness.query("#w78-pop-popup").is_none(),
        "LD-2: Patient click (>= 500ms) on hover-opened Popover trigger must close"
    );

    // (b) Detached handle open_on_hover Popover.
    let (dtx, dty) = harness.center_of("#w78-det-pop-trigger");
    harness.move_mouse_to(dtx, dty);
    advance_frame_and_pump(&mut harness, 0.02);
    advance_frame_and_pump(&mut harness, 0.02);
    assert!(harness.query("#w78-det-pop-popup").is_some());

    click_and_pump(&mut harness, "#w78-det-pop-trigger");
    advance_frame_and_pump(&mut harness, 0.02);
    assert!(
        harness.query("#w78-det-pop-popup").is_some(),
        "LD-2: Detached open_on_hover Popover trigger must stick open on < 500ms click"
    );
    harness.move_mouse_to(5.0, 5.0);
    advance_frame_and_pump(&mut harness, 0.03);
    advance_frame_and_pump(&mut harness, 0.03);
    assert!(
        harness.query("#w78-det-pop-popup").is_some(),
        "LD-2: Detached click-promoted Popover must ignore hover-leave"
    );
    click_and_pump(&mut harness, "#w78-det-pop-trigger");
    advance_frame_and_pump(&mut harness, 0.03);
    assert!(harness.query("#w78-det-pop-popup").is_none());
}
