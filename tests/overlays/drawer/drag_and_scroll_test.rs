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
fn NativeDrawerScrollLockPresenceScenario() -> Element {
    let mut open = use_signal(|| false);
    let mut mode = use_signal(|| DrawerMode::Modal);
    let mut keep_mounted = use_signal(|| false);
    let mut mounted = use_signal(|| true);

    rsx! {
        style {
            "@keyframes s2-drawer-exit {{ from {{ opacity: 1; }} to {{ opacity: 0; }} }}
             #s2-drawer-popup[data-ending-style] {{ animation: s2-drawer-exit 0.25s linear; }}"
        }
        div {
            id: "s2-ext-sibling",
            style: "width: 200px; height: 24px;",
            "External Sibling"
        }
        div {
            style: "display: flex; gap: 8px;",
            button {
                id: "s2-open-btn",
                style: "width: 90px; height: 32px;",
                onclick: move |_| open.set(true),
                "Open"
            }
            button {
                id: "s2-enable-keep-mounted-btn",
                style: "width: 140px; height: 32px;",
                onclick: move |_| keep_mounted.set(true),
                "Enable KeepMounted"
            }
            button {
                id: "s2-unmount-drawer-btn",
                style: "width: 120px; height: 32px;",
                onclick: move |_| mounted.set(false),
                "Unmount Drawer"
            }
        }
        if mounted() {
            DrawerRoot {
                open: Some(open()),
                on_open_change: move |next| open.set(next),
                modal: mode(),
                DrawerPortal {
                    keep_mounted: keep_mounted(),
                    DrawerBackdrop {
                        id: "s2-drawer-backdrop",
                        style: "position: fixed; inset: 0;",
                    }
                    DrawerViewport {
                        id: "s2-drawer-viewport",
                        DrawerPopup {
                            id: "s2-drawer-popup",
                            style: "position: fixed; left: 0; right: 0; bottom: 0; height: 200px;",
                            DrawerContent {
                                DrawerTitle { "Scroll Lock Presence" }
                                button {
                                    id: "s2-close-btn",
                                    style: "width: 90px; height: 32px;",
                                    onclick: move |_| open.set(false),
                                    "Close"
                                }
                                button {
                                    id: "s2-downgrade-btn",
                                    style: "width: 110px; height: 32px;",
                                    onclick: move |_| mode.set(DrawerMode::NonModal),
                                    "Downgrade"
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
fn test_native_drawer_exit_holds_scroll_lock_and_rapid_reopen_preserves_lock() {
    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut harness = mount_native_scenario(NativeDrawerScrollLockPresenceScenario);
    let body_id = harness.node("body");

    // 1. Open modal drawer -> scroll lock, body pointer-events lock, and inert shield active.
    click_and_pump(&mut harness, "#s2-open-btn");
    advance_frame_and_pump(&mut harness, 0.02);

    assert!(harness.query("#s2-drawer-popup").is_some());
    assert!(oxidase::dom::is_scroll_locked());
    assert!(oxidase::dom::is_body_pointer_events_locked());
    assert_eq!(
        harness.attr("#s2-ext-sibling", "aria-hidden").as_deref(),
        Some("true")
    );
    assert!(harness.attr("#s2-ext-sibling", "inert").is_some());
    {
        let base = harness.base();
        let body_style = base
            .get_node(body_id)
            .unwrap()
            .attr("style".into())
            .unwrap_or_default();
        assert!(body_style.contains("overflow: hidden"));
        assert!(body_style.contains("pointer-events: none"));
    }

    // 2. Close drawer -> popup enters Suspended (`data-ending-style`):
    //    inert shield & body pointer-events clear immediately while scroll lock stays held.
    click_and_pump(&mut harness, "#s2-close-btn");
    advance_frame_and_pump(&mut harness, 0.05);

    assert!(
        harness.query("#s2-drawer-popup").is_some(),
        "popup must remain mounted during 0.25s exit animation"
    );
    assert!(
        harness.attr("#s2-drawer-popup", "data-ending-style").is_some(),
        "popup must carry data-ending-style while exiting"
    );
    assert_eq!(
        harness.attr("#s2-ext-sibling", "aria-hidden"),
        None,
        "aria-hidden must clear immediately when drawer starts closing"
    );
    assert_eq!(
        harness.attr("#s2-ext-sibling", "inert"),
        None,
        "inert must clear immediately when drawer starts closing"
    );
    assert!(
        !oxidase::dom::is_body_pointer_events_locked(),
        "body pointer-events lock must clear synchronously when drawer starts closing"
    );
    assert!(
        oxidase::dom::is_scroll_locked(),
        "scroll lock must remain held while drawer popup is exiting (Suspended)"
    );
    {
        let base = harness.base();
        let body_style = base
            .get_node(body_id)
            .unwrap()
            .attr("style".into())
            .unwrap_or_default();
        assert!(
            body_style.contains("overflow: hidden"),
            "overflow: hidden must stay held while drawer is exiting, got: {body_style}"
        );
        assert!(
            !body_style.contains("pointer-events: none"),
            "pointer-events: none must clear while drawer is exiting, got: {body_style}"
        );
    }

    // 3. Rapid reopen mid-exit -> preserves scroll lock and re-applies body pointer-events + shield.
    click_and_pump(&mut harness, "#s2-open-btn");
    advance_frame_and_pump(&mut harness, 0.02);

    assert!(harness.query("#s2-drawer-popup").is_some());
    assert!(oxidase::dom::is_scroll_locked());
    assert!(oxidase::dom::is_body_pointer_events_locked());
    assert_eq!(
        harness.attr("#s2-ext-sibling", "aria-hidden").as_deref(),
        Some("true")
    );
    assert!(harness.attr("#s2-ext-sibling", "inert").is_some());

    // 4. Close again and let exit animation complete -> Unmounted unlocks scroll cleanly.
    click_and_pump(&mut harness, "#s2-close-btn");
    advance_frame_and_pump(&mut harness, 0.05);
    assert!(oxidase::dom::is_scroll_locked());
    assert!(!oxidase::dom::is_body_pointer_events_locked());

    advance_frame_and_pump(&mut harness, 0.30);
    assert!(
        harness.query("#s2-drawer-popup").is_none(),
        "popup must unmount once exit animation completes"
    );
    assert!(
        !oxidase::dom::is_scroll_locked(),
        "scroll lock must release once drawer reaches Unmounted"
    );
    {
        let base = harness.base();
        let body_style = base
            .get_node(body_id)
            .unwrap()
            .attr("style".into())
            .unwrap_or_default();
        assert!(
            !body_style.contains("overflow: hidden"),
            "overflow: hidden must clear once drawer reaches Unmounted, got: {body_style}"
        );
    }

    // 5. Mid-exit unmount (`use_drop`) releases scroll lock without leaking.
    click_and_pump(&mut harness, "#s2-open-btn");
    advance_frame_and_pump(&mut harness, 0.02);
    click_and_pump(&mut harness, "#s2-close-btn");
    advance_frame_and_pump(&mut harness, 0.05);
    assert!(oxidase::dom::is_scroll_locked());

    click_and_pump(&mut harness, "#s2-unmount-drawer-btn");
    assert!(
        !oxidase::dom::is_scroll_locked(),
        "unmounting drawer mid-exit must release scroll lock cleanly"
    );
}

#[test]
fn test_native_drawer_keep_mounted_releases_scroll_lock_on_unmounted() {
    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut harness = mount_native_scenario(NativeDrawerScrollLockPresenceScenario);
    let body_id = harness.node("body");

    click_and_pump(&mut harness, "#s2-enable-keep-mounted-btn");
    click_and_pump(&mut harness, "#s2-open-btn");
    advance_frame_and_pump(&mut harness, 0.02);

    assert!(oxidase::dom::is_scroll_locked());
    assert!(oxidase::dom::is_body_pointer_events_locked());

    // Start close -> Suspended holds scroll lock while clearing body pointer-events.
    click_and_pump(&mut harness, "#s2-close-btn");
    advance_frame_and_pump(&mut harness, 0.05);
    assert!(oxidase::dom::is_scroll_locked());
    assert!(!oxidase::dom::is_body_pointer_events_locked());

    // Complete exit animation -> popup remains in DOM (keep_mounted),
    // but scroll lock MUST release once PresenceState::Unmounted is reached.
    advance_frame_and_pump(&mut harness, 0.30);
    assert!(
        harness.query("#s2-drawer-popup").is_some(),
        "keep_mounted popup must remain in DOM after close"
    );
    assert!(
        !oxidase::dom::is_scroll_locked(),
        "keep_mounted drawer must NOT hold scroll lock once Unmounted"
    );
    {
        let base = harness.base();
        let body_style = base
            .get_node(body_id)
            .unwrap()
            .attr("style".into())
            .unwrap_or_default();
        assert!(
            !body_style.contains("overflow: hidden"),
            "overflow: hidden must clear for keep_mounted drawer once Unmounted, got: {body_style}"
        );
    }
}

#[test]
fn test_native_drawer_live_modal_downgrade_unlocks_scroll_immediately() {
    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut harness = mount_native_scenario(NativeDrawerScrollLockPresenceScenario);
    let body_id = harness.node("body");

    click_and_pump(&mut harness, "#s2-open-btn");
    advance_frame_and_pump(&mut harness, 0.02);

    assert!(oxidase::dom::is_scroll_locked());
    assert!(oxidase::dom::is_body_pointer_events_locked());
    assert_eq!(
        harness.attr("#s2-ext-sibling", "aria-hidden").as_deref(),
        Some("true")
    );
    assert!(harness.attr("#s2-ext-sibling", "inert").is_some());

    // Live downgrade Modal -> NonModal while open must immediately release scroll lock,
    // body pointer-events lock, and inert shield.
    click_and_pump(&mut harness, "#s2-downgrade-btn");
    assert!(
        harness.query("#s2-drawer-popup").is_some(),
        "drawer remains open after Modal -> NonModal downgrade"
    );
    assert!(
        !oxidase::dom::is_scroll_locked(),
        "Modal -> NonModal downgrade must unlock scroll immediately"
    );
    assert!(
        !oxidase::dom::is_body_pointer_events_locked(),
        "Modal -> NonModal downgrade must clear body pointer-events lock immediately"
    );
    assert_eq!(harness.attr("#s2-ext-sibling", "aria-hidden"), None);
    assert_eq!(harness.attr("#s2-ext-sibling", "inert"), None);
    {
        let base = harness.base();
        let body_style = base
            .get_node(body_id)
            .unwrap()
            .attr("style".into())
            .unwrap_or_default();
        assert!(
            !body_style.contains("overflow: hidden"),
            "overflow: hidden must clear immediately on Modal -> NonModal downgrade, got: {body_style}"
        );
    }
}

#[component]
fn NativeScrollablePopupChromeDragApp() -> Element {
    let mut open = use_signal(|| true);
    rsx! {
        div { style: "width: 600px; height: 700px;",
            span { id: "scroll-chrome-open-state", "{open}" }
            DrawerRoot {
                id: "scroll-chrome-drawer",
                open: Some(open()),
                on_open_change: move |next: bool| open.set(next),
                swipe_direction: DrawerSwipeDirection::Down,
                DrawerPortal {
                    DrawerBackdrop { id: "scroll-chrome-backdrop", style: "position: fixed; inset: 0;" }
                    DrawerViewport {
                        id: "scroll-chrome-viewport",
                        style: "position: fixed; inset: 0;",
                        DrawerPopup {
                            id: "scroll-chrome-popup",
                            style: "position: fixed; left: 0; right: 0; bottom: 0; height: 200px; overflow-y: auto;",
                            // Bare div grab bar (not DrawerSwipeHandle) inside overflowing DrawerPopup.
                            div {
                                id: "scroll-chrome-bare-bar",
                                style: "width: 80px; height: 24px; margin: 0 auto;",
                            }
                            DrawerContent {
                                id: "scroll-chrome-content",
                                style: "width: 100%; height: 500px;",
                                "Tall overflowing content"
                            }
                        }
                    }
                }
            }
        }
    }
}

#[test]
fn test_native_drawer_scrollable_popup_overflow_auto_chrome_drag_does_not_abort() {
    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut harness = mount_native_scenario(NativeScrollablePopupChromeDragApp);

    let (gx, gy) = harness.center_of("#scroll-chrome-bare-bar");
    harness.dispatch(UiEvent::untimed(UiEventData::PointerDown(make_mouse_ptr(
        gx,
        gy,
        MouseEventButtons::Primary,
    ))));
    harness.pump();

    // Drag UP then back through origin then DOWN on a bare grab bar inside an overflowing
    // `overflow-y: auto` Drawer::Popup: Popup itself must NOT block mouse drags.
    harness.dispatch(UiEvent::untimed(UiEventData::PointerMove(make_mouse_ptr(
        gx + 10.0,
        gy - 60.0,
        MouseEventButtons::Primary,
    ))));
    harness.pump();
    assert_eq!(
        harness.attr("#scroll-chrome-popup", "data-swiping").as_deref(),
        Some(""),
        "bare grab bar UP drag inside overflow-y: auto DrawerPopup must start swiping"
    );

    harness.dispatch(UiEvent::untimed(UiEventData::PointerMove(make_mouse_ptr(
        gx + 10.0,
        gy,
        MouseEventButtons::Primary,
    ))));
    harness.pump();
    assert_eq!(
        harness.attr("#scroll-chrome-popup", "data-swiping").as_deref(),
        Some(""),
        "returning through origin must keep swiping active"
    );

    harness.dispatch(UiEvent::untimed(UiEventData::PointerMove(make_mouse_ptr(
        gx + 10.0,
        gy + 100.0,
        MouseEventButtons::Primary,
    ))));
    harness.pump();
    assert_eq!(
        harness.attr("#scroll-chrome-popup", "data-swiping").as_deref(),
        Some(""),
        "continuing DOWN (+100px) must remain swiping"
    );
    let style_down = harness
        .attr("#scroll-chrome-popup", "style")
        .unwrap_or_default();
    let move_y_down = parse_css_px_var(&style_down, "--drawer-swipe-movement-y")
        .expect("missing --drawer-swipe-movement-y");
    assert!(
        (move_y_down - 100.0).abs() < 1.0,
        "expected ~100px on DOWN drag, got {move_y_down}px"
    );
}
