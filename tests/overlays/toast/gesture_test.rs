#![allow(unused_imports, dead_code)]

use std::time::Duration;

use crate::common;
use crate::common::native_fixture::*;
use crate::playground_fixtures::playground_toast;
use dioxus::prelude::*;
use keyboard_types::{Code, Key, Modifiers, NamedKey};
use monoxus_dom_overlays::toast::*;

use super::fixtures::*;

#[test]
fn test_native_toast_swipe_dismiss_gesture() {
    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());

    let mut harness = mount_native_scenario(playground_toast::ToastPage);
    harness.set_viewport_size(800, 1400);
    harness.pump();

    // a. Clean any residual toast store state within Dioxus runtime
    {
        let _guard = dioxus::core::RuntimeGuard::new(harness.doc.vdom.runtime());
        toast::dismiss(None);
        TOAST_STORE.write().toasts.clear();
    }
    harness.pump();

    // Viewport landmark assertion
    assert!(
        harness.query("#monoxus-toast-viewport").is_some(),
        "Toast viewport should be present"
    );
    let vp_rect = harness.layout_rect("#monoxus-toast-viewport");
    assert!(
        vp_rect.width > 0.0,
        "Toast viewport should have non-empty width (356px)"
    );
    assert_eq!(
        harness.attr("#monoxus-toast-viewport", "role").as_deref(),
        Some("region"),
        "Toast viewport should have role='region'"
    );

    // Initial state: no toasts active
    let toast_card_sel = "#monoxus-toast-viewport [role=\"dialog\"]";
    assert!(
        harness.query(toast_card_sel).is_none(),
        "No toasts should be mounted initially"
    );

    // b. Click #dispatch-info to dispatch a toast with standard duration (so it does not auto-close early)
    click_and_pump(&mut harness, "#dispatch-info");
    advance_frame_and_pump(&mut harness, 0.02);

    // c. Assert toast mounts active (no data-ending-style) and non-empty rect
    assert!(
        harness.query(toast_card_sel).is_some(),
        "Toast item should mount after #dispatch-info click"
    );
    assert_rect_non_empty(&harness, toast_card_sel);
    assert_eq!(
        harness.attr(toast_card_sel, "data-ending-style").as_deref(),
        None,
        "Active toast should not have data-ending-style"
    );
    assert_eq!(
        harness.attr(toast_card_sel, "data-sonner-toast"),
        None,
        "Base UI toast must not emit data-sonner-toast"
    );

    // d. Query toast layout rect
    let rect = harness.layout_rect(toast_card_sel);
    assert!(
        rect.width > 0.0 && rect.height > 0.0,
        "Toast should have non-empty rect"
    );

    // e. Synthesize real pointer drag exceeding 40px swipe threshold:
    harness.mouse_down_at(rect.x + 20.0, rect.y + 20.0);
    harness.move_mouse_to(rect.x + 100.0, rect.y + 20.0);
    harness.pump();

    // Assert transient presence-only data-swiping="" and live data-swipe-direction="right":
    assert_eq!(
        harness.attr(toast_card_sel, "data-swiping").as_deref(),
        Some(""),
        "Toast should reflect presence-only data-swiping while actively dragging"
    );
    assert_eq!(
        harness
            .attr(toast_card_sel, "data-swipe-direction")
            .as_deref(),
        Some("right"),
        "Toast should publish live data-swipe-direction='right' while dragging"
    );

    harness.mouse_up_at(rect.x + 100.0, rect.y + 20.0);
    harness.pump();

    // Assert swipe-out exit attributes:
    assert_eq!(
        harness.attr(toast_card_sel, "data-ending-style").as_deref(),
        Some(""),
        "Toast should reflect data-ending-style after release exceeding threshold"
    );
    assert_eq!(
        harness
            .attr(toast_card_sel, "data-swipe-direction")
            .as_deref(),
        Some("right"),
        "Toast should reflect data-swipe-direction='right'"
    );

    // Advance animation clock past swipe-out exit animation (200ms)
    advance_frame_and_pump(&mut harness, 0.25);

    // Assert toast is unmounted from #monoxus-toast-viewport
    assert!(
        harness.query(toast_card_sel).is_none(),
        "Toast should be unmounted from #monoxus-toast-viewport after swipe dismissal"
    );
}

