#![allow(unused_imports)]

use crate::common::native_fixture::*;
use dioxus::prelude::*;
use keyboard_types::{Code, Key, NamedKey};

#[test]
fn test_native_triggerless_dialog_restores_focus_to_idless_external_button() {
    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());

    #[component]
    fn TriggerlessIdlessDialogScenario() -> Element {
        use monoxus_dom_overlays_core::dialog::{DialogClose, DialogPopup, DialogBackdrop, DialogPortal, DialogRoot};

        let mut open = use_signal(|| false);
        rsx! {
            div {
                style: "width: 600px; height: 400px; padding: 24px;",
                button {
                    r#type: "button",
                    "data-ext-open": "true",
                    style: "width: 140px; height: 36px;",
                    onclick: move |_| open.set(true),
                    "Open Without Trigger"
                }
                DialogRoot {
                    open: open(),
                    on_open_change: move |next| open.set(next),
                    DialogPortal {
                        DialogBackdrop {
                            id: "idless-dlg-overlay",
                            style: "position: fixed; inset: 0;",
                        }
                        DialogPopup {
                            id: "idless-dlg-content",
                            style: "width: 240px; height: 120px;",
                            DialogClose {
                                id: "idless-dlg-close",
                                style: "width: 80px; height: 32px;",
                                "Close"
                            }
                        }
                    }
                }
            }
        }
    }

    let mut harness = mount_native_scenario(TriggerlessIdlessDialogScenario);
    let ext_btn_node = harness.node("[data-ext-open='true']");
    assert!(
        harness.attr("[data-ext-open='true']", "id").is_none(),
        "External opener button must start without an id attribute"
    );

    // Path 1: Open from focused id-less external button -> close via Escape (`LostToBody`)
    focus_node(&mut harness, "[data-ext-open='true']");
    assert_eq!(harness.base().active_focus_node_id(), Some(ext_btn_node));
    click_and_pump(&mut harness, "[data-ext-open='true']");
    advance_frame_and_pump(&mut harness, 0.05);
    assert!(harness.query("#idless-dlg-content").is_some());

    send_key_and_pump(&mut harness, Key::Named(NamedKey::Escape), Code::Escape);
    advance_frame_and_pump(&mut harness, 0.25);
    assert!(
        harness.query("#idless-dlg-content").is_none(),
        "Dialog content must unmount on Escape when retain_mount is false"
    );
    assert_eq!(
        harness.base().active_focus_node_id(),
        Some(ext_btn_node),
        "Escape must restore focus to the exact id-less external button"
    );
    assert!(
        harness.attr("[data-ext-open='true']", "id").is_none(),
        "Focus restoration must not mutate consumer DOM id attributes"
    );

    // Path 2: Re-open from id-less external button -> close via DialogClose button click
    focus_node(&mut harness, "[data-ext-open='true']");
    click_and_pump(&mut harness, "[data-ext-open='true']");
    advance_frame_and_pump(&mut harness, 0.05);
    assert!(harness.query("#idless-dlg-content").is_some());

    click_and_pump(&mut harness, "#idless-dlg-close");
    advance_frame_and_pump(&mut harness, 0.25);
    assert!(harness.query("#idless-dlg-content").is_none());
    assert_eq!(
        harness.base().active_focus_node_id(),
        Some(ext_btn_node),
        "DialogClose must restore focus to the exact id-less external button"
    );
    assert!(harness.attr("[data-ext-open='true']", "id").is_none());
}

/// Test: `DialogRoot` with default `retain_mount == false` unmounts content on close
/// (`CloseFocusLocation::LostToBody`) and still restores focus cleanly to its trigger.
#[test]
fn test_native_dialog_unmount_lost_to_body_restores_focus() {
    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());

    #[component]
    fn UnmountLostToBodyDialogScenario() -> Element {
        use monoxus_dom_overlays_core::dialog::{DialogClose, DialogPopup, DialogBackdrop, DialogPortal, DialogRoot, DialogTrigger};

        rsx! {
            div {
                style: "width: 600px; height: 400px; padding: 24px;",
                DialogRoot {
                    DialogTrigger {
                        id: "unmount-dlg-trigger",
                        style: "width: 120px; height: 36px;",
                        "Open Dialog"
                    }
                    DialogPortal {
                        DialogBackdrop {
                            id: "unmount-dlg-overlay",
                            style: "position: fixed; inset: 0;",
                        }
                        DialogPopup {
                            id: "unmount-dlg-content",
                            style: "width: 240px; height: 120px;",
                            DialogClose {
                                id: "unmount-dlg-close",
                                style: "width: 80px; height: 32px;",
                                "Close"
                            }
                        }
                    }
                }
            }
        }
    }

    let mut harness = mount_native_scenario(UnmountLostToBodyDialogScenario);
    focus_node(&mut harness, "#unmount-dlg-trigger");
    send_key_and_pump(&mut harness, Key::Named(NamedKey::Enter), Code::Enter);
    advance_frame_and_pump(&mut harness, 0.05);
    assert!(harness.query("#unmount-dlg-content").is_some());

    send_key_and_pump(&mut harness, Key::Named(NamedKey::Escape), Code::Escape);
    advance_frame_and_pump(&mut harness, 0.25);
    assert!(harness.query("#unmount-dlg-content").is_none());
    assert_native_focus_visible(&harness, "#unmount-dlg-trigger", true);
}
