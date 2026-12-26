#![allow(unused_imports, dead_code)]

use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use crate::common;
use crate::common::native_fixture::*;
use crate::playground_fixtures::playground_toast;
use dioxus::prelude::*;
use keyboard_types::{Code, Key, Modifiers, NamedKey};
use monoxus_dom_overlays::toast::*;

use super::fixtures::*;

#[cfg(feature = "native")]
#[test]
fn pointer_close_and_action_keep_viewport_unfocused_collapse_on_mouseleave_and_expire_test() {
    use crate::common::native_fixture::{NATIVE_TEST_LOCK, advance_frame_and_pump as advance_frame, mount_native_scenario};
    use std::rc::Rc;

    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());

    const STACK_POINTER_CSS: &str = r#"
        html, body { width: 800px; height: 800px; margin: 0; padding: 0; }
        #monoxus-toast-viewport {
            position: fixed;
            right: 24px;
            bottom: 24px;
            width: 356px;
            margin: 0;
            padding: 0;
            list-style: none;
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
            transform: var(--y);
        }
        #monoxus-toast-viewport [role="dialog"][data-expanded] {
            --y: translateY(calc(var(--lift, -1) * (var(--toast-offset-y, 0px) + var(--gap, 14px) * var(--toast-index, 0))));
            transform: var(--y);
            height: var(--toast-height, auto);
        }
        #monoxus-toast-viewport [role="dialog"][data-ending-style] {
            pointer-events: none !important;
            opacity: 0;
        }
        #monoxus-toast-viewport [role="dialog"] [data-close-button] {
            position: absolute;
            top: 8px;
            right: 8px;
            width: 24px;
            height: 24px;
        }
        #monoxus-toast-viewport [role="dialog"] [data-button] {
            display: inline-block;
            margin-top: 8px;
            padding: 4px 10px;
        }
    "#;

    #[component]
    fn StackedPointerDismissScenario() -> Element {
        rsx! {
            style { "{STACK_POINTER_CSS}" }
            button { id: "outside-anchor", "Outside" }
            ToastViewport {}
        }
    }

    struct DocResetGuard;
    impl Drop for DocResetGuard {
        fn drop(&mut self) {
            reset_toast_watcher();
            oxidase::dom::Document::set_current(None);
        }
    }
    let _reset_guard = DocResetGuard;

    let mut harness = mount_native_scenario(StackedPointerDismissScenario);
    harness.set_viewport_size(800, 800);
    harness.pump();

    let action_fired = Rc::new(AtomicBool::new(false));
    let action_fired_cb = action_fired.clone();

    let (id_back, id_mid, id_front) = {
        let _guard = dioxus::core::RuntimeGuard::new(harness.doc.vdom.runtime());
        toast::dismiss(None);
        let mut store = TOAST_STORE.write();
        store.toasts.clear();
        store.toast_heights.clear();
        store.config = ToastConfig::default();
        store.set_page_hidden(false);
        store.set_hovered(false);
        store.set_focused(false);
        store.set_swiping(false);
        drop(store);

        let b = toast::message(
            "Back stacked toast",
            Some(ToastOptions {
                duration: Some(Duration::from_millis(350)),
                ..Default::default()
            }),
        );
        let m = toast::info(
            "Middle actionable toast",
            Some(ToastOptions {
                duration: Some(Duration::from_millis(350)),
                action: Some(ToastActionData::new("Apply", "Apply update").with_handler(
                    move || {
                        action_fired_cb.store(true, Ordering::SeqCst);
                    },
                )),
                ..Default::default()
            }),
        );
        let f = toast::success(
            "Front closeable toast",
            Some(ToastOptions {
                duration: Some(Duration::from_millis(350)),
                ..Default::default()
            }),
        );
        (b, m, f)
    };
    harness.pump();
    advance_frame(&mut harness, 0.02);

    let vp_nid = harness.node("#monoxus-toast-viewport");
    let front_sel = format!("#monoxus-toast-{}", id_front.0);
    let mid_sel = format!("#monoxus-toast-{}", id_mid.0);
    let back_sel = format!("#monoxus-toast-{}", id_back.0);

    // 1. Hover viewport over front toast -> stack expands and timers pause while focused remains false
    let (fx, fy) = harness.center_of(&front_sel);
    harness.move_mouse_to(fx, fy);
    harness.pump();
    advance_frame(&mut harness, 0.02);

    assert_eq!(
        harness
            .attr("#monoxus-toast-viewport", "data-expanded")
            .as_deref(),
        Some("")
    );
    {
        let _guard = dioxus::core::RuntimeGuard::new(harness.doc.vdom.runtime());
        let store = TOAST_STORE.peek();
        assert!(store.interaction_state.hovered);
        assert!(!store.interaction_state.focused);
        assert!(store.expanded);
        assert!(store.paused);
    }

    // 2. Press [data-close-button] (x) on front toast, hold across multiple frames (>1 frame),
    //    then release to verify pointer press suppression spans the entire press-and-release gesture.
    let close_sel = format!("{front_sel} [data-close-button]");
    let (cx, cy) = harness.center_of(&close_sel);
    harness.mouse_down_at(cx, cy);
    advance_frame(&mut harness, 0.05);
    advance_frame(&mut harness, 0.05);
    harness.mouse_up_at(cx, cy);
    advance_frame(&mut harness, 0.02);

    assert_eq!(
        harness.attr(&front_sel, "data-ending-style").as_deref(),
        Some(""),
        "Pointer click on [data-close-button] must dismiss front toast"
    );
    assert_eq!(
        harness.attr(&mid_sel, "data-ending-style").as_deref(),
        None
    );
    assert_eq!(
        harness.attr(&back_sel, "data-ending-style").as_deref(),
        None
    );
    assert_ne!(
        harness.base().active_focus_node_id(),
        Some(vp_nid),
        "Pointer close must NOT move active DOM focus to #monoxus-toast-viewport"
    );
    assert_eq!(
        harness.base().active_focus_node_id(),
        None,
        "Clicked close button inside dismissing toast must blur DOM focus cleanly"
    );
    {
        let _guard = dioxus::core::RuntimeGuard::new(harness.doc.vdom.runtime());
        assert!(
            !TOAST_STORE.peek().interaction_state.focused,
            "Pointer click on [data-close-button] must leave interaction_state.focused == false"
        );
    }

    // 3. Move pointer out (mouseleave): deferred while front toast is still dismissing, then flushes & collapses once 200ms exit finishes
    harness.move_mouse_to(10.0, 10.0);
    harness.pump();
    advance_frame(&mut harness, 0.24);

    assert_eq!(
        harness
            .attr("#monoxus-toast-viewport", "data-expanded")
            .as_deref(),
        None,
        "mouseleave after pointer close must collapse remaining stack once exit completes"
    );
    {
        let _guard = dioxus::core::RuntimeGuard::new(harness.doc.vdom.runtime());
        let store = TOAST_STORE.peek();
        assert!(!store.expanded, "expanded must become false after deferred mouseleave flush");
        assert!(!store.paused, "paused must become false after deferred mouseleave flush");
        assert!(!store.interaction_state.focused);
    }

    // 4. Re-hover remaining 2-card stack and click [data-button] (Action) on id_mid with pointer
    let (mx, my) = harness.center_of(&mid_sel);
    harness.move_mouse_to(mx, my);
    harness.pump();
    advance_frame(&mut harness, 0.02);

    let action_sel = format!("{mid_sel} [data-button]");
    let (ax, ay) = harness.center_of(&action_sel);
    harness.mouse_down_at(ax, ay);
    advance_frame(&mut harness, 0.04);
    harness.mouse_up_at(ax, ay);
    advance_frame(&mut harness, 0.02);

    assert!(
        action_fired.load(Ordering::SeqCst),
        "Action handler must fire"
    );
    assert_eq!(
        harness.attr(&mid_sel, "data-ending-style").as_deref(),
        Some(""),
        "Pointer click on [data-button] must dismiss actionable toast"
    );
    assert_eq!(
        harness.attr(&back_sel, "data-ending-style").as_deref(),
        None
    );
    assert_ne!(
        harness.base().active_focus_node_id(),
        Some(vp_nid),
        "Pointer click on [data-button] must NOT move active DOM focus to #monoxus-toast-viewport"
    );
    assert_eq!(
        harness.base().active_focus_node_id(),
        None,
        "Clicked action button inside dismissing toast must blur DOM focus cleanly"
    );
    {
        let _guard = dioxus::core::RuntimeGuard::new(harness.doc.vdom.runtime());
        assert!(
            !TOAST_STORE.peek().interaction_state.focused,
            "Pointer click on [data-button] must leave interaction_state.focused == false"
        );
    }

    // 5. Move pointer out (mouseleave) -> deferred flush collapses, unpauses, and remaining toast expires & unmounts
    harness.move_mouse_to(10.0, 10.0);
    harness.pump();
    advance_frame(&mut harness, 0.24);

    assert_eq!(
        harness
            .attr("#monoxus-toast-viewport", "data-expanded")
            .as_deref(),
        None
    );
    {
        let _guard = dioxus::core::RuntimeGuard::new(harness.doc.vdom.runtime());
        let store = TOAST_STORE.peek();
        assert!(!store.expanded);
        assert!(!store.paused);
    }

    // Advance past remaining duration (<350ms) and TIME_BEFORE_UNMOUNT (200ms)
    advance_frame(&mut harness, 0.20);
    advance_frame(&mut harness, 0.20);
    advance_frame(&mut harness, 0.25);

    assert!(
        harness.query("#monoxus-toast-viewport [role=\"dialog\"]").is_none(),
        "Remaining toast(s) must expire and unmount after mouseleave resumes countdown"
    );
    {
        let _guard = dioxus::core::RuntimeGuard::new(harness.doc.vdom.runtime());
        assert!(TOAST_STORE.peek().toasts.is_empty());
    }
}

