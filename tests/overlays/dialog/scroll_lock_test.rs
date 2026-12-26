#![allow(unused_imports)]

use dioxus::prelude::*;
use monoxus::foundation;
use monoxus_dom_overlays_core::dialog::{DialogClose, DialogPopup, DialogBackdrop, DialogPortal, DialogRoot, DialogTitle, DialogTrigger};

use crate::common;
use crate::common::native_fixture::*;
use crate::common::vdom::clear_active_overlay_stack;
use super::modal_shield_test::ModalShieldScenario;

use common::native_fixture::*;
use monoxus_dom_overlays_core::popover::{PopoverClose, PopoverPopup, PopoverPositioner, PopoverPortal, PopoverRoot, PopoverTrigger};
use monoxus_dom_select::select::{SelectPopup, SelectPositioner, SelectItem, SelectRoot, SelectTrigger, SelectValue, SelectList};

#[component]
fn ControlledLockDialog(mut open: Signal<bool>, prevent_body_pointer_events: bool) -> Element {
    rsx! {
        DialogRoot {
            id: "lock-test-dialog",
            open: open(),
            on_open_change: move |v| open.set(v),
            DialogTrigger { id: "lock-test-trigger", "Open" }
            DialogPortal {
                DialogBackdrop { id: "lock-test-overlay" }
                DialogPopup {
                    id: "lock-test-content",
                    prevent_body_pointer_events: prevent_body_pointer_events,
                    DialogTitle { "Title" }
                    DialogClose { id: "lock-test-close", "Close" }
                }
            }
        }
    }
}

#[test]
fn test_dialog_scroll_lock_prevent_body_pointer_events_and_synchronous_unlock() {
    let _guard = common::native_fixture::NATIVE_TEST_LOCK
        .lock()
        .unwrap_or_else(|e| e.into_inner());

    // 1. Default prevent_body_pointer_events = true
    #[component]
    fn HostBlocking() -> Element {
        let open = use_signal(|| true);
        rsx! {
            ControlledLockDialog {
                open: open,
                prevent_body_pointer_events: true,
            }
        }
    }

    {
        let mut dom = VirtualDom::new(HostBlocking);
        dom.rebuild_in_place();
        dom.render_immediate(&mut dioxus::core::NoOpMutations);
    }

    // After drop, lock is released cleanly
    assert!(!oxidase::dom::is_body_pointer_events_locked());

    // 2. prevent_body_pointer_events = false leaves pointer-events unlocked while scroll is locked
    oxidase::dom::acquire_scroll_lock_with_options(
        "manual-non-blocking",
        oxidase::dom::ScrollLockOptions {
            prevent_body_pointer_events: false,
        },
    );
    assert!(oxidase::dom::is_scroll_locked());
    assert!(!oxidase::dom::is_body_pointer_events_locked());
    oxidase::dom::release_scroll_lock("manual-non-blocking", None);
    assert!(!oxidase::dom::is_scroll_locked());
}


#[test]
fn test_native_body_cssom_scroll_lock_non_destructive_restore() {
    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut harness = mount_native_scenario(ModalShieldScenario);

    // Pre-populate <body> inline style with priority declarations
    let doc = oxidase::dom::Document::from_base(harness.doc.inner.clone());
    oxidase::dom::Document::set_current(Some(doc));
    let body_id = harness.node("body");
    {
        let mut base = harness.base_mut();
        let mut mutator = base.mutate();
        mutator.set_attribute(
            body_id,
            blitz_dom::qual_name!("style"),
            "overflow-y: scroll; margin-right: 12px !important;",
        );
    }
    harness.pump();

    // Open modal Dialog -> body acquires scroll lock + pointer-events: none
    click_and_pump(&mut harness, "#shield-trigger");
    advance_frame_and_pump(&mut harness, 0.02);

    assert!(oxidase::dom::is_scroll_locked());
    assert!(oxidase::dom::is_body_pointer_events_locked());
    {
        let base = harness.base();
        let body_style = base
            .get_node(body_id)
            .unwrap()
            .attr("style".into())
            .unwrap_or_default();
        assert!(
            body_style.contains("pointer-events: none"),
            "Expected pointer-events: none on locked body, got: {body_style}"
        );
        assert!(
            body_style.contains("overflow: hidden"),
            "Expected overflow: hidden on locked body, got: {body_style}"
        );
    }

    // Click close -> pointer-events restores synchronously before 200ms restore_delay!
    harness.click("#shield-close");
    harness.pump();
    assert!(
        !oxidase::dom::is_body_pointer_events_locked(),
        "pointer-events lock must release synchronously before restore_delay"
    );
    {
        let base = harness.base();
        let body_style = base
            .get_node(body_id)
            .unwrap()
            .attr("style".into())
            .unwrap_or_default();
        assert!(
            !body_style.contains("pointer-events: none"),
            "pointer-events: none must be removed immediately on close, got: {body_style}"
        );
    }

    // Advance past 200ms restore_delay -> pre-existing CSSOM properties & priority restored
    advance_frame_and_pump(&mut harness, 0.3);
    {
        let base = harness.base();
        let body_style = base
            .get_node(body_id)
            .unwrap()
            .attr("style".into())
            .unwrap_or_default();
        assert!(
            body_style.contains("overflow-y: scroll"),
            "Expected overflow-y: scroll restored, got: {body_style}"
        );
        assert!(
            body_style.contains("margin-right: 12px !important"),
            "Expected margin-right: 12px !important restored, got: {body_style}"
        );
        assert!(!body_style.contains("overflow: hidden"));
    }
}

