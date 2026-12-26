#![allow(unused_imports, dead_code)]

use std::time::Duration;

use blitz_traits::events::{
    BlitzPointerEvent, BlitzPointerId, MouseEventButton, MouseEventButtons, PointerCoords,
    PointerDetails, UiEvent, UiEventData,
};
use dioxus::prelude::*;
use monoxus_dom_overlays::toast::*;

use crate::common::native_fixture::*;

const VARYING_HEIGHTS_SWIPE_CSS: &str = r#"
    html, body { width: 800px; height: 800px; margin: 0; padding: 0; }
    #monoxus-toast-viewport {
        position: fixed;
        right: 24px;
        bottom: 24px;
        width: 356px;
        margin: 0;
        padding: 0;
        outline: none;
        pointer-events: none;
    }
    #monoxus-toast-viewport [role="dialog"] {
        position: absolute;
        bottom: 0;
        width: 100%;
        box-sizing: border-box;
        pointer-events: auto;
        padding: 14px 40px 14px 16px;
        background: #ffffff;
        border: 1px solid #e2e8f0;
        --gap: 14px;
        --lift: -1;
        --scale: max(0.7, calc(1 - var(--toast-index, 0) * 0.05));
        --y: translateY(calc(var(--lift, -1) * var(--gap, 14px) * var(--toast-index, 0))) scale(var(--scale));
        transform: translateX(var(--toast-swipe-movement-x, 0px)) translateY(var(--toast-swipe-movement-y, 0px)) var(--y);
        transition: transform 350ms ease, opacity 300ms ease, height 350ms ease;
        z-index: calc(1000 - var(--toast-index, 0));
    }
    #monoxus-toast-viewport [role="dialog"][data-expanded] {
        --y: translateY(calc(var(--lift, -1) * (var(--toast-offset-y, 0px) + var(--gap, 14px) * var(--toast-index, 0))));
        transform: translateX(var(--toast-swipe-movement-x, 0px)) translateY(var(--toast-swipe-movement-y, 0px)) var(--y);
    }
    #monoxus-toast-viewport [role="dialog"][data-ending-style] {
        pointer-events: none !important;
        opacity: 0;
    }
"#;

#[component]
fn VaryingHeightsToastScenario() -> Element {
    rsx! {
        style { "{VARYING_HEIGHTS_SWIPE_CSS}" }
        ToastViewport {}
    }
}

fn pointer_event_at(
    x: f32,
    y: f32,
    button: MouseEventButton,
    buttons: MouseEventButtons,
) -> BlitzPointerEvent {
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
        button,
        buttons,
        mods: Default::default(),
        details: PointerDetails::default(),
        element: Default::default(),
        active_pointers: Default::default(),
    }
}

fn dispatch_drag_move(
    harness: &mut blitz_test_harness::Harness<dioxus_native_dom::DioxusDocument>,
    x: f32,
    y: f32,
) {
    harness.dispatch(UiEvent::untimed(UiEventData::PointerMove(
        pointer_event_at(x, y, MouseEventButton::Main, MouseEventButtons::Primary),
    )));
    harness.pump();
}

/// Dispatches a real `NativePointerData` `pointerdown` to `target_sel` while holding a shared
/// immutable borrow on `BaseDocument` so `set_pointer_capture`'s `try_borrow_mut` returns `Err`,
/// exercising `ToastRoot`'s `captured_pid.is_none()` document-observer fallback path while
/// preserving `get_computed_transform` (`try_borrow` succeeds).
fn dispatch_uncaptured_pointer_down(
    harness: &mut blitz_test_harness::Harness<dioxus_native_dom::DioxusDocument>,
    target_sel: &str,
    x: f32,
    y: f32,
) {
    use std::any::Any;
    use std::rc::Rc;

    use dioxus::core::{ElementId, Event};
    use dioxus::html::PlatformEventData;

    let dioxus_id = harness
        .attr(target_sel, "data-dioxus-id")
        .and_then(|v| v.parse::<usize>().ok())
        .map(ElementId::from_raw)
        .expect("target element must have a numeric data-dioxus-id");

    let native_evt = dioxus_native::NativePointerData::new(pointer_event_at(
        x,
        y,
        MouseEventButton::Main,
        MouseEventButtons::Primary,
    ));
    let event_data: Rc<dyn Any> = Rc::new(PlatformEventData::new(Box::new(native_evt)));
    let dx_event = Event::new(event_data, true);

    {
        let _shared_doc_borrow = harness.base();
        harness
            .doc
            .vdom
            .runtime()
            .handle_event("pointerdown", dx_event, dioxus_id);
    }
    harness.pump();
}

