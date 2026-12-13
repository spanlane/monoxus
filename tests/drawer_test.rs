use dioxus::prelude::*;
use monoxus::dialog::{DialogContent, DialogPortal, DialogRoot, DialogTitle, DialogTrigger};
use monoxus::drawer::{
    self, DrawerBackdrop, DrawerClose, DrawerContent, DrawerDef, DrawerDescription,
    DrawerDirection, DrawerDragPhysics, DrawerDragReleaseInput, DrawerIndent,
    DrawerIndentBackground, DrawerMode, DrawerNestedRoot, DrawerOpenChangeReason, DrawerOutlet,
    DrawerOverlay, DrawerPopup, DrawerPortal, DrawerProvider, DrawerReleaseDecision, DrawerRoot,
    DrawerSnapContext, DrawerSnapPoint, DrawerState, DrawerSwipeArea, DrawerSwipeDirection,
    DrawerSwipeHandle, DrawerTitle, DrawerTrigger, DrawerViewport, evaluate_drag_release,
    resolve_snap_points, use_drawer_context, use_drawer_handle, use_drawer_payload,
};
use monoxus::foundation::overlay::OverlayPayload;
use monoxus::foundation::shared::ScopeHandle;
use monoxus::kernel::{ChangeEvent, ChangeReason, ChangeSource};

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
                    drawer::SwipeArea {}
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

#[component]
fn DetachedTriggerAndSwipeAreaVdomApp() -> Element {
    let handle = use_drawer_handle::<String>();
    rsx! {
        div {
            DrawerTrigger {
                id: "vdom-det-trigger-a",
                handle: handle.clone(),
                payload: Some(OverlayPayload::new("alpha".to_string())),
                "Trigger A"
            }
            DrawerTrigger {
                id: "vdom-det-trigger-b",
                handle: handle.clone(),
                payload: Some(OverlayPayload::new("beta".to_string())),
                "Trigger B"
            }
            DrawerRoot {
                id: "vdom-det-drawer",
                handle: handle,
                default_open: true,
                default_trigger_id: Some("vdom-det-trigger-a".to_string()),
                DrawerSwipeArea { id: "vdom-swipe-area" }
                DrawerPortal {
                    DrawerBackdrop { id: "vdom-det-backdrop" }
                    DrawerViewport {
                        DrawerPopup {
                            id: "vdom-det-popup",
                            DrawerContent {
                                DrawerTitle { "Detached VDOM Drawer" }
                            }
                        }
                    }
                }
            }
        }
    }
}