#[cfg(feature = "native")]
#[test]
fn fm_ovl_1_and_fm_ovl_8_toast_ime_escape_and_nested_dialog_escape_coordination() {
    use blitz_traits::events::{BlitzKeyEvent, KeyState, UiEvent};
    use keyboard_types::{Code, Key, Location, Modifiers, NamedKey};
    use monoxus_dom_overlays_core::dialog::{DialogPopup, DialogBackdrop, DialogPortal, DialogRoot, DialogTitle, DialogTrigger};

    let _lock = crate::common::native_fixture::NATIVE_TEST_LOCK
        .lock()
        .unwrap_or_else(|e| e.into_inner());

    #[component]
    fn ToastWithDialogScenario() -> Element {
        let mut dialog_open = use_signal(|| false);
        rsx! {
            div {
                DialogRoot {
                    id: "toast-coord-dialog",
                    open: dialog_open(),
                    on_open_change: move |v| dialog_open.set(v),
                    DialogTrigger { id: "toast-coord-dialog-trigger", "Open Dialog" }
                    DialogPortal {
                        DialogBackdrop { id: "toast-coord-dialog-overlay" }
                        DialogPopup {
                            id: "toast-coord-dialog-content",
                            DialogTitle { "Overlay Above Toast" }
                        }
                    }
                }
                ToastProvider {
                    toast_manager: ToastManager::global(),
                    ToastViewport { id: "monoxus-toast-viewport" }
                }
            }
        }
    }

    let mut harness = crate::common::native_fixture::mount_native_scenario(ToastWithDialogScenario);
    let toast_id = {
        let _guard = dioxus::core::RuntimeGuard::new(harness.doc.vdom.runtime());
        TOAST_STORE.write().toasts.clear();
        TOAST_STORE.write().toast_heights.clear();
        toast::message(
            "Coordinated Toast",
            Some(ToastOptions {
                duration: Some(Duration::from_secs(60)),
                ..Default::default()
            }),
        )
    };
    crate::common::native_fixture::advance_frame_and_pump(&mut harness, 0.02);

    // Open Dialog so an overlay layer is active on top
    crate::common::native_fixture::click_and_pump(&mut harness, "#toast-coord-dialog-trigger");
    crate::common::native_fixture::advance_frame_and_pump(&mut harness, 0.02);
    assert!(harness.query("#toast-coord-dialog-content").is_some());

    // Focus the toast card while Dialog is open
    let toast_sel = format!("#monoxus-toast-{}", toast_id.0);
    crate::common::native_fixture::focus_node(&mut harness, &toast_sel);
    crate::common::native_fixture::advance_frame_and_pump(&mut harness, 0.02);

    // FM-OVL-8: Escape while Dialog is open must close ONLY Dialog, leaving Toast active
    crate::common::native_fixture::send_key_and_pump(
        &mut harness,
        Key::Named(NamedKey::Escape),
        Code::Escape,
    );
    crate::common::native_fixture::advance_frame_and_pump(&mut harness, 0.02);
    assert!(
        harness.query("#toast-coord-dialog-content").is_none(),
        "First Escape must close active Dialog"
    );
    assert_eq!(
        harness.attr(&toast_sel, "data-ending-style").as_deref(),
        None,
        "Toast must remain active when Dialog consumes Escape"
    );

    // Re-focus toast and dispatch IME composing Escape -> must NOT dismiss Toast (FM-OVL-1)
    crate::common::native_fixture::focus_node(&mut harness, &toast_sel);
    let ime_down = BlitzKeyEvent {
        key: Key::Named(NamedKey::Escape),
        code: Code::Escape,
        modifiers: Modifiers::default(),
        location: Location::Standard,
        is_auto_repeating: false,
        is_composing: true,
        state: KeyState::Pressed,
        text: None,
    };
    let ime_up = BlitzKeyEvent {
        key: Key::Named(NamedKey::Escape),
        code: Code::Escape,
        modifiers: Modifiers::default(),
        location: Location::Standard,
        is_auto_repeating: false,
        is_composing: true,
        state: KeyState::Released,
        text: None,
    };
    harness.dispatch(UiEvent::untimed(blitz_traits::events::UiEventData::KeyDown(ime_down)));
    harness.dispatch(UiEvent::untimed(blitz_traits::events::UiEventData::KeyUp(ime_up)));
    crate::common::native_fixture::drain_polls_and_resolve(&mut harness);
    assert_eq!(
        harness.attr(&toast_sel, "data-ending-style").as_deref(),
        None,
        "IME composing Escape must not dismiss focused Toast"
    );

    // Normal Escape with no active overlay dismisses focused Toast
    crate::common::native_fixture::send_key_and_pump(
        &mut harness,
        Key::Named(NamedKey::Escape),
        Code::Escape,
    );
    crate::common::native_fixture::advance_frame_and_pump(&mut harness, 0.02);
    assert_eq!(
        harness.attr(&toast_sel, "data-ending-style").as_deref(),
        Some(""),
        "Second normal Escape must dismiss focused Toast"
    );
}


