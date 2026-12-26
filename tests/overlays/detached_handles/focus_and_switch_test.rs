
use dioxus::prelude::*;
use keyboard_types::{Code, Key, NamedKey};
use monoxus::*;
use monoxus_dom_overlays_core::{dialog, popover};

use crate::common::native_fixture::*;
use crate::common::vdom::clear_active_overlay_stack;

#[derive(Clone, Debug, PartialEq)]
struct ItemPayload {
    id: u32,
    label: &'static str,
}

#[component]
fn NativeDetachedDialogApp() -> Element {
    let handle = foundation::overlay::use_dialog_handle::<ItemPayload>();
    let mut close_count = use_signal(|| 0_usize);
    let payload_label = handle.payload().map(|p| p.label).unwrap_or("None");

    rsx! {
        div {
            style: "display: flex; flex-direction: column; gap: 8px; padding: 16px;",
            div {
                id: "native-dlg-close-count",
                "data-close-count": "{close_count()}",
                "{close_count()}"
            }
            dialog::DialogTrigger {
                id: "native-trig-a",
                style: "width: 120px; height: 36px;",
                handle: handle.clone(),
                payload: Some(handle.trigger_payload(ItemPayload { id: 1, label: "Alpha" })),
                "Trigger A"
            }
            dialog::DialogTrigger {
                id: "native-trig-b",
                style: "width: 120px; height: 36px;",
                handle: handle.clone(),
                payload: Some(handle.trigger_payload(ItemPayload { id: 2, label: "Beta" })),
                "Trigger B"
            }
            dialog::DialogRoot {
                id: "native-detached-dlg",
                mode: dialog::DialogMode::NonModal,
                handle: handle.clone(),
                on_open_change: move |open: bool| {
                    if !open {
                        close_count += 1;
                    }
                },
                dialog::DialogPopup {
                    id: "native-detached-dlg-content",
                    style: "width: 240px; height: 120px;",
                    div {
                        id: "native-payload-readout",
                        "data-payload": "{payload_label}",
                        "{payload_label}"
                    }
                    dialog::DialogClose {
                        id: "native-detached-dlg-close",
                        style: "width: 80px; height: 32px;",
                        "Close"
                    }
                }
            }
        }
    }
}

#[test]
fn native_detached_dialog_triggers_switch_payload_and_restore_focus_to_active_trigger() {
    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    clear_active_overlay_stack();

    let mut harness = mount_native_scenario(NativeDetachedDialogApp);
    assert!(harness.query("#native-detached-dlg-content").is_none());

    // Click Trigger A -> opens with Alpha, aria-expanded="true" ONLY on Trigger A.
    click_and_pump(&mut harness, "#native-trig-a");
    assert!(harness.query("#native-detached-dlg-content").is_some());
    {
        let base = harness.base();
        let a = base.get_node(harness.node("#native-trig-a")).unwrap();
        let b = base.get_node(harness.node("#native-trig-b")).unwrap();
        let p = base
            .get_node(harness.node("#native-payload-readout"))
            .unwrap();
        let cc = base
            .get_node(harness.node("#native-dlg-close-count"))
            .unwrap();
        assert_eq!(a.attr("aria-expanded".into()), Some("true"));
        assert_eq!(b.attr("aria-expanded".into()), Some("false"));
        assert_eq!(p.attr("data-payload".into()), Some("Alpha"));
        assert_eq!(cc.attr("data-close-count".into()), Some("0"));
    }

    // Click Trigger B while open -> switches active trigger & payload to Beta WITHOUT closing.
    click_and_pump(&mut harness, "#native-trig-b");
    assert!(harness.query("#native-detached-dlg-content").is_some());
    {
        let base = harness.base();
        let a = base.get_node(harness.node("#native-trig-a")).unwrap();
        let b = base.get_node(harness.node("#native-trig-b")).unwrap();
        let p = base
            .get_node(harness.node("#native-payload-readout"))
            .unwrap();
        let cc = base
            .get_node(harness.node("#native-dlg-close-count"))
            .unwrap();
        assert_eq!(a.attr("aria-expanded".into()), Some("false"));
        assert_eq!(b.attr("aria-expanded".into()), Some("true"));
        assert_eq!(p.attr("data-payload".into()), Some("Beta"));
        assert_eq!(
            cc.attr("data-close-count".into()),
            Some("0"),
            "switching detached DialogTrigger must never fire on_open_change(false)"
        );
    }

    // Dismiss via Escape -> closes dialog and restores focus to Trigger B.
    focus_node(&mut harness, "#native-detached-dlg-content");
    send_key_and_pump(&mut harness, Key::Named(NamedKey::Escape), Code::Escape);
    advance_frame_and_pump(&mut harness, 0.35);

    assert!(harness.query("#native-detached-dlg-content").is_none());
    assert_eq!(
        harness
            .attr("#native-dlg-close-count", "data-close-count")
            .as_deref(),
        Some("1")
    );
    assert_native_focus_id(&harness, "#native-trig-b");
}

