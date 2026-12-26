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
pub(super) fn DrawerPayloadProbe() -> Element {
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
