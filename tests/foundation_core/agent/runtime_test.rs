#![allow(non_snake_case)]

use std::cell::{Cell, RefCell};
use std::future::Future;
use std::pin::Pin;
use std::rc::Rc;
use std::task::{Context, Poll};
use std::time::Duration;

use dioxus::prelude::*;
use monoxus_dom_forms::button::Button;
use monoxus_dom_forms::switch::SwitchRoot;
use monoxus_dom_foundation::agent::{
    ActionCall, AgentBoundary, AgentBridgeHandle, AgentError, AgentHints, AgentProvider,
    AgentReply, AgentRequest, ApprovalDecision, StepOutcome,
    TargetQuery, TurnState,
};

use super::fixtures::{label_hint, noop_waker};
use crate::common::vdom::{flush_vdom, mount_with_props};

#[test]
fn agent_reentrant_callback_mounts_unmounts_siblings_and_reads_snapshot_without_panic() {
    let bridge_slot: Rc<RefCell<Option<AgentBridgeHandle>>> = Rc::new(RefCell::new(None));
    let snapshot_len_during_cb = Rc::new(Cell::new(0_usize));

    #[component]
    fn ReentrantApp(
        bridge_slot: Rc<RefCell<Option<AgentBridgeHandle>>>,
        snapshot_len_during_cb: Rc<Cell<usize>>,
    ) -> Element {
        let mut show_sibling = use_signal(|| false);
        let bridge_for_ready = Rc::clone(&bridge_slot);
        let bridge_for_cb = Rc::clone(&bridge_slot);
        let snap_len_cb = Rc::clone(&snapshot_len_during_cb);

        rsx! {
            AgentProvider {
                on_ready: move |h| {
                    *bridge_for_ready.borrow_mut() = Some(h);
                },
                SwitchRoot {
                    agent: Some(label_hint("reentrant-switch")),
                    on_checked_change: move |checked| {
                        // Re-entrantly read snapshot during Phase 2 dispatch (zero RefCell borrows held).
                        if let Some(b) = bridge_for_cb.borrow().as_ref() {
                            snap_len_cb.set(b.registry_snapshot().components.len());
                        }
                        show_sibling.set(checked);
                    },
                }
                if show_sibling() {
                    Button {
                        agent: Some(label_hint("dynamic-sibling")),
                        "Sibling"
                    }
                }
            }
        }
    }

    let mut dom = mount_with_props(
        ReentrantApp,
        ReentrantAppProps {
            bridge_slot: Rc::clone(&bridge_slot),
            snapshot_len_during_cb: Rc::clone(&snapshot_len_during_cb),
        },
    );
    let bridge = bridge_slot.borrow().clone().expect("bridge ready");
    assert_eq!(bridge.registry_snapshot().components.len(), 1);

    // Act -> mounts sibling via signal + reads snapshot re-entrantly without panicking.
    let reply = bridge.handle_request(AgentRequest::Act {
        target: TargetQuery::parse("reentrant-switch"),
        call: ActionCall::new("toggle"),
    });
    assert!(matches!(
        reply,
        AgentReply::Step(StepOutcome::Applied { .. })
    ));
    assert_eq!(snapshot_len_during_cb.get(), 1);
    assert_eq!(bridge.registry_snapshot().turn_state, TurnState::Idle);

    flush_vdom(&mut dom);
    assert_eq!(bridge.registry_snapshot().components.len(), 2);

    // Act again -> unmounts sibling via signal + reads snapshot re-entrantly.
    let reply2 = bridge.handle_request(AgentRequest::Act {
        target: TargetQuery::parse("reentrant-switch"),
        call: ActionCall::new("toggle"),
    });
    assert!(matches!(
        reply2,
        AgentReply::Step(StepOutcome::Applied { .. })
    ));
    assert_eq!(snapshot_len_during_cb.get(), 2);

    flush_vdom(&mut dom);
    assert_eq!(bridge.registry_snapshot().components.len(), 1);
}