#[component]
fn NativeDetachedPopoverApp() -> Element {
    let handle = foundation::overlay::use_popover_handle::<ItemPayload>();
    let mut close_count = use_signal(|| 0_usize);
    let payload_label = handle.payload().map(|p| p.label).unwrap_or("None");

    rsx! {
        div {
            style: "width: 720px; height: 480px; position: relative; padding: 24px;",
            div {
                id: "native-pop-close-count",
                "data-close-count": "{close_count()}",
                "{close_count()}"
            }
            popover::PopoverTrigger {
                id: "native-pop-trig-a",
                style: "position: absolute; left: 24px; top: 48px; width: 100px; height: 32px;",
                handle: handle.clone(),
                payload: Some(handle.trigger_payload(ItemPayload { id: 1, label: "Alpha" })),
                "Pop A"
            }
            popover::PopoverTrigger {
                id: "native-pop-trig-b",
                style: "position: absolute; left: 360px; top: 48px; width: 100px; height: 32px;",
                handle: handle.clone(),
                payload: Some(handle.trigger_payload(ItemPayload { id: 2, label: "Beta" })),
                "Pop B"
            }
            popover::PopoverRoot {
                id: "native-detached-pop",
                handle: handle.clone(),
                on_open_change: move |open: bool| {
                    if !open {
                        close_count += 1;
                    }
                },
                popover::PopoverPortal {
                    popover::PopoverPositioner { popover::PopoverPopup {
                        id: "native-detached-pop-content",
                        style: "width: 140px; height: 64px;",
                        div {
                            id: "native-pop-payload",
                            "data-payload": "{payload_label}",
                            "{payload_label}"
                        }
                    } }
                }
            }
        }
    }
}