fn dispatch_pointer_cancel_at(
    harness: &mut blitz_test_harness::Harness<dioxus_native_dom::DioxusDocument>,
    x: f32,
    y: f32,
) {
    harness.dispatch(UiEvent::untimed(UiEventData::PointerCancel(
        pointer_event_at(x, y, MouseEventButton::Main, MouseEventButtons::None),
    )));
    harness.pump();
}

#[test]
fn test_native_toast_multi_opposite_direction_drag_preserves_expanded_and_frozen_transform() {
    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());

    let mut harness = mount_native_scenario(VaryingHeightsToastScenario);
    harness.set_viewport_size(800, 800);
    harness.pump();

    let (id_back, id_mid, id_front) = {
        let _guard = dioxus::core::RuntimeGuard::new(harness.doc.vdom.runtime());
        toast::dismiss(None);
        let mut store = TOAST_STORE.write();
        store.toasts.clear();
        store.toast_heights.clear();
        store.config = ToastConfig::default();
        store.set_hovered(false);
        store.set_focused(false);
        store.set_swiping(false);
        store.set_pointer_active(false);
        drop(store);

        let b = toast::message(
            "Back varying-height toast",
            Some(
                ToastOptions::new()
                    .with_description("Line 1\nLine 2\nLine 3 extra height content")
                    .with_duration(Duration::from_secs(60)),
            ),
        );
        let m = toast::info(
            "Middle varying-height toast",
            Some(
                ToastOptions::new()
                    .with_description("Medium height description")
                    .with_duration(Duration::from_secs(60)),
            ),
        );
        let f = toast::success(
            "Front varying-height toast",
            Some(ToastOptions::new().with_duration(Duration::from_secs(60))),
        );
        (b, m, f)
    };
    harness.pump();
    advance_frame_and_pump(&mut harness, 0.05);
    advance_frame_and_pump(&mut harness, 0.40);

    let mid_sel = format!("#monoxus-toast-{}", id_mid.0);
    let front_sel = format!("#monoxus-toast-{}", id_front.0);
    let _back_sel = format!("#monoxus-toast-{}", id_back.0);

    // Hover front toast so multi-toast stack expands and settles at expanded offsets.
    let front_rect = harness.layout_rect(&front_sel);
    harness.move_mouse_to(front_rect.x + 40.0, front_rect.y + 18.0);
    harness.pump();
    advance_frame_and_pump(&mut harness, 0.45);
    assert_eq!(
        harness
            .attr("#monoxus-toast-viewport", "data-expanded")
            .as_deref(),
        Some(""),
        "multi-toast stack must be expanded on hover"
    );

    // Drag the middle toast (which has a non-identity expanded translateY transform) in the
    // OPPOSITE (disallowed Left) direction well outside the viewport left edge.
    let mid_rect = harness.layout_rect(&mid_sel);
    let start_x = mid_rect.x + 60.0;
    let start_y = mid_rect.y + 18.0;

    harness.mouse_down_at(start_x, start_y);
    harness.pump();

    // Drag far left (x = 40.0 is strictly outside the bottom-right viewport at x >= 420.0).
    dispatch_drag_move(&mut harness, start_x - 160.0, start_y);
    dispatch_drag_move(&mut harness, 40.0, start_y);

    assert_eq!(
        harness.attr(&mid_sel, "data-swiping").as_deref(),
        Some(""),
        "opposite-direction drag must still enter data-swiping after 1px deadband"
    );
    assert_eq!(
        harness
            .attr("#monoxus-toast-viewport", "data-expanded")
            .as_deref(),
        Some(""),
        "opposite-direction drag leaving viewport must preserve data-expanded on viewport"
    );
    assert_eq!(
        harness.attr(&mid_sel, "data-expanded").as_deref(),
        Some(""),
        "opposite-direction drag leaving viewport must preserve data-expanded on toast"
    );

    let dragging_style = harness.attr(&mid_sel, "style").unwrap_or_default();
    assert!(
        dragging_style.contains("transform: translate("),
        "dragging toast with computed transform must freeze inline transform with translate(dx, dy) <frozen>, got: {dragging_style}"
    );
    assert!(
        dragging_style.contains("transition: none;"),
        "dragging toast must keep transition: none;, got: {dragging_style}"
    );
    {
        let _guard = dioxus::core::RuntimeGuard::new(harness.doc.vdom.runtime());
        let store = TOAST_STORE.read();
        assert!(
            store.expanded,
            "store.expanded must remain true during opposite-direction drag"
        );
        assert!(store.interaction_state.pointer_active);
        assert!(store.interaction_state.swiping);
    }

    // Release outside viewport -> snaps back (disallowed Left does not dismiss), clears frozen
    // inline transform, clears pointer_active/swiping, and flushes deferred hover leave.
    harness.mouse_up_at(40.0, start_y);
    harness.pump();
    advance_frame_and_pump(&mut harness, 0.05);

    assert_eq!(
        harness.attr(&mid_sel, "data-ending-style"),
        None,
        "opposite-direction drag must snap back, never dismiss"
    );
    assert_eq!(
        harness.attr(&mid_sel, "data-swiping"),
        None,
        "pointerup must clear data-swiping"
    );
    let released_style = harness.attr(&mid_sel, "style").unwrap_or_default();
    assert!(
        !released_style.contains("transform:"),
        "pointerup must clear frozen inline transform so CSS transitions resume, got: {released_style}"
    );
    {
        let _guard = dioxus::core::RuntimeGuard::new(harness.doc.vdom.runtime());
        let store = TOAST_STORE.read();
        assert!(!store.interaction_state.pointer_active);
        assert!(!store.interaction_state.swiping);
    }
}

