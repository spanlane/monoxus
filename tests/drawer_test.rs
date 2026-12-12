use dioxus::prelude::*;
use monoxus::dialog::{DialogContent, DialogPortal, DialogRoot, DialogTitle, DialogTrigger};
use monoxus::drawer::{
    self, DrawerBackdrop, DrawerClose, DrawerContent, DrawerDef, DrawerDescription,
    DrawerDirection, DrawerDragPhysics, DrawerDragReleaseInput, DrawerIndent,
    DrawerIndentBackground, DrawerMode, DrawerNestedRoot, DrawerOpenChangeReason, DrawerOutlet,
    DrawerOverlay, DrawerPopup, DrawerPortal, DrawerProvider, DrawerReleaseDecision, DrawerRoot,
    DrawerSnapContext, DrawerSnapPoint, DrawerState, DrawerSwipeDirection, DrawerSwipeHandle,
    DrawerTitle, DrawerTrigger, DrawerViewport, evaluate_drag_release, resolve_snap_points,
    use_drawer_context,
};
use monoxus::foundation::shared::ScopeHandle;
use monoxus::kernel::ChangeEvent;

#[cfg(feature = "native")]
use crate::common;

#[component]
fn DrawerDirectionProbe() -> Element {
    let ctx = use_drawer_context();
    let dir = ctx.direction().as_str();
    let open = ctx.is_open();
    rsx! {
        span {
            id: "drawer-probe",
            "data-probed-direction": "{dir}",
            "data-probed-open": "{open}",
        }
    }
}

