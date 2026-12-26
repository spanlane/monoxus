#![allow(unused_imports)]

use dioxus::prelude::*;
use monoxus::foundation::overlay::OverlayPayload;
use monoxus::foundation::shared::ScopeHandle;
use monoxus::kernel::{ChangeEvent, ChangeReason, ChangeSource};
use monoxus_dom_overlays::drawer::{self, DrawerBackdrop, DrawerClose, DrawerContent, DrawerDef, DrawerDescription, DrawerDirection, DrawerDragPhysics, DrawerDragReleaseInput, DrawerIndent, DrawerIndentBackground, DrawerMode, DrawerRoot, DrawerOpenChangeReason, DrawerPopup, DrawerPortal, DrawerProvider, DrawerReleaseDecision, DrawerSnapContext, DrawerSnapPoint, DrawerState, DrawerSwipeArea, DrawerSwipeDirection, DrawerSwipeHandle, DrawerTitle, DrawerTrigger, DrawerViewport, evaluate_drag_release, resolve_snap_points, use_drawer_context, use_drawer_handle, use_drawer_payload};
use monoxus_dom_overlays_core::dialog::{DialogPopup, DialogPortal, DialogRoot, DialogTitle, DialogTrigger};

use crate::common;

use blitz_traits::events::{BlitzPointerEvent, BlitzPointerId, MouseEventButton, MouseEventButtons, PointerCoords, PointerDetails, UiEvent, UiEventData};
use common::native_fixture::*;
use keyboard_types::{Code, Key, NamedKey};
use super::fixtures::{make_mouse_ptr, make_touch_ptr, parse_css_px_var};
use super::handles_and_focus_test::DrawerPayloadProbe;

#[component]
fn NativeModalAboveDrawerApp() -> Element {
    rsx! {
        div { style: "width: 600px; height: 600px;",
            DrawerRoot {
                id: "modal-above-drawer",
                default_open: true,
                direction: DrawerDirection::Bottom,
                snap_points: vec![
                    DrawerSnapPoint::Fraction(0.4),
                    DrawerSnapPoint::Fraction(0.9),
                ],
                default_snap_point: Some(DrawerSnapPoint::Fraction(0.4)),
                modal_above: Some(DrawerSnapPoint::Fraction(0.4)),
                DrawerPortal {
                    DrawerBackdrop {
                        id: "ma-overlay",
                        style: "position: fixed; inset: 0;",
                    }
                    DrawerViewport {
                        id: "ma-viewport",
                        style: "position: fixed; inset: 0;",
                        DrawerPopup {
                            id: "ma-popup",
                            style: "position: fixed; left: 0; right: 0; bottom: 0; height: 300px;",
                            DrawerSwipeHandle {
                                id: "ma-handle",
                                interactive: true,
                                style: "width: 80px; height: 24px;",
                                "Expand"
                            }
                            DrawerContent {
                                DrawerTitle { "Modal Above" }
                            }
                        }
                    }
                }
            }
        }
    }
}