#[test]
fn test_native_toast_pointer_active_protects_pre_deadband_without_data_swiping() {
    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());

    let mut harness = mount_native_scenario(VaryingHeightsToastScenario);
    harness.set_viewport_size(800, 800);
    harness.pump();

    let (_id_back, id_front) = {
        let _guard = dioxus::core::RuntimeGuard::new(harness.doc.vdom.runtime());
        toast::dismiss(None);
        let mut store = TOAST_STORE.write();
        store.toasts.clear();
        store.toast_heights.clear();
        store.config = ToastConfig::default();
        store.set_hovered(false);
        store.set_focused(false);
        store.set_swiping(false);
        store.set_pointer_active(false);
        drop(store);

        let b = toast::message(
            "Back toast",
            Some(ToastOptions::new().with_duration(Duration::from_secs(60))),
        );
        let f = toast::info(
            "Front toast",
            Some(ToastOptions::new().with_duration(Duration::from_secs(60))),
        );
        (b, f)
    };
    harness.pump();
    advance_frame_and_pump(&mut harness, 0.05);
    advance_frame_and_pump(&mut harness, 0.40);

    let front_sel = format!("#monoxus-toast-{}", id_front.0);
    let rect = harness.layout_rect(&front_sel);

    // Press down WITHOUT moving past the 1px deadband.
    harness.mouse_down_at(rect.x + 30.0, rect.y + 18.0);
    harness.pump();

    assert_eq!(
        harness.attr(&front_sel, "data-swiping"),
        None,
        "pointerdown before 1px deadband must NOT publish data-swiping"
    );
    {
        let _guard = dioxus::core::RuntimeGuard::new(harness.doc.vdom.runtime());
        let store = TOAST_STORE.read();
        assert!(
            store.interaction_state.pointer_active,
            "pointerdown must latch pointer_active=true immediately"
        );
        assert!(
            store.interaction_state.hovered && store.expanded,
            "pointerdown must latch hovered=true and expanded=true"
        );
        assert!(
            !store.interaction_state.swiping,
            "swiping must remain false before 1px deadband"
        );
    }

    // Simulate viewport mouseleave while pressed pre-deadband -> must defer instead of collapsing.
    {
        let _guard = dioxus::core::RuntimeGuard::new(harness.doc.vdom.runtime());
        TOAST_STORE.write().handle_viewport_mouse_leave();
    }
    harness.pump();
    {
        let _guard = dioxus::core::RuntimeGuard::new(harness.doc.vdom.runtime());
        let store = TOAST_STORE.read();
        assert!(
            store.expanded && store.interaction_state.hovered,
            "pointer_active must defer viewport mouseleave before deadband"
        );
    }

    // Releasing pointer clears pointer_active and flushes the deferred hover leave.
    harness.mouse_up_at(rect.x + 30.0, rect.y + 18.0);
    harness.pump();
    {
        let _guard = dioxus::core::RuntimeGuard::new(harness.doc.vdom.runtime());
        let store = TOAST_STORE.read();
        assert!(!store.interaction_state.pointer_active);
        assert!(!store.interaction_state.swiping);
        assert!(
            !store.expanded && !store.interaction_state.hovered,
            "releasing pointer_active must flush deferred mouseleave and collapse stack"
        );
    }
}