/// Test 3: Toast timer auto-close lifecycle
///
/// Verifies that short-duration toasts auto-close after their duration expires
/// and are evicted from the DOM without any pointer interaction.

#[test]
fn test_native_toast_pointer_capture_out_of_bounds_release_button_guard_and_lost_capture() {
    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    use blitz_traits::events::{BlitzPointerEvent, BlitzPointerId, MouseEventButton, MouseEventButtons, PointerCoords, PointerDetails, UiEvent};
    use monoxus_dom_overlays::toast::ToastActionData;
    let mouse_pid = BlitzPointerId::MOUSE;

    let drag_move_to =
        |harness: &mut blitz_test_harness::Harness<dioxus_native_dom::DioxusDocument>,
         x: f32,
         y: f32| {
            harness.dispatch(UiEvent::untimed(blitz_traits::events::UiEventData::PointerMove(BlitzPointerEvent {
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
                buttons: MouseEventButtons::Primary,
                mods: Default::default(),
                details: PointerDetails::default(),
                element: Default::default(),
                active_pointers: Default::default(),
            })));
            harness.pump();
        };

    let mut harness = mount_native_scenario(playground_toast::ToastPage);
    harness.set_viewport_size(800, 1400);
    harness.pump();

    {
        let _guard = dioxus::core::RuntimeGuard::new(harness.doc.vdom.runtime());
        toast::dismiss(None);
        TOAST_STORE.write().toasts.clear();
        toast::message(
            "Pointer Capture Toast",
            Some(ToastOptions {
                action: Some(ToastActionData::new("Undo", "Undo action")),
                duration: Some(Duration::from_secs(60)),
                ..Default::default()
            }),
        );
    }
    harness.pump();
    advance_frame_and_pump(&mut harness, 0.02);

    let toast_sel = "#monoxus-toast-viewport [role=\"dialog\"]";
    assert!(harness.query(toast_sel).is_some(), "Toast must mount");
    let toast_nid = harness.node(toast_sel);

    // -------------------------------------------------------------------------
    // Part A: Interactive <button> child guard (ToastAction button)
    // -------------------------------------------------------------------------
    let action_sel = "#monoxus-toast-viewport [role=\"dialog\"] button[aria-label=\"Undo action\"]";
    assert!(
        harness.query(action_sel).is_some(),
        "ToastAction button must be mounted"
    );
    let action_rect = harness.layout_rect(action_sel);
    harness.mouse_down_at(
        action_rect.x + action_rect.width * 0.5,
        action_rect.y + action_rect.height * 0.5,
    );
    drag_move_to(&mut harness, action_rect.x + 120.0, action_rect.y + 10.0);

    assert_eq!(
        harness.attr(toast_sel, "data-swiping"),
        None,
        "Pointer down on descendant <button> must NOT start toast swipe"
    );
    assert!(
        !harness.base().has_pointer_capture(toast_nid, mouse_pid),
        "Toast root must NOT acquire pointer capture when pressing a descendant <button>"
    );
    // Release outside the button so click does not dismiss toast
    harness.mouse_up_at(10.0, 10.0);
    harness.pump();
    assert_eq!(
        harness.attr(toast_sel, "data-ending-style").as_deref(),
        None
    );

    // -------------------------------------------------------------------------
    // Part B: Mid-drag lostpointercapture cancels swipe and snaps back cleanly
    // -------------------------------------------------------------------------
    let rect = harness.layout_rect(toast_sel);
    let start_x = rect.x + 20.0;
    let start_y = rect.y + 16.0;

    harness.mouse_down_at(start_x, start_y);
    harness.pump();
    assert!(
        harness.base().has_pointer_capture(toast_nid, mouse_pid),
        "Toast root must acquire native W3C pointer capture on pointerdown"
    );

    drag_move_to(&mut harness, start_x + 30.0, start_y);
    assert_eq!(
        harness.attr(toast_sel, "data-swiping").as_deref(),
        Some(""),
        "Toast must enter swiping state during captured drag"
    );

    // Force external release of pointer capture mid-drag -> next pointer event fires lostpointercapture
    assert!(
        harness
            .base_mut()
            .release_pointer_capture(mouse_pid, Some(toast_nid)),
        "release_pointer_capture on active capture target must succeed"
    );
    drag_move_to(&mut harness, 5.0, 5.0);

    assert_eq!(
        harness.attr(toast_sel, "data-swiping"),
        None,
        "lostpointercapture must cancel active swipe and clear data-swiping"
    );
    assert_eq!(
        harness.attr(toast_sel, "data-ending-style").as_deref(),
        None,
        "lostpointercapture must snap back instead of dismissing"
    );
    {
        let _guard = dioxus::core::RuntimeGuard::new(harness.doc.vdom.runtime());
        assert!(
            !TOAST_STORE.read().interaction_state.swiping,
            "TOAST_STORE.interaction_state.swiping must reset to false on lostpointercapture"
        );
    }
    harness.mouse_up_at(5.0, 5.0);
    harness.pump();
    advance_frame_and_pump(&mut harness, 0.5);

    // -------------------------------------------------------------------------
    // Part C: Out-of-bounds drag + release outside toast bounds dismisses via pointer capture
    // -------------------------------------------------------------------------
    let rect = harness.layout_rect(toast_sel);
    let down_x = rect.x + 20.0;
    let down_y = rect.y + 16.0;
    // Release coordinates well outside the toast's vertical bounds (top of page y=20.0) and >80px right
    let out_x = (down_x + 95.0).min(795.0);
    let out_y = 20.0;
    assert!(
        out_y < rect.y - 20.0,
        "Release y={out_y} must be strictly outside toast rect y={}",
        rect.y
    );

    harness.mouse_down_at(down_x, down_y);
    harness.pump();
    // Move horizontally first to lock X swipe axis, then move completely outside vertical bounds
    drag_move_to(&mut harness, out_x, down_y);
    drag_move_to(&mut harness, out_x, out_y);
    assert_eq!(
        harness.attr(toast_sel, "data-swiping").as_deref(),
        Some("")
    );

    harness.mouse_up_at(out_x, out_y);
    harness.pump();

    assert_eq!(
        harness.attr(toast_sel, "data-ending-style").as_deref(),
        Some(""),
        "Out-of-bounds pointerup under pointer capture must finalize swipe-out dismissal"
    );
    assert_eq!(
        harness.attr(toast_sel, "data-swipe-direction").as_deref(),
        Some("right")
    );
    assert!(
        !harness.base().has_pointer_capture(toast_nid, mouse_pid),
        "Pointer capture must be released after pointerup"
    );

    advance_frame_and_pump(&mut harness, 0.25);
    assert!(
        harness.query(toast_sel).is_none(),
        "Toast must unmount after out-of-bounds captured swipe dismissal"
    );
}