#[cfg(feature = "native")]
#[test]
fn base_ui_f6_toggle_focus_and_high_priority_aria_mirror_test() {
    use crate::common::native_fixture::{NATIVE_TEST_LOCK, advance_frame_and_pump as advance_frame, focus_node, mount_native_scenario, send_key_and_pump};
    use keyboard_types::{Code, Key, NamedKey};

    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());

    struct CleanupGuard;
    impl Drop for CleanupGuard {
        fn drop(&mut self) {
            reset_toast_watcher();
            oxidase::dom::Document::set_current(None);
        }
    }
    let _cleanup = CleanupGuard;
    reset_toast_watcher();

    #[component]
    fn F6AndHighPriorityScenario() -> Element {
        rsx! {
            button { id: "prev-focus-btn", "Trigger" }
            ToastViewport {}
        }
    }

    let mut harness = mount_native_scenario(F6AndHighPriorityScenario);
    advance_frame(&mut harness, 0.02);

    let high_id = {
        let _guard = dioxus::core::RuntimeGuard::new(harness.doc.vdom.runtime());
        TOAST_STORE.write().toasts.clear();
        TOAST_STORE.write().config = ToastConfig::default();
        toast::error(
            "Critical alert",
            Some(ToastOptions {
                description: Some("Database connection lost".to_string()),
                priority: ToastPriority::High,
                duration: Some(Duration::from_secs(30)),
                ..Default::default()
            }),
        )
    };
    advance_frame(&mut harness, 0.02);
    advance_frame(&mut harness, 0.02);

    let card_sel = format!("#monoxus-toast-{}", high_id.0);
    assert_eq!(
        harness.attr(&card_sel, "role").as_deref(),
        Some("alertdialog"),
        "High-priority toast must render role=\"alertdialog\""
    );
    assert_eq!(
        harness.attr(&card_sel, "aria-hidden").as_deref(),
        Some("true"),
        "Unfocused high-priority toast must set aria-hidden=\"true\" while mirrored in viewport alert live region"
    );
    assert!(
        harness
            .query("[data-toast-high-priority-mirror] [role=\"alert\"][aria-atomic=\"true\"]")
            .is_some(),
        "Viewport must render visually-hidden role=\"alert\" aria-atomic=\"true\" mirror for unfocused high-priority toast"
    );

    // Focus outside button, press F6 -> moves focus into ToastViewport
    focus_node(&mut harness, "#prev-focus-btn");
    let prev_nid = harness.node("#prev-focus-btn");
    assert_eq!(harness.base().active_focus_node_id(), Some(prev_nid));

    send_key_and_pump(&mut harness, Key::Named(NamedKey::F6), Code::F6);
    advance_frame(&mut harness, 0.02);

    let vp_nid = harness.node("#monoxus-toast-viewport");
    assert_eq!(
        harness.base().active_focus_node_id(),
        Some(vp_nid),
        "First F6 must move focus into ToastViewport"
    );
    assert_eq!(
        harness
            .attr("#monoxus-toast-viewport", "data-expanded")
            .as_deref(),
        Some("")
    );

    // Press F6 again while inside viewport -> toggles focus back to saved prev_focus_element
    send_key_and_pump(&mut harness, Key::Named(NamedKey::F6), Code::F6);
    advance_frame(&mut harness, 0.02);

    assert_eq!(
        harness.base().active_focus_node_id(),
        Some(prev_nid),
        "Second F6 inside viewport must restore focus to saved previous element"
    );
}