#[test]
fn test_native_toast_pointer_active_cleanup_on_cancel_and_unmount() {
    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());

    let mut harness = mount_native_scenario(VaryingHeightsToastScenario);
    harness.set_viewport_size(800, 800);
    harness.pump();

    let (_id_keep, id_target) = {
        let _guard = dioxus::core::RuntimeGuard::new(harness.doc.vdom.runtime());
        toast::dismiss(None);
        let mut store = TOAST_STORE.write();
        store.toasts.clear();
        store.toast_heights.clear();
        store.config = ToastConfig::default();
        store.set_hovered(false);
        store.set_focused(false);
        store.set_swiping(false);
        store.set_pointer_active(false);
        drop(store);

        let keep = toast::message(
            "Remaining toast",
            Some(ToastOptions::new().with_duration(Duration::from_secs(60))),
        );
        let target = toast::info(
            "Cancel & unmount target toast",
            Some(ToastOptions::new().with_duration(Duration::from_secs(60))),
        );
        (keep, target)
    };
    harness.pump();
    advance_frame_and_pump(&mut harness, 0.05);
    advance_frame_and_pump(&mut harness, 0.40);

    let target_sel = format!("#monoxus-toast-{}", id_target.0);
    let target_nid = harness.node(&target_sel);
    let rect = harness.layout_rect(&target_sel);

    // Part 1: Cleanup on lostpointercapture / cancel while pointer_active before deadband.
    harness.mouse_down_at(rect.x + 24.0, rect.y + 18.0);
    harness.pump();
    {
        let _guard = dioxus::core::RuntimeGuard::new(harness.doc.vdom.runtime());
        assert!(TOAST_STORE.read().interaction_state.pointer_active);
    }
    assert!(
        harness
            .base_mut()
            .release_pointer_capture(BlitzPointerId::MOUSE, Some(target_nid)),
        "release_pointer_capture must succeed on captured toast"
    );
    dispatch_drag_move(&mut harness, rect.x + 24.0, rect.y + 18.0);
    {
        let _guard = dioxus::core::RuntimeGuard::new(harness.doc.vdom.runtime());
        let store = TOAST_STORE.read();
        assert!(
            !store.interaction_state.pointer_active && !store.interaction_state.swiping,
            "lostpointercapture must clear pointer_active and swiping"
        );
    }
    let after_cancel_style = harness.attr(&target_sel, "style").unwrap_or_default();
    assert!(
        !after_cancel_style.contains("transform:"),
        "lostpointercapture must clear frozen inline transform, got: {after_cancel_style}"
    );
    harness.mouse_up_at(rect.x + 24.0, rect.y + 18.0);
    harness.pump();

    // Part 2: Cleanup on unmount (`use_drop`) while another active toast remains in queue.
    let rect2 = harness.layout_rect(&target_sel);
    harness.mouse_down_at(rect2.x + 24.0, rect2.y + 18.0);
    harness.pump();
    {
        let _guard = dioxus::core::RuntimeGuard::new(harness.doc.vdom.runtime());
        assert!(TOAST_STORE.read().interaction_state.pointer_active);
        // Remove ONLY id_target while _id_keep stays active so queue is non-empty!
        TOAST_STORE.write().remove_toast(id_target);
    }
    harness.pump();

    assert!(
        harness.query(&target_sel).is_none(),
        "removed target toast must unmount"
    );
    {
        let _guard = dioxus::core::RuntimeGuard::new(harness.doc.vdom.runtime());
        let store = TOAST_STORE.read();
        assert!(
            store.has_active_toasts(),
            "remaining toast must still be active so unmount cleanup is proven via use_drop"
        );
        assert!(
            !store.interaction_state.pointer_active && !store.interaction_state.swiping,
            "unmounting pressed toast must clear pointer_active and swiping via use_drop"
        );
    }
}

