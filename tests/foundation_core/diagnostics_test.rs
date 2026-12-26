#![allow(non_snake_case)]

use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;

use dioxus::prelude::*;
#[cfg(debug_assertions)]
use monoxus::foundation::diagnostics::DiagnosticKind;
use monoxus::foundation::diagnostics::{
    capture_diagnostics, flush_pending_controlled_checks, with_controlled_refusal_grace,
};
use monoxus::foundation::overlay::DialogHandle;
use monoxus::kernel::ChangeEvent;
use monoxus_dom_navigation::tabs::TabsRoot;
use monoxus_dom_overlays_core::dialog::DialogRoot;

use crate::common::vdom::{flush_vdom, mount_vdom, mount_with_props};

#[test]
fn diagnostics_controlled_refusal_emits_once_and_zero_false_positives() {
    let prev_grace = with_controlled_refusal_grace(Duration::from_secs(60));
    // Clear any stale pending checks from earlier tests on this thread.
    flush_pending_controlled_checks();

    // Positive case: controlled prop ignored after non-canceled interaction emits ControlledRefusal once.
    {
        let guard = capture_diagnostics();
        let handle = DialogHandle::<()>::new();

        #[component]
        fn IgnoredControlledDialog(handle: DialogHandle<()>) -> Element {
            rsx! {
                DialogRoot {
                    open: Some(false),
                    handle,
                    div {}
                }
            }
        }

        let mut dom = mount_with_props(
            IgnoredControlledDialog,
            IgnoredControlledDialogProps {
                handle: handle.clone(),
            },
        );
        assert!(handle.open(None));
        flush_vdom(&mut dom);
        flush_pending_controlled_checks();

        #[cfg(debug_assertions)]
        {
            let refusals: Vec<_> = guard
                .diagnostics()
                .into_iter()
                .filter(|d| d.kind == DiagnosticKind::ControlledRefusal)
                .collect();
            assert_eq!(
                refusals.len(),
                1,
                "expected exactly 1 ControlledRefusal, got {refusals:?}"
            );
        }

        // Second ignored attempt on the same instance must NOT emit a duplicate ControlledRefusal.
        let _ = guard.take();
        assert!(handle.open(None));
        flush_vdom(&mut dom);
        flush_pending_controlled_checks();

        #[cfg(debug_assertions)]
        {
            let second_refusals: Vec<_> = guard
                .diagnostics()
                .into_iter()
                .filter(|d| d.kind == DiagnosticKind::ControlledRefusal)
                .collect();
            assert!(
                second_refusals.is_empty(),
                "ControlledRefusal must be deduplicated per instance, got {second_refusals:?}"
            );
        }
        let _ = guard;
    }

    // Zero false positive (a): intentional ev.cancel() inside on_open_change_details.
    {
        let guard = capture_diagnostics();
        let handle = DialogHandle::<()>::new();

        #[component]
        fn CanceledControlledDialog(handle: DialogHandle<()>) -> Element {
            rsx! {
                DialogRoot {
                    open: Some(false),
                    handle,
                    on_open_change_details: move |ev: ChangeEvent<bool>| {
                        ev.cancel();
                    },
                    div {}
                }
            }
        }

        let mut dom = mount_with_props(
            CanceledControlledDialog,
            CanceledControlledDialogProps {
                handle: handle.clone(),
            },
        );
        assert!(handle.open(None));
        flush_vdom(&mut dom);
        flush_pending_controlled_checks();

        #[cfg(debug_assertions)]
        assert!(
            guard
                .diagnostics()
                .iter()
                .all(|d| d.kind != DiagnosticKind::ControlledRefusal),
            "intentional ev.cancel() must not emit ControlledRefusal"
        );
        let _ = guard;
    }

    // Zero false positive (b): parent updates controlled prop before grace expires.
    {
        let guard = capture_diagnostics();
        let handle = DialogHandle::<()>::new();

        #[component]
        fn UpdatingControlledDialog(handle: DialogHandle<()>) -> Element {
            let mut open = use_signal(|| false);
            rsx! {
                DialogRoot {
                    open: Some(open()),
                    handle,
                    on_open_change: move |next| open.set(next),
                    div {}
                }
            }
        }

        let mut dom = mount_with_props(
            UpdatingControlledDialog,
            UpdatingControlledDialogProps {
                handle: handle.clone(),
            },
        );
        assert!(handle.open(None));
        flush_vdom(&mut dom);
        flush_pending_controlled_checks();

        #[cfg(debug_assertions)]
        assert!(
            guard
                .diagnostics()
                .iter()
                .all(|d| d.kind != DiagnosticKind::ControlledRefusal),
            "updating controlled prop before grace expires must not emit ControlledRefusal"
        );
        let _ = guard;
    }

    // Zero false positive (c): rapid false -> true -> false round-trip.
    {
        let guard = capture_diagnostics();
        let handle = DialogHandle::<()>::new();
        let open_slot: Rc<RefCell<Option<Signal<bool>>>> = Rc::new(RefCell::new(None));

        #[component]
        fn RoundTripDialog(
            handle: DialogHandle<()>,
            open_slot: Rc<RefCell<Option<Signal<bool>>>>,
        ) -> Element {
            let mut open = use_signal(|| false);
            *open_slot.borrow_mut() = Some(open);
            rsx! {
                DialogRoot {
                    open: Some(open()),
                    handle,
                    on_open_change: move |next| open.set(next),
                    div {}
                }
            }
        }

        let mut dom = mount_with_props(
            RoundTripDialog,
            RoundTripDialogProps {
                handle: handle.clone(),
                open_slot: Rc::clone(&open_slot),
            },
        );
        assert!(handle.open(None));
        flush_vdom(&mut dom);
        assert!(handle.close());
        flush_vdom(&mut dom);
        flush_pending_controlled_checks();

        #[cfg(debug_assertions)]
        assert!(
            guard
                .diagnostics()
                .iter()
                .all(|d| d.kind != DiagnosticKind::ControlledRefusal),
            "rapid false -> true -> false round-trip must not emit ControlledRefusal"
        );
        let _ = guard;
    }

    // Zero false positive (d): same-value echo (proposing false when already false).
    {
        let guard = capture_diagnostics();
        let handle = DialogHandle::<()>::new();

        #[component]
        fn SameValueDialog(handle: DialogHandle<()>) -> Element {
            rsx! {
                DialogRoot {
                    open: Some(false),
                    handle,
                    div {}
                }
            }
        }

        let mut dom = mount_with_props(
            SameValueDialog,
            SameValueDialogProps {
                handle: handle.clone(),
            },
        );
        assert!(handle.close());
        flush_vdom(&mut dom);
        flush_pending_controlled_checks();

        #[cfg(debug_assertions)]
        assert!(
            guard
                .diagnostics()
                .iter()
                .all(|d| d.kind != DiagnosticKind::ControlledRefusal),
            "same-value echo must not emit ControlledRefusal"
        );
        let _ = guard;
    }

    // Zero false positive (e): component unmounts before grace expires.
    {
        let guard = capture_diagnostics();
        let handle = DialogHandle::<()>::new();
        let show_slot: Rc<RefCell<Option<Signal<bool>>>> = Rc::new(RefCell::new(None));

        #[component]
        fn UnmountingDialog(
            handle: DialogHandle<()>,
            show_slot: Rc<RefCell<Option<Signal<bool>>>>,
        ) -> Element {
            let show = use_signal(|| true);
            *show_slot.borrow_mut() = Some(show);
            rsx! {
                if show() {
                    DialogRoot {
                        open: Some(false),
                        handle,
                        div {}
                    }
                }
            }
        }

        let mut dom = mount_with_props(
            UnmountingDialog,
            UnmountingDialogProps {
                handle: handle.clone(),
                show_slot: Rc::clone(&show_slot),
            },
        );
        assert!(handle.open(None));
        flush_vdom(&mut dom);
        let mut show = show_slot.borrow().expect("show signal");
        show.set(false);
        flush_vdom(&mut dom);
        flush_pending_controlled_checks();

        #[cfg(debug_assertions)]
        assert!(
            guard
                .diagnostics()
                .iter()
                .all(|d| d.kind != DiagnosticKind::ControlledRefusal),
            "unmounting before grace expires must not emit ControlledRefusal"
        );
        let _ = guard;
    }

    with_controlled_refusal_grace(prev_grace);
}