#[test]
fn test_native_toast_f6_landmark_focus_and_escape_dismissal() {
    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());

    let mut harness = mount_native_scenario(playground_toast::ToastPage);
    harness.set_viewport_size(800, 1400);
    harness.pump();

    let (id_back, id_front) = {
        let _guard = dioxus::core::RuntimeGuard::new(harness.doc.vdom.runtime());
        toast::dismiss(None);
        let mut store = TOAST_STORE.write();
        store.toasts.clear();
        store.toast_heights.clear();
        store.config = monoxus_dom_overlays::toast::ToastConfig::default();
        drop(store);
        let b = toast::message(
            "Older toast",
            Some(ToastOptions {
                duration: Some(Duration::from_secs(60)),
                ..Default::default()
            }),
        );
        let f = toast::success(
            "Newest front toast",
            Some(ToastOptions {
                duration: Some(Duration::from_secs(60)),
                ..Default::default()
            }),
        );
        (b, f)
    };
    harness.pump();
    advance_frame_and_pump(&mut harness, 0.02);

    // 1. Pressing Escape while focused outside #monoxus-toast-viewport must NOT dismiss toasts
    focus_node(&mut harness, "#dispatch-info");
    send_key_and_pump(&mut harness, Key::Named(NamedKey::Escape), Code::Escape);
    assert_eq!(
        harness
            .attr(&format!("#monoxus-toast-{}", id_front.0), "data-ending-style")
            .as_deref(),
        None,
        "Escape outside viewport must never intercept or dismiss toasts"
    );

    // 2. Pressing F6 focuses #monoxus-toast-viewport and expands/pauses the stack
    send_key_and_pump(&mut harness, Key::Named(NamedKey::F6), Code::F6);
    assert_native_focus_id(&harness, "#monoxus-toast-viewport");
    assert_eq!(
        harness
            .attr("#monoxus-toast-viewport", "data-expanded")
            .as_deref(),
        Some(""),
        "Focusing viewport via F6 must expand stack"
    );

    // 3. Pressing Escape on #monoxus-toast-viewport dismisses ONLY frontmost toast (id_front)
    send_key_and_pump(&mut harness, Key::Named(NamedKey::Escape), Code::Escape);
    assert_eq!(
        harness
            .attr(&format!("#monoxus-toast-{}", id_front.0), "data-ending-style")
            .as_deref(),
        Some(""),
        "Escape on viewport must dismiss frontmost active toast"
    );
    assert_eq!(
        harness
            .attr(&format!("#monoxus-toast-{}", id_back.0), "data-ending-style")
            .as_deref(),
        None,
        "Escape on viewport must leave older toasts open"
    );
    advance_frame_and_pump(&mut harness, 0.4);

    // 4. Add two more toasts, focus middle card directly, and press Escape ->
    //    dismisses ONLY that focused card and restores focus to #monoxus-toast-viewport
    let (id_mid, id_top) = {
        let _guard = dioxus::core::RuntimeGuard::new(harness.doc.vdom.runtime());
        let m = toast::info(
            "Middle target toast",
            Some(ToastOptions {
                duration: Some(Duration::from_secs(60)),
                ..Default::default()
            }),
        );
        let t = toast::warning(
            "Top untouched toast",
            Some(ToastOptions {
                duration: Some(Duration::from_secs(60)),
                ..Default::default()
            }),
        );
        (m, t)
    };
    harness.pump();
    advance_frame_and_pump(&mut harness, 0.02);
    advance_frame_and_pump(&mut harness, 0.40);

    let mid_sel = format!("#monoxus-toast-{}", id_mid.0);
    focus_node(&mut harness, &mid_sel);
    assert_native_focus_id(&harness, &mid_sel);

    send_key_and_pump(&mut harness, Key::Named(NamedKey::Escape), Code::Escape);
    assert_eq!(
        harness.attr(&mid_sel, "data-ending-style").as_deref(),
        Some(""),
        "Escape on focused toast card must dismiss that specific card"
    );
    assert_eq!(
        harness
            .attr(&format!("#monoxus-toast-{}", id_top.0), "data-ending-style")
            .as_deref(),
        None,
        "Front toast must remain open when Escape targeted middle card"
    );
    assert_eq!(
        harness
            .attr(&format!("#monoxus-toast-{}", id_back.0), "data-ending-style")
            .as_deref(),
        None,
        "Back toast must remain open when Escape targeted middle card"
    );
    assert_native_focus_id(&harness, "#monoxus-toast-viewport");

    // 5. Clicking [data-close-button] inside a focused toast also restores focus to #monoxus-toast-viewport
    let top_close_sel = format!("#monoxus-toast-{} [data-close-button]", id_top.0);
    focus_node(&mut harness, &top_close_sel);
    click_and_pump(&mut harness, &top_close_sel);
    assert_eq!(
        harness
            .attr(&format!("#monoxus-toast-{}", id_top.0), "data-ending-style")
            .as_deref(),
        Some("")
    );
    assert_native_focus_id(&harness, "#monoxus-toast-viewport");
}

