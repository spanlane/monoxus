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

        // At 0.4 (<= modal_above 0.4): interactive mode -> overlay has pointer-events: none.
        assert_eq!(
            harness.attr("#ma-overlay", "data-interactive").as_deref(),
            Some("")
        );
        assert_eq!(
            harness.attr("#ma-content", "aria-modal").as_deref(),
            Some("false")
        );
        let overlay_style_css =
            |harness: &blitz_test_harness::Harness<dioxus_native_dom::DioxusDocument>| {
                let nid = harness.node("#ma-overlay");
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

        let interactive_style = overlay_style_css(&harness);
        assert!(
            interactive_style.contains("pointer-events: none;"),
            "interactive modal_above overlay must have pointer-events: none, got: {interactive_style}"
        );

        // Step handle to 0.9 (> modal_above 0.4): modal mode -> overlay is no longer interactive.
        click_and_pump(&mut harness, "#ma-handle");
        assert_eq!(harness.attr("#ma-overlay", "data-interactive"), None);
        assert_eq!(
            harness.attr("#ma-content", "aria-modal").as_deref(),
            Some("true")
        );
        let modal_style = overlay_style_css(&harness);
        assert!(
            !modal_style.contains("pointer-events: none;"),
            "modal overlay above modal_above must not disable pointer-events, got: {modal_style}"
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
}