#[test]
fn test_native_toast_loading_and_non_dismissible_swipe_immunity() {
    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());

    let mut harness = mount_native_scenario(playground_toast::ToastPage);
    harness.set_viewport_size(800, 1400);
    harness.pump();

    // 1. ToastType::Loading must ignore pointer swipe and omit close button
    let loading_id = {
        let _guard = dioxus::core::RuntimeGuard::new(harness.doc.vdom.runtime());
        toast::dismiss(None);
        let mut store = TOAST_STORE.write();
        store.toasts.clear();
        store.toast_heights.clear();
        drop(store);
        toast::loading("Syncing snapshot...", None)
    };
    harness.pump();
    advance_frame_and_pump(&mut harness, 0.02);

    let loading_sel = format!("#monoxus-toast-{}", loading_id.0);
    assert_eq!(
        harness.attr(&loading_sel, "data-type").as_deref(),
        Some("loading")
    );
    assert!(
        harness
            .query(&format!("{loading_sel} [data-close-button]"))
            .is_none(),
        "Loading toast must not render default close button"
    );

    let rect = harness.layout_rect(&loading_sel);
    harness.mouse_down_at(rect.x + 20.0, rect.y + 18.0);
    harness.move_mouse_to(rect.x + 120.0, rect.y + 18.0);
    harness.pump();
    assert_eq!(
        harness.attr(&loading_sel, "data-swiping"),
        None,
        "Loading toast must be immune to pointer swipe"
    );
    harness.mouse_up_at(rect.x + 120.0, rect.y + 18.0);
    harness.pump();
    advance_frame_and_pump(&mut harness, 0.3);
    assert!(
        harness.query(&loading_sel).is_some(),
        "Loading toast must remain mounted after attempted swipe"
    );
    assert_eq!(
        harness.attr(&loading_sel, "data-ending-style").as_deref(),
        None
    );

    // 2. dismissible: Some(false) must also ignore pointer swipe and omit close button
    let locked_id = {
        let _guard = dioxus::core::RuntimeGuard::new(harness.doc.vdom.runtime());
        TOAST_STORE.write().toasts.clear();
        toast::warning(
            "Mandatory security notice",
            Some(ToastOptions {
                dismissible: Some(false),
                duration: Some(Duration::from_secs(60)),
                ..Default::default()
            }),
        )
    };
    harness.pump();
    advance_frame_and_pump(&mut harness, 0.02);

    let locked_sel = format!("#monoxus-toast-{}", locked_id.0);
    assert!(
        harness
            .query(&format!("{locked_sel} [data-close-button]"))
            .is_none(),
        "dismissible: Some(false) toast must not render close button"
    );

    let locked_rect = harness.layout_rect(&locked_sel);
    harness.mouse_down_at(locked_rect.x + 20.0, locked_rect.y + 18.0);
    harness.move_mouse_to(locked_rect.x + 120.0, locked_rect.y + 18.0);
    harness.pump();
    assert_eq!(
        harness.attr(&locked_sel, "data-swiping"),
        None,
        "dismissible: false toast must be immune to pointer swipe"
    );
    harness.mouse_up_at(locked_rect.x + 120.0, locked_rect.y + 18.0);
    harness.pump();
    advance_frame_and_pump(&mut harness, 0.3);
    assert_eq!(
        harness.attr(&locked_sel, "data-ending-style").as_deref(),
        None
    );
}