#[component]
fn BasicDrawerScenario() -> Element {
    rsx! {
        DrawerProvider {
            DrawerIndentBackground {}
            DrawerIndent {
                DrawerRoot {
                    id: "drawer-basic",
                    default_open: true,
                    direction: DrawerDirection::Right,
                    should_scale_background: true,
                    snap_points: vec![DrawerSnapPoint::Fraction(0.5), DrawerSnapPoint::Fraction(1.0)],
                    default_snap_point: Some(DrawerSnapPoint::Fraction(0.5)),
                    DrawerOutlet {
                        id: "drawer-basic-outlet",
                        DrawerTrigger { "Open Drawer" }
                    }
                    DrawerPortal {
                        DrawerBackdrop {}
                        DrawerViewport {
                            DrawerPopup {
                                DrawerSwipeHandle {}
                                DrawerContent {
                                    DrawerTitle { "Drawer Title" }
                                    DrawerDescription { "Drawer Description" }
                                    DrawerDirectionProbe {}
                                    DrawerClose { "Close" }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn NestedDrawerScenario() -> Element {
    rsx! {
        DrawerRoot {
            id: "drawer-outer",
            default_open: true,
            swipe_direction: DrawerSwipeDirection::Down,
            DrawerPortal {
                DrawerBackdrop {}
                DrawerViewport {
                    DrawerPopup {
                        DrawerContent {
                            DrawerTitle { "Outer" }
                            DrawerNestedRoot {
                                id: "drawer-inner",
                                default_open: true,
                                DrawerPortal {
                                    DrawerViewport {
                                        DrawerPopup {
                                            DrawerContent {
                                                DrawerTitle { "Inner" }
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
}

#[component]
fn ShortAliasDrawerScenario() -> Element {
    rsx! {
        drawer::Provider {
            drawer::IndentBackground {}
            drawer::Indent {
                drawer::Root {
                    default_open: true,
                    drawer::Outlet {
                        drawer::Trigger { "Trigger" }
                    }
                    drawer::Portal {
                        drawer::Backdrop {}
                        drawer::Overlay {}
                        drawer::Viewport {
                            drawer::Popup {
                                drawer::SwipeHandle {}
                                drawer::Content {
                                    drawer::Title { "Alias Title" }
                                    drawer::Description { "Alias Desc" }
                                    drawer::Close { "Done" }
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
fn drawer_scenarios_render_cleanly() {
    let mut basic = VirtualDom::new(BasicDrawerScenario);
    basic.rebuild_in_place();

    let mut nested = VirtualDom::new(NestedDrawerScenario);
    nested.rebuild_in_place();

    let mut aliases = VirtualDom::new(ShortAliasDrawerScenario);
    aliases.rebuild_in_place();
}

#[test]
fn drawer_state_and_drag_release_contract() {
    let scope = ScopeHandle::root("drawer").child("test-1");
    let def = DrawerDef::new()
        .with_direction(DrawerDirection::Bottom)
        .with_mode(DrawerMode::Modal)
        .with_dismissible(true)
        .with_snap_points(vec![
            DrawerSnapPoint::Fraction(0.4),
            DrawerSnapPoint::Fraction(0.8),
        ])
        .with_default_snap_point(Some(DrawerSnapPoint::Fraction(0.4)));

    let mut state = DrawerState::new(scope, def, true);
    assert!(state.is_open());
    assert_eq!(state.direction(), DrawerDirection::Bottom);
    assert_eq!(state.popup().role(), "dialog");
    assert_eq!(state.popup().data_swipe_direction(), "down");
    assert!(state.popup().aria_modal());

    let resolved = resolve_snap_points(
        state.snap_points(),
        DrawerSnapContext::new(1000.0, 800.0),
    );
    assert_eq!(resolved.len(), 2);

    let decision = evaluate_drag_release(DrawerDragReleaseInput {
        active_extent_px: 400.0,
        drag_offset_px: 350.0,
        velocity_px_per_ms: 0.9,
        dismissible: true,
        resolved_snaps: &resolved,
        physics: DrawerDragPhysics::ios_default(),
    });
    assert_eq!(decision, DrawerReleaseDecision::Dismiss);

    assert!(state.set_open(false, DrawerOpenChangeReason::CloseButton));
    assert!(!state.is_open());
}

#[cfg(feature = "native")]
mod native_tests {
    use super::*;
    use blitz_traits::events::{
        BlitzPointerEvent, BlitzPointerId, MouseEventButton, MouseEventButtons, PointerCoords,
        PointerDetails, UiEvent, UiEventData,
    };
    use common::native_fixture::*;
    use keyboard_types::{Code, Key, NamedKey};

    fn make_mouse_ptr(x: f32, y: f32, buttons: MouseEventButtons) -> BlitzPointerEvent {
        BlitzPointerEvent {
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
        }
    }

    fn make_touch_ptr(finger: u64, x: f32, y: f32, buttons: MouseEventButtons) -> BlitzPointerEvent {
        BlitzPointerEvent {
            id: BlitzPointerId::finger(finger),
            is_primary: finger == 1,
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
        }
    }

    #[component]
    fn NativeInteractiveDrawerApp() -> Element {
        rsx! {
            div { style: "width: 600px; height: 600px; padding: 16px;",
                DrawerRoot {
                    id: "native-drawer",
                    direction: DrawerDirection::Bottom,
                    should_scale_background: true,
                    snap_points: vec![
                        DrawerSnapPoint::Fraction(0.4),
                        DrawerSnapPoint::Fraction(0.8),
                        DrawerSnapPoint::Fraction(1.0),
                    ],
                    default_snap_point: Some(DrawerSnapPoint::Fraction(0.4)),
                    DrawerOutlet {
                        id: "drawer-outlet",
                        style: "width: 100%; height: 200px;",
                        DrawerTrigger {
                            id: "drawer-trigger",
                            style: "width: 120px; height: 36px;",
                            "Open Drawer"
                        }
                    }
                    DrawerPortal {
                        DrawerOverlay {
                            id: "drawer-overlay",
                            style: "position: fixed; inset: 0;",
                        }
                        DrawerViewport {
                            id: "drawer-viewport",
                            style: "position: fixed; inset: 0;",
                            DrawerPopup {
                                id: "drawer-popup",
                                style: "position: fixed; left: 0; right: 0; bottom: 0; height: 100%;",
                                DrawerSwipeHandle {
                                    id: "drawer-handle",
                                    interactive: true,
                                    style: "width: 80px; height: 24px;",
                                    "Snap"
                                }
                                DrawerContent {
                                    id: "drawer-content",
                                    DrawerTitle { id: "drawer-title", "Native Drawer" }
                                    DrawerDescription { id: "drawer-desc", "Drawer description" }
                                    DrawerClose {
                                        id: "drawer-close",
                                        style: "width: 80px; height: 32px;",
                                        "Close"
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
    fn test_native_drawer_open_close_outlet_and_handle_stepping() {
        let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let mut harness = mount_native_scenario(NativeInteractiveDrawerApp);

        assert_eq!(
            harness.attr("#drawer-trigger", "data-state").as_deref(),
            Some("closed")
        );
        assert_eq!(
            harness.attr("#drawer-trigger", "aria-expanded").as_deref(),
            Some("false")
        );
        assert!(harness.query("#drawer-popup").is_none());
        assert_eq!(
            harness.attr("#drawer-outlet", "data-state").as_deref(),
            Some("closed")
        );
        assert_eq!(harness.attr("#drawer-outlet", "data-open"), None);
        let closed_outlet_style = harness.attr("#drawer-outlet", "style").unwrap_or_default();
        assert!(
            !closed_outlet_style.contains("scale("),
            "closed outlet must not scale, got: {closed_outlet_style}"
        );

        click_and_pump(&mut harness, "#drawer-trigger");
        assert_eq!(
            harness.attr("#drawer-trigger", "data-state").as_deref(),
            Some("open")
        );
        assert_eq!(
            harness.attr("#drawer-trigger", "aria-expanded").as_deref(),
            Some("true")
        );
        assert_eq!(
            harness.attr("#drawer-popup", "role").as_deref(),
            Some("dialog")
        );
        assert_eq!(
            harness.attr("#drawer-popup", "aria-modal").as_deref(),
            Some("true")
        );
        assert_eq!(
            harness.attr("#drawer-popup", "data-state").as_deref(),
            Some("open")
        );
        assert_eq!(
            harness.attr("#drawer-popup", "data-open").as_deref(),
            Some("")
        );
        assert_eq!(
            harness
                .attr("#drawer-popup", "data-drawer-direction")
                .as_deref(),
            Some("bottom")
        );
        assert_eq!(
            harness
                .attr("#drawer-popup", "data-vaul-drawer-direction")
                .as_deref(),
            Some("bottom")
        );
        assert_eq!(
            harness
                .attr("#drawer-popup", "data-swipe-direction")
                .as_deref(),
            Some("down")
        );
        assert_eq!(
            harness.attr("#drawer-popup", "data-snap-point").as_deref(),
            Some("0.4")
        );
        assert_eq!(harness.attr("#drawer-popup", "data-expanded"), None);
        assert_eq!(
            harness
                .attr("#drawer-content", "data-drawer-content")
                .as_deref(),
            Some("")
        );

        // Outlet reflects open state, progress CSS vars, and scale transform.
        assert_eq!(
            harness.attr("#drawer-outlet", "data-state").as_deref(),
            Some("open")
        );
        assert_eq!(
            harness.attr("#drawer-outlet", "data-open").as_deref(),
            Some("")
        );
        let open_outlet_style = harness.attr("#drawer-outlet", "style").unwrap_or_default();
        assert!(
            open_outlet_style.contains("--drawer-progress:"),
            "expected --drawer-progress on outlet, got: {open_outlet_style}"
        );
        assert!(
            open_outlet_style.contains("--drawer-expand:"),
            "expected --drawer-expand on outlet, got: {open_outlet_style}"
        );
        assert!(
            open_outlet_style.contains("transform: scale("),
            "expected scale transform on outlet when should_scale_background=true, got: {open_outlet_style}"
        );

        // Handle click cycles through snap points: 0.4 -> 0.8 -> 1 -> 0.4.
        click_and_pump(&mut harness, "#drawer-handle");
        assert_eq!(
            harness.attr("#drawer-popup", "data-snap-point").as_deref(),
            Some("0.8")
        );
        click_and_pump(&mut harness, "#drawer-handle");
        assert_eq!(
            harness.attr("#drawer-popup", "data-snap-point").as_deref(),
            Some("1")
        );
        assert_eq!(
            harness.attr("#drawer-popup", "data-expanded").as_deref(),
            Some("")
        );
        click_and_pump(&mut harness, "#drawer-handle");
        assert_eq!(
            harness.attr("#drawer-popup", "data-snap-point").as_deref(),
            Some("0.4")
        );

        // Handle keyboard navigation (runs before Popup's bubble COMPOSITE_KEYS stop).
        focus_node(&mut harness, "#drawer-handle");
        send_key_and_pump(&mut harness, Key::Named(NamedKey::ArrowUp), Code::ArrowUp);
        assert_eq!(
            harness.attr("#drawer-popup", "data-snap-point").as_deref(),
            Some("0.8")
        );
        send_key_and_pump(&mut harness, Key::Named(NamedKey::End), Code::End);
        assert_eq!(
            harness.attr("#drawer-popup", "data-snap-point").as_deref(),
            Some("1")
        );
        send_key_and_pump(
            &mut harness,
            Key::Named(NamedKey::ArrowDown),
            Code::ArrowDown,
        );
        assert_eq!(
            harness.attr("#drawer-popup", "data-snap-point").as_deref(),
            Some("0.8")
        );
        send_key_and_pump(&mut harness, Key::Named(NamedKey::Home), Code::Home);
        assert_eq!(
            harness.attr("#drawer-popup", "data-snap-point").as_deref(),
            Some("0.4")
        );

        // Step to 0.8, close via DrawerClose, then reopen -> uncontrolled snap resets to default (0.4).
        click_and_pump(&mut harness, "#drawer-handle");
        assert_eq!(
            harness.attr("#drawer-popup", "data-snap-point").as_deref(),
            Some("0.8")
        );
        click_and_pump(&mut harness, "#drawer-close");
        assert_eq!(
            harness.attr("#drawer-trigger", "data-state").as_deref(),
            Some("closed")
        );
        assert!(harness.query("#drawer-popup").is_none());

        click_and_pump(&mut harness, "#drawer-trigger");
        assert_eq!(
            harness.attr("#drawer-popup", "data-snap-point").as_deref(),
            Some("0.4")
        );
    }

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
                        DrawerOverlay {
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
                        DrawerOverlay {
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
    fn NativeRetainMountExitDrawerApp() -> Element {
        rsx! {
            style {
                "@keyframes drawer-exit-fade {{ from {{ opacity: 1; }} to {{ opacity: 0; }} }}
                 #retain-overlay[data-ending-style],
                 #retain-popup[data-ending-style] {{ animation: drawer-exit-fade 0.2s linear; }}"
            }
            div { style: "width: 600px; height: 600px;",
                DrawerRoot {
                    id: "retain-drawer",
                    direction: DrawerDirection::Bottom,
                    DrawerTrigger {
                        id: "retain-trigger",
                        style: "width: 120px; height: 36px;",
                        "Open"
                    }
                    DrawerPortal {
                        DrawerOverlay {
                            id: "retain-overlay",
                            style: "position: fixed; inset: 0;",
                        }
                        DrawerViewport {
                            id: "retain-viewport",
                            DrawerPopup {
                                id: "retain-popup",
                                style: "position: fixed; left: 0; right: 0; bottom: 0; height: 240px;",
                                DrawerContent {
                                    DrawerTitle { "Retain Mount Drawer" }
                                    DrawerClose {
                                        id: "retain-close",
                                        style: "width: 80px; height: 32px;",
                                        "Close"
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
    fn test_native_drawer_retain_mount_exit_animation() {
        let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let mut harness = mount_native_scenario(NativeRetainMountExitDrawerApp);

        click_and_pump(&mut harness, "#retain-trigger");
        assert_eq!(
            harness.attr("#retain-overlay", "data-state").as_deref(),
            Some("open")
        );
        assert_eq!(
            harness.attr("#retain-popup", "data-state").as_deref(),
            Some("open")
        );

        click_and_pump(&mut harness, "#retain-close");
        assert!(harness.query("#retain-overlay").is_some());
        assert!(harness.query("#retain-popup").is_some());
        assert_eq!(
            harness.attr("#retain-overlay", "data-state").as_deref(),
            Some("closed")
        );
        assert_eq!(
            harness.attr("#retain-popup", "data-state").as_deref(),
            Some("closed")
        );
        assert_eq!(
            harness
                .attr("#retain-overlay", "data-ending-style")
                .as_deref(),
            Some("")
        );
        assert_eq!(
            harness
                .attr("#retain-popup", "data-ending-style")
                .as_deref(),
            Some("")
        );
        let exiting_popup_style = harness.attr("#retain-popup", "style").unwrap_or_default();
        assert!(
            exiting_popup_style.contains("pointer-events: none;"),
            "closing DrawerPopup must disable pointer events, got: {exiting_popup_style}"
        );

        advance_frame_and_pump(&mut harness, 0.25);
        assert!(harness.query("#retain-overlay").is_none());
        assert!(harness.query("#retain-popup").is_none());
    }

    #[component]
    fn NativeSwipeMovementDrawerApp(direction: DrawerDirection) -> Element {
        let content_style = match direction {
            DrawerDirection::Bottom => {
                "position: fixed; left: 0; right: 0; bottom: 0; height: 300px;"
            }
            DrawerDirection::Top => "position: fixed; left: 0; right: 0; top: 0; height: 300px;",
            DrawerDirection::Left => "position: fixed; top: 0; bottom: 0; left: 0; width: 300px;",
            DrawerDirection::Right => "position: fixed; top: 0; bottom: 0; right: 0; width: 300px;",
        };
        let physics = DrawerDragPhysics {
            velocity_threshold: 100.0,
            ..DrawerDragPhysics::ios_default()
        };
        rsx! {
            div { style: "width: 600px; height: 600px;",
                DrawerRoot {
                    id: "swipe-drawer",
                    default_open: true,
                    direction: direction,
                    physics: Some(physics),
                    DrawerPortal {
                        DrawerBackdrop {
                            id: "swipe-backdrop",
                            style: "position: fixed; inset: 0;",
                        }
                        DrawerViewport {
                            id: "swipe-viewport",
                            style: "position: fixed; inset: 0;",
                            DrawerPopup {
                                id: "swipe-popup",
                                style: "{content_style}",
                                DrawerSwipeHandle {
                                    id: "swipe-handle",
                                    style: "width: 100%; height: 40px;",
                                }
                                DrawerContent {
                                    id: "swipe-content",
                                    style: "width: 100%; height: 200px;",
                                    DrawerTitle { "Swipe Drawer" }
                                    p { id: "swipe-body-text", "Selectable text inside content" }
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    /// Assertion 1 (S5): 3-layer text selection vs handle drag + signed movement CSS vars.
    #[test]
    fn test_native_drawer_3_layer_text_selection_vs_handle_drag() {
        let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());

        // 1. Bottom drawer: mouse pointerdown inside DrawerContent does NOT start drag;
        //    mouse pointerdown on DrawerSwipeHandle starts drag and emits --drawer-swipe-movement-y.
        {
            let mut harness = mount_native_scenario_with_props(
                NativeSwipeMovementDrawerApp,
                NativeSwipeMovementDrawerAppProps {
                    direction: DrawerDirection::Bottom,
                },
            );
            assert_eq!(harness.attr("#swipe-popup", "data-swiping"), None);
            assert_eq!(harness.attr("#swipe-popup", "data-expanded"), None);
            let idle_style = harness.attr("#swipe-popup", "style").unwrap_or_default();
            assert!(
                idle_style.contains("pointer-events: auto;")
                    && idle_style.contains("--drawer-swipe-movement-x: 0px;")
                    && idle_style.contains("--drawer-swipe-movement-y: 0px;")
                    && !idle_style.contains("transform:"),
                "unexpected idle DrawerPopup style: {idle_style}"
            );

            // Mouse drag inside DrawerContent (`[data-drawer-content]`) MUST NOT start swipe.
            let (bx, by) = harness.center_of("#swipe-content");
            harness.dispatch(UiEvent::untimed(UiEventData::PointerDown(make_mouse_ptr(
                bx,
                by,
                MouseEventButtons::Primary,
            ))));
            harness.pump();
            harness.dispatch(UiEvent::untimed(UiEventData::PointerMove(make_mouse_ptr(
                bx,
                by + 40.0,
                MouseEventButtons::Primary,
            ))));
            harness.pump();
            assert_eq!(
                harness.attr("#swipe-popup", "data-swiping"),
                None,
                "mouse drag inside DrawerContent must preserve text selection and not start swipe"
            );
            let content_drag_style = harness.attr("#swipe-popup", "style").unwrap_or_default();
            assert!(
                content_drag_style.contains("--drawer-swipe-movement-y: 0px;"),
                "mouse drag inside DrawerContent must keep --drawer-swipe-movement-y at 0px, got: {content_drag_style}"
            );
            harness.dispatch(UiEvent::untimed(UiEventData::PointerUp(make_mouse_ptr(
                bx,
                by + 40.0,
                MouseEventButtons::None,
            ))));
            harness.pump();

            // Mouse drag on DrawerSwipeHandle MUST start swipe and update movement vars.
            let (hx, hy) = harness.center_of("#swipe-handle");
            harness.dispatch(UiEvent::untimed(UiEventData::PointerDown(make_mouse_ptr(
                hx,
                hy,
                MouseEventButtons::Primary,
            ))));
            harness.pump();
            harness.dispatch(UiEvent::untimed(UiEventData::PointerMove(make_mouse_ptr(
                hx,
                hy + 40.0,
                MouseEventButtons::Primary,
            ))));
            harness.pump();

            assert_eq!(
                harness.attr("#swipe-popup", "data-swiping").as_deref(),
                Some("")
            );
            assert_eq!(
                harness.attr("#swipe-backdrop", "data-swiping").as_deref(),
                Some("")
            );
            let drag_style = harness.attr("#swipe-popup", "style").unwrap_or_default();
            assert!(
                drag_style.contains("--drawer-swipe-movement-x: 0px;")
                    && drag_style.contains("--drawer-swipe-movement-y: 40px;")
                    && !drag_style.contains("transform:"),
                "handle drag (+40px) must emit signed movement vars without inline transform, got: {drag_style}"
            );

            harness.dispatch(UiEvent::untimed(UiEventData::PointerUp(make_mouse_ptr(
                hx,
                hy + 40.0,
                MouseEventButtons::None,
            ))));
            harness.pump();

            assert_eq!(harness.attr("#swipe-popup", "data-swiping"), None);
            let settled_style = harness.attr("#swipe-popup", "style").unwrap_or_default();
            assert!(
                settled_style.contains("--drawer-swipe-movement-x: 0px;")
                    && settled_style.contains("--drawer-swipe-movement-y: 0px;"),
                "released DrawerPopup must reset movement vars to 0px, got: {settled_style}"
            );
        }

        // 2. Horizontal Left drawer: dragging leftward (-40px) on handle sets negative x movement.
        {
            let mut harness = mount_native_scenario_with_props(
                NativeSwipeMovementDrawerApp,
                NativeSwipeMovementDrawerAppProps {
                    direction: DrawerDirection::Left,
                },
            );
            let (hx, hy) = harness.center_of("#swipe-handle");
            harness.dispatch(UiEvent::untimed(UiEventData::PointerDown(make_mouse_ptr(
                hx,
                hy,
                MouseEventButtons::Primary,
            ))));
            harness.pump();
            harness.dispatch(UiEvent::untimed(UiEventData::PointerMove(make_mouse_ptr(
                hx - 40.0,
                hy,
                MouseEventButtons::Primary,
            ))));
            harness.pump();

            assert_eq!(
                harness.attr("#swipe-popup", "data-swiping").as_deref(),
                Some("")
            );
            let drag_style = harness.attr("#swipe-popup", "style").unwrap_or_default();
            assert!(
                drag_style.contains("--drawer-swipe-movement-x: -40px;")
                    && drag_style.contains("--drawer-swipe-movement-y: 0px;"),
                "left drag (-40px) must emit negative x movement var, got: {drag_style}"
            );
        }
    }

    #[component]
    fn NativeScrollEdgeHandoffDrawerApp() -> Element {
        let physics = DrawerDragPhysics {
            velocity_threshold: 100.0,
            ..DrawerDragPhysics::ios_default()
        };
        rsx! {
            div { style: "width: 600px; height: 600px;",
                DrawerRoot {
                    id: "scroll-drawer",
                    default_open: true,
                    swipe_direction: DrawerSwipeDirection::Down,
                    physics: Some(physics),
                    DrawerPortal {
                        DrawerBackdrop { id: "scroll-backdrop", style: "position: fixed; inset: 0;" }
                        DrawerViewport {
                            id: "scroll-viewport",
                            style: "position: fixed; inset: 0;",
                            DrawerPopup {
                                id: "scroll-popup",
                                style: "position: fixed; left: 0; right: 0; bottom: 0; height: 320px;",
                                DrawerContent {
                                    id: "scroll-content",
                                    style: "width: 100%; height: 320px;",
                                    // Untagged arbitrary overflow-y: auto container (no data-drawer-scrollable).
                                    div {
                                        id: "auto-scroller",
                                        style: "overflow-y: auto; width: 100%; height: 120px;",
                                        div {
                                            id: "auto-inner",
                                            style: "width: 100%; height: 400px;",
                                            "Scrollable content"
                                        }
                                    }
                                    // Untagged overflow-y: hidden container with overflowing child.
                                    div {
                                        id: "hidden-box",
                                        style: "overflow-y: hidden; width: 100%; height: 120px;",
                                        div {
                                            id: "hidden-inner",
                                            style: "width: 100%; height: 400px;",
                                            "Hidden overflow content"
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

    /// Assertion 2 (S5): Arbitrary `overflow-y: auto` vs `overflow-y: hidden` scroll-edge handoff.
    #[test]
    fn test_native_drawer_arbitrary_scrollable_overflow_auto_vs_hidden() {
        let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let mut harness = mount_native_scenario(NativeScrollEdgeHandoffDrawerApp);

        let scroller_el = oxidase::dom::Document::current()
            .and_then(|doc| doc.element_by_id("auto-scroller"))
            .expect("auto-scroller element");

        // 1. Scroll auto-scroller away from top (`scrollTop = 60`) -> touch drag yields to scroll.
        scroller_el.scroll_to_sync(0.0, 60.0).expect("scroll_to 60");
        harness.pump();
        let (ax, ay) = harness.center_of("#auto-scroller");
        harness.dispatch(UiEvent::untimed(UiEventData::PointerDown(make_touch_ptr(
            1,
            ax,
            ay,
            MouseEventButtons::Primary,
        ))));
        harness.pump();
        harness.dispatch(UiEvent::untimed(UiEventData::PointerMove(make_touch_ptr(
            1,
            ax,
            ay + 40.0,
            MouseEventButtons::Primary,
        ))));
        harness.pump();
        assert_eq!(
            harness.attr("#scroll-popup", "data-swiping"),
            None,
            "touch drag inside overflow-y: auto with scrollTop > 0 must yield to scroll"
        );
        harness.dispatch(UiEvent::untimed(UiEventData::PointerUp(make_touch_ptr(
            1,
            ax,
            ay + 40.0,
            MouseEventButtons::None,
        ))));
        harness.pump();

        // 2. At `scrollTop == 0`, dragging downward hands off to drawer swipe.
        scroller_el.scroll_to_sync(0.0, 0.0).expect("scroll_to 0");
        harness.pump();
        harness.dispatch(UiEvent::untimed(UiEventData::PointerDown(make_touch_ptr(
            1,
            ax,
            ay,
            MouseEventButtons::Primary,
        ))));
        harness.pump();
        harness.dispatch(UiEvent::untimed(UiEventData::PointerMove(make_touch_ptr(
            1,
            ax,
            ay + 40.0,
            MouseEventButtons::Primary,
        ))));
        harness.pump();
        assert_eq!(
            harness.attr("#scroll-popup", "data-swiping").as_deref(),
            Some(""),
            "touch drag downward at scrollTop == 0 must hand off to drawer swipe"
        );
        harness.dispatch(UiEvent::untimed(UiEventData::PointerUp(make_touch_ptr(
            1,
            ax,
            ay + 40.0,
            MouseEventButtons::None,
        ))));
        harness.pump();
        assert_eq!(harness.attr("#scroll-popup", "data-swiping"), None);

        // 3. Inside `overflow-y: hidden` with overflowing child, swipe starts immediately.
        let (hx, hy) = harness.center_of("#hidden-box");
        harness.dispatch(UiEvent::untimed(UiEventData::PointerDown(make_touch_ptr(
            1,
            hx,
            hy,
            MouseEventButtons::Primary,
        ))));
        harness.pump();
        harness.dispatch(UiEvent::untimed(UiEventData::PointerMove(make_touch_ptr(
            1,
            hx,
            hy + 40.0,
            MouseEventButtons::Primary,
        ))));
        harness.pump();
        assert_eq!(
            harness.attr("#scroll-popup", "data-swiping").as_deref(),
            Some(""),
            "overflow-y: hidden must not be treated as a scroll container and must start swipe immediately"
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
                                            DialogContent {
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
    fn NativeSnapCancelDrawerApp() -> Element {
        let mut cancel_count = use_signal(|| 0usize);
        rsx! {
            div { style: "width: 600px; height: 600px;",
                span { id: "cancel-count", "data-count": "{cancel_count()}" }
                DrawerRoot {
                    id: "snap-cancel-drawer",
                    default_open: true,
                    swipe_direction: DrawerSwipeDirection::Down,
                    snap_points: vec![
                        DrawerSnapPoint::Fraction(0.5),
                        DrawerSnapPoint::Fraction(1.0),
                    ],
                    default_snap_point: Some(DrawerSnapPoint::Fraction(0.5)),
                    on_snap_point_change_details: move |evt: ChangeEvent<Option<DrawerSnapPoint>>| {
                        if evt.value().is_none() {
                            cancel_count.set(cancel_count() + 1);
                            evt.cancel();
                        }
                    },
                    DrawerPortal {
                        DrawerBackdrop { id: "sc-backdrop", style: "position: fixed; inset: 0;" }
                        DrawerViewport {
                            id: "sc-viewport",
                            style: "position: fixed; inset: 0;",
                            DrawerPopup {
                                id: "sc-popup",
                                style: "position: fixed; left: 0; right: 0; bottom: 0; height: 300px;",
                                DrawerSwipeHandle {
                                    id: "sc-handle",
                                    style: "width: 100%; height: 32px;",
                                }
                                DrawerContent {
                                    DrawerTitle { "Snap Cancel" }
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    #[component]
    fn NativeControlledRejectDrawerApp() -> Element {
        rsx! {
            div { style: "width: 600px; height: 600px;",
                DrawerRoot {
                    id: "ctrl-reject-drawer",
                    open: Some(true),
                    swipe_direction: DrawerSwipeDirection::Down,
                    DrawerPortal {
                        DrawerBackdrop { id: "cr-backdrop", style: "position: fixed; inset: 0;" }
                        DrawerViewport {
                            id: "cr-viewport",
                            style: "position: fixed; inset: 0;",
                            DrawerPopup {
                                id: "cr-popup",
                                style: "position: fixed; left: 0; right: 0; bottom: 0; height: 240px;",
                                DrawerSwipeHandle {
                                    id: "cr-handle",
                                    style: "width: 100%; height: 32px;",
                                }
                                DrawerContent {
                                    DrawerTitle { "Controlled Reject" }
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    /// Assertion 5 (S5): Canceling `on_snap_point_change_details(None)` aborts swipe-dismiss before
    /// `data-ending-style`; controlled `open: Some(true)` rejection resets movement and `data-swipe-dismiss`.
    #[test]
    fn test_native_drawer_snap_cancel_and_controlled_reject() {
        let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());

        // 1. Cancelable on_snap_point_change_details(None).
        {
            let mut harness = mount_native_scenario(NativeSnapCancelDrawerApp);
            advance_frame_and_pump(&mut harness, 0.02);

            let (hx, hy) = harness.center_of("#sc-handle");
            harness.dispatch(UiEvent::untimed(UiEventData::PointerDown(make_mouse_ptr(
                hx,
                hy,
                MouseEventButtons::Primary,
            ))));
            harness.pump();
            harness.dispatch(UiEvent::untimed(UiEventData::PointerMove(make_mouse_ptr(
                hx,
                hy + 220.0,
                MouseEventButtons::Primary,
            ))));
            harness.pump();
            harness.dispatch(UiEvent::untimed(UiEventData::PointerUp(make_mouse_ptr(
                hx,
                hy + 220.0,
                MouseEventButtons::None,
            ))));
            harness.pump();

            assert_eq!(
                harness.attr("#cancel-count", "data-count").as_deref(),
                Some("1"),
                "on_snap_point_change_details(None) must have fired and canceled"
            );
            assert!(harness.query("#sc-popup").is_some());
            assert_eq!(harness.attr("#sc-popup", "data-ending-style"), None);
            assert_eq!(harness.attr("#sc-popup", "data-swipe-dismiss"), None);
            let style = harness.attr("#sc-popup", "style").unwrap_or_default();
            assert!(
                style.contains("--drawer-swipe-movement-y: 0px;"),
                "canceled snap dismiss must reset movement to 0px, got: {style}"
            );
        }

        // 2. Controlled `open: Some(true)` rejection reverts swipe state cleanly.
        {
            let mut harness = mount_native_scenario(NativeControlledRejectDrawerApp);
            advance_frame_and_pump(&mut harness, 0.02);

            let (hx, hy) = harness.center_of("#cr-handle");
            harness.dispatch(UiEvent::untimed(UiEventData::PointerDown(make_mouse_ptr(
                hx,
                hy,
                MouseEventButtons::Primary,
            ))));
            harness.pump();
            harness.dispatch(UiEvent::untimed(UiEventData::PointerMove(make_mouse_ptr(
                hx,
                hy + 180.0,
                MouseEventButtons::Primary,
            ))));
            harness.pump();
            harness.dispatch(UiEvent::untimed(UiEventData::PointerUp(make_mouse_ptr(
                hx,
                hy + 180.0,
                MouseEventButtons::None,
            ))));
            harness.pump();
            advance_frame_and_pump(&mut harness, 0.02);

            assert!(harness.query("#cr-popup").is_some());
            assert_eq!(harness.attr("#cr-popup", "data-swipe-dismiss"), None);
            assert_eq!(harness.attr("#cr-popup", "data-ending-style"), None);
            let style = harness.attr("#cr-popup", "style").unwrap_or_default();
            assert!(
                style.contains("--drawer-swipe-movement-y: 0px;"),
                "controlled rejection must reset --drawer-swipe-movement-y to 0px, got: {style}"
            );
        }
    }

    #[component]
    fn NativeProviderIndentApp() -> Element {
        let physics = DrawerDragPhysics {
            velocity_threshold: 100.0,
            ..DrawerDragPhysics::ios_default()
        };
        rsx! {
            div { style: "width: 600px; height: 600px;",
                DrawerProvider {
                    DrawerIndentBackground { id: "indent-bg" }
                    DrawerIndent {
                        id: "indent-el",
                        DrawerRoot {
                            id: "prov-drawer",
                            swipe_direction: DrawerSwipeDirection::Down,
                            physics: Some(physics),
                            DrawerTrigger {
                                id: "prov-trigger",
                                style: "width: 100px; height: 36px;",
                                "Open"
                            }
                            DrawerPortal {
                                DrawerBackdrop { id: "prov-backdrop", style: "position: fixed; inset: 0;" }
                                DrawerViewport {
                                    id: "prov-viewport",
                                    style: "position: fixed; inset: 0;",
                                    DrawerPopup {
                                        id: "prov-popup",
                                        style: "position: fixed; left: 0; right: 0; bottom: 0; height: 240px;",
                                        DrawerSwipeHandle {
                                            id: "prov-handle",
                                            style: "width: 100%; height: 32px;",
                                        }
                                        DrawerContent {
                                            DrawerTitle { "Provider Drawer" }
                                            DrawerClose {
                                                id: "prov-close",
                                                style: "width: 80px; height: 32px;",
                                                "Close"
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

    #[component]
    fn NativeStandaloneIndentApp() -> Element {
        rsx! {
            div {
                DrawerIndentBackground { id: "standalone-bg" }
                DrawerIndent { id: "standalone-indent", "No provider" }
            }
        }
    }

    /// Assertion 6 (S5): `DrawerProvider` + `DrawerIndent` + `DrawerIndentBackground` state/vars,
    /// plus non-panicking render without `DrawerProvider`.
    #[test]
    fn test_native_drawer_provider_indent_and_standalone_indent() {
        let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());

        // Standalone without DrawerProvider must not panic and emits data-inactive.
        {
            let harness = mount_native_scenario(NativeStandaloneIndentApp);
            assert_eq!(
                harness.attr("#standalone-indent", "data-inactive").as_deref(),
                Some("")
            );
            assert_eq!(harness.attr("#standalone-indent", "data-active"), None);
            assert_eq!(
                harness.attr("#standalone-bg", "data-inactive").as_deref(),
                Some("")
            );
        }

        // With DrawerProvider: toggles data-active/data-inactive and syncs swipe progress & height.
        {
            let mut harness = mount_native_scenario(NativeProviderIndentApp);
            assert_eq!(
                harness.attr("#indent-el", "data-inactive").as_deref(),
                Some("")
            );
            assert_eq!(
                harness.attr("#indent-bg", "data-inactive").as_deref(),
                Some("")
            );

            click_and_pump(&mut harness, "#prov-trigger");
            advance_frame_and_pump(&mut harness, 0.02);
            assert_eq!(
                harness.attr("#indent-el", "data-active").as_deref(),
                Some("")
            );
            assert_eq!(harness.attr("#indent-el", "data-inactive"), None);
            assert_eq!(
                harness.attr("#indent-bg", "data-active").as_deref(),
                Some("")
            );
            let open_indent_style = harness.attr("#indent-el", "style").unwrap_or_default();
            assert!(
                open_indent_style.contains("--drawer-height: 240px;"),
                "DrawerIndent must sync --drawer-height, got: {open_indent_style}"
            );

            // Swipe downward -> --drawer-swipe-progress updates on DrawerIndent.
            let (hx, hy) = harness.center_of("#prov-handle");
            harness.dispatch(UiEvent::untimed(UiEventData::PointerDown(make_mouse_ptr(
                hx,
                hy,
                MouseEventButtons::Primary,
            ))));
            harness.pump();
            harness.dispatch(UiEvent::untimed(UiEventData::PointerMove(make_mouse_ptr(
                hx,
                hy + 60.0,
                MouseEventButtons::Primary,
            ))));
            harness.pump();
            let swiping_indent_style = harness.attr("#indent-el", "style").unwrap_or_default();
            assert!(
                swiping_indent_style.contains("--drawer-swipe-progress: 0.25;"),
                "DrawerIndent must sync live --drawer-swipe-progress, got: {swiping_indent_style}"
            );
            harness.dispatch(UiEvent::untimed(UiEventData::PointerUp(make_mouse_ptr(
                hx,
                hy + 60.0,
                MouseEventButtons::None,
            ))));
            harness.pump();

            click_and_pump(&mut harness, "#prov-close");
            assert_eq!(
                harness.attr("#indent-el", "data-inactive").as_deref(),
                Some("")
            );
            assert_eq!(
                harness.attr("#indent-bg", "data-inactive").as_deref(),
                Some("")
            );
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
                        DrawerOverlay {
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
    fn NativeDefaultHandleDrawerApp() -> Element {
        rsx! {
            div { style: "width: 600px; height: 600px; padding: 16px;",
                DrawerRoot {
                    id: "default-handle-drawer",
                    direction: DrawerDirection::Bottom,
                    DrawerTrigger {
                        id: "default-handle-trigger",
                        style: "width: 120px; height: 36px;",
                        "Open"
                    }
                    DrawerPortal {
                        DrawerBackdrop {
                            id: "default-handle-backdrop",
                            style: "position: fixed; inset: 0;",
                        }
                        DrawerViewport {
                            DrawerPopup {
                                id: "default-handle-popup",
                                style: "position: fixed; left: 0; right: 0; bottom: 0; height: 240px;",
                                DrawerSwipeHandle {
                                    id: "default-handle",
                                    style: "width: 100px; height: 6px;",
                                }
                                DrawerContent {
                                    DrawerTitle { "Default Handle Drawer" }
                                    DrawerClose {
                                        id: "default-handle-close",
                                        style: "width: 80px; height: 32px;",
                                        "Close"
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
    fn test_native_drawer_default_handle_non_focusable_div_and_popup_default_focus() {
        let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let mut harness = mount_native_scenario(NativeDefaultHandleDrawerApp);

        click_and_pump(&mut harness, "#default-handle-trigger");
        advance_frame_and_pump(&mut harness, 0.02);
        let handle_nid = harness.node("#default-handle");
        {
            let base = harness.base();
            let handle_node = base.get_node(handle_nid).unwrap();
            let tag_name = &*handle_node.element_data().unwrap().name.local;
            assert_eq!(
                tag_name, "div",
                "default DrawerSwipeHandle must render as <div>, got <{tag_name}>"
            );
        }
        assert_eq!(
            harness.attr("#default-handle", "aria-hidden").as_deref(),
            Some("true")
        );
        assert_eq!(
            harness
                .attr("#default-handle", "data-drawer-swipe-handle")
                .as_deref(),
            Some("")
        );
        assert_eq!(harness.attr("#default-handle", "tabindex"), None);
        assert_eq!(harness.attr("#default-handle", "type"), None);
        assert_ne!(
            harness.base().active_focus_node_id(),
            Some(handle_nid),
            "FocusScope must not steal initial focus onto decorative DrawerSwipeHandle <div>"
        );
        // Base UI default initial_focus focuses DrawerPopup (`tabindex="-1"`).
        assert_native_focus_id(&harness, "#default-handle-popup");
    }
}