#[component]
fn UnmountScrollLockDialogScenario() -> Element {
    let mut mounted = use_signal(|| true);
    let mut open = use_signal(|| true);
    rsx! {
        div {
            if mounted() {
                DialogRoot {
                    id: "unmount-delay-dialog",
                    open: open(),
                    on_open_change: move |v| open.set(v),
                    DialogPortal {
                        DialogBackdrop { id: "unmount-delay-overlay" }
                        DialogPopup {
                            id: "unmount-delay-content",
                            DialogTitle { "Unmount Lock Title" }
                            button {
                                id: "unmount-dialog-btn",
                                r#type: "button",
                                onclick: move |_| mounted.set(false),
                                "Unmount Dialog"
                            }
                        }
                    }
                }
            }
        }
    }
}

#[test]
fn test_native_dialog_restore_delay_holds_scroll_lock_until_delay_elapses_or_unmount() {
    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());

    // 1. On Dialog close, pointer-events releases synchronously while scroll lock /
    //    overflow: hidden stays held across the 200ms restore_delay and releases after.
    {
        let mut harness = mount_native_scenario(ModalShieldScenario);
        let body_id = harness.node("body");

        click_and_pump(&mut harness, "#shield-trigger");
        advance_frame_and_pump(&mut harness, 0.02);

        assert!(oxidase::dom::is_scroll_locked());
        assert!(oxidase::dom::is_body_pointer_events_locked());

        harness.click("#shield-close");
        harness.pump();

        assert!(
            !oxidase::dom::is_body_pointer_events_locked(),
            "pointer-events lock must release synchronously on Dialog close"
        );
        assert!(
            oxidase::dom::is_scroll_locked(),
            "scroll lock must remain held immediately on Dialog close during 200ms restore_delay"
        );
        {
            let base = harness.base();
            let body_style = base
                .get_node(body_id)
                .unwrap()
                .attr("style".into())
                .unwrap_or_default();
            assert!(
                !body_style.contains("pointer-events: none"),
                "pointer-events: none must clear synchronously on close, got: {body_style}"
            );
            assert!(
                body_style.contains("overflow: hidden"),
                "overflow: hidden must remain held during restore_delay, got: {body_style}"
            );
        }

        // Mid-delay (80ms < 200ms): scroll lock still held
        advance_frame_and_pump(&mut harness, 0.08);
        assert!(
            oxidase::dom::is_scroll_locked(),
            "scroll lock must stay held at 80ms (< 200ms restore_delay)"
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
                "overflow: hidden must remain held at 80ms, got: {body_style}"
            );
        }

        // Past 200ms restore_delay: scroll lock and overflow: hidden release cleanly
        advance_frame_and_pump(&mut harness, 0.20);
        assert!(
            !oxidase::dom::is_scroll_locked(),
            "scroll lock must release once 200ms restore_delay elapses"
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
                "overflow: hidden must clear after restore_delay elapses, got: {body_style}"
            );
        }
    }

    // 2. Unmounting an open Dialog releases scroll lock synchronously (no restore_delay).
    {
        let mut harness = mount_native_scenario(UnmountScrollLockDialogScenario);
        advance_frame_and_pump(&mut harness, 0.02);
        assert!(oxidase::dom::is_scroll_locked());
        assert!(oxidase::dom::is_body_pointer_events_locked());

        harness.click("#unmount-dialog-btn");
        harness.pump();

        assert!(
            !oxidase::dom::is_scroll_locked(),
            "unmounting Dialog must release scroll lock synchronously"
        );
        assert!(
            !oxidase::dom::is_body_pointer_events_locked(),
            "unmounting Dialog must release pointer-events lock synchronously"
        );
    }
}