#[test]
fn native_detached_popover_triggers_switch_payload_reanchor_and_restore_focus() {
    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    clear_active_overlay_stack();

    let mut harness = mount_native_scenario(NativeDetachedPopoverApp);
    assert!(harness.query("#native-detached-pop-content").is_none());

    // 1. Click Trigger A -> opens anchored under Trigger A with Payload Alpha.
    click_and_pump(&mut harness, "#native-pop-trig-a");
    advance_frame_and_pump(&mut harness, 0.05);
    drain_polls_and_resolve(&mut harness);
    assert!(harness.query("#native-detached-pop-content").is_some());
    assert_eq!(
        harness
            .attr("#native-pop-trig-a", "aria-expanded")
            .as_deref(),
        Some("true")
    );
    assert_eq!(
        harness
            .attr("#native-pop-trig-b", "aria-expanded")
            .as_deref(),
        Some("false")
    );
    assert_eq!(
        harness
            .attr("#native-pop-payload", "data-payload")
            .as_deref(),
        Some("Alpha")
    );
    assert_eq!(
        harness
            .attr("#native-pop-close-count", "data-close-count")
            .as_deref(),
        Some("0")
    );
    let rect_a = harness.layout_rect("#native-detached-pop-content");
    assert!(rect_a.width > 0.0 && rect_a.height > 0.0);

    // 2. Click Trigger B while open -> NEVER closes (close_count == 0), switches payload to Beta,
    //    and re-anchors floating content rect horizontally to Trigger B.
    click_and_pump(&mut harness, "#native-pop-trig-b");
    advance_frame_and_pump(&mut harness, 0.05);
    drain_polls_and_resolve(&mut harness);
    assert!(harness.query("#native-detached-pop-content").is_some());
    assert_eq!(
        harness
            .attr("#native-pop-close-count", "data-close-count")
            .as_deref(),
        Some("0"),
        "switching detached PopoverTrigger must never fire on_open_change(false)"
    );
    assert_eq!(
        harness
            .attr("#native-pop-trig-a", "aria-expanded")
            .as_deref(),
        Some("false")
    );
    assert_eq!(
        harness
            .attr("#native-pop-trig-b", "aria-expanded")
            .as_deref(),
        Some("true")
    );
    assert_eq!(
        harness
            .attr("#native-pop-payload", "data-payload")
            .as_deref(),
        Some("Beta")
    );
    let rect_b = harness.layout_rect("#native-detached-pop-content");
    assert!(
        rect_b.x > rect_a.x + 150.0,
        "PopoverPopup, PopoverPositioner must re-anchor from Trigger A (x={}) to Trigger B (x={})",
        rect_a.x,
        rect_b.x
    );

    // 3. Escape closes Popover (close_count == 1) and restores focus to Trigger B.
    focus_node(&mut harness, "#native-detached-pop-content");
    send_key_and_pump(&mut harness, Key::Named(NamedKey::Escape), Code::Escape);
    advance_frame_and_pump(&mut harness, 0.35);

    assert!(harness.query("#native-detached-pop-content").is_none());
    assert_eq!(
        harness
            .attr("#native-pop-close-count", "data-close-count")
            .as_deref(),
        Some("1")
    );
    assert_native_focus_id(&harness, "#native-pop-trig-b");
}