#[test]
fn diagnostics_controlled_and_default_provided_guard() {
    // 1. Implicit default_open = false on DialogRoot { open: Some(false) } must NOT warn.
    {
        let guard = capture_diagnostics();
        fn ImplicitDefaultDialog() -> Element {
            rsx! {
                DialogRoot {
                    open: Some(false),
                    div {}
                }
            }
        }
        let _dom = mount_vdom(ImplicitDefaultDialog);

        #[cfg(debug_assertions)]
        assert!(
            guard
                .diagnostics()
                .iter()
                .all(|d| d.kind != DiagnosticKind::ControlledAndDefaultProvided),
            "DialogRoot {{ open: Some(false) }} with implicit default must not warn"
        );
        let _ = guard;
    }

    // 2. Explicit default_open: true alongside open: Some(false) MUST warn.
    {
        let guard = capture_diagnostics();
        fn ExplicitDefaultDialog() -> Element {
            rsx! {
                DialogRoot {
                    open: Some(false),
                    default_open: true,
                    div {}
                }
            }
        }
        let _dom = mount_vdom(ExplicitDefaultDialog);

        #[cfg(debug_assertions)]
        assert!(
            guard
                .diagnostics()
                .iter()
                .any(|d| d.kind == DiagnosticKind::ControlledAndDefaultProvided),
            "DialogRoot {{ open: Some(false), default_open: true }} must emit ControlledAndDefaultProvided"
        );
        let _ = guard;
    }

    // 3. TabsRoot { value: Some("a"), default_value: Some("b") } MUST warn.
    {
        let guard = capture_diagnostics();
        fn ExplicitDefaultTabs() -> Element {
            rsx! {
                TabsRoot {
                    value: Some(String::from("a")),
                    default_value: Some(String::from("b")),
                    div {}
                }
            }
        }
        let _dom = mount_vdom(ExplicitDefaultTabs);

        #[cfg(debug_assertions)]
        assert!(
            guard
                .diagnostics()
                .iter()
                .any(|d| d.kind == DiagnosticKind::ControlledAndDefaultProvided),
            "TabsRoot {{ value: Some(\"a\"), default_value: Some(\"b\") }} must emit ControlledAndDefaultProvided"
        );
        let _ = guard;
    }
}