/// Test 12: Tooltip 184px grid layout wraps unbroken tokens cleanly without horizontal overflow.

#[test]
fn test_native_toast_pointer_close_and_action_keep_viewport_unfocused_and_collapse_on_mouseleave() {
    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    use monoxus_dom_overlays::toast::ToastActionData;
    use std::rc::Rc;
    use std::sync::atomic::{AtomicBool, Ordering};

    let mut harness = mount_native_scenario(playground_toast::ToastPage);
    harness.set_viewport_size(800, 1400);
    harness.pump();

    if let Some(doc) = oxidase::dom::Document::current() {
        doc.set_document_hidden(false);
    }

    // Verify #monoxus-toast-viewport has zero height (so focusing it with a ring would draw a flat bar)
    let vp_rect = harness.layout_rect("#monoxus-toast-viewport");
    assert_eq!(
        vp_rect.height, 0.0,
        "#monoxus-toast-viewport container height is 0px because child cards are position: absolute"
    );

    let action_clicked = Rc::new(AtomicBool::new(false));
    let action_clicked_cb = action_clicked.clone();

    let (id_back, id_mid, id_front) = {
        let _guard = dioxus::core::RuntimeGuard::new(harness.doc.vdom.runtime());
        toast::dismiss(None);
        let mut store = TOAST_STORE.write();
        store.toasts.clear();
        store.toast_heights.clear();
        store.config = monoxus_dom_overlays::toast::ToastConfig::default();
        store.set_page_hidden(false);
        store.set_hovered(false);
        store.set_focused(false);
        store.set_swiping(false);
        drop(store);

        let b = toast::message(
            "Back stack card (auto-expires after mouseleave)",
            Some(ToastOptions {
                duration: Some(Duration::from_millis(750)),
                ..Default::default()
            }),
        );
        let m = toast::info(
            "Middle stack card with Action button",
            Some(ToastOptions {
                duration: Some(Duration::from_millis(750)),
                action: Some(
                    ToastActionData::new("Confirm", "Confirm change").with_handler(move || {
                        action_clicked_cb.store(true, Ordering::SeqCst);
                    }),
                ),
                ..Default::default()
            }),
        );
        let f = toast::success(
            "Front stack card with Close button",
            Some(ToastOptions {
                duration: Some(Duration::from_millis(750)),
                ..Default::default()
            }),
        );
        (b, m, f)
    };
    harness.pump();
    advance_frame_and_pump(&mut harness, 0.02);
    advance_frame_and_pump(&mut harness, 0.40);

    let vp_nid = harness.node("#monoxus-toast-viewport");
    let front_sel = format!("#monoxus-toast-{}", id_front.0);
    let mid_sel = format!("#monoxus-toast-{}", id_mid.0);
    let back_sel = format!("#monoxus-toast-{}", id_back.0);

    // 1. Hover #monoxus-toast-viewport -> stack expands and pauses, focused stays false
    let (fx, fy) = harness.center_of(&front_sel);
    harness.move_mouse_to(fx, fy);
    harness.pump();
    advance_frame_and_pump(&mut harness, 0.05);

    assert_eq!(
        harness
            .attr("#monoxus-toast-viewport", "data-expanded")
            .as_deref(),
        Some("")
    );
    {
        let _guard = dioxus::core::RuntimeGuard::new(harness.doc.vdom.runtime());
        let store = TOAST_STORE.peek();
        assert!(store.interaction_state.hovered);
        assert!(!store.interaction_state.focused);
        assert!(store.expanded);
        assert!(store.paused);
    }

    // 2. Click [data-close-button] (x) on front card with pointer (holding press across multiple frames)
    let close_sel = format!("{front_sel} [data-close-button]");
    let (cx, cy) = harness.center_of(&close_sel);
    harness.mouse_down_at(cx, cy);
    advance_frame_and_pump(&mut harness, 0.05);
    advance_frame_and_pump(&mut harness, 0.05);
    harness.mouse_up_at(cx, cy);
    advance_frame_and_pump(&mut harness, 0.02);

    assert_eq!(
        harness.attr(&front_sel, "data-ending-style").as_deref(),
        Some(""),
        "Clicking [data-close-button] must dismiss front card"
    );
    assert_eq!(
        harness.attr(&mid_sel, "data-ending-style").as_deref(),
        None
    );
    assert_eq!(
        harness.attr(&back_sel, "data-ending-style").as_deref(),
        None
    );
    assert_ne!(
        harness.base().active_focus_node_id(),
        Some(vp_nid),
        "Pointer click on [data-close-button] must NOT focus #monoxus-toast-viewport"
    );
    assert_eq!(
        harness.base().active_focus_node_id(),
        None,
        "Pointer click on [data-close-button] must blur the dismissing button instead of leaving stale focus"
    );
    {
        let _guard = dioxus::core::RuntimeGuard::new(harness.doc.vdom.runtime());
        assert!(
            !TOAST_STORE.peek().interaction_state.focused,
            "Pointer click on [data-close-button] must leave interaction_state.focused == false"
        );
    }

    // 3. Move pointer out (mouseleave) -> deferred while front exits, then flushes & collapses remaining 2-card stack
    harness.move_mouse_to(20.0, 20.0);
    harness.pump();
    advance_frame_and_pump(&mut harness, 0.24);

    assert_eq!(
        harness
            .attr("#monoxus-toast-viewport", "data-expanded")
            .as_deref(),
        None,
        "mouseleave after pointer [data-close-button] dismissal must collapse remaining 2-card stack once exit completes"
    );
    {
        let _guard = dioxus::core::RuntimeGuard::new(harness.doc.vdom.runtime());
        let store = TOAST_STORE.peek();
        assert!(!store.expanded, "expanded must be false after mouseleave flush");
        assert!(!store.paused, "paused must be false after mouseleave flush");
        assert!(!store.interaction_state.focused);
    }

    // 4. Hover remaining 2-card stack and click [data-button] (Action) on middle card with pointer
    let (mx, my) = harness.center_of(&mid_sel);
    harness.move_mouse_to(mx, my);
    harness.pump();
    advance_frame_and_pump(&mut harness, 0.45);

    let action_sel = format!("{mid_sel} [data-button]");
    let (ax, ay) = harness.center_of(&action_sel);
    click_at_and_pump(&mut harness, ax, ay);

    assert!(
        action_clicked.load(Ordering::SeqCst),
        "Clicking [data-button] must invoke ToastAction callback"
    );
    assert_eq!(
        harness.attr(&mid_sel, "data-ending-style").as_deref(),
        Some(""),
        "Clicking [data-button] without prevent_default must dismiss toast"
    );
    assert_eq!(
        harness.attr(&back_sel, "data-ending-style").as_deref(),
        None
    );
    assert_ne!(
        harness.base().active_focus_node_id(),
        Some(vp_nid),
        "Pointer click on [data-button] must NOT focus #monoxus-toast-viewport"
    );
    assert_eq!(
        harness.base().active_focus_node_id(),
        None,
        "Pointer click on [data-button] must blur the dismissing action button"
    );
    {
        let _guard = dioxus::core::RuntimeGuard::new(harness.doc.vdom.runtime());
        assert!(
            !TOAST_STORE.peek().interaction_state.focused,
            "Pointer click on [data-button] must leave interaction_state.focused == false"
        );
    }

    // 5. Move pointer out (mouseleave) -> deferred flush collapses, unpauses, and remaining toast expires & unmounts
    harness.move_mouse_to(20.0, 20.0);
    harness.pump();
    advance_frame_and_pump(&mut harness, 0.24);

    assert_eq!(
        harness
            .attr("#monoxus-toast-viewport", "data-expanded")
            .as_deref(),
        None,
        "mouseleave after pointer [data-button] dismissal must collapse viewport once exit completes"
    );
    {
        let _guard = dioxus::core::RuntimeGuard::new(harness.doc.vdom.runtime());
        let store = TOAST_STORE.peek();
        assert!(!store.expanded);
        assert!(!store.paused);
    }

    // Advance past remaining ~360ms lifespan + 200ms TIME_BEFORE_UNMOUNT
    advance_frame_and_pump(&mut harness, 0.25);
    advance_frame_and_pump(&mut harness, 0.25);
    advance_frame_and_pump(&mut harness, 0.25);

    assert!(
        harness.query("#monoxus-toast-viewport [role=\"dialog\"]").is_none(),
        "Remaining toast(s) must expire and unmount after mouseleave resumes auto-close countdown"
    );
    {
        let _guard = dioxus::core::RuntimeGuard::new(harness.doc.vdom.runtime());
        assert!(TOAST_STORE.peek().toasts.is_empty());
    }
}