#[test]
fn test_native_drawer_modal_above_overlay_pointer_events_none() {
    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut harness = mount_native_scenario(NativeModalAboveDrawerApp);

    assert!(
        harness.query("#ma-overlay").is_none(),
        "overlay must be suppressed while active snap point is at or below modal_above"
    );
    assert_eq!(
        harness.attr("#ma-popup", "aria-modal").as_deref(),
        Some("false")
    );

    let overlay_style_css =
        |harness: &blitz_test_harness::Harness<dioxus_native_dom::DioxusDocument>, sel: &str| {
            let nid = harness.node(sel);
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

    click_and_pump(&mut harness, "#ma-handle");
    assert!(
        harness.query("#ma-overlay").is_some(),
        "overlay must mount once snap point rises above modal_above"
    );
    assert_eq!(harness.attr("#ma-overlay", "data-interactive"), None);
    assert_eq!(
        harness.attr("#ma-popup", "aria-modal").as_deref(),
        Some("true")
    );
    let modal_style = overlay_style_css(&harness, "#ma-overlay");
    assert!(
        modal_style.contains("pointer-events: auto;")
            && !modal_style.contains("pointer-events: none;"),
        "modal overlay above modal_above must enable pointer-events, got: {modal_style}"
    );

    click_and_pump(&mut harness, "#ma-handle");
    assert!(
        harness.query("#ma-overlay").is_none(),
        "overlay must unmount when returning to an interactive snap point"
    );
}

#[component]
fn NativeModalAboveForceMountOverlayApp() -> Element {
    rsx! {
        div { style: "width: 600px; height: 600px;",
            DrawerRoot {
                id: "modal-above-forced-drawer",
                default_open: true,
                direction: DrawerDirection::Bottom,
                snap_points: vec![
                    DrawerSnapPoint::Fraction(0.4),
                    DrawerSnapPoint::Fraction(0.9),
                ],
                default_snap_point: Some(DrawerSnapPoint::Fraction(0.4)),
                modal_above: Some(DrawerSnapPoint::Fraction(0.4)),
                DrawerPortal {
                    DrawerBackdrop {
                        id: "ma-forced-overlay",
                        force_mount: true,
                        style: "position: fixed; inset: 0;",
                    }
                    DrawerViewport {
                        DrawerPopup {
                            id: "ma-forced-popup",
                            style: "position: fixed; left: 0; right: 0; bottom: 0; height: 300px;",
                            DrawerSwipeHandle {
                                id: "ma-forced-handle",
                                interactive: true,
                                style: "width: 80px; height: 24px;",
                                "Expand"
                            }
                            DrawerContent {
                                DrawerTitle { "Modal Above Forced" }
                            }
                        }
                    }
                }
            }
        }
    }
}

#[test]
fn test_native_drawer_modal_above_force_mount_overlay_pointer_events_none() {
    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut harness = mount_native_scenario(NativeModalAboveForceMountOverlayApp);

    let overlay_style_css =
        |harness: &blitz_test_harness::Harness<dioxus_native_dom::DioxusDocument>| {
            let nid = harness.node("#ma-forced-overlay");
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

    assert_eq!(
        harness
            .attr("#ma-forced-overlay", "data-interactive")
            .as_deref(),
        Some("")
    );
    let interactive_style = overlay_style_css(&harness);
    assert!(
        interactive_style.contains("pointer-events: none;"),
        "force_mount overlay below modal_above must have pointer-events: none, got: {interactive_style}"
    );

    click_and_pump(&mut harness, "#ma-forced-handle");
    assert_eq!(harness.attr("#ma-forced-overlay", "data-interactive"), None);
    let modal_style = overlay_style_css(&harness);
    assert!(
        modal_style.contains("pointer-events: auto;")
            && !modal_style.contains("pointer-events: none;"),
        "force_mount overlay above modal_above must enable pointer-events, got: {modal_style}"
    );
}

#[component]
fn NativeNestedStackAndDialogApp() -> Element {
    let mut level2_open = use_signal(|| false);
    let mut level3_open = use_signal(|| false);
    let mut dialog_open = use_signal(|| false);
    let physics = DrawerDragPhysics {
        velocity_threshold: 100.0,
        ..DrawerDragPhysics::ios_default()
    };

    rsx! {
        div { style: "width: 600px; height: 700px;",
            DrawerRoot {
                id: "nest-l1",
                default_open: true,
                swipe_direction: DrawerSwipeDirection::Down,
                physics: Some(physics),
                DrawerPortal {
                    DrawerBackdrop { id: "l1-backdrop", style: "position: fixed; inset: 0; pointer-events: none;" }
                    DrawerViewport {
                        id: "l1-viewport",
                        style: "position: fixed; inset: 0; pointer-events: none;",
                        DrawerPopup {
                            id: "l1-popup",
                            style: "position: fixed; left: 0; width: 600px; bottom: 0; height: 300px; pointer-events: auto;",
                            DrawerSwipeHandle {
                                id: "l1-handle",
                                style: "width: 120px; height: 24px;",
                            }
                            DrawerContent {
                                DrawerTitle { "Level 1" }
                                button {
                                    id: "toggle-l2",
                                    style: "width: 80px; height: 24px;",
                                    onclick: move |_| level2_open.set(!level2_open()),
                                    "L2"
                                }
                                button {
                                    id: "toggle-dlg",
                                    style: "width: 80px; height: 24px;",
                                    onclick: move |_| dialog_open.set(!dialog_open()),
                                    "Dlg"
                                }
                                // Plain nested DrawerRoot (level 2, taller: 400px).
                                DrawerRoot {
                                    id: "nest-l2",
                                    open: Some(level2_open()),
                                    on_open_change: move |next| level2_open.set(next),
                                    disable_pointer_dismissal: true,
                                    swipe_direction: DrawerSwipeDirection::Down,
                                    physics: Some(physics),
                                    DrawerPortal {
                                        DrawerBackdrop { id: "l2-backdrop" }
                                        DrawerViewport {
                                            id: "l2-viewport",
                                            style: "position: fixed; inset: 0; pointer-events: none;",
                                            DrawerPopup {
                                                id: "l2-popup",
                                                style: "position: fixed; left: 160px; width: 440px; bottom: 0; height: 400px; pointer-events: auto;",
                                                DrawerSwipeHandle {
                                                    id: "l2-handle",
                                                    style: "width: 120px; height: 24px;",
                                                }
                                                DrawerContent {
                                                    DrawerTitle { "Level 2" }
                                                    button {
                                                        id: "toggle-l3",
                                                        style: "width: 80px; height: 24px;",
                                                        onclick: move |_| level3_open.set(!level3_open()),
                                                        "L3"
                                                    }
                                                    DrawerClose {
                                                        id: "close-l2",
                                                        style: "width: 80px; height: 24px;",
                                                        "Close L2"
                                                    }
                                                    // Level 3 nested drawer (tallest: 500px).
                                                    DrawerRoot {
                                                        id: "nest-l3",
                                                        open: Some(level3_open()),
                                                        on_open_change: move |next| level3_open.set(next),
                                                        disable_pointer_dismissal: true,
                                                        swipe_direction: DrawerSwipeDirection::Down,
                                                        physics: Some(physics),
                                                        DrawerPortal {
                                                            DrawerViewport {
                                                                id: "l3-viewport",
                                                                style: "position: fixed; inset: 0; pointer-events: none;",
                                                                DrawerPopup {
                                                                    id: "l3-popup",
                                                                    style: "position: fixed; left: 320px; width: 280px; bottom: 0; height: 500px; pointer-events: auto;",
                                                                    DrawerSwipeHandle {
                                                                        id: "l3-handle",
                                                                        style: "width: 120px; height: 24px;",
                                                                    }
                                                                    DrawerContent {
                                                                        DrawerTitle { "Level 3" }
                                                                        DrawerClose {
                                                                            id: "close-l3",
                                                                            style: "width: 80px; height: 24px;",
                                                                            "Close L3"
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
                                }
                                // Nested Dialog inside Drawer (must NOT increment --nested-drawers).
                                DialogRoot {
                                    open: Some(dialog_open()),
                                    on_open_change: move |next| dialog_open.set(next),
                                    DialogTrigger { style: "display: none;", "Open Dialog" }
                                    DialogPortal {
                                        DialogPopup {
                                            id: "inner-dialog",
                                            DialogTitle { "Nested Dialog" }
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
}

/// Assertion 3 (S5): 3-level nested stack, frozen `--drawer-height`, `--drawer-frontmost-height`,
/// blocked parent drag, canceled child drag reset, and nested `Dialog` exclusion.
#[test]
fn test_native_drawer_nested_3_level_stack_and_dialog_exclusion() {
    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut harness = mount_native_scenario(NativeNestedStackAndDialogApp);
    advance_frame_and_pump(&mut harness, 0.02);

    // Initially only Level 1 is open (300px).
    let l1_initial_style = harness.attr("#l1-popup", "style").unwrap_or_default();
    assert!(
        l1_initial_style.contains("--nested-drawers: 0;"),
        "L1 should start with --nested-drawers: 0;, got: {l1_initial_style}"
    );
    assert!(
        l1_initial_style.contains("--drawer-frontmost-height: 300px;"),
        "L1 frontmost height should be 300px, got: {l1_initial_style}"
    );

    // Open Level 2 (400px) -> L2 backdrop suppressed, L1 frozen at 300px, frontmost 400px.
    click_and_pump(&mut harness, "#toggle-l2");
    advance_frame_and_pump(&mut harness, 0.02);
    assert!(
        harness.query("#l2-backdrop").is_none(),
        "nested DrawerBackdrop must be suppressed unless force_render is true"
    );
    assert_eq!(
        harness.attr("#l2-popup", "data-nested").as_deref(),
        Some("")
    );

    // Open Level 3 (500px) -> L1 has --nested-drawers: 2, frozen --drawer-height: 300px, frontmost: 500px.
    click_and_pump(&mut harness, "#toggle-l3");
    advance_frame_and_pump(&mut harness, 0.02);

    assert_eq!(
        harness
            .attr("#l1-popup", "data-nested-drawer-open")
            .as_deref(),
        Some("")
    );
    let l1_stacked_style = harness.attr("#l1-popup", "style").unwrap_or_default();
    assert!(
        l1_stacked_style.contains("--nested-drawers: 2;"),
        "L1 must report --nested-drawers: 2;, got: {l1_stacked_style}"
    );
    assert!(
        l1_stacked_style.contains("--drawer-height: 300px;"),
        "L1 must keep frozen --drawer-height: 300px;, got: {l1_stacked_style}"
    );
    assert!(
        l1_stacked_style.contains("--drawer-frontmost-height: 500px;"),
        "L1 must track tallest child --drawer-frontmost-height: 500px;, got: {l1_stacked_style}"
    );

    // Parent drag while nested drawers are open is blocked.
    let (p1x, p1y) = harness.center_of("#l1-handle");
    harness.dispatch(UiEvent::untimed(UiEventData::PointerDown(make_mouse_ptr(
        p1x,
        p1y,
        MouseEventButtons::Primary,
    ))));
    harness.pump();
    harness.dispatch(UiEvent::untimed(UiEventData::PointerMove(make_mouse_ptr(
        p1x,
        p1y + 40.0,
        MouseEventButtons::Primary,
    ))));
    harness.pump();
    assert_eq!(
        harness.attr("#l1-popup", "data-swiping"),
        None,
        "dragging parent drawer while nested child is open must be blocked"
    );
    harness.dispatch(UiEvent::untimed(UiEventData::PointerUp(make_mouse_ptr(
        p1x,
        p1y + 40.0,
        MouseEventButtons::None,
    ))));
    harness.pump();

    // Drag Level 3 downward -> parent L2 and L1 report data-nested-drawer-swiping and progress > 0.
    assert_eq!(
        harness.attr("#l3-popup", "data-open").as_deref(),
        Some(""),
        "L3 must still be open before dragging"
    );
    let (p3x, p3y) = harness.center_of("#l3-handle");
    harness.dispatch(UiEvent::untimed(UiEventData::PointerDown(make_mouse_ptr(
        p3x,
        p3y,
        MouseEventButtons::Primary,
    ))));
    harness.pump();
    harness.dispatch(UiEvent::untimed(UiEventData::PointerMove(make_mouse_ptr(
        p3x,
        p3y + 100.0,
        MouseEventButtons::Primary,
    ))));
    harness.pump();
    assert_eq!(
        harness.attr("#l3-popup", "data-swiping").as_deref(),
        Some(""),
        "L3 itself must be swiping during downward drag"
    );
    assert_eq!(
        harness
            .attr("#l2-popup", "data-nested-drawer-swiping")
            .as_deref(),
        Some("")
    );
    assert_eq!(
        harness
            .attr("#l1-popup", "data-nested-drawer-swiping")
            .as_deref(),
        Some("")
    );
    let l1_swiping_style = harness.attr("#l1-popup", "style").unwrap_or_default();
    assert!(
        !l1_swiping_style.contains("--drawer-swipe-progress: 0;"),
        "L1 must reflect non-zero nested swipe progress, got: {l1_swiping_style}"
    );

    // Cancel Level 3 drag -> parent data-nested-drawer-swiping and --drawer-swipe-progress reset to 0.
    harness.dispatch(UiEvent::untimed(UiEventData::PointerCancel(make_mouse_ptr(
        p3x,
        p3y + 100.0,
        MouseEventButtons::None,
    ))));
    harness.pump();
    assert_eq!(harness.attr("#l2-popup", "data-nested-drawer-swiping"), None);
    assert_eq!(harness.attr("#l1-popup", "data-nested-drawer-swiping"), None);
    let l1_reset_style = harness.attr("#l1-popup", "style").unwrap_or_default();
    assert!(
        l1_reset_style.contains("--drawer-swipe-progress: 0;"),
        "canceled child drag must reset parent --drawer-swipe-progress to 0, got: {l1_reset_style}"
    );

    // Close L3 and L2 via their inner DrawerClose buttons, then open a nested Dialog inside L1 -> Dialog must NOT increment --nested-drawers.
    click_and_pump(&mut harness, "#close-l3");
    advance_frame_and_pump(&mut harness, 0.02);
    click_and_pump(&mut harness, "#close-l2");
    advance_frame_and_pump(&mut harness, 0.02);
    click_and_pump(&mut harness, "#toggle-dlg");
    advance_frame_and_pump(&mut harness, 0.02);
    assert!(harness.query("#inner-dialog").is_some());
    assert_eq!(harness.attr("#l1-popup", "data-nested-drawer-open"), None);
    let l1_with_dialog_style = harness.attr("#l1-popup", "style").unwrap_or_default();
    assert!(
        l1_with_dialog_style.contains("--nested-drawers: 0;"),
        "nested Dialog must NOT increment --nested-drawers, got: {l1_with_dialog_style}"
    );
}

#[component]
fn NativeModalityMatrixApp(modal: DrawerMode, disable_pointer_dismissal: bool) -> Element {
    rsx! {
        div { style: "width: 600px; height: 600px;",
            button {
                id: "outside-btn",
                style: "width: 100px; height: 36px;",
                "Outside"
            }
            DrawerRoot {
                id: "mode-drawer",
                default_open: true,
                modal: modal,
                disable_pointer_dismissal: disable_pointer_dismissal,
                swipe_direction: DrawerSwipeDirection::Down,
                DrawerTrigger {
                    id: "mode-trigger",
                    style: "width: 100px; height: 36px;",
                    "Open"
                }
                DrawerPortal {
                    DrawerBackdrop {
                        id: "mode-backdrop",
                        style: "position: fixed; inset: 0;",
                    }
                    DrawerViewport {
                        id: "mode-viewport",
                        style: "position: fixed; left: 0; right: 0; bottom: 0; height: 240px;",
                        DrawerPopup {
                            id: "mode-popup",
                            style: "width: 100%; height: 240px;",
                            DrawerSwipeHandle {
                                id: "mode-handle",
                                style: "width: 100%; height: 32px;",
                            }
                            DrawerContent {
                                DrawerTitle { "Mode Drawer" }
                                button {
                                    id: "inside-btn-1",
                                    style: "width: 80px; height: 32px;",
                                    "One"
                                }
                                button {
                                    id: "inside-btn-2",
                                    style: "width: 80px; height: 32px;",
                                    "Two"
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

/// Assertion 4 (S5): Modality & dismissal matrix (`NonModal` + `disable_pointer_dismissal` + `TrapFocus`).
#[test]
fn test_native_drawer_modality_and_dismissal_matrix() {
    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());

    // 1. `modal: NonModal`, `disable_pointer_dismissal: false`: closes on outside click and focus-out.
    {
        let mut harness = mount_native_scenario_with_props(
            NativeModalityMatrixApp,
            NativeModalityMatrixAppProps {
                modal: DrawerMode::NonModal,
                disable_pointer_dismissal: false,
            },
        );
        assert!(harness.query("#mode-backdrop").is_none());
        assert!(harness.query("#mode-popup").is_some());
        click_and_pump(&mut harness, "#outside-btn");
        assert!(
            harness.query("#mode-popup").is_none(),
            "non-modal drawer with disable_pointer_dismissal=false must close on outside press"
        );
    }

    // 2. `modal: NonModal`, `disable_pointer_dismissal: true`:
    //    stays open on outside click and focus-out, but still closes on Escape and Swipe.
    {
        let mut harness = mount_native_scenario_with_props(
            NativeModalityMatrixApp,
            NativeModalityMatrixAppProps {
                modal: DrawerMode::NonModal,
                disable_pointer_dismissal: true,
            },
        );
        click_and_pump(&mut harness, "#outside-btn");
        focus_node(&mut harness, "#outside-btn");
        assert!(
            harness.query("#mode-popup").is_some(),
            "disable_pointer_dismissal=true must ignore outside click and focus-out"
        );

        // Escape still closes it.
        focus_node(&mut harness, "#mode-popup");
        send_key_and_pump(&mut harness, Key::Named(NamedKey::Escape), Code::Escape);
        assert!(
            harness.query("#mode-popup").is_none(),
            "disable_pointer_dismissal=true must still allow Escape dismissal"
        );

        // Reopen and swipe past half height (> 120px) -> Swipe still closes it.
        click_and_pump(&mut harness, "#mode-trigger");
        assert!(harness.query("#mode-popup").is_some());
        let (hx, hy) = harness.center_of("#mode-handle");
        harness.dispatch(UiEvent::untimed(UiEventData::PointerDown(make_mouse_ptr(
            hx,
            hy,
            MouseEventButtons::Primary,
        ))));
        harness.pump();
        harness.dispatch(UiEvent::untimed(UiEventData::PointerMove(make_mouse_ptr(
            hx,
            hy + 160.0,
            MouseEventButtons::Primary,
        ))));
        harness.pump();
        harness.dispatch(UiEvent::untimed(UiEventData::PointerUp(make_mouse_ptr(
            hx,
            hy + 160.0,
            MouseEventButtons::None,
        ))));
        harness.pump();
        advance_frame_and_pump(&mut harness, 0.02);
        assert!(
            harness.query("#mode-popup").is_none(),
            "disable_pointer_dismissal=true must still allow Swipe dismissal"
        );
    }

    // 3. `modal: DrawerMode::TrapFocus`: no backdrop, no outside inert shielding, Tab stays trapped.
    {
        let mut harness = mount_native_scenario_with_props(
            NativeModalityMatrixApp,
            NativeModalityMatrixAppProps {
                modal: DrawerMode::TrapFocus,
                disable_pointer_dismissal: false,
            },
        );
        assert!(
            harness.query("#mode-backdrop").is_none(),
            "TrapFocus must not render a backdrop by default"
        );
        assert_eq!(
            harness.attr("#outside-btn", "inert"),
            None,
            "TrapFocus must not apply modal inert shielding to external DOM"
        );
        focus_node(&mut harness, "#inside-btn-2");
        send_key_and_pump(&mut harness, Key::Named(NamedKey::Tab), Code::Tab);
        assert_native_focus_id(&harness, "#inside-btn-1");
    }
}

#[component]
fn NativeNonModalDrawerApp(force_mount_overlay: bool) -> Element {
    rsx! {
        div { style: "width: 600px; height: 600px;",
            DrawerRoot {
                id: "non-modal-drawer",
                default_open: true,
                modal: false,
                direction: DrawerDirection::Bottom,
                DrawerPortal {
                    DrawerBackdrop {
                        id: "non-modal-overlay",
                        force_mount: force_mount_overlay,
                        style: "position: fixed; inset: 0;",
                    }
                    DrawerViewport {
                        DrawerPopup {
                            id: "non-modal-popup",
                            style: "position: fixed; left: 0; right: 0; bottom: 0; height: 240px;",
                            DrawerContent {
                                DrawerTitle { "Non-Modal Drawer" }
                            }
                        }
                    }
                }
            }
        }
    }
}

#[test]
fn test_native_drawer_non_modal_suppresses_overlay() {
    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());

    {
        let harness = mount_native_scenario_with_props(
            NativeNonModalDrawerApp,
            NativeNonModalDrawerAppProps {
                force_mount_overlay: false,
            },
        );
        assert!(harness.query("#non-modal-overlay").is_none());
        assert!(harness.query("#non-modal-popup").is_some());
        assert_eq!(
            harness.attr("#non-modal-popup", "aria-modal").as_deref(),
            Some("false")
        );
    }

    {
        let harness = mount_native_scenario_with_props(
            NativeNonModalDrawerApp,
            NativeNonModalDrawerAppProps {
                force_mount_overlay: true,
            },
        );
        assert!(harness.query("#non-modal-overlay").is_some());
        let overlay_style = harness.attr("#non-modal-overlay", "style").unwrap_or_default();
        assert!(
            overlay_style.contains("pointer-events: none;"),
            "force_mount overlay on non-modal drawer must keep pointer-events: none, got: {overlay_style}"
        );
    }
}

#[component]
fn NativeNonModalFullViewportDetachedApp(disable_pointer_dismissal: bool) -> Element {
    let handle = use_drawer_handle::<String>();
    let mut popup_clicks = use_signal(|| 0usize);

    rsx! {
        div { style: "width: 600px; height: 600px; position: relative;",
            DrawerTrigger {
                id: "nm-vp-trig-a",
                handle: handle.clone(),
                payload: Some(OverlayPayload::new("Trigger A".to_string())),
                style: "position: fixed; left: 20px; top: 20px; width: 110px; height: 32px; z-index: 1;",
                "Trigger A"
            }
            DrawerTrigger {
                id: "nm-vp-trig-b",
                handle: handle.clone(),
                payload: Some(OverlayPayload::new("Trigger B".to_string())),
                style: "position: fixed; left: 150px; top: 20px; width: 110px; height: 32px; z-index: 1;",
                "Trigger B"
            }
            button {
                id: "nm-vp-outside-btn",
                style: "position: fixed; left: 20px; top: 80px; width: 110px; height: 32px; z-index: 1;",
                "Outside"
            }
            DrawerRoot {
                id: "nm-vp-root",
                handle: handle,
                modal: false,
                disable_pointer_dismissal: disable_pointer_dismissal,
                swipe_direction: DrawerSwipeDirection::Right,
                DrawerPortal {
                    DrawerViewport {
                        id: "nm-vp-viewport",
                        style: "position: fixed; inset: 0; z-index: 50;",
                        DrawerPopup {
                            id: "nm-vp-popup",
                            style: "position: fixed; right: 0; top: 0; bottom: 0; width: 220px; z-index: 50;",
                            DrawerContent {
                                DrawerTitle { "Detached Non-Modal" }
                                DrawerPayloadProbe {}
                                button {
                                    id: "nm-vp-inner-btn",
                                    "data-clicks": "{popup_clicks}",
                                    style: "width: 100px; height: 32px;",
                                    onclick: move |_| popup_clicks += 1,
                                    "Inner Action"
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

/// Blocker 1 (`FM-W2-DR-2`): Non-modal `DrawerViewport` must emit `pointer-events: none;`
/// (never `pointer-events: auto;`), letting physical clicks pass through to external
/// detached triggers while `DrawerPopup` keeps `pointer-events: auto;` and non-modal
/// outside dismissal continues working when `disable_pointer_dismissal: false`.
#[test]
fn test_native_drawer_non_modal_viewport_pointer_events_none_allows_detached_triggers() {
    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());

    // 1. `modal: false, disable_pointer_dismissal: true`: physical click on Trigger B passes
    //    through full-screen `z-index: 50` `DrawerViewport` while `DrawerPopup` stays interactive.
    {
        let mut harness = mount_native_scenario_with_props(
            NativeNonModalFullViewportDetachedApp,
            NativeNonModalFullViewportDetachedAppProps {
                disable_pointer_dismissal: true,
            },
        );

        click_and_pump(&mut harness, "#nm-vp-trig-a");
        advance_frame_and_pump(&mut harness, 0.05);
        assert!(harness.query("#nm-vp-popup").is_some());
        assert_eq!(
            harness.attr("#drawer-payload-probe", "data-payload").as_deref(),
            Some("Trigger A")
        );

        let vp_style = harness.attr("#nm-vp-viewport", "style").unwrap_or_default();
        assert!(
            vp_style.contains("pointer-events: none;")
                && !vp_style.contains("pointer-events: auto;"),
            "non-modal DrawerViewport must emit pointer-events: none; (not auto), got: {vp_style}"
        );

        let popup_style = harness.attr("#nm-vp-popup", "style").unwrap_or_default();
        assert!(
            popup_style.contains("pointer-events: auto;"),
            "open DrawerPopup must keep pointer-events: auto; in non-modal mode, got: {popup_style}"
        );

        // Physical click inside DrawerPopup succeeds.
        click_and_pump(&mut harness, "#nm-vp-inner-btn");
        assert_eq!(
            harness.attr("#nm-vp-inner-btn", "data-clicks").as_deref(),
            Some("1"),
            "DrawerPopup must remain interactive in non-modal mode"
        );

        // Physical click on external detached Trigger B (z-index: 1 behind z-index: 50 viewport)
        // must NOT be intercepted by DrawerViewport.
        click_and_pump(&mut harness, "#nm-vp-trig-b");
        advance_frame_and_pump(&mut harness, 0.05);
        assert!(harness.query("#nm-vp-popup").is_some());
        assert_eq!(
            harness.attr("#drawer-payload-probe", "data-payload").as_deref(),
            Some("Trigger B"),
            "physical click on external detached Trigger B must pass through non-modal DrawerViewport"
        );
        assert_eq!(
            harness.attr("#nm-vp-trig-b", "aria-expanded").as_deref(),
            Some("true")
        );
        assert_eq!(
            harness.attr("#nm-vp-trig-a", "aria-expanded").as_deref(),
            Some("false")
        );
    }

    // 2. `modal: false, disable_pointer_dismissal: false`: clicking outside through
    //    `pointer-events: none;` `DrawerViewport` still dismisses cleanly.
    {
        let mut harness = mount_native_scenario_with_props(
            NativeNonModalFullViewportDetachedApp,
            NativeNonModalFullViewportDetachedAppProps {
                disable_pointer_dismissal: false,
            },
        );

        click_and_pump(&mut harness, "#nm-vp-trig-a");
        advance_frame_and_pump(&mut harness, 0.05);
        assert!(harness.query("#nm-vp-popup").is_some());

        click_and_pump(&mut harness, "#nm-vp-outside-btn");
        advance_frame_and_pump(&mut harness, 0.25);
        assert!(
            harness.query("#nm-vp-popup").is_none(),
            "non-modal drawer with disable_pointer_dismissal=false must dismiss on outside click"
        );
    }
}

#[component]
fn NativeFullViewportOutsideClickApp() -> Element {
    let physics = DrawerDragPhysics {
        velocity_threshold: 100.0,
        ..DrawerDragPhysics::ios_default()
    };
    rsx! {
        div { style: "width: 600px; height: 600px; position: relative;",
            DrawerRoot {
                swipe_direction: DrawerSwipeDirection::Left,
                physics: Some(physics),
                DrawerSwipeArea {
                    id: "full-vp-zone",
                    style: "position: fixed; left: 0; top: 0; bottom: 0; width: 40px;",
                }
                DrawerTrigger {
                    id: "full-vp-trigger",
                    style: "position: fixed; left: 250px; top: 20px; width: 120px; height: 40px;",
                    "Open Drawer"
                }
                DrawerPortal {
                    DrawerBackdrop {
                        id: "full-vp-backdrop",
                        style: "position: fixed; inset: 0;",
                    }
                    DrawerViewport {
                        id: "full-vp-viewport",
                        style: "position: fixed; inset: 0;",
                        DrawerPopup {
                            id: "drawer-swipe-area-popup",
                            style: "position: fixed; left: 0; top: 0; bottom: 0; width: 200px;",
                            DrawerContent {
                                DrawerTitle { "Edge Swipe Drawer" }
                            }
                        }
                    }
                }
            }
        }
    }
}

/// Blocker 2 (`FM-W2-DR-4` & `W2-GAP-1`): Modal `DrawerRoot` with full-screen `DrawerViewport`
/// covering `DrawerBackdrop` and custom `id` on `DrawerPopup` must dismiss when clicking
/// directly on `DrawerViewport` outside `DrawerPopup` after BOTH trigger open and swipe-area
/// open, while still suppressing the trailing physical release click 10/10 times.
#[test]
fn test_native_drawer_modal_fullscreen_viewport_outside_click_dismisses_10x() {
    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut harness = mount_native_scenario(NativeFullViewportOutsideClickApp);

    // Case 1: Open via trigger click, verify viewport has pointer-events: auto, then click
    // directly on full-screen DrawerViewport outside DrawerPopup at (450, 200).
    click_and_pump(&mut harness, "#full-vp-trigger");
    advance_frame_and_pump(&mut harness, 0.05);
    assert!(
        harness.query("#drawer-swipe-area-popup").is_some(),
        "Case 1: drawer should open via trigger click"
    );
    let vp_style = harness.attr("#full-vp-viewport", "style").unwrap_or_default();
    assert!(
        vp_style.contains("pointer-events: auto;"),
        "modal open DrawerViewport must emit pointer-events: auto;, got: {vp_style}"
    );

    click_at_and_pump(&mut harness, 450.0, 200.0);
    advance_frame_and_pump(&mut harness, 0.25);
    assert!(
        harness.query("#drawer-swipe-area-popup").is_none(),
        "Case 1: clicking full-screen DrawerViewport outside popup after trigger open must dismiss"
    );

    // Case 2: Swipe-area open 10/10 times releasing over full-screen DrawerViewport (x=300)
    // must suppress trailing physical release click, then dismiss on fresh click at (450, 200).
    for iter in 0..10 {
        assert!(
            harness.query("#drawer-swipe-area-popup").is_none(),
            "iteration {iter}: drawer should start closed"
        );

        harness.dispatch(UiEvent::untimed(UiEventData::PointerDown(make_mouse_ptr(
            10.0,
            200.0,
            MouseEventButtons::Primary,
        ))));
        harness.pump();
        harness.dispatch(UiEvent::untimed(UiEventData::PointerMove(make_mouse_ptr(
            80.0,
            200.0,
            MouseEventButtons::Primary,
        ))));
        harness.pump();
        harness.dispatch(UiEvent::untimed(UiEventData::PointerMove(make_mouse_ptr(
            300.0,
            200.0,
            MouseEventButtons::Primary,
        ))));
        harness.pump();
        harness.dispatch(UiEvent::untimed(UiEventData::PointerUp(make_mouse_ptr(
            300.0,
            200.0,
            MouseEventButtons::None,
        ))));
        harness.pump();
        advance_frame_and_pump(&mut harness, 0.05);
        assert!(
            harness.query("#drawer-swipe-area-popup").is_some(),
            "iteration {iter}: trailing release click over full-screen DrawerViewport must NOT dismiss swipe-opened drawer"
        );

        click_at_and_pump(&mut harness, 450.0, 200.0);
        advance_frame_and_pump(&mut harness, 0.25);
        assert!(
            harness.query("#drawer-swipe-area-popup").is_none(),
            "iteration {iter}: fresh click on full-screen DrawerViewport outside popup after swipe-open must dismiss"
        );
    }
}