#[test]
fn agent_unmount_during_executing_and_awaiting_approval_aborts_turn() {
    let bridge_slot: Rc<RefCell<Option<AgentBridgeHandle>>> = Rc::new(RefCell::new(None));
    let show_exec_sig: Rc<RefCell<Option<Signal<bool>>>> = Rc::new(RefCell::new(None));
    let show_approve_sig: Rc<RefCell<Option<Signal<bool>>>> = Rc::new(RefCell::new(None));

    #[component]
    fn UnmountTurnApp(
        bridge_slot: Rc<RefCell<Option<AgentBridgeHandle>>>,
        show_exec_sig: Rc<RefCell<Option<Signal<bool>>>>,
        show_approve_sig: Rc<RefCell<Option<Signal<bool>>>>,
    ) -> Element {
        let show_exec = use_signal(|| true);
        let show_approve = use_signal(|| true);
        *show_exec_sig.borrow_mut() = Some(show_exec);
        *show_approve_sig.borrow_mut() = Some(show_approve);

        let slot = Rc::clone(&bridge_slot);
        rsx! {
            AgentProvider {
                on_ready: move |h| {
                    *slot.borrow_mut() = Some(h);
                },
                if show_exec() {
                    Button {
                        agent: Some(label_hint("exec-target")),
                        "Exec"
                    }
                }
                if show_approve() {
                    Button {
                        agent: Some(AgentHints {
                            label: Some(String::from("approve-target")),
                            confirm: Some(String::from("Confirm destructive action?")),
                            ..Default::default()
                        }),
                        "Approve"
                    }
                }
            }
        }
    }

    let mut dom = mount_with_props(
        UnmountTurnApp,
        UnmountTurnAppProps {
            bridge_slot: Rc::clone(&bridge_slot),
            show_exec_sig: Rc::clone(&show_exec_sig),
            show_approve_sig: Rc::clone(&show_approve_sig),
        },
    );
    let bridge = bridge_slot.borrow().clone().expect("bridge ready");

    // Case 1: Unmount while TurnState::Executing (mid-settlement in handle_request_settled).
    let waker = noop_waker();
    let mut cx = Context::from_waker(&waker);
    let mut fut = Box::pin(bridge.handle_request_settled(AgentRequest::Act {
        target: TargetQuery::parse("exec-target"),
        call: ActionCall::new("press"),
    }));
    // First poll runs Phase 1 + Phase 2 and suspends on next_frame().
    assert!(matches!(Pin::as_mut(&mut fut).poll(&mut cx), Poll::Pending));
    assert!(matches!(
        bridge.registry_snapshot().turn_state,
        TurnState::Executing { .. }
    ));

    // Unmount the executing target while still in TurnState::Executing.
    let mut exec_sig = show_exec_sig.borrow().expect("exec signal");
    exec_sig.set(false);
    flush_vdom(&mut dom);
    assert_eq!(bridge.registry_snapshot().turn_state, TurnState::Idle);

    // Tick frame so handle_request_settled resumes Phase 3 and returns AgentReply::Aborted.
    oxidase::frame::tick(Duration::from_millis(16));
    let exec_reply = match Pin::as_mut(&mut fut).poll(&mut cx) {
        Poll::Ready(reply) => reply,
        Poll::Pending => panic!("expected handle_request_settled to complete after frame tick"),
    };
    assert!(
        matches!(exec_reply, AgentReply::Aborted(_)),
        "unmounting during Executing must return AgentReply::Aborted, got {exec_reply:?}"
    );
    assert_eq!(bridge.registry_snapshot().turn_state, TurnState::Idle);

    // Case 2: Unmount while TurnState::AwaitingApproval.
    let approval_id = match bridge.handle_request(AgentRequest::Act {
        target: TargetQuery::parse("approve-target"),
        call: ActionCall::new("press"),
    }) {
        AgentReply::Step(StepOutcome::NeedsApproval { approval_id, .. }) => approval_id,
        other => panic!("expected NeedsApproval, got {other:?}"),
    };
    assert!(matches!(
        bridge.registry_snapshot().turn_state,
        TurnState::AwaitingApproval { .. }
    ));

    let mut approve_sig = show_approve_sig.borrow().expect("approve signal");
    approve_sig.set(false);
    flush_vdom(&mut dom);
    assert_eq!(bridge.registry_snapshot().turn_state, TurnState::Idle);

    let resumed = bridge.resume_approval(approval_id, ApprovalDecision::Allow);
    assert!(
        matches!(resumed, AgentReply::Aborted(_)),
        "resuming after AwaitingApproval unmount must return AgentReply::Aborted, got {resumed:?}"
    );
}

