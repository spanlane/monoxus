#![allow(unused_imports)]

use dioxus::prelude::*;
use monoxus_dom_overlays_core::dialog::{DialogPopup, DialogPortal, DialogRoot, DialogTitle, DialogTrigger};
use monoxus_dom_overlays::drawer::{self, DrawerBackdrop, DrawerClose, DrawerContent, DrawerDef, DrawerDescription, DrawerDirection, DrawerDragPhysics, DrawerDragReleaseInput, DrawerIndent, DrawerIndentBackground, DrawerMode, DrawerRoot, DrawerOpenChangeReason, DrawerPopup, DrawerPortal, DrawerProvider, DrawerReleaseDecision, DrawerSnapContext, DrawerSnapPoint, DrawerState, DrawerSwipeArea, DrawerSwipeDirection, DrawerSwipeHandle, DrawerTitle, DrawerTrigger, DrawerViewport, evaluate_drag_release, resolve_snap_points, use_drawer_context, use_drawer_handle, use_drawer_payload};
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
                    div {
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
                            DrawerRoot {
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
                    drawer::Trigger { "Trigger" }
                    drawer::Portal {
                        drawer::Backdrop {}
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
mod native_lifecycle_tests {
    use super::super::fixtures::{make_mouse_ptr, make_touch_ptr, parse_css_px_var};
    use super::*;
    use blitz_traits::events::{BlitzPointerEvent, BlitzPointerId, MouseEventButton, MouseEventButtons, PointerCoords, PointerDetails, UiEvent, UiEventData};
    use common::native_fixture::*;
    use keyboard_types::{Code, Key, NamedKey};

    #[component]
    fn NativeInteractiveDrawerApp() -> Element {
        rsx! {
            div { style: "width: 600px; height: 600px; padding: 16px;",
                DrawerProvider {
                    DrawerIndent {
                        id: "drawer-outlet",
                        style: "width: 100%; height: 200px;",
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
                            DrawerTrigger {
                                id: "drawer-trigger",
                                style: "width: 120px; height: 36px;",
                                "Open Drawer"
                            }
                            DrawerPortal {
                                DrawerBackdrop {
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
            harness.attr("#drawer-outlet", "data-inactive").as_deref(),
            Some("")
        );
        assert_eq!(harness.attr("#drawer-outlet", "data-active"), None);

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

        // DrawerIndent reflects active state when drawer opens.
        assert_eq!(
            harness.attr("#drawer-outlet", "data-active").as_deref(),
            Some("")
        );
        assert_eq!(harness.attr("#drawer-outlet", "data-inactive"), None);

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
                        DrawerBackdrop {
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
    fn NativeDrawerVirtualKeyboardScenario() -> Element {
        use monoxus::Drawer;

        let mut with_vkb_open = use_signal(|| false);
        let mut without_vkb_open = use_signal(|| false);

        rsx! {
            div {
                style: "width: 600px; height: 600px;",
                button {
                    id: "vkb-open-btn",
                    style: "width: 90px; height: 32px;",
                    onclick: move |_| with_vkb_open.set(true),
                    "Open VKB"
                }
                button {
                    id: "vkb-close-btn",
                    style: "width: 90px; height: 32px;",
                    onclick: move |_| with_vkb_open.set(false),
                    "Close VKB"
                }
                button {
                    id: "no-vkb-open-btn",
                    style: "width: 90px; height: 32px;",
                    onclick: move |_| without_vkb_open.set(true),
                    "Open Plain"
                }
                Drawer {
                    id: "vkb-drawer",
                    open: Some(with_vkb_open()),
                    on_open_change: move |next| with_vkb_open.set(next),
                    Drawer::VirtualKeyboardProvider {
                        Drawer::Portal {
                            Drawer::Viewport {
                                id: "vkb-drawer-viewport",
                                Drawer::Popup {
                                    id: "vkb-drawer-popup",
                                    Drawer::Content {
                                        Drawer::Title { "Keyboard Sheet" }
                                        Drawer::Close { "Dismiss" }
                                    }
                                }
                            }
                        }
                    }
                }
                Drawer {
                    id: "plain-drawer",
                    open: Some(without_vkb_open()),
                    on_open_change: move |next| without_vkb_open.set(next),
                    Drawer::Portal {
                        Drawer::Viewport {
                            id: "plain-drawer-viewport",
                            Drawer::Popup {
                                id: "plain-drawer-popup",
                                Drawer::Content {
                                    Drawer::Title { "Plain Sheet" }
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn test_native_drawer_virtual_keyboard_provider_marker_and_lifecycle() {
        let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let mut harness = mount_native_scenario(NativeDrawerVirtualKeyboardScenario);

        // Initially closed: neither viewport is mounted.
        assert!(harness.query("#vkb-drawer-viewport").is_none());
        assert!(harness.query("#plain-drawer-viewport").is_none());

        // Open drawer wrapped in Drawer::VirtualKeyboardProvider -> data-virtual-keyboard="" present.
        click_and_pump(&mut harness, "#vkb-open-btn");
        advance_frame_and_pump(&mut harness, 0.02);

        assert!(harness.query("#vkb-drawer-viewport").is_some());
        assert!(harness.query("#vkb-drawer-popup").is_some());
        assert_eq!(
            harness
                .attr("#vkb-drawer-viewport", "data-virtual-keyboard")
                .as_deref(),
            Some(""),
            "Drawer::Viewport inside Drawer::VirtualKeyboardProvider must emit data-virtual-keyboard=\"\""
        );

        // Close drawer -> unmounts cleanly.
        click_and_pump(&mut harness, "#vkb-close-btn");
        advance_frame_and_pump(&mut harness, 0.05);
        assert!(
            harness.query("#vkb-drawer-viewport").is_none(),
            "Drawer::Viewport must unmount cleanly on close"
        );

        // Open drawer WITHOUT Drawer::VirtualKeyboardProvider -> data-virtual-keyboard must be absent.
        click_and_pump(&mut harness, "#no-vkb-open-btn");
        advance_frame_and_pump(&mut harness, 0.02);

        assert!(harness.query("#plain-drawer-viewport").is_some());
        assert_eq!(
            harness.attr("#plain-drawer-viewport", "data-virtual-keyboard"),
            None,
            "Drawer::Viewport without Drawer::VirtualKeyboardProvider must not emit data-virtual-keyboard"
        );
    }

}