#[test]
fn native_open_programmatically_with_trigger_id_restores_invoking_button_for_dialog_alert_dialog_popover() {
    use monoxus::{AlertDialog, Dialog, Popover};

    #[component]
    fn OpenProgrammaticallyScenario() -> Element {
        let dlg_handle = foundation::overlay::use_dialog_handle::<&'static str>();
        let mut dlg_open = use_signal(|| false);
        let mut dlg_trig_id = use_signal(|| Option::<String>::None);

        let alert_handle = foundation::overlay::use_alert_dialog_handle::<&'static str>();
        let mut alert_open = use_signal(|| false);
        let mut alert_trig_id = use_signal(|| Option::<String>::None);

        let pop_handle = foundation::overlay::use_popover_handle::<&'static str>();
        let mut pop_open = use_signal(|| false);
        let mut pop_trig_id = use_signal(|| Option::<String>::None);

        let dlg_h_cb = dlg_handle.clone();
        let alert_h_cb = alert_handle.clone();
        let pop_h_cb = pop_handle.clone();

        rsx! {
            div { style: "padding: 24px; display: flex; gap: 12px; flex-wrap: wrap;",
                Dialog::Trigger {
                    id: "w75-dlg-trig-1",
                    handle: dlg_handle.clone(),
                    payload: dlg_handle.trigger_payload("One"),
                    "Dlg 1"
                }
                Dialog::Trigger {
                    id: "w75-dlg-trig-2",
                    handle: dlg_handle.clone(),
                    payload: dlg_handle.trigger_payload("Two"),
                    "Dlg 2"
                }
                button {
                    id: "w75-dlg-prog-btn",
                    onclick: move |_| {
                        dlg_trig_id.set(Some("w75-dlg-trig-2".to_string()));
                        dlg_open.set(true);
                    },
                    "Open Dlg Programmatically"
                }
                Dialog {
                    handle: dlg_handle.clone(),
                    open: Some(dlg_open()),
                    trigger_id: dlg_trig_id(),
                    on_open_change: move |next| {
                        dlg_open.set(next);
                        if next {
                            dlg_trig_id.set(dlg_h_cb.active_trigger_id());
                        }
                    },
                    Dialog::Portal {
                        Dialog::Popup {
                            id: "w75-dlg-content",
                            Dialog::Title { "Programmatic Dialog" }
                            Dialog::Close { id: "w75-dlg-close", "Close" }
                        }
                    }
                }

                AlertDialog::Trigger {
                    id: "w75-alert-trig-1",
                    handle: alert_handle.clone(),
                    payload: alert_handle.trigger_payload("One"),
                    "Alert 1"
                }
                AlertDialog::Trigger {
                    id: "w75-alert-trig-2",
                    handle: alert_handle.clone(),
                    payload: alert_handle.trigger_payload("Two"),
                    "Alert 2"
                }
                button {
                    id: "w75-alert-prog-btn",
                    onclick: move |_| {
                        alert_trig_id.set(Some("w75-alert-trig-2".to_string()));
                        alert_open.set(true);
                    },
                    "Open Alert Programmatically"
                }
                AlertDialog {
                    handle: alert_handle.clone(),
                    open: Some(alert_open()),
                    trigger_id: alert_trig_id(),
                    on_open_change: move |next| {
                        alert_open.set(next);
                        if next {
                            alert_trig_id.set(alert_h_cb.active_trigger_id());
                        }
                    },
                    AlertDialog::Portal {
                        AlertDialog::Popup {
                            id: "w75-alert-content",
                            AlertDialog::Title { "Programmatic Alert" }
                            AlertDialog::Close { id: "w75-alert-cancel", "Cancel" }
                        }
                    }
                }

                Popover::Trigger {
                    id: "w75-pop-trig-1",
                    handle: pop_handle.clone(),
                    payload: pop_handle.trigger_payload("One"),
                    "Pop 1"
                }
                Popover::Trigger {
                    id: "w75-pop-trig-2",
                    handle: pop_handle.clone(),
                    payload: pop_handle.trigger_payload("Two"),
                    "Pop 2"
                }
                button {
                    id: "w75-pop-prog-btn",
                    onclick: move |_| {
                        pop_trig_id.set(Some("w75-pop-trig-2".to_string()));
                        pop_open.set(true);
                    },
                    "Open Pop Programmatically"
                }
                Popover {
                    handle: pop_handle.clone(),
                    open: Some(pop_open()),
                    trigger_id: pop_trig_id(),
                    on_open_change: move |next| {
                        pop_open.set(next);
                        if next {
                            pop_trig_id.set(pop_h_cb.active_trigger_id());
                        }
                    },
                    Popover::Portal {
                        Popover::Positioner { Popover::Popup {
                            id: "w75-pop-content",
                            Popover::Close { id: "w75-pop-close", "Close Pop" }
                        } }
                    }
                }
            }
        }
    }

    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    clear_active_overlay_stack();
    let mut harness = mount_native_scenario(OpenProgrammaticallyScenario);

    // 1. Dialog: Open programmatically -> Escape restores #w75-dlg-prog-btn (NOT #w75-dlg-trig-2).
    focus_node(&mut harness, "#w75-dlg-prog-btn");
    click_and_pump(&mut harness, "#w75-dlg-prog-btn");
    advance_frame_and_pump(&mut harness, 0.05);
    assert!(harness.query("#w75-dlg-content").is_some());
    send_key_and_pump(&mut harness, Key::Named(NamedKey::Escape), Code::Escape);
    advance_frame_and_pump(&mut harness, 0.35);
    assert!(harness.query("#w75-dlg-content").is_none());
    assert_native_focus_id(&harness, "#w75-dlg-prog-btn");

    // 2. AlertDialog: Open programmatically -> Escape restores #w75-alert-prog-btn (NOT #w75-alert-trig-2).
    focus_node(&mut harness, "#w75-alert-prog-btn");
    click_and_pump(&mut harness, "#w75-alert-prog-btn");
    advance_frame_and_pump(&mut harness, 0.05);
    assert!(harness.query("#w75-alert-content").is_some());
    send_key_and_pump(&mut harness, Key::Named(NamedKey::Escape), Code::Escape);
    advance_frame_and_pump(&mut harness, 0.35);
    assert!(harness.query("#w75-alert-content").is_none());
    assert_native_focus_id(&harness, "#w75-alert-prog-btn");

    // 3. Popover: Open programmatically -> Escape restores #w75-pop-prog-btn (NOT #w75-pop-trig-2).
    focus_node(&mut harness, "#w75-pop-prog-btn");
    click_and_pump(&mut harness, "#w75-pop-prog-btn");
    advance_frame_and_pump(&mut harness, 0.05);
    assert!(harness.query("#w75-pop-content").is_some());
    send_key_and_pump(&mut harness, Key::Named(NamedKey::Escape), Code::Escape);
    advance_frame_and_pump(&mut harness, 0.35);
    assert!(harness.query("#w75-pop-content").is_none());
    assert_native_focus_id(&harness, "#w75-pop-prog-btn");
}