#[test]
fn agent_unchanged_rerender_preserves_meta_epoch_and_approval_fingerprint() {
    let bridge_slot: Rc<RefCell<Option<AgentBridgeHandle>>> = Rc::new(RefCell::new(None));
    let tick_slot: Rc<RefCell<Option<Signal<u64>>>> = Rc::new(RefCell::new(None));
    let pressed = Rc::new(Cell::new(0_usize));

    #[component]
    fn EpochApp(
        bridge_slot: Rc<RefCell<Option<AgentBridgeHandle>>>,
        tick_slot: Rc<RefCell<Option<Signal<u64>>>>,
        pressed: Rc<Cell<usize>>,
    ) -> Element {
        let tick = use_signal(|| 0_u64);
        *tick_slot.borrow_mut() = Some(tick);
        let slot = Rc::clone(&bridge_slot);
        let p = Rc::clone(&pressed);
        let current_tick = tick();

        rsx! {
            AgentProvider {
                on_ready: move |h| {
                    *slot.borrow_mut() = Some(h);
                },
                AgentBoundary {
                    section: "Checkout",
                    Button {
                        id: "pay-now-btn",
                        agent: Some(AgentHints {
                            label: Some(String::from("Pay now")),
                            confirm: Some(String::from("Charge card?")),
                            ..Default::default()
                        }),
                        on_press: move |_| p.set(p.get() + 1),
                        "Pay now ({current_tick})"
                    }
                }
            }
        }
    }

    let mut dom = mount_with_props(
        EpochApp,
        EpochAppProps {
            bridge_slot: Rc::clone(&bridge_slot),
            tick_slot: Rc::clone(&tick_slot),
            pressed: Rc::clone(&pressed),
        },
    );
    let bridge = bridge_slot.borrow().clone().expect("bridge ready");
    let initial_epoch = bridge.registry_snapshot().components[0].meta.meta_epoch;
    assert_eq!(initial_epoch, 0);

    let approval_id = match bridge.handle_request(AgentRequest::Act {
        target: TargetQuery::parse("Checkout > Pay now"),
        call: ActionCall::new("press"),
    }) {
        AgentReply::Step(StepOutcome::NeedsApproval { approval_id, .. }) => approval_id,
        other => panic!("expected NeedsApproval, got {other:?}"),
    };

    // Re-render multiple times with identical semantic metadata.
    let mut tick_sig = tick_slot.borrow().expect("tick signal");
    tick_sig.set(1);
    flush_vdom(&mut dom);
    tick_sig.set(2);
    flush_vdom(&mut dom);

    assert_eq!(
        bridge.registry_snapshot().components[0].meta.meta_epoch,
        initial_epoch,
        "unchanged semantic metadata must not increment meta_epoch"
    );

    let resumed = bridge.resume_approval(approval_id, ApprovalDecision::Allow);
    assert!(matches!(
        resumed,
        AgentReply::Step(StepOutcome::Applied { .. })
    ));
    assert_eq!(pressed.get(), 1);
}