#[test]
fn test_native_toast_uncaptured_fallback_document_pointerup_clears_gesture_state() {
    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());

    let mut harness = mount_native_scenario(VaryingHeightsToastScenario);
    harness.set_viewport_size(800, 800);
    harness.pump();

    let (_id_back, id_mid, id_front) = {
        let _guard = dioxus::core::RuntimeGuard::new(harness.doc.vdom.runtime());
        toast::dismiss(None);
        let mut store = TOAST_STORE.write();
        store.toasts.clear();
        store.toast_heights.clear();
        store.config = ToastConfig::default();
        store.set_hovered(false);
        store.set_focused(false);
        store.set_swiping(false);
        store.set_pointer_active(false);
        drop(store);

        let b = toast::message(
            "Back toast",
            Some(ToastOptions::new().with_duration(Duration::from_secs(60))),
        );
        let m = toast::info(
            "Uncaptured pointerup fallback toast",
            Some(ToastOptions::new().with_duration(Duration::from_secs(60))),
        );
        let f = toast::success(
            "Front toast",
            Some(ToastOptions::new().with_duration(Duration::from_secs(60))),
        );
        (b, m, f)
    };
    harness.pump();
    advance_frame_and_pump(&mut harness, 0.05);
    advance_frame_and_pump(&mut harness, 0.40);

    let mid_sel = format!("#monoxus-toast-{}", id_mid.0);
    let front_sel = format!("#monoxus-toast-{}", id_front.0);
    let mid_nid = harness.node(&mid_sel);

    // Expand stack so middle toast has a non-identity computed transform.
    let front_rect = harness.layout_rect(&front_sel);
    harness.move_mouse_to(front_rect.x + 40.0, front_rect.y + 18.0);
    harness.pump();
    advance_frame_and_pump(&mut harness, 0.45);

    let mid_rect = harness.layout_rect(&mid_sel);
    let start_x = mid_rect.x + 60.0;
    let start_y = mid_rect.y + 18.0;

    // Part 1: Opposite-direction uncaptured drag released outside toast bounds snaps back via
    // the document pointerup observer.
    dispatch_uncaptured_pointer_down(&mut harness, &mid_sel, start_x, start_y);
    assert!(
        !harness
            .base()
            .has_pointer_capture(mid_nid, BlitzPointerId::MOUSE),
        "uncaptured pointerdown must leave pointer capture unset to exercise fallback observers"
    );

    dispatch_drag_move(&mut harness, start_x - 160.0, start_y);
    dispatch_drag_move(&mut harness, 40.0, 20.0);

    assert_eq!(
        harness.attr(&mid_sel, "data-swiping").as_deref(),
        Some(""),
        "uncaptured document pointer stream must enter data-swiping"
    );
    let dragging_style = harness.attr(&mid_sel, "style").unwrap_or_default();
    assert!(
        dragging_style.contains("transform: translate("),
        "uncaptured drag must freeze inline transform, got: {dragging_style}"
    );

    // Release well outside the toast bounds so only the document pointerup observer receives it.
    harness.mouse_up_at(40.0, 20.0);
    harness.pump();
    advance_frame_and_pump(&mut harness, 0.05);

    assert_eq!(
        harness.attr(&mid_sel, "data-ending-style"),
        None,
        "opposite-direction uncaptured drag must snap back, never dismiss"
    );
    assert_eq!(
        harness.attr(&mid_sel, "data-swiping"),
        None,
        "document pointerup observer must clear data-swiping"
    );
    let released_style = harness.attr(&mid_sel, "style").unwrap_or_default();
    assert!(
        !released_style.contains("transform:"),
        "document pointerup observer must clear frozen inline transform, got: {released_style}"
    );
    {
        let _guard = dioxus::core::RuntimeGuard::new(harness.doc.vdom.runtime());
        let store = TOAST_STORE.read();
        assert!(!store.interaction_state.pointer_active);
        assert!(!store.interaction_state.swiping);
    }

    // Part 2: Allowed-direction uncaptured drag released outside toast bounds dismisses via
    // the document pointerup observer.
    let mid_rect2 = harness.layout_rect(&mid_sel);
    let start_x2 = mid_rect2.x + 20.0;
    let start_y2 = mid_rect2.y + 18.0;

    dispatch_uncaptured_pointer_down(&mut harness, &mid_sel, start_x2, start_y2);
    assert!(
        !harness
            .base()
            .has_pointer_capture(mid_nid, BlitzPointerId::MOUSE),
        "second uncaptured pointerdown must also use fallback observers"
    );
    let out_x = (start_x2 + 95.0).min(795.0);
    dispatch_drag_move(&mut harness, out_x, start_y2);
    dispatch_drag_move(&mut harness, out_x, 20.0);
    assert_eq!(
        harness.attr(&mid_sel, "data-swiping").as_deref(),
        Some("")
    );

    harness.mouse_up_at(out_x, 20.0);
    harness.pump();

    assert_eq!(
        harness.attr(&mid_sel, "data-ending-style").as_deref(),
        Some(""),
        "out-of-bounds document pointerup observer must finalize swipe-out dismissal"
    );
    assert_eq!(
        harness.attr(&mid_sel, "data-swipe-direction").as_deref(),
        Some("right")
    );
    {
        let _guard = dioxus::core::RuntimeGuard::new(harness.doc.vdom.runtime());
        let store = TOAST_STORE.read();
        assert!(!store.interaction_state.pointer_active);
        assert!(!store.interaction_state.swiping);
    }
}