#[test]
fn diagnostics_detached_handle_action_once_per_verb_and_never_on_reads_or_after_unmount() {
    let guard = capture_diagnostics();
    let handle = DialogHandle::<String>::new();

    // Reads on a detached handle must NEVER emit DetachedHandleAction.
    assert!(!handle.is_open());
    assert_eq!(handle.payload(), None);
    assert_eq!(handle.active_trigger_id(), None);
    assert!(!handle.is_attached());
    assert!(!handle.opened_without_trigger());

    #[cfg(debug_assertions)]
    assert!(
        guard
            .diagnostics()
            .iter()
            .all(|d| d.kind != DiagnosticKind::DetachedHandleAction),
        "reads on detached handle must never emit DetachedHandleAction"
    );

    // Verbs before first attach warn once per verb.
    assert!(!handle.open(None));
    assert!(!handle.open(None));
    assert!(!handle.close());
    assert!(!handle.close());
    assert!(!handle.open_with_payload(String::from("payload-1")));
    assert!(!handle.open_with_payload(String::from("payload-2")));

    #[cfg(debug_assertions)]
    {
        let detached: Vec<_> = guard
            .take()
            .into_iter()
            .filter(|d| d.kind == DiagnosticKind::DetachedHandleAction)
            .collect();
        let verbs: Vec<&str> = detached.iter().map(|d| d.prop).collect();
        assert_eq!(
            verbs,
            vec!["open", "close", "open_with_payload"],
            "DetachedHandleAction must fire exactly once per verb before first attach"
        );
    }

    // Attach to a mounted DialogRoot, then unmount (has_ever_attached == true).
    let show_slot: Rc<RefCell<Option<Signal<bool>>>> = Rc::new(RefCell::new(None));

    #[component]
    fn MountThenUnmountDialog(
        handle: DialogHandle<String>,
        show_slot: Rc<RefCell<Option<Signal<bool>>>>,
    ) -> Element {
        let show = use_signal(|| true);
        *show_slot.borrow_mut() = Some(show);
        rsx! {
            if show() {
                DialogRoot {
                    handle,
                    div {}
                }
            }
        }
    }

    let mut dom = mount_with_props(
        MountThenUnmountDialog,
        MountThenUnmountDialogProps {
            handle: handle.clone(),
            show_slot: Rc::clone(&show_slot),
        },
    );
    assert!(handle.is_attached());

    let mut show = show_slot.borrow().expect("show signal");
    show.set(false);
    flush_vdom(&mut dom);
    assert!(!handle.is_attached());

    // After unmount, calling verbs again must NOT emit DetachedHandleAction.
    let _ = guard.take();
    assert!(!handle.open(None));
    assert!(!handle.close());
    assert!(!handle.open_with_payload(String::from("after-unmount")));

    #[cfg(debug_assertions)]
    assert!(
        guard
            .diagnostics()
            .iter()
            .all(|d| d.kind != DiagnosticKind::DetachedHandleAction),
        "DetachedHandleAction must never fire after unmount (has_ever_attached == true)"
    );
    let _ = guard;
}

// ============================================================================
// Native DOM Verification (Blitz)
// ============================================================================