#[test]
fn native_controlled_multi_trigger_popover_switches_while_open_without_snapping_back() {
    use monoxus::Popover;

    #[component]
    fn ControlledMultiTriggerPopoverScenario() -> Element {
        let handle = foundation::overlay::use_popover_handle::<&'static str>();
        let mut open = use_signal(|| false);
        let mut trigger_id = use_signal(|| Option::<String>::None);
        let mut open_true_count = use_signal(|| 0usize);
        let h_cb = handle.clone();
        let payload_label = handle.payload().unwrap_or("None");

        rsx! {
            div { style: "padding: 24px; display: flex; gap: 24px;",
                span { id: "w75-cpop-open-true-count", "{open_true_count()}" }
                span { id: "w75-cpop-active-tid", "{trigger_id().unwrap_or_default()}" }
                Popover::Trigger {
                    id: "w75-cpop-trig-1",
                    style: "width: 100px; height: 32px;",
                    handle: handle.clone(),
                    payload: handle.trigger_payload("Alpha"),
                    "Trigger 1"
                }
                Popover::Trigger {
                    id: "w75-cpop-trig-2",
                    style: "width: 100px; height: 32px;",
                    handle: handle.clone(),
                    payload: handle.trigger_payload("Beta"),
                    "Trigger 2"
                }
                Popover {
                    handle: handle.clone(),
                    open: Some(open()),
                    trigger_id: trigger_id(),
                    on_open_change: move |next| {
                        open.set(next);
                        if next {
                            open_true_count.set(open_true_count() + 1);
                            trigger_id.set(h_cb.active_trigger_id());
                        }
                    },
                    Popover::Portal {
                        Popover::Positioner { Popover::Popup {
                            id: "w75-cpop-content",
                            span { id: "w75-cpop-payload", "{payload_label}" }
                        } }
                    }
                }
            }
        }
    }

    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    clear_active_overlay_stack();
    let mut harness = mount_native_scenario(ControlledMultiTriggerPopoverScenario);

    // Open on Trigger 1.
    click_and_pump(&mut harness, "#w75-cpop-trig-1");
    advance_frame_and_pump(&mut harness, 0.05);
    assert!(harness.query("#w75-cpop-content").is_some());
    assert_eq!(harness.text_content("#w75-cpop-active-tid"), "w75-cpop-trig-1");
    assert_eq!(harness.text_content("#w75-cpop-payload"), "Alpha");
    assert_eq!(harness.text_content("#w75-cpop-open-true-count"), "1");

    // Switch to Trigger 2 while already open -> on_open_change(true) fires and updates trigger_id (no snap-back).
    click_and_pump(&mut harness, "#w75-cpop-trig-2");
    advance_frame_and_pump(&mut harness, 0.05);
    assert!(harness.query("#w75-cpop-content").is_some());
    assert_eq!(harness.text_content("#w75-cpop-active-tid"), "w75-cpop-trig-2");
    assert_eq!(harness.text_content("#w75-cpop-payload"), "Beta");
    assert_eq!(harness.text_content("#w75-cpop-open-true-count"), "2");
}
