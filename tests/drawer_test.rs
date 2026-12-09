use dioxus::prelude::*;
use monoxus::drawer::{
    self, DrawerClose, DrawerContent, DrawerDef, DrawerDescription, DrawerDirection,
    DrawerDragPhysics, DrawerDragReleaseInput, DrawerHandle, DrawerMode, DrawerNestedRoot,
    DrawerOpenChangeReason, DrawerOutlet, DrawerOverlay, DrawerPortal, DrawerReleaseDecision,
    DrawerRoot, DrawerSnapContext, DrawerSnapPoint, DrawerState, DrawerTitle, DrawerTrigger,
    evaluate_drag_release, resolve_snap_points, use_drawer_context,
};
use monoxus::foundation::shared::ScopeHandle;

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
                DrawerOverlay {}
                DrawerContent {
                    DrawerHandle {}
                    DrawerTitle { "Drawer Title" }
                    DrawerDescription { "Drawer Description" }
                    DrawerDirectionProbe {}
                    DrawerClose { "Close" }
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
            direction: DrawerDirection::Bottom,
            DrawerPortal {
                DrawerOverlay {}
                DrawerContent {
                    DrawerTitle { "Outer" }
                    DrawerNestedRoot {
                        id: "drawer-inner",
                        default_open: true,
                        DrawerPortal {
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

#[component]
fn ShortAliasDrawerScenario() -> Element {
    rsx! {
        drawer::Root {
            default_open: true,
            drawer::Outlet {
                drawer::Trigger { "Trigger" }
            }
            drawer::Portal {
                drawer::Overlay {}
                drawer::Content {
                    drawer::Handle {}
                    drawer::Title { "Alias Title" }
                    drawer::Description { "Alias Desc" }
                    drawer::Close { "Done" }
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
    assert_eq!(state.content().role(), "dialog");
    assert_eq!(state.content().data_drawer_direction(), "bottom");
    assert!(state.content().aria_modal());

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
    use common::native_fixture::*;
    use keyboard_types::{Code, Key, NamedKey};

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
                        DrawerContent {
                            id: "drawer-content",
                            style: "position: fixed; left: 0; right: 0; bottom: 0; height: 100%;",
                            DrawerHandle {
                                id: "drawer-handle",
                                interactive: true,
                                style: "width: 80px; height: 24px;",
                                "Snap"
                            }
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

    #[test]
    fn test_native_drawer_open_close_outlet_and_handle_stepping() {
        let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let mut harness = mount_native_scenario(NativeInteractiveDrawerApp);

        // Initially closed: trigger closed, content not mounted, outlet unscaled.
        assert_eq!(
            harness.attr("#drawer-trigger", "data-state").as_deref(),
            Some("closed")
        );
        assert_eq!(
            harness.attr("#drawer-trigger", "aria-expanded").as_deref(),
            Some("false")
        );
        assert!(harness.query("#drawer-content").is_none());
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

        // Open via trigger.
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
            harness.attr("#drawer-content", "role").as_deref(),
            Some("dialog")
        );
        assert_eq!(
            harness.attr("#drawer-content", "aria-modal").as_deref(),
            Some("true")
        );
        assert_eq!(
            harness.attr("#drawer-content", "data-state").as_deref(),
            Some("open")
        );
        assert_eq!(
            harness
                .attr("#drawer-content", "data-drawer-direction")
                .as_deref(),
            Some("bottom")
        );
        assert_eq!(
            harness
                .attr("#drawer-content", "data-vaul-drawer-direction")
                .as_deref(),
            Some("bottom")
        );
        assert_eq!(
            harness
                .attr("#drawer-content", "data-snap-point")
                .as_deref(),
            Some("0.4")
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
            harness
                .attr("#drawer-content", "data-snap-point")
                .as_deref(),
            Some("0.8")
        );
        click_and_pump(&mut harness, "#drawer-handle");
        assert_eq!(
            harness
                .attr("#drawer-content", "data-snap-point")
                .as_deref(),
            Some("1")
        );
        click_and_pump(&mut harness, "#drawer-handle");
        assert_eq!(
            harness
                .attr("#drawer-content", "data-snap-point")
                .as_deref(),
            Some("0.4")
        );

        // Handle keyboard navigation: ArrowUp -> 0.8, End -> 1, ArrowDown -> 0.8, Home -> 0.4.
        focus_node(&mut harness, "#drawer-handle");
        send_key_and_pump(&mut harness, Key::Named(NamedKey::ArrowUp), Code::ArrowUp);
        assert_eq!(
            harness
                .attr("#drawer-content", "data-snap-point")
                .as_deref(),
            Some("0.8")
        );
        send_key_and_pump(&mut harness, Key::Named(NamedKey::End), Code::End);
        assert_eq!(
            harness
                .attr("#drawer-content", "data-snap-point")
                .as_deref(),
            Some("1")
        );
        send_key_and_pump(
            &mut harness,
            Key::Named(NamedKey::ArrowDown),
            Code::ArrowDown,
        );
        assert_eq!(
            harness
                .attr("#drawer-content", "data-snap-point")
                .as_deref(),
            Some("0.8")
        );
        send_key_and_pump(&mut harness, Key::Named(NamedKey::Home), Code::Home);
        assert_eq!(
            harness
                .attr("#drawer-content", "data-snap-point")
                .as_deref(),
            Some("0.4")
        );

        // Step to 0.8, close via DrawerClose, then reopen -> uncontrolled snap resets to default_snap_point (0.4).
        click_and_pump(&mut harness, "#drawer-handle");
        assert_eq!(
            harness
                .attr("#drawer-content", "data-snap-point")
                .as_deref(),
            Some("0.8")
        );
        click_and_pump(&mut harness, "#drawer-close");
        assert_eq!(
            harness.attr("#drawer-trigger", "data-state").as_deref(),
            Some("closed")
        );
        assert!(harness.query("#drawer-content").is_none());

        click_and_pump(&mut harness, "#drawer-trigger");
        assert_eq!(
            harness
                .attr("#drawer-content", "data-snap-point")
                .as_deref(),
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
                        DrawerContent {
                            id: "ma-content",
                            style: "position: fixed; left: 0; right: 0; bottom: 0; height: 300px;",
                            DrawerHandle {
                                id: "ma-handle",
                                interactive: true,
                                style: "width: 80px; height: 24px;",
                                "Expand"
                            }
                            DrawerTitle { "Modal Above" }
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

        // At 0.4 (<= modal_above 0.4): interactive mode -> runtime.is_modal() is false -> overlay suppressed.
        assert!(
            harness.query("#ma-overlay").is_none(),
            "overlay must be suppressed while active snap point is at or below modal_above"
        );
        assert_eq!(
            harness.attr("#ma-content", "aria-modal").as_deref(),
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

        // Step handle to 0.9 (> modal_above 0.4): modal mode -> overlay mounts and accepts pointer events.
        click_and_pump(&mut harness, "#ma-handle");
        assert!(
            harness.query("#ma-overlay").is_some(),
            "overlay must mount once snap point rises above modal_above"
        );
        assert_eq!(harness.attr("#ma-overlay", "data-interactive"), None);
        assert_eq!(
            harness.attr("#ma-content", "aria-modal").as_deref(),
            Some("true")
        );
        let modal_style = overlay_style_css(&harness, "#ma-overlay");
        assert!(
            modal_style.contains("pointer-events: auto;")
                && !modal_style.contains("pointer-events: none;"),
            "modal overlay above modal_above must enable pointer-events, got: {modal_style}"
        );

        // Cycle back to 0.4 (<= modal_above 0.4): overlay unmounts again.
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
                        DrawerContent {
                            id: "ma-forced-content",
                            style: "position: fixed; left: 0; right: 0; bottom: 0; height: 300px;",
                            DrawerHandle {
                                id: "ma-forced-handle",
                                interactive: true,
                                style: "width: 80px; height: 24px;",
                                "Expand"
                            }
                            DrawerTitle { "Modal Above Forced" }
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

        // force_mount keeps the overlay mounted below modal_above with data-interactive + pointer-events: none.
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

        // Step handle to 0.9 (> modal_above 0.4): overlay switches to modal pointer-events: auto.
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
    fn NativeNestedDrawerApp() -> Element {
        rsx! {
            div { style: "width: 600px; height: 600px;",
                DrawerRoot {
                    id: "nested-outer",
                    default_open: true,
                    direction: DrawerDirection::Bottom,
                    DrawerPortal {
                        DrawerOverlay { id: "outer-overlay" }
                        DrawerContent {
                            id: "outer-content",
                            style: "height: 300px;",
                            DrawerTitle { "Outer Drawer" }
                            DrawerNestedRoot {
                                id: "nested-inner",
                                default_open: true,
                                DrawerPortal {
                                    DrawerContent {
                                        id: "inner-content",
                                        style: "height: 200px;",
                                        DrawerTitle { "Inner Drawer" }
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
    fn test_native_nested_drawer_emits_nested_drawers_css_var() {
        let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let harness = mount_native_scenario(NativeNestedDrawerApp);

        assert_eq!(
            harness.attr("#outer-content", "data-nested-open").as_deref(),
            Some("")
        );
        let outer_style = harness.attr("#outer-content", "style").unwrap_or_default();
        assert!(
            outer_style.contains("--nested-drawers: 1;"),
            "outer drawer should emit --nested-drawers: 1;, got: {outer_style}"
        );

        assert_eq!(
            harness.attr("#inner-content", "data-nested").as_deref(),
            Some("")
        );
        let inner_style = harness.attr("#inner-content", "style").unwrap_or_default();
        assert!(
            inner_style.contains("--nested-drawers: 0;"),
            "inner drawer should emit --nested-drawers: 0;, got: {inner_style}"
        );
    }

    #[component]
    fn NativeRetainMountExitDrawerApp() -> Element {
        rsx! {
            style {
                "@keyframes drawer-exit-fade {{ from {{ opacity: 1; }} to {{ opacity: 0; }} }}
                 #retain-overlay[data-ending-style],
                 #retain-content[data-ending-style] {{ animation: drawer-exit-fade 0.2s linear; }}"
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
                        DrawerContent {
                            id: "retain-content",
                            style: "position: fixed; left: 0; right: 0; bottom: 0; height: 240px;",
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
            harness.attr("#retain-content", "data-state").as_deref(),
            Some("open")
        );

        // Close drawer: retain_mount=true keeps both overlay and content mounted while exit animation runs.
        click_and_pump(&mut harness, "#retain-close");
        assert!(
            harness.query("#retain-overlay").is_some(),
            "DrawerOverlay must stay mounted while exit animation is running"
        );
        assert!(
            harness.query("#retain-content").is_some(),
            "DrawerContent must stay mounted while exit animation is running"
        );
        assert_eq!(
            harness.attr("#retain-overlay", "data-state").as_deref(),
            Some("closed")
        );
        assert_eq!(
            harness.attr("#retain-content", "data-state").as_deref(),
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
                .attr("#retain-content", "data-ending-style")
                .as_deref(),
            Some("")
        );
        let exiting_content_style = harness.attr("#retain-content", "style").unwrap_or_default();
        assert!(
            exiting_content_style.contains("pointer-events: none;"),
            "closing DrawerContent must disable pointer events, got: {exiting_content_style}"
        );

        // Advance past the 0.2s exit animation -> both overlay and content unmount cleanly.
        advance_frame_and_pump(&mut harness, 0.25);
        assert!(
            harness.query("#retain-overlay").is_none(),
            "DrawerOverlay must unmount after exit animation completes"
        );
        assert!(
            harness.query("#retain-content").is_none(),
            "DrawerContent must unmount after exit animation completes"
        );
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
                        DrawerOverlay {
                            id: "swipe-overlay",
                            style: "position: fixed; inset: 0;",
                        }
                        DrawerContent {
                            id: "swipe-content",
                            style: "{content_style}",
                            DrawerTitle { "Swipe Drawer" }
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn test_native_drawer_swiping_attr_and_signed_movement_css_vars() {
        let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        use blitz_traits::events::{
            BlitzPointerEvent, BlitzPointerId, MouseEventButton, MouseEventButtons, PointerCoords,
            PointerDetails, UiEvent, UiEventData,
        };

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

        // 1. Vertical Bottom drawer: dragging downward (+40px) sets positive --drawer-swipe-movement-y.
        {
            let mut harness = mount_native_scenario_with_props(
                NativeSwipeMovementDrawerApp,
                NativeSwipeMovementDrawerAppProps {
                    direction: DrawerDirection::Bottom,
                },
            );
            assert_eq!(harness.attr("#swipe-content", "data-swiping"), None);
            let idle_style = harness.attr("#swipe-content", "style").unwrap_or_default();
            assert!(
                idle_style.contains("pointer-events: auto;"),
                "open DrawerContent must emit pointer-events: auto;, got: {idle_style}"
            );
            assert!(
                idle_style.contains("--drawer-swipe-movement-x: 0px;")
                    && idle_style.contains("--drawer-swipe-movement-y: 0px;"),
                "idle DrawerContent must emit 0px swipe movement vars, got: {idle_style}"
            );
            assert!(
                !idle_style.contains("transform:"),
                "DrawerContent must not emit inline transform, got: {idle_style}"
            );

            let (cx, cy) = harness.center_of("#swipe-content");
            harness.dispatch(UiEvent::untimed(UiEventData::PointerDown(make_ptr(
                cx,
                cy,
                MouseEventButtons::Primary,
            ))));
            harness.pump();
            harness.dispatch(UiEvent::untimed(UiEventData::PointerMove(make_ptr(
                cx,
                cy + 40.0,
                MouseEventButtons::Primary,
            ))));
            harness.pump();

            assert_eq!(
                harness.attr("#swipe-content", "data-swiping").as_deref(),
                Some("")
            );
            assert_eq!(
                harness.attr("#swipe-overlay", "data-swiping").as_deref(),
                Some("")
            );
            let drag_style = harness.attr("#swipe-content", "style").unwrap_or_default();
            assert!(
                drag_style.contains("--drawer-swipe-movement-x: 0px;")
                    && drag_style.contains("--drawer-swipe-movement-y: 40.00px;"),
                "bottom drag (+40px) must emit signed movement vars, got: {drag_style}"
            );
            assert!(
                !drag_style.contains("transform:"),
                "dragging DrawerContent must not emit inline transform, got: {drag_style}"
            );

            harness.dispatch(UiEvent::untimed(UiEventData::PointerUp(make_ptr(
                cx,
                cy + 40.0,
                MouseEventButtons::None,
            ))));
            harness.pump();

            assert_eq!(harness.attr("#swipe-content", "data-swiping"), None);
            let settled_style = harness.attr("#swipe-content", "style").unwrap_or_default();
            assert!(
                settled_style.contains("--drawer-swipe-movement-x: 0px;")
                    && settled_style.contains("--drawer-swipe-movement-y: 0px;"),
                "released DrawerContent must reset swipe movement vars to 0px, got: {settled_style}"
            );
        }

        // 2. Horizontal Left drawer: dragging leftward (-40px) sets negative --drawer-swipe-movement-x.
        {
            let mut harness = mount_native_scenario_with_props(
                NativeSwipeMovementDrawerApp,
                NativeSwipeMovementDrawerAppProps {
                    direction: DrawerDirection::Left,
                },
            );
            let (cx, cy) = harness.center_of("#swipe-content");
            harness.dispatch(UiEvent::untimed(UiEventData::PointerDown(make_ptr(
                cx,
                cy,
                MouseEventButtons::Primary,
            ))));
            harness.pump();
            harness.dispatch(UiEvent::untimed(UiEventData::PointerMove(make_ptr(
                cx - 40.0,
                cy,
                MouseEventButtons::Primary,
            ))));
            harness.pump();

            assert_eq!(
                harness.attr("#swipe-content", "data-swiping").as_deref(),
                Some("")
            );
            let drag_style = harness.attr("#swipe-content", "style").unwrap_or_default();
            assert!(
                drag_style.contains("--drawer-swipe-movement-x: -40.00px;")
                    && drag_style.contains("--drawer-swipe-movement-y: 0px;"),
                "left drag (-40px) must emit negative x movement var, got: {drag_style}"
            );
            assert!(
                !drag_style.contains("transform:"),
                "dragging left DrawerContent must not emit inline transform, got: {drag_style}"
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
                        DrawerContent {
                            id: "non-modal-content",
                            style: "position: fixed; left: 0; right: 0; bottom: 0; height: 240px;",
                            DrawerTitle { "Non-Modal Drawer" }
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn test_native_drawer_non_modal_suppresses_overlay() {
        let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());

        // Default non-modal drawer suppresses DrawerOverlay completely.
        {
            let harness = mount_native_scenario_with_props(
                NativeNonModalDrawerApp,
                NativeNonModalDrawerAppProps {
                    force_mount_overlay: false,
                },
            );
            assert!(
                harness.query("#non-modal-overlay").is_none(),
                "DrawerOverlay must be suppressed when modal is false"
            );
            assert!(
                harness.query("#non-modal-content").is_some(),
                "DrawerContent must still render when modal is false"
            );
            assert_eq!(
                harness.attr("#non-modal-content", "aria-modal").as_deref(),
                Some("false")
            );
        }

        // Explicit force_mount: true overrides modal suppression with pointer-events: none.
        {
            let harness = mount_native_scenario_with_props(
                NativeNonModalDrawerApp,
                NativeNonModalDrawerAppProps {
                    force_mount_overlay: true,
                },
            );
            assert!(
                harness.query("#non-modal-overlay").is_some(),
                "DrawerOverlay with force_mount: true must render even when modal is false"
            );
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
                        DrawerOverlay {
                            id: "default-handle-overlay",
                            style: "position: fixed; inset: 0;",
                        }
                        DrawerContent {
                            id: "default-handle-content",
                            style: "position: fixed; left: 0; right: 0; bottom: 0; height: 240px;",
                            DrawerHandle {
                                id: "default-handle",
                                style: "width: 100px; height: 6px;",
                            }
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

    #[test]
    fn test_native_drawer_default_handle_non_focusable_div() {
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
                "default DrawerHandle must render as <div>, got <{tag_name}>"
            );
        }
        assert_eq!(
            harness.attr("#default-handle", "aria-hidden").as_deref(),
            Some("true")
        );
        assert_eq!(
            harness
                .attr("#default-handle", "data-drawer-handle")
                .as_deref(),
            Some("")
        );
        assert_eq!(harness.attr("#default-handle", "tabindex"), None);
        assert_eq!(harness.attr("#default-handle", "type"), None);
        assert_ne!(
            harness.base().active_focus_node_id(),
            Some(handle_nid),
            "FocusScope must not steal initial focus onto decorative DrawerHandle <div>"
        );
        assert_native_focus_id(&harness, "#default-handle-close");
    }
}