#[test]
fn test_drawer_detached_trigger_and_swipe_area_vdom_render() {
    let mut dom = VirtualDom::new(DetachedTriggerAndSwipeAreaVdomApp);
    dom.rebuild_in_place();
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

    // =========================================================================
    // Base UI Wave 2 (`W2-S3`): Detached Handle & DrawerSwipeArea (`FM-W2-DR-1..8`)
    // =========================================================================

    #[component]
    fn DrawerPayloadProbe() -> Element {
        let payload = use_drawer_payload::<String>().unwrap_or_else(|| "none".to_string());
        rsx! {
            span {
                id: "drawer-payload-probe",
                "data-payload": "{payload}",
                "{payload}"
            }
        }
    }

    #[component]
    fn NativeDetachedMultiTriggerDrawerApp() -> Element {
        let handle = use_drawer_handle::<String>();
        let mut open_events = use_signal(|| 0usize);
        let mut close_events = use_signal(|| 0usize);

        rsx! {
            div { style: "width: 600px; height: 600px; padding: 16px;",
                span {
                    id: "det-event-counts",
                    "data-opens": "{open_events}",
                    "data-closes": "{close_events}",
                }
                DrawerTrigger {
                    id: "det-trig-a",
                    handle: handle.clone(),
                    payload: Some(OverlayPayload::new("Alpha".to_string())),
                    style: "position: relative; z-index: 10; pointer-events: auto; width: 100px; height: 32px;",
                    "Trigger A"
                }
                DrawerTrigger {
                    id: "det-trig-b",
                    handle: handle.clone(),
                    payload: Some(OverlayPayload::new("Beta".to_string())),
                    style: "position: relative; z-index: 10; pointer-events: auto; width: 100px; height: 32px; margin-left: 16px;",
                    "Trigger B"
                }
                DrawerRoot {
                    id: "det-multi-root",
                    handle: handle,
                    on_open_change: move |next: bool| {
                        if next {
                            open_events += 1;
                        } else {
                            close_events += 1;
                        }
                    },
                    DrawerPortal {
                        DrawerBackdrop {
                            id: "det-multi-backdrop",
                            style: "position: fixed; inset: 0; z-index: 1;",
                        }
                        DrawerViewport {
                            style: "position: fixed; left: 0; right: 0; bottom: 0; height: 220px; z-index: 2;",
                            DrawerPopup {
                                id: "det-multi-popup",
                                style: "width: 100%; height: 220px;",
                                DrawerContent {
                                    DrawerTitle { "Detached Multi-Trigger" }
                                    DrawerPayloadProbe {}
                                    DrawerClose {
                                        id: "det-multi-close",
                                        style: "width: 80px; height: 28px;",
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

    /// `FM-W2-DR-1` & `FM-W2-DR-2`: Detached triggers outside `DrawerRoot` track live `popup.id`
    /// in `aria-controls`, switch `active_trigger_id` + `payload` while open without closing,
    /// and restore focus to the newly active trigger on close.
    #[test]
    fn test_native_drawer_detached_handle_multi_trigger_switch_and_focus() {
        let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let mut harness = mount_native_scenario(NativeDetachedMultiTriggerDrawerApp);

        // Initial closed state: neither detached trigger emits aria-controls or data-popup-open.
        assert_eq!(harness.attr("#det-trig-a", "aria-expanded").as_deref(), Some("false"));
        assert_eq!(harness.attr("#det-trig-a", "aria-controls"), None);
        assert_eq!(harness.attr("#det-trig-a", "data-popup-open"), None);
        assert_eq!(harness.attr("#det-trig-b", "aria-expanded").as_deref(), Some("false"));
        assert_eq!(harness.attr("#det-trig-b", "aria-controls"), None);
        assert!(harness.query("#det-multi-popup").is_none());

        // Click detached Trigger A -> opens drawer with payload "Alpha" and aria-controls === popup.id.
        click_and_pump(&mut harness, "#det-trig-a");
        advance_frame_and_pump(&mut harness, 0.02);
        assert!(harness.query("#det-multi-popup").is_some());
        assert_eq!(harness.attr("#det-trig-a", "aria-expanded").as_deref(), Some("true"));
        assert_eq!(
            harness.attr("#det-trig-a", "aria-controls").as_deref(),
            Some("det-multi-popup")
        );
        assert_eq!(harness.attr("#det-trig-a", "data-open").as_deref(), Some(""));
        assert_eq!(harness.attr("#det-trig-a", "data-popup-open").as_deref(), Some(""));
        assert_eq!(harness.attr("#det-trig-b", "aria-expanded").as_deref(), Some("false"));
        assert_eq!(harness.attr("#det-trig-b", "aria-controls"), None);
        assert_eq!(harness.attr("#det-trig-b", "data-popup-open"), None);
        assert_eq!(
            harness.attr("#drawer-payload-probe", "data-payload").as_deref(),
            Some("Alpha")
        );

        // Click detached Trigger B WHILE OPEN -> switches active trigger & payload WITHOUT closing.
        click_and_pump(&mut harness, "#det-trig-b");
        advance_frame_and_pump(&mut harness, 0.02);
        assert!(harness.query("#det-multi-popup").is_some());
        assert_eq!(
            harness.attr("#det-event-counts", "data-closes").as_deref(),
            Some("0"),
            "switching triggers while open must not close the drawer"
        );
        assert_eq!(harness.attr("#det-trig-a", "aria-expanded").as_deref(), Some("false"));
        assert_eq!(harness.attr("#det-trig-a", "aria-controls"), None);
        assert_eq!(harness.attr("#det-trig-a", "data-popup-open"), None);
        assert_eq!(harness.attr("#det-trig-b", "aria-expanded").as_deref(), Some("true"));
        assert_eq!(
            harness.attr("#det-trig-b", "aria-controls").as_deref(),
            Some("det-multi-popup")
        );
        assert_eq!(harness.attr("#det-trig-b", "data-popup-open").as_deref(), Some(""));
        assert_eq!(
            harness.attr("#drawer-payload-probe", "data-payload").as_deref(),
            Some("Beta")
        );

        // Press Escape to close -> focus restores to active Trigger B (not Trigger A).
        send_key_and_pump(&mut harness, Key::Named(NamedKey::Escape), Code::Escape);
        advance_frame_and_pump(&mut harness, 0.25);
        assert!(harness.query("#det-multi-popup").is_none());
        assert_native_focus_id(&harness, "#det-trig-b");
    }

    #[component]
    fn NativeImperativeHandleDrawerApp() -> Element {
        let handle = use_drawer_handle::<String>();
        let mut last_reason = use_signal(|| String::from("none"));
        let mut last_source = use_signal(|| String::from("none"));

        let h_open = handle.clone();
        rsx! {
            div { style: "width: 600px; height: 600px; padding: 16px;",
                span {
                    id: "imp-reason-probe",
                    "data-reason": "{last_reason}",
                    "data-source": "{last_source}",
                }
                DrawerTrigger {
                    id: "imp-unrelated-trigger",
                    handle: handle.clone(),
                    style: "width: 100px; height: 32px;",
                    "Unrelated Trigger"
                }
                button {
                    id: "imp-open-btn",
                    style: "width: 120px; height: 32px; margin-left: 16px;",
                    onclick: move |_| {
                        h_open.open_with_payload("ImperativePayload".to_string());
                    },
                    "Open Imperatively"
                }
                DrawerRoot {
                    id: "imp-drawer-root",
                    handle: handle,
                    on_open_change_details: move |evt: ChangeEvent<bool>| {
                        let reason_str = match evt.reason() {
                            ChangeReason::Programmatic => "programmatic",
                            ChangeReason::EscapeKey => "escape",
                            ChangeReason::Open => "open",
                            ChangeReason::Close => "close",
                            _ => "other",
                        };
                        let source_str = match evt.source() {
                            ChangeSource::Programmatic => "programmatic",
                            ChangeSource::Keyboard => "keyboard",
                            ChangeSource::Mouse => "mouse",
                            _ => "other",
                        };
                        last_reason.set(reason_str.to_string());
                        last_source.set(source_str.to_string());
                    },
                    DrawerPortal {
                        DrawerBackdrop {
                            id: "imp-backdrop",
                            style: "position: fixed; inset: 0;",
                        }
                        DrawerViewport {
                            DrawerPopup {
                                id: "imp-popup",
                                style: "position: fixed; left: 0; right: 0; bottom: 0; height: 220px;",
                                DrawerContent {
                                    DrawerTitle { "Imperative Drawer" }
                                    DrawerPayloadProbe {}
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    /// `FM-W2-DR-3` & `W2-D2`: Imperative `handle.open_with_payload(...)` emits
    /// `ChangeReason::Programmatic` / `ChangeSource::Programmatic`, renders the payload,
    /// leaves unrelated triggers unexpanded, and does not hijack focus to an unrelated
    /// trigger when closing.
    #[test]
    fn test_native_drawer_imperative_handle_open_payload_and_focus_guard() {
        let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let mut harness = mount_native_scenario(NativeImperativeHandleDrawerApp);

        focus_node(&mut harness, "#imp-open-btn");
        click_and_pump(&mut harness, "#imp-open-btn");
        advance_frame_and_pump(&mut harness, 0.02);

        assert!(harness.query("#imp-popup").is_some());
        assert_eq!(
            harness.attr("#imp-reason-probe", "data-reason").as_deref(),
            Some("programmatic"),
            "W2-D2: imperative handle open must emit ChangeReason::Programmatic"
        );
        assert_eq!(
            harness.attr("#imp-reason-probe", "data-source").as_deref(),
            Some("programmatic"),
            "W2-D2: imperative handle open must emit ChangeSource::Programmatic"
        );
        assert_eq!(
            harness.attr("#drawer-payload-probe", "data-payload").as_deref(),
            Some("ImperativePayload")
        );
        assert_eq!(
            harness.attr("#imp-unrelated-trigger", "aria-expanded").as_deref(),
            Some("false")
        );
        assert_eq!(harness.attr("#imp-unrelated-trigger", "aria-controls"), None);

        send_key_and_pump(&mut harness, Key::Named(NamedKey::Escape), Code::Escape);
        advance_frame_and_pump(&mut harness, 0.25);
        assert!(harness.query("#imp-popup").is_none());

        let unrelated_nid = harness.node("#imp-unrelated-trigger");
        assert_ne!(
            harness.base().active_focus_node_id(),
            Some(unrelated_nid),
            "closing an imperatively opened drawer must not hijack focus to an unrelated trigger"
        );
    }

    #[component]
    fn NativeSwipeAreaGuardApp(modal: DrawerMode) -> Element {
        let physics = DrawerDragPhysics {
            velocity_threshold: 100.0,
            ..DrawerDragPhysics::ios_default()
        };
        rsx! {
            div { style: "width: 600px; height: 600px; position: relative;",
                button {
                    id: "sa-guard-outside-btn",
                    style: "position: fixed; left: 400px; top: 180px; width: 120px; height: 40px;",
                    "Outside"
                }
                DrawerRoot {
                    id: "sa-guard-root",
                    modal: modal,
                    swipe_direction: DrawerSwipeDirection::Left,
                    physics: Some(physics),
                    DrawerSwipeArea {
                        id: "sa-guard-zone",
                        style: "position: fixed; left: 0; top: 0; bottom: 0; width: 40px;",
                    }
                    DrawerPortal {
                        DrawerBackdrop {
                            id: "sa-guard-backdrop",
                            style: "position: fixed; inset: 0;",
                        }
                        DrawerViewport {
                            id: "sa-guard-viewport",
                            style: "position: fixed; left: 0; top: 0; bottom: 0; width: 200px;",
                            DrawerPopup {
                                id: "sa-guard-popup",
                                style: "position: fixed; left: 0; top: 0; bottom: 0; width: 200px;",
                                DrawerContent {
                                    DrawerTitle { "Swipe Area Guard" }
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    /// `FM-W2-DR-4` & `W2-GAP-1`: Swipe-open releasing past the popup suppresses the
    /// synthesized trailing physical click (both Modal backdrop and NonModal outside-press
    /// `dismiss_details_handler` paths), while the very next fresh deliberate outside press
    /// dismisses 10/10 times deterministically on Blitz Native.
    #[test]
    fn test_native_drawer_swipe_area_trailing_click_guard_deterministic_10x() {
        let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());

        for mode in [DrawerMode::Modal, DrawerMode::NonModal] {
            let mut harness = mount_native_scenario_with_props(
                NativeSwipeAreaGuardApp,
                NativeSwipeAreaGuardAppProps { modal: mode },
            );

            for iter in 0..10 {
                assert!(
                    harness.query("#sa-guard-popup").is_none(),
                    "mode={mode:?} iteration {iter}: drawer should start closed"
                );

                // Drag right from edge strip (`x=10`) past the 200px popup onto the outside/backdrop
                // (`x=300`) and release; PointerUp synthesizes a physical click (`detail=1`).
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
                advance_frame_and_pump(&mut harness, 0.02);

                assert!(
                    harness.query("#sa-guard-popup").is_some(),
                    "mode={mode:?} iteration {iter}: trailing release click must NOT dismiss freshly swipe-opened drawer"
                );

                // Next deliberate outside press (`PointerDown` + `PointerUp`) MUST dismiss 100%.
                click_at_and_pump(&mut harness, 450.0, 200.0);
                advance_frame_and_pump(&mut harness, 0.25);

                assert!(
                    harness.query("#sa-guard-popup").is_none(),
                    "mode={mode:?} iteration {iter}: fresh outside press after swipe-open must dismiss deterministically (W2-GAP-1)"
                );
            }
        }
    }

    #[component]
    fn NativeSwipeAreaProgressSyncApp() -> Element {
        let physics = DrawerDragPhysics {
            velocity_threshold: 100.0,
            ..DrawerDragPhysics::ios_default()
        };
        rsx! {
            div { style: "width: 600px; height: 600px;",
                DrawerProvider {
                    DrawerIndent {
                        id: "sa-sync-indent",
                        DrawerRoot {
                            id: "sa-sync-root",
                            swipe_direction: DrawerSwipeDirection::Left,
                            physics: Some(physics),
                            DrawerSwipeArea {
                                id: "sa-sync-zone",
                                style: "position: fixed; left: 0; top: 0; bottom: 0; width: 40px;",
                            }
                            DrawerPortal {
                                DrawerBackdrop {
                                    id: "sa-sync-backdrop",
                                    style: "position: fixed; inset: 0;",
                                }
                                DrawerViewport {
                                    id: "sa-sync-viewport",
                                    style: "position: fixed; inset: 0;",
                                    DrawerPopup {
                                        id: "sa-sync-popup",
                                        style: "position: fixed; left: 0; top: 0; height: 240px; width: 200px;",
                                        DrawerContent {
                                            DrawerTitle { "Swipe Sync" }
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

    /// `FM-W2-DR-5`, `FM-W2-DR-6`, & `W2-GAP-7`: During swipe-open drag, Backdrop
    /// `--drawer-swipe-progress` moves `1 -> 0` while `DrawerIndent` `--drawer-swipe-progress`
    /// moves `0 -> 1` without being overwritten to `0` by `DrawerRoot`, initially unmounted
    /// popup immediately receives live `--drawer-swipe-movement-x` + `data-swiping`, and
    /// overshoot past `closed_offset` applies square-root damping.
    #[test]
    fn test_native_drawer_swipe_area_backdrop_provider_progress_and_overshoot() {
        let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let mut harness = mount_native_scenario(NativeSwipeAreaProgressSyncApp);

        assert!(harness.query("#sa-sync-popup").is_none());
        assert_eq!(
            harness.attr("#sa-sync-zone", "role").as_deref(),
            Some("presentation")
        );
        assert_eq!(
            harness.attr("#sa-sync-zone", "aria-hidden").as_deref(),
            Some("true")
        );
        assert_eq!(
            harness
                .attr("#sa-sync-zone", "data-swipe-direction")
                .as_deref(),
            Some("right"),
            "Left-dismiss drawer SwipeArea must default to opposite direction (right)"
        );
        let init_zone_style = harness.attr("#sa-sync-zone", "style").unwrap_or_default();
        assert!(
            init_zone_style.contains("touch-action: pan-y;"),
            "Horizontal DrawerSwipeArea must set touch-action: pan-y, got: {init_zone_style}"
        );

        // Start swipe right (`dx = 100px` = 50% of 200px popup width).
        harness.dispatch(UiEvent::untimed(UiEventData::PointerDown(make_mouse_ptr(
            10.0,
            100.0,
            MouseEventButtons::Primary,
        ))));
        harness.pump();
        harness.dispatch(UiEvent::untimed(UiEventData::PointerMove(make_mouse_ptr(
            110.0,
            100.0,
            MouseEventButtons::Primary,
        ))));
        harness.pump();
        advance_frame_and_pump(&mut harness, 0.02);

        // Popup mounted from unmounted state and received re-applied swipe movement (`FM-W2-DR-6`).
        assert!(harness.query("#sa-sync-popup").is_some());
        assert_eq!(harness.attr("#sa-sync-popup", "data-swiping").as_deref(), Some(""));
        let popup_style = harness.attr("#sa-sync-popup", "style").unwrap_or_default();
        assert!(
            popup_style.contains("--drawer-swipe-movement-x: -100px;"),
            "half-open left drawer should sit at -100px, got: {popup_style}"
        );

        // Backdrop progress = 1.0 - 0.5 = 0.5; DrawerIndent progress = 0.5 (not overwritten to 0!).
        assert_eq!(harness.attr("#sa-sync-backdrop", "data-swiping").as_deref(), Some(""));
        let backdrop_style = harness.attr("#sa-sync-backdrop", "style").unwrap_or_default();
        assert!(
            backdrop_style.contains("--drawer-swipe-progress: 0.5;"),
            "backdrop --drawer-swipe-progress should be 0.5 at 50% open, got: {backdrop_style}"
        );
        let indent_style = harness.attr("#sa-sync-indent", "style").unwrap_or_default();
        assert!(
            indent_style.contains("--drawer-swipe-progress: 0.5;"),
            "DrawerIndent --drawer-swipe-progress must stay 0.5 (W2-GAP-7), got: {indent_style}"
        );

        // Move to `dx = 150px` (75% open): backdrop moves down to 0.25 while indent moves up to 0.75.
        harness.dispatch(UiEvent::untimed(UiEventData::PointerMove(make_mouse_ptr(
            160.0,
            100.0,
            MouseEventButtons::Primary,
        ))));
        harness.pump();
        let backdrop_style_75 = harness.attr("#sa-sync-backdrop", "style").unwrap_or_default();
        let indent_style_75 = harness.attr("#sa-sync-indent", "style").unwrap_or_default();
        assert!(
            backdrop_style_75.contains("--drawer-swipe-progress: 0.25;"),
            "backdrop progress must move 1 -> 0 (0.25 at 75% open), got: {backdrop_style_75}"
        );
        assert!(
            indent_style_75.contains("--drawer-swipe-progress: 0.75;"),
            "indent progress must move 0 -> 1 (0.75 at 75% open), got: {indent_style_75}"
        );

        // Overshoot past `closed_offset` (`dx = 216px` = 200 + 16 -> sqrt(16) = 4px damped overshoot).
        harness.dispatch(UiEvent::untimed(UiEventData::PointerMove(make_mouse_ptr(
            226.0,
            100.0,
            MouseEventButtons::Primary,
        ))));
        harness.pump();
        let overshoot_style = harness.attr("#sa-sync-popup", "style").unwrap_or_default();
        assert!(
            overshoot_style.contains("--drawer-swipe-movement-x: 4px;"),
            "overshoot by 16px past 200px closed_offset must damp to sqrt(16)=4px, got: {overshoot_style}"
        );

        // Release: drawer stays open and styles/progress settle back to 0.
        harness.dispatch(UiEvent::untimed(UiEventData::PointerUp(make_mouse_ptr(
            226.0,
            100.0,
            MouseEventButtons::None,
        ))));
        harness.pump();
        assert!(harness.query("#sa-sync-popup").is_some());
        assert_eq!(harness.attr("#sa-sync-popup", "data-swiping"), None);
        let settled_popup = harness.attr("#sa-sync-popup", "style").unwrap_or_default();
        assert!(
            settled_popup.contains("--drawer-swipe-movement-x: 0px;"),
            "settled popup must reset --drawer-swipe-movement-x to 0px, got: {settled_popup}"
        );
        let settled_indent = harness.attr("#sa-sync-indent", "style").unwrap_or_default();
        assert!(
            settled_indent.contains("--drawer-swipe-progress: 0;"),
            "settled DrawerIndent must reset --drawer-swipe-progress to 0, got: {settled_indent}"
        );
    }

    #[component]
    fn NativeSwipeAreaFallbackThresholdApp() -> Element {
        let physics = DrawerDragPhysics {
            velocity_threshold: 100.0,
            ..DrawerDragPhysics::ios_default()
        };
        rsx! {
            div { style: "width: 600px; height: 600px;",
                DrawerRoot {
                    id: "sa-fb-root",
                    swipe_direction: DrawerSwipeDirection::Left,
                    physics: Some(physics),
                    DrawerSwipeArea {
                        id: "sa-fb-zone",
                        style: "position: fixed; left: 0; top: 0; bottom: 0; width: 40px;",
                    }
                    // No DrawerPopup width (0px) -> exercises 40px FALLBACK_SWIPE_OPEN_THRESHOLD.
                    DrawerPortal {
                        DrawerViewport {
                            DrawerPopup {
                                id: "sa-fb-popup",
                                style: "position: fixed; left: 0; top: 0; width: 0px; height: 0px;",
                                DrawerContent { DrawerTitle { "Fallback" } }
                            }
                        }
                    }
                }
            }
        }
    }

    /// `FM-W2-DR-6`: Unmeasured (`0px`) popup falls back to `40.0px` threshold (`30px` closes
    /// back; `45px` commits open).
    #[test]
    fn test_native_drawer_swipe_area_fallback_40px_threshold() {
        let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let mut harness = mount_native_scenario(NativeSwipeAreaFallbackThresholdApp);

        // Drag 30px (< 40px fallback) -> closes back.
        harness.dispatch(UiEvent::untimed(UiEventData::PointerDown(make_mouse_ptr(
            10.0,
            100.0,
            MouseEventButtons::Primary,
        ))));
        harness.pump();
        harness.dispatch(UiEvent::untimed(UiEventData::PointerMove(make_mouse_ptr(
            40.0,
            100.0,
            MouseEventButtons::Primary,
        ))));
        harness.pump();
        // Wait briefly so velocity decays below 0.1 px/ms and displacement alone decides.
        std::thread::sleep(std::time::Duration::from_millis(50));
        harness.dispatch(UiEvent::untimed(UiEventData::PointerUp(make_mouse_ptr(
            40.0,
            100.0,
            MouseEventButtons::None,
        ))));
        harness.pump();
        advance_frame_and_pump(&mut harness, 0.25);
        assert!(
            harness.query("#sa-fb-popup").is_none(),
            "30px drag (< 40px fallback threshold) with stale velocity must snap closed"
        );

        // Drag 45px (>= 40px fallback) -> commits open.
        harness.dispatch(UiEvent::untimed(UiEventData::PointerDown(make_mouse_ptr(
            10.0,
            100.0,
            MouseEventButtons::Primary,
        ))));
        harness.pump();
        harness.dispatch(UiEvent::untimed(UiEventData::PointerMove(make_mouse_ptr(
            55.0,
            100.0,
            MouseEventButtons::Primary,
        ))));
        harness.pump();
        std::thread::sleep(std::time::Duration::from_millis(50));
        harness.dispatch(UiEvent::untimed(UiEventData::PointerUp(make_mouse_ptr(
            55.0,
            100.0,
            MouseEventButtons::None,
        ))));
        harness.pump();
        advance_frame_and_pump(&mut harness, 0.02);
        assert!(
            harness.query("#sa-fb-popup").is_some(),
            "45px drag (>= 40px fallback threshold) must commit drawer open"
        );
    }

    #[component]
    fn NativeSwipeAreaMidDisableApp() -> Element {
        let mut disabled = use_signal(|| false);
        let physics = DrawerDragPhysics {
            velocity_threshold: 100.0,
            ..DrawerDragPhysics::ios_default()
        };
        rsx! {
            div { style: "width: 600px; height: 600px;",
                DrawerRoot {
                    id: "sa-dis-root",
                    swipe_direction: DrawerSwipeDirection::Left,
                    physics: Some(physics),
                    DrawerSwipeArea {
                        id: "sa-dis-zone",
                        disabled: disabled(),
                        style: "position: fixed; left: 0; top: 0; bottom: 0; width: 40px;",
                    }
                    DrawerPortal {
                        DrawerBackdrop {
                            id: "sa-dis-backdrop",
                            style: "position: fixed; inset: 0;",
                        }
                        DrawerViewport {
                            DrawerPopup {
                                id: "sa-dis-popup",
                                style: "position: fixed; left: 0; top: 0; bottom: 0; width: 200px;",
                                DrawerContent {
                                    DrawerTitle { "Mid Disable" }
                                    button {
                                        id: "sa-dis-toggle",
                                        style: "width: 100px; height: 32px;",
                                        onkeydown: move |_| disabled.set(true),
                                        "Disable SwipeArea"
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    /// `FM-W2-DR-7`: Flipping `disabled: false -> true` mid-drag synchronously clears
    /// `--drawer-swipe-movement-*` and `data-swiping`, sets `pointer-events: none`, and
    /// arms trailing-click protection.
    #[test]
    fn test_native_drawer_swipe_area_mid_gesture_disable() {
        let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let mut harness = mount_native_scenario(NativeSwipeAreaMidDisableApp);

        // Start swipe right so popup mounts and enters swiping state.
        harness.dispatch(UiEvent::untimed(UiEventData::PointerDown(make_mouse_ptr(
            10.0,
            100.0,
            MouseEventButtons::Primary,
        ))));
        harness.pump();
        harness.dispatch(UiEvent::untimed(UiEventData::PointerMove(make_mouse_ptr(
            90.0,
            100.0,
            MouseEventButtons::Primary,
        ))));
        harness.pump();
        advance_frame_and_pump(&mut harness, 0.02);

        assert_eq!(harness.attr("#sa-dis-zone", "data-swiping").as_deref(), Some(""));
        assert_eq!(harness.attr("#sa-dis-popup", "data-swiping").as_deref(), Some(""));
        let active_popup_style = harness.attr("#sa-dis-popup", "style").unwrap_or_default();
        assert!(
            active_popup_style.contains("--drawer-swipe-movement-x: -120px;"),
            "expected -120px during mid-drag, got: {active_popup_style}"
        );

        // Flip `disabled = true` mid-drag via keyboard event (zero pointerup before disable!).
        focus_node(&mut harness, "#sa-dis-toggle");
        send_key_and_pump(&mut harness, Key::Character("d".into()), Code::KeyD);
        advance_frame_and_pump(&mut harness, 0.02);

        assert_eq!(harness.attr("#sa-dis-zone", "data-disabled").as_deref(), Some(""));
        assert_eq!(harness.attr("#sa-dis-zone", "data-swiping"), None);
        let zone_style = harness.attr("#sa-dis-zone", "style").unwrap_or_default();
        assert!(
            zone_style.contains("pointer-events: none;"),
            "disabled DrawerSwipeArea must set pointer-events: none, got: {zone_style}"
        );
        assert_eq!(harness.attr("#sa-dis-popup", "data-swiping"), None);
        let cleared_popup_style = harness.attr("#sa-dis-popup", "style").unwrap_or_default();
        assert!(
            cleared_popup_style.contains("--drawer-swipe-movement-x: 0px;"),
            "mid-gesture disable must clear swipe movement back to 0px, got: {cleared_popup_style}"
        );

        // Trailing PointerUp over backdrop after mid-gesture disable must NOT dismiss drawer.
        harness.dispatch(UiEvent::untimed(UiEventData::PointerUp(make_mouse_ptr(
            400.0,
            100.0,
            MouseEventButtons::None,
        ))));
        harness.pump();
        advance_frame_and_pump(&mut harness, 0.02);
        assert!(
            harness.query("#sa-dis-popup").is_some(),
            "trailing release after mid-gesture disable must not dismiss drawer"
        );
    }

    #[component]
    fn NativeSwipeAreaControlledClosedApp() -> Element {
        let mut open_calls = use_signal(|| 0usize);
        let mut close_calls = use_signal(|| 0usize);
        rsx! {
            div { style: "width: 600px; height: 600px;",
                span {
                    id: "sa-ctrl-counts",
                    "data-opens": "{open_calls}",
                    "data-closes": "{close_calls}",
                }
                DrawerRoot {
                    id: "sa-ctrl-root",
                    open: Some(false),
                    swipe_direction: DrawerSwipeDirection::Left,
                    on_open_change: move |next: bool| {
                        if next {
                            open_calls += 1;
                        } else {
                            close_calls += 1;
                        }
                    },
                    DrawerSwipeArea {
                        id: "sa-ctrl-zone",
                        style: "position: fixed; left: 0; top: 0; bottom: 0; width: 40px;",
                    }
                    DrawerPortal {
                        DrawerViewport {
                            DrawerPopup {
                                id: "sa-ctrl-popup",
                                style: "position: fixed; left: 0; top: 0; bottom: 0; width: 200px;",
                                DrawerContent { DrawerTitle { "Controlled Closed" } }
                            }
                        }
                    }
                }
            }
        }
    }

    #[component]
    fn NativeSwipeAreaEdgeCasesApp() -> Element {
        let mut open_calls = use_signal(|| 0usize);
        let physics = DrawerDragPhysics {
            velocity_threshold: 100.0,
            ..DrawerDragPhysics::ios_default()
        };
        rsx! {
            div { style: "width: 600px; height: 600px;",
                span {
                    id: "sa-edge-counts",
                    "data-opens": "{open_calls}",
                }
                DrawerRoot {
                    id: "sa-edge-root",
                    swipe_direction: DrawerSwipeDirection::Left,
                    physics: Some(physics),
                    on_open_change: move |next: bool| {
                        if next {
                            open_calls += 1;
                        }
                    },
                    DrawerSwipeArea {
                        id: "sa-edge-zone",
                        style: "position: fixed; left: 0; top: 0; bottom: 0; width: 40px;",
                    }
                    DrawerPortal {
                        DrawerBackdrop {
                            id: "sa-edge-backdrop",
                            style: "position: fixed; inset: 0;",
                        }
                        DrawerViewport {
                            DrawerPopup {
                                id: "sa-edge-popup",
                                style: "position: fixed; left: 0; top: 0; bottom: 0; width: 200px;",
                                DrawerContent { DrawerTitle { "Edge Cases" } }
                            }
                        }
                    }
                }
            }
        }
    }

    /// `FM-W2-DR-8`:
    /// 1. Controlled parent keeping `open: Some(false)` never receives spurious `on_open_change(false)` on release.
    /// 2. Single-move quick flick preserves press origin and commits open.
    /// 3. Released-move (`buttons == 0`) followed by trailing `PointerUp` commits open cleanly once.
    #[test]
    fn test_native_drawer_swipe_area_edge_cases_controlled_flick_and_released_move() {
        let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());

        // 1. Controlled parent keeping `open: Some(false)` does not get spurious close callback.
        {
            let mut harness = mount_native_scenario(NativeSwipeAreaControlledClosedApp);
            harness.dispatch(UiEvent::untimed(UiEventData::PointerDown(make_mouse_ptr(
                10.0,
                100.0,
                MouseEventButtons::Primary,
            ))));
            harness.pump();
            harness.dispatch(UiEvent::untimed(UiEventData::PointerMove(make_mouse_ptr(
                30.0,
                100.0,
                MouseEventButtons::Primary,
            ))));
            harness.pump();
            // Let velocity decay below 0.1 px/ms so release evaluates below threshold (`should_open = false`).
            std::thread::sleep(std::time::Duration::from_millis(50));
            harness.dispatch(UiEvent::untimed(UiEventData::PointerUp(make_mouse_ptr(
                30.0,
                100.0,
                MouseEventButtons::None,
            ))));
            harness.pump();

            assert_eq!(
                harness.attr("#sa-ctrl-counts", "data-opens").as_deref(),
                Some("1")
            );
            assert_eq!(
                harness.attr("#sa-ctrl-counts", "data-closes").as_deref(),
                Some("0"),
                "controlled parent keeping open=false must never receive spurious close callback"
            );
        }

        // 2. Single-move quick flick preserves original press origin and commits open.
        {
            let mut harness = mount_native_scenario(NativeSwipeAreaEdgeCasesApp);
            harness.dispatch(UiEvent::untimed(UiEventData::PointerDown(make_mouse_ptr(
                10.0,
                100.0,
                MouseEventButtons::Primary,
            ))));
            harness.pump();
            harness.dispatch(UiEvent::untimed(UiEventData::PointerMove(make_mouse_ptr(
                170.0,
                100.0,
                MouseEventButtons::Primary,
            ))));
            harness.pump();
            harness.dispatch(UiEvent::untimed(UiEventData::PointerUp(make_mouse_ptr(
                170.0,
                100.0,
                MouseEventButtons::None,
            ))));
            harness.pump();
            advance_frame_and_pump(&mut harness, 0.02);

            assert!(
                harness.query("#sa-edge-popup").is_some(),
                "single-move quick flick past threshold must commit open without re-baselining"
            );
        }

        // 3. Released-move (`buttons == 0`) followed by trailing `PointerUp` commits open cleanly once.
        {
            let mut harness = mount_native_scenario(NativeSwipeAreaEdgeCasesApp);
            harness.dispatch(UiEvent::untimed(UiEventData::PointerDown(make_mouse_ptr(
                10.0,
                100.0,
                MouseEventButtons::Primary,
            ))));
            harness.pump();
            harness.dispatch(UiEvent::untimed(UiEventData::PointerMove(make_mouse_ptr(
                50.0,
                100.0,
                MouseEventButtons::Primary,
            ))));
            harness.pump();
            harness.dispatch(UiEvent::untimed(UiEventData::PointerMove(make_mouse_ptr(
                170.0,
                100.0,
                MouseEventButtons::None,
            ))));
            harness.pump();
            harness.dispatch(UiEvent::untimed(UiEventData::PointerUp(make_mouse_ptr(
                170.0,
                100.0,
                MouseEventButtons::None,
            ))));
            harness.pump();
            advance_frame_and_pump(&mut harness, 0.02);

            assert!(
                harness.query("#sa-edge-popup").is_some(),
                "released-move (buttons==0) past threshold must commit open"
            );
            assert_eq!(
                harness.attr("#sa-edge-counts", "data-opens").as_deref(),
                Some("1"),
                "released-move + trailing pointerup must commit open exactly once"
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

    #[component]
    fn NativeSwipeAreaPointerEventsRestoreApp() -> Element {
        let mut area_disabled = use_signal(|| false);
        let physics = DrawerDragPhysics {
            velocity_threshold: 100.0,
            ..DrawerDragPhysics::ios_default()
        };
        rsx! {
            div { style: "width: 600px; height: 600px; position: relative;",
                button {
                    id: "sa-pe-toggle-disabled",
                    style: "position: fixed; left: 400px; top: 20px; width: 120px; height: 32px;",
                    onclick: move |_| area_disabled.toggle(),
                    "Toggle Disabled"
                }
                DrawerRoot {
                    swipe_direction: DrawerSwipeDirection::Left,
                    physics: Some(physics),
                    DrawerSwipeArea {
                        id: "sa-pe-zone",
                        disabled: area_disabled(),
                        style: "position: fixed; left: 0; top: 0; bottom: 0; width: 40px;",
                    }
                    DrawerTrigger {
                        id: "sa-pe-trigger",
                        style: "position: fixed; left: 250px; top: 20px; width: 120px; height: 32px;",
                        "Open"
                    }
                    DrawerPortal {
                        DrawerBackdrop {
                            id: "sa-pe-backdrop",
                            style: "position: fixed; inset: 0;",
                        }
                        DrawerViewport {
                            id: "sa-pe-viewport",
                            style: "position: fixed; inset: 0;",
                            DrawerPopup {
                                id: "sa-pe-popup",
                                style: "position: fixed; left: 0; top: 0; bottom: 0; width: 200px;",
                                DrawerContent {
                                    DrawerTitle { "PE Restore" }
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    /// Blocker 3: `DrawerSwipeArea` must emit explicit `pointer-events: auto;` initially,
    /// `pointer-events: none;` while open or disabled, and explicitly restore
    /// `pointer-events: auto;` after close and after `disabled: true -> false`.
    #[test]
    fn test_native_drawer_swipe_area_explicit_pointer_events_restore() {
        let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let mut harness = mount_native_scenario(NativeSwipeAreaPointerEventsRestoreApp);

        // Initial closed & enabled state: explicit `pointer-events: auto;`.
        let init_style = harness.attr("#sa-pe-zone", "style").unwrap_or_default();
        assert!(
            init_style.contains("pointer-events: auto;")
                && !init_style.contains("pointer-events: none;")
                && init_style.contains("touch-action: pan-y;"),
            "initial DrawerSwipeArea must explicitly emit pointer-events: auto; touch-action: pan-y;, got: {init_style}"
        );

        // Open via trigger -> `pointer-events: none;`.
        click_and_pump(&mut harness, "#sa-pe-trigger");
        advance_frame_and_pump(&mut harness, 0.05);
        assert!(harness.query("#sa-pe-popup").is_some());
        let open_style = harness.attr("#sa-pe-zone", "style").unwrap_or_default();
        assert!(
            open_style.contains("pointer-events: none;")
                && !open_style.contains("pointer-events: auto;"),
            "open DrawerSwipeArea must emit pointer-events: none;, got: {open_style}"
        );

        // Close via outside click -> explicitly restores `pointer-events: auto;`.
        click_at_and_pump(&mut harness, 450.0, 200.0);
        advance_frame_and_pump(&mut harness, 0.25);
        assert!(harness.query("#sa-pe-popup").is_none());
        let closed_style = harness.attr("#sa-pe-zone", "style").unwrap_or_default();
        assert!(
            closed_style.contains("pointer-events: auto;")
                && !closed_style.contains("pointer-events: none;"),
            "closed DrawerSwipeArea must explicitly restore pointer-events: auto;, got: {closed_style}"
        );

        // Disable -> `pointer-events: none;`, then re-enable -> explicitly restores `pointer-events: auto;`.
        click_and_pump(&mut harness, "#sa-pe-toggle-disabled");
        let disabled_style = harness.attr("#sa-pe-zone", "style").unwrap_or_default();
        assert!(
            disabled_style.contains("pointer-events: none;")
                && !disabled_style.contains("pointer-events: auto;"),
            "disabled DrawerSwipeArea must emit pointer-events: none;, got: {disabled_style}"
        );

        click_and_pump(&mut harness, "#sa-pe-toggle-disabled");
        let reenabled_style = harness.attr("#sa-pe-zone", "style").unwrap_or_default();
        assert!(
            reenabled_style.contains("pointer-events: auto;")
                && !reenabled_style.contains("pointer-events: none;"),
            "re-enabled DrawerSwipeArea must explicitly restore pointer-events: auto;, got: {reenabled_style}"
        );

        // Subsequent swipe-open drag after close & disable/re-enable works end-to-end.
        harness.dispatch(UiEvent::untimed(UiEventData::PointerDown(make_mouse_ptr(
            10.0,
            200.0,
            MouseEventButtons::Primary,
        ))));
        harness.pump();
        harness.dispatch(UiEvent::untimed(UiEventData::PointerMove(make_mouse_ptr(
            160.0,
            200.0,
            MouseEventButtons::Primary,
        ))));
        harness.pump();
        harness.dispatch(UiEvent::untimed(UiEventData::PointerUp(make_mouse_ptr(
            160.0,
            200.0,
            MouseEventButtons::None,
        ))));
        harness.pump();
        advance_frame_and_pump(&mut harness, 0.05);
        assert!(
            harness.query("#sa-pe-popup").is_some(),
            "DrawerSwipeArea must remain swipeable after open->close and disabled->enabled transitions"
        );
    }
}