#[test]
fn test_native_toast_uncaptured_fallback_document_pointercancel_snaps_back_without_dismissing() {
    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());

    let mut harness = mount_native_scenario(VaryingHeightsToastScenario);
    harness.set_viewport_size(800, 800);
    harness.pump();

    let (_id_back, id_mid, id_front) = {
        let _guard = dioxus::core::RuntimeGuard::new(harness.doc.vdom.runtime());
        toast::dismiss(None);
        let mut store = TOAST_STORE.write();
        store.toasts.clear();
        store.toast_heights.clear();
        store.config = ToastConfig::default();
        store.set_hovered(false);
        store.set_focused(false);
        store.set_swiping(false);
        store.set_pointer_active(false);
        drop(store);

        let b = toast::message(
            "Back toast",
            Some(ToastOptions::new().with_duration(Duration::from_secs(60))),
        );
        let m = toast::info(
            "Uncaptured pointercancel fallback toast",
            Some(ToastOptions::new().with_duration(Duration::from_secs(60))),
        );
        let f = toast::success(
            "Front toast",
            Some(ToastOptions::new().with_duration(Duration::from_secs(60))),
        );
        (b, m, f)
    };
    harness.pump();
    advance_frame_and_pump(&mut harness, 0.05);
    advance_frame_and_pump(&mut harness, 0.40);

    let mid_sel = format!("#monoxus-toast-{}", id_mid.0);
    let front_sel = format!("#monoxus-toast-{}", id_front.0);
    let mid_nid = harness.node(&mid_sel);

    let front_rect = harness.layout_rect(&front_sel);
    harness.move_mouse_to(front_rect.x + 40.0, front_rect.y + 18.0);
    harness.pump();
    advance_frame_and_pump(&mut harness, 0.45);

    let mid_rect = harness.layout_rect(&mid_sel);
    let start_x = mid_rect.x + 20.0;
    let start_y = mid_rect.y + 18.0;

    dispatch_uncaptured_pointer_down(&mut harness, &mid_sel, start_x, start_y);
    assert!(
        !harness
            .base()
            .has_pointer_capture(mid_nid, BlitzPointerId::MOUSE),
        "uncaptured pointerdown must leave pointer capture unset"
    );

    // Drag right past the 40px dismiss threshold, then move outside toast bounds.
    let out_x = (start_x + 95.0).min(795.0);
    dispatch_drag_move(&mut harness, out_x, start_y);
    dispatch_drag_move(&mut harness, out_x, 20.0);
    assert_eq!(
        harness.attr(&mid_sel, "data-swiping").as_deref(),
        Some("")
    );
    let dragging_style = harness.attr(&mid_sel, "style").unwrap_or_default();
    assert!(
        dragging_style.contains("transform: translate("),
        "uncaptured drag must freeze inline transform, got: {dragging_style}"
    );

    // Dispatch pointercancel outside the toast bounds so only the document pointercancel
    // observer receives it; must snap back even past the dismiss threshold.
    dispatch_pointer_cancel_at(&mut harness, 40.0, 20.0);
    advance_frame_and_pump(&mut harness, 0.05);

    assert_eq!(
        harness.attr(&mid_sel, "data-ending-style"),
        None,
        "document pointercancel observer must snap back without dismissing even past threshold"
    );
    assert_eq!(
        harness.attr(&mid_sel, "data-swiping"),
        None,
        "document pointercancel observer must clear data-swiping"
    );
    let canceled_style = harness.attr(&mid_sel, "style").unwrap_or_default();
    assert!(
        !canceled_style.contains("transform:"),
        "document pointercancel observer must clear frozen inline transform, got: {canceled_style}"
    );
    {
        let _guard = dioxus::core::RuntimeGuard::new(harness.doc.vdom.runtime());
        let store = TOAST_STORE.read();
        assert!(!store.interaction_state.pointer_active);
        assert!(!store.interaction_state.swiping);
    }
}