#[test]
fn agent_boundary_nested_inheritance_propagates_monotonically() {
    let bridge_slot: Rc<RefCell<Option<AgentBridgeHandle>>> = Rc::new(RefCell::new(None));

    #[component]
    fn BoundaryApp(bridge_slot: Rc<RefCell<Option<AgentBridgeHandle>>>) -> Element {
        let slot = Rc::clone(&bridge_slot);
        rsx! {
            AgentProvider {
                on_ready: move |h| {
                    *slot.borrow_mut() = Some(h);
                },
                AgentBoundary {
                    section: "Account",
                    sections: vec![String::from("Security")],
                    secret: true,
                    confirm: "Confirm security change?",
                    // Child drops whitespace-only confirm, preserves parent confirm,
                    // monotonically preserves secret: true even when child sets secret: false.
                    AgentBoundary {
                        section: "Billing",
                        secret: false,
                        confirm: "   \t\n  ",
                        Button {
                            agent: Some(label_hint("billing-btn")),
                            "Update card"
                        }
                    }
                    // Child sets hidden: true -> hidden from snapshot and NotFound on Act.
                    AgentBoundary {
                        section: "HiddenZone",
                        hidden: true,
                        Button {
                            agent: Some(label_hint("hidden-btn")),
                            "Hidden"
                        }
                    }
                    // Child sets inert: true -> visible but BlockedInert on Act.
                    AgentBoundary {
                        section: "ReadOnlyZone",
                        inert: true,
                        Button {
                            agent: Some(label_hint("inert-btn")),
                            "Inert"
                        }
                    }
                }
            }
        }
    }

    let _dom = mount_with_props(
        BoundaryApp,
        BoundaryAppProps {
            bridge_slot: Rc::clone(&bridge_slot),
        },
    );
    let bridge = bridge_slot.borrow().clone().expect("bridge ready");
    let snap = bridge.registry_snapshot();

    // Hidden child is omitted from visible snapshot.
    assert!(
        snap.components.iter().all(|c| c.meta.label != "hidden-btn"),
        "hidden boundary child must not appear in snapshot"
    );

    let billing = snap
        .components
        .iter()
        .find(|c| c.meta.label == "billing-btn")
        .expect("billing-btn registered");
    assert_eq!(
        billing.meta.sections,
        vec![
            String::from("Account"),
            String::from("Security"),
            String::from("Billing"),
        ]
    );
    assert!(billing.meta.secret, "secret must propagate monotonically");
    assert_eq!(
        billing.meta.confirm.as_deref(),
        Some("Confirm security change?"),
        "whitespace-only child confirm must preserve parent confirm"
    );

    // Hidden target returns NotFound.
    let hidden_res = bridge.handle_request(AgentRequest::Act {
        target: TargetQuery::parse("hidden-btn"),
        call: ActionCall::new("press"),
    });
    assert_eq!(hidden_res, AgentReply::Error(AgentError::NotFound));

    // Inert target returns BlockedInert.
    let inert_res = bridge.handle_request(AgentRequest::Act {
        target: TargetQuery::parse("inert-btn"),
        call: ActionCall::new("press"),
    });
    assert_eq!(inert_res, AgentReply::Error(AgentError::BlockedInert));
}



#[cfg(feature = "native")]
mod native_tests {
    use dioxus::prelude::*;
    use monoxus_dom_foundation::agent::{AgentBoundary, AgentProvider};

    use crate::common::native_fixture::{NATIVE_TEST_LOCK, mount_native_scenario};

    #[test]
    fn native_agent_boundary_renders_zero_wrapper_dom_elements() {
        let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());

        fn BoundaryDomApp() -> Element {
            rsx! {
                AgentProvider {
                    div {
                        id: "boundary-parent",
                        AgentBoundary {
                            section: "Outer",
                            AgentBoundary {
                                section: "Inner",
                                button {
                                    id: "boundary-leaf",
                                    "Leaf"
                                }
                            }
                        }
                    }
                }
            }
        }

        let harness = mount_native_scenario(BoundaryDomApp);
        let parent_id = harness.node("#boundary-parent");
        let leaf_id = harness.node("#boundary-leaf");
        let leaf_parent = harness
            .base()
            .get_node(leaf_id)
            .and_then(|node| node.parent);
        assert_eq!(
            leaf_parent,
            Some(parent_id),
            "<AgentBoundary> must render zero wrapper DOM elements"
        );
    }
}