/// Test 11: Global `F6` landmark hotkey focus, `Escape` targeted & frontmost dismissal,
/// and focus restoration to `#monoxus-toast-viewport`.

#[test]
fn test_native_toast_pointer_snapback_loading_click_and_clear_all_focus_hover_reset() {
    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());

    let mut harness = mount_native_scenario(playground_toast::ToastPage);
    harness.set_viewport_size(800, 1400);
    harness.pump();

    // 1. Short drag / snapback on dismissible <li tabindex="0"> must blur card and keep focused=false
    let dismissible_id = {
        let _guard = dioxus::core::RuntimeGuard::new(harness.doc.vdom.runtime());
        toast::dismiss(None);
        let mut store = TOAST_STORE.write();
        store.toasts.clear();
        store.toast_heights.clear();
        store.config = monoxus_dom_overlays::toast::ToastConfig::default();
        drop(store);
        toast::info(
            "Snapback focus hygiene card",
            Some(ToastOptions {
                duration: Some(Duration::from_secs(60)),
                ..Default::default()
            }),
        )
    };
    harness.pump();
    advance_frame_and_pump(&mut harness, 0.02);
    advance_frame_and_pump(&mut harness, 0.40);

    let d_sel = format!("#monoxus-toast-{}", dismissible_id.0);
    let d_nid = harness.node(&d_sel);
    let d_rect = harness.layout_rect(&d_sel);
    harness.mouse_down_at(d_rect.x + 24.0, d_rect.y + 18.0);
    harness.move_mouse_to(d_rect.x + 34.0, d_rect.y + 18.0);
    harness.mouse_up_at(d_rect.x + 34.0, d_rect.y + 18.0);
    harness.pump();
    advance_frame_and_pump(&mut harness, 0.05);
    // Move pointer away so only focus could hold expanded state if leaked
    harness.move_mouse_to(20.0, 20.0);
    harness.pump();
    advance_frame_and_pump(&mut harness, 0.05);

    assert_ne!(
        harness.base().active_focus_node_id(),
        Some(d_nid),
        "Pointer snapback on dismissible <li> must blur active focus off the card"
    );
    {
        let _guard = dioxus::core::RuntimeGuard::new(harness.doc.vdom.runtime());
        let store = TOAST_STORE.read();
        assert!(
            !store.interaction_state.focused && !store.expanded,
            "Pointer snapback must not leave interaction_state.focused or expanded stuck true"
        );
    }

    // 2. Clicking Loading <li tabindex="0"> must also blur card and never trap focus
    let loading_id = {
        let _guard = dioxus::core::RuntimeGuard::new(harness.doc.vdom.runtime());
        toast::loading("Persistent loading upload...", None)
    };
    harness.pump();
    advance_frame_and_pump(&mut harness, 0.02);
    advance_frame_and_pump(&mut harness, 0.40);

    let l_sel = format!("#monoxus-toast-{}", loading_id.0);
    let l_nid = harness.node(&l_sel);
    let l_rect = harness.layout_rect(&l_sel);
    click_at_and_pump(&mut harness, l_rect.x + 24.0, l_rect.y + 18.0);
    harness.move_mouse_to(20.0, 20.0);
    harness.pump();
    advance_frame_and_pump(&mut harness, 0.05);

    assert_ne!(
        harness.base().active_focus_node_id(),
        Some(l_nid),
        "Clicking Loading <li> must blur card rather than leaving focus trapped"
    );
    {
        let _guard = dioxus::core::RuntimeGuard::new(harness.doc.vdom.runtime());
        let store = TOAST_STORE.read();
        assert!(
            !store.interaction_state.focused && !store.expanded,
            "Clicking Loading <li> must not leave focused or expanded true"
        );
    }

    // 3. Hover stack so hovered=true & expanded=true, then click #clear-all -> resets immediately
    harness.move_mouse_to(l_rect.x + 24.0, l_rect.y + 18.0);
    harness.pump();
    advance_frame_and_pump(&mut harness, 0.05);
    {
        let _guard = dioxus::core::RuntimeGuard::new(harness.doc.vdom.runtime());
        assert!(TOAST_STORE.read().interaction_state.hovered);
        assert!(TOAST_STORE.read().expanded);
    }

    click_and_pump(&mut harness, "#clear-all");
    {
        let _guard = dioxus::core::RuntimeGuard::new(harness.doc.vdom.runtime());
        let store = TOAST_STORE.read();
        assert!(!store.has_active_toasts());
        assert!(
            !store.interaction_state.hovered && !store.interaction_state.focused && !store.expanded,
            "#clear-all emptying active queue must clear hovered, focused, and expanded state"
        );
    }
    advance_frame_and_pump(&mut harness, 0.25);

    // 4. Focus #dispatch-info, press F6, then press Escape on single active toast -> restores #dispatch-info
    let single_id = {
        let _guard = dioxus::core::RuntimeGuard::new(harness.doc.vdom.runtime());
        toast::success(
            "Single toast for F6 -> Escape focus restore",
            Some(ToastOptions {
                duration: Some(Duration::from_secs(60)),
                ..Default::default()
            }),
        )
    };
    harness.pump();
    advance_frame_and_pump(&mut harness, 0.05);
    advance_frame_and_pump(&mut harness, 0.40);

    focus_node(&mut harness, "#dispatch-info");
    assert_native_focus_id(&harness, "#dispatch-info");

    send_key_and_pump(&mut harness, Key::Named(NamedKey::F6), Code::F6);
    assert_native_focus_id(&harness, "#monoxus-toast-viewport");
    {
        let _guard = dioxus::core::RuntimeGuard::new(harness.doc.vdom.runtime());
        assert_eq!(
            TOAST_STORE.read().last_focused_element_id.as_deref(),
            Some("dispatch-info")
        );
    }

    send_key_and_pump(&mut harness, Key::Named(NamedKey::Escape), Code::Escape);
    assert_eq!(
        harness
            .attr(&format!("#monoxus-toast-{}", single_id.0), "data-ending-style")
            .as_deref(),
        Some("")
    );
    assert_native_focus_id(&harness, "#dispatch-info");
    {
        let _guard = dioxus::core::RuntimeGuard::new(harness.doc.vdom.runtime());
        let store = TOAST_STORE.read();
        assert!(!store.interaction_state.focused && !store.expanded);
    }
}
