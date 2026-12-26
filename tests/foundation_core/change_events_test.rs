use std::cell::{Cell, RefCell};
use std::collections::BTreeMap;
use std::rc::Rc;

use dioxus::prelude::*;
use monoxus::foundation::state::{
    ChangeOutcome, ControllableConfig, ControllableSignal, sync_f64_signal,
    use_controllable_signal_config,
};
use monoxus::kernel::{ChangeContext, ChangeEvent, ChangeReason, ChangeSource};
use monoxus_dom_forms::checkbox::{CheckboxGroup, CheckboxRoot};
use monoxus_dom_forms::rating_group::RatingGroupRoot;
use monoxus_dom_forms::slider::{SliderRoot, SliderValue};
use monoxus_dom_foundation::agent::{
    ActionCall, AgentBridgeHandle, AgentHints, AgentProvider, AgentReply, AgentRequest,
    SnapshotValue, StepOutcome, TargetQuery,
};
use monoxus_dom_navigation::accordion::{AccordionItem, AccordionRoot, AccordionTrigger};
use monoxus_dom_navigation::tabs::{TabsContext, TabsList, TabsRoot, TabsTab};
use monoxus_dom_overlays_core::dialog::DialogRoot;
use monoxus_dom_select::select::{SelectItem, SelectItemData, SelectRoot};

use crate::common::vdom::{flush_vdom, mount_with_props};

fn args_one(key: &str, value: SnapshotValue) -> BTreeMap<String, SnapshotValue> {
    let mut map = BTreeMap::new();
    map.insert(key.to_owned(), value);
    map
}

fn label_hint(label: &str) -> AgentHints {
    AgentHints {
        label: Some(label.to_owned()),
        ..Default::default()
    }
}

#[derive(Clone)]
struct CancelAuditCounters {
    bridge: Rc<RefCell<Option<AgentBridgeHandle>>>,
    accordion_legacy: Rc<Cell<usize>>,
    slider_legacy: Rc<Cell<usize>>,
    slider_commit: Rc<Cell<usize>>,
    select_open_legacy: Rc<Cell<usize>>,
    select_val_legacy: Rc<Cell<usize>>,
    tabs_legacy: Rc<Cell<usize>>,
    tabs_stop: Rc<RefCell<String>>,
    checkbox_group_legacy: Rc<Cell<usize>>,
    dialog_legacy: Rc<Cell<usize>>,
}

impl PartialEq for CancelAuditCounters {
    fn eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.bridge, &other.bridge)
            && Rc::ptr_eq(&self.accordion_legacy, &other.accordion_legacy)
            && Rc::ptr_eq(&self.slider_legacy, &other.slider_legacy)
            && Rc::ptr_eq(&self.slider_commit, &other.slider_commit)
            && Rc::ptr_eq(&self.select_open_legacy, &other.select_open_legacy)
            && Rc::ptr_eq(&self.select_val_legacy, &other.select_val_legacy)
            && Rc::ptr_eq(&self.tabs_legacy, &other.tabs_legacy)
            && Rc::ptr_eq(&self.tabs_stop, &other.tabs_stop)
            && Rc::ptr_eq(&self.checkbox_group_legacy, &other.checkbox_group_legacy)
            && Rc::ptr_eq(&self.dialog_legacy, &other.dialog_legacy)
    }
}

impl CancelAuditCounters {
    fn new() -> Self {
        Self {
            bridge: Rc::new(RefCell::new(None)),
            accordion_legacy: Rc::new(Cell::new(0)),
            slider_legacy: Rc::new(Cell::new(0)),
            slider_commit: Rc::new(Cell::new(0)),
            select_open_legacy: Rc::new(Cell::new(0)),
            select_val_legacy: Rc::new(Cell::new(0)),
            tabs_legacy: Rc::new(Cell::new(0)),
            tabs_stop: Rc::new(RefCell::new(String::new())),
            checkbox_group_legacy: Rc::new(Cell::new(0)),
            dialog_legacy: Rc::new(Cell::new(0)),
        }
    }
}

#[component]
fn TabsStopProbe(slot: Rc<RefCell<String>>) -> Element {
    let ctx = use_context::<TabsContext>();
    *slot.borrow_mut() = ctx.runtime.current_tab_stop();
    rsx! {}
}

#[component]
fn SixPrimitiveCancelHarness(
    controlled: bool,
    cancel_all: bool,
    counters: CancelAuditCounters,
) -> Element {
    let bridge_slot = Rc::clone(&counters.bridge);
    let acc_leg = Rc::clone(&counters.accordion_legacy);
    let sld_leg = Rc::clone(&counters.slider_legacy);
    let sld_com = Rc::clone(&counters.slider_commit);
    let sel_open_leg = Rc::clone(&counters.select_open_legacy);
    let sel_val_leg = Rc::clone(&counters.select_val_legacy);
    let tabs_leg = Rc::clone(&counters.tabs_legacy);
    let tabs_stop = Rc::clone(&counters.tabs_stop);
    let cbg_leg = Rc::clone(&counters.checkbox_group_legacy);
    let dlg_leg = Rc::clone(&counters.dialog_legacy);

    rsx! {
        AgentProvider {
            on_ready: move |h| {
                *bridge_slot.borrow_mut() = Some(h);
            },

            AccordionRoot {
                value: if controlled { Some(String::from("a")) } else { None },
                default_value: if controlled { None } else { Some(String::from("a")) },
                agent: Some(label_hint("cancel-accordion")),
                on_value_change: move |_| acc_leg.set(acc_leg.get() + 1),
                on_value_change_details: move |ev: ChangeEvent<String>| {
                    if cancel_all {
                        ev.cancel();
                    }
                },
                AccordionItem {
                    value: "a",
                    AccordionTrigger { "Item A" }
                }
                AccordionItem {
                    value: "b",
                    AccordionTrigger { "Item B" }
                }
            }

            SliderRoot {
                value: if controlled { Some(SliderValue::Single(20.0)) } else { None },
                default_value: if controlled { None } else { Some(SliderValue::Single(20.0)) },
                min: 0.0,
                max: 100.0,
                step: 1.0,
                agent: Some(label_hint("cancel-slider")),
                on_value_change: move |_| sld_leg.set(sld_leg.get() + 1),
                on_value_change_details: move |ev: ChangeEvent<SliderValue>| {
                    if cancel_all {
                        ev.cancel();
                    }
                },
                on_value_commit: move |_| sld_com.set(sld_com.get() + 1),
                div {}
            }

            SelectRoot {
                open: if controlled { Some(false) } else { None },
                value: if controlled { Some(String::from("opt1")) } else { None },
                default_value: if controlled { None } else { Some(String::from("opt1")) },
                items: Some(vec![
                    SelectItemData::new("opt1", "Option 1", false),
                    SelectItemData::new("opt2", "Option 2", false),
                ]),
                agent: Some(label_hint("cancel-select")),
                on_open_change: move |_| sel_open_leg.set(sel_open_leg.get() + 1),
                on_open_change_details: move |ev: ChangeEvent<bool>| {
                    if cancel_all {
                        ev.cancel();
                    }
                },
                on_value_change: move |_| sel_val_leg.set(sel_val_leg.get() + 1),
                on_value_change_details: move |ev: ChangeEvent<Option<String>>| {
                    if cancel_all {
                        ev.cancel();
                    }
                },
                SelectItem { value: "opt1", "Option 1" }
                SelectItem { value: "opt2", "Option 2" }
            }

            TabsRoot {
                value: if controlled { Some(String::from("t1")) } else { None },
                default_value: if controlled { None } else { Some(String::from("t1")) },
                agent: Some(label_hint("cancel-tabs")),
                on_value_change: move |_| tabs_leg.set(tabs_leg.get() + 1),
                on_value_change_details: move |ev: ChangeEvent<String>| {
                    if cancel_all {
                        ev.cancel();
                    }
                },
                TabsList {
                    TabsTab { value: "t1", "Tab 1" }
                    TabsTab { value: "t2", "Tab 2" }
                }
                TabsStopProbe { slot: tabs_stop }
            }

            CheckboxGroup {
                values: if controlled { Some(vec![String::from("c1")]) } else { None },
                default_values: if controlled { Vec::new() } else { vec![String::from("c1")] },
                agent: Some(label_hint("cancel-checkbox-group")),
                on_values_change: move |_| cbg_leg.set(cbg_leg.get() + 1),
                on_values_change_details: move |ev: ChangeEvent<Vec<String>>| {
                    if cancel_all {
                        ev.cancel();
                    }
                },
                CheckboxRoot { value: "c1", "C1" }
                CheckboxRoot { value: "c2", "C2" }
            }

            DialogRoot {
                open: if controlled { Some(false) } else { None },
                agent: Some(label_hint("cancel-dialog")),
                on_open_change: move |_| dlg_leg.set(dlg_leg.get() + 1),
                on_open_change_details: move |ev: ChangeEvent<bool>| {
                    if cancel_all {
                        ev.cancel();
                    }
                },
                div {}
            }
        }
    }
}

#[test]
fn change_event_cancel_uncontrolled_and_controlled_across_six_primitives() {
    for controlled in [false, true] {
        let counters = CancelAuditCounters::new();
        let mut dom = mount_with_props(
            SixPrimitiveCancelHarness,
            SixPrimitiveCancelHarnessProps {
                controlled,
                cancel_all: true,
                counters: counters.clone(),
            },
        );
        let bridge = counters.bridge.borrow().clone().expect("bridge ready");

        // 1. Accordion: cancel toggle -> state unchanged, legacy on_value_change skipped.
        let r = bridge.handle_request(AgentRequest::Act {
            target: TargetQuery::parse("cancel-accordion"),
            call: ActionCall::with_args("toggle", args_one("value", SnapshotValue::text("b"))),
        });
        assert!(matches!(r, AgentReply::Step(StepOutcome::Canceled { .. })));
        flush_vdom(&mut dom);
        assert_eq!(counters.accordion_legacy.get(), 0);
        let acc = match bridge.handle_request(AgentRequest::Query {
            target: TargetQuery::parse("cancel-accordion"),
        }) {
            AgentReply::Component(c) => c,
            other => panic!("expected Component, got {other:?}"),
        };
        assert_eq!(
            acc.snapshot.fields.get("value"),
            Some(&SnapshotValue::text("a"))
        );

        // 2. Slider: cancel set -> state unchanged, legacy on_value_change & on_value_commit skipped.
        let r = bridge.handle_request(AgentRequest::Act {
            target: TargetQuery::parse("cancel-slider"),
            call: ActionCall::with_args("set", args_one("value", SnapshotValue::Float(75.0))),
        });
        assert!(matches!(r, AgentReply::Step(StepOutcome::Canceled { .. })));
        flush_vdom(&mut dom);
        assert_eq!(counters.slider_legacy.get(), 0);
        assert_eq!(counters.slider_commit.get(), 0);
        let sld = match bridge.handle_request(AgentRequest::Query {
            target: TargetQuery::parse("cancel-slider"),
        }) {
            AgentReply::Component(c) => c,
            other => panic!("expected Component, got {other:?}"),
        };
        assert_eq!(
            sld.snapshot.fields.get("value"),
            Some(&SnapshotValue::Float(20.0))
        );

        // 3. Select: cancel open AND cancel select -> open/value unchanged, legacy callbacks skipped.
        let r_open = bridge.handle_request(AgentRequest::Act {
            target: TargetQuery::parse("cancel-select"),
            call: ActionCall::new("open"),
        });
        assert!(matches!(
            r_open,
            AgentReply::Step(StepOutcome::Canceled { .. })
        ));
        let r_sel = bridge.handle_request(AgentRequest::Act {
            target: TargetQuery::parse("cancel-select"),
            call: ActionCall::with_args("set", args_one("value", SnapshotValue::text("opt2"))),
        });
        assert!(matches!(
            r_sel,
            AgentReply::Step(StepOutcome::Canceled { .. })
        ));
        flush_vdom(&mut dom);
        assert_eq!(counters.select_open_legacy.get(), 0);
        assert_eq!(counters.select_val_legacy.get(), 0);
        let sel = match bridge.handle_request(AgentRequest::Query {
            target: TargetQuery::parse("cancel-select"),
        }) {
            AgentReply::Component(c) => c,
            other => panic!("expected Component, got {other:?}"),
        };
        assert_eq!(
            sel.snapshot.fields.get("open"),
            Some(&SnapshotValue::Bool(false))
        );
        assert_eq!(
            sel.snapshot.fields.get("value"),
            Some(&SnapshotValue::text("opt1"))
        );

        // 4. Tabs: cancel select -> value & roving tab stop unchanged, legacy skipped.
        let r = bridge.handle_request(AgentRequest::Act {
            target: TargetQuery::parse("cancel-tabs"),
            call: ActionCall::with_args("select", args_one("value", SnapshotValue::text("t2"))),
        });
        assert!(matches!(r, AgentReply::Step(StepOutcome::Canceled { .. })));
        flush_vdom(&mut dom);
        assert_eq!(counters.tabs_legacy.get(), 0);
        assert_eq!(counters.tabs_stop.borrow().as_str(), "t1");
        let tabs = match bridge.handle_request(AgentRequest::Query {
            target: TargetQuery::parse("cancel-tabs"),
        }) {
            AgentReply::Component(c) => c,
            other => panic!("expected Component, got {other:?}"),
        };
        assert_eq!(
            tabs.snapshot.fields.get("value"),
            Some(&SnapshotValue::text("t1"))
        );

        // 5. CheckboxGroup: cancel toggle -> values unchanged, legacy skipped.
        let r = bridge.handle_request(AgentRequest::Act {
            target: TargetQuery::parse("cancel-checkbox-group"),
            call: ActionCall::with_args("toggle", args_one("value", SnapshotValue::text("c2"))),
        });
        assert!(matches!(r, AgentReply::Step(StepOutcome::Canceled { .. })));
        flush_vdom(&mut dom);
        assert_eq!(counters.checkbox_group_legacy.get(), 0);
        let cbg = match bridge.handle_request(AgentRequest::Query {
            target: TargetQuery::parse("cancel-checkbox-group"),
        }) {
            AgentReply::Component(c) => c,
            other => panic!("expected Component, got {other:?}"),
        };
        assert_eq!(
            cbg.snapshot.fields.get("values"),
            Some(&SnapshotValue::List(vec![SnapshotValue::text("c1")]))
        );

        // 6. Dialog: cancel open -> open unchanged, legacy skipped.
        let r = bridge.handle_request(AgentRequest::Act {
            target: TargetQuery::parse("cancel-dialog"),
            call: ActionCall::new("open"),
        });
        assert!(matches!(r, AgentReply::Step(StepOutcome::Canceled { .. })));
        flush_vdom(&mut dom);
        assert_eq!(counters.dialog_legacy.get(), 0);
        let dlg = match bridge.handle_request(AgentRequest::Query {
            target: TargetQuery::parse("cancel-dialog"),
        }) {
            AgentReply::Component(c) => c,
            other => panic!("expected Component, got {other:?}"),
        };
        assert_eq!(
            dlg.snapshot.fields.get("open"),
            Some(&SnapshotValue::Bool(false))
        );
    }

    // Positive control: uncontrolled without cancel commits & fires legacy + commit side effects.
    let counters = CancelAuditCounters::new();
    let mut dom = mount_with_props(
        SixPrimitiveCancelHarness,
        SixPrimitiveCancelHarnessProps {
            controlled: false,
            cancel_all: false,
            counters: counters.clone(),
        },
    );
    let bridge = counters.bridge.borrow().clone().expect("bridge ready");
    let r = bridge.handle_request(AgentRequest::Act {
        target: TargetQuery::parse("cancel-slider"),
        call: ActionCall::with_args("set", args_one("value", SnapshotValue::Float(60.0))),
    });
    assert!(matches!(r, AgentReply::Step(StepOutcome::Applied { .. })));
    flush_vdom(&mut dom);
    assert_eq!(counters.slider_legacy.get(), 1);
    assert_eq!(counters.slider_commit.get(), 1);
}

#[test]
fn transition_gate_reentrant_clamp_back_supersedes_outer_transition() {
    let ctl_slot: Rc<RefCell<Option<ControllableSignal<i32>>>> = Rc::new(RefCell::new(None));
    let legacy_seen: Rc<RefCell<Vec<i32>>> = Rc::new(RefCell::new(Vec::new()));

    #[component]
    fn ClampHarness(
        ctl_slot: Rc<RefCell<Option<ControllableSignal<i32>>>>,
        legacy_seen: Rc<RefCell<Vec<i32>>>,
    ) -> Element {
        let ctl_for_details: Rc<RefCell<Option<ControllableSignal<i32>>>> =
            use_hook(|| Rc::new(RefCell::new(None)));
        let ctl_for_cb = Rc::clone(&ctl_for_details);
        let seen_cb = Rc::clone(&legacy_seen);

        let ctl = use_controllable_signal_config(
            ControllableConfig::new(None, 10_i32)
                .with_on_change(Some(EventHandler::new(move |val: i32| {
                    seen_cb.borrow_mut().push(val);
                })))
                .with_on_change_details(Some(EventHandler::new(move |ev: ChangeEvent<i32>| {
                    if *ev.value() == 50
                        && let Some(inner_ctl) = *ctl_for_cb.borrow()
                    {
                        // Re-entrant clamp-back: 10 -> 50 -> 10 while outer 50 is in flight.
                        // `TransitionGate::begin_ask_by` bumps `ask_epoch` (superseding outer 50)
                        // and returns `Unchanged` because owned value is already 10.
                        let inner_outcome = inner_ctl.set_with_context(
                            10,
                            ChangeContext::new(
                                ChangeReason::ValueChange,
                                ChangeSource::Programmatic,
                            ),
                        );
                        assert_eq!(inner_outcome, ChangeOutcome::Unchanged);
                    }
                })))
                .with_component("ClampHarness")
                .with_prop("value"),
        );

        *ctl_for_details.borrow_mut() = Some(ctl);
        *ctl_slot.borrow_mut() = Some(ctl);
        let _ = ctl.get();
        rsx! {}
    }

    let mut dom = mount_with_props(
        ClampHarness,
        ClampHarnessProps {
            ctl_slot: Rc::clone(&ctl_slot),
            legacy_seen: Rc::clone(&legacy_seen),
        },
    );

    let ctl = ctl_slot.borrow().expect("controllable signal captured");
    assert_eq!(ctl.peek(), 10);

    let outcome = ctl.set_with_context(
        50,
        ChangeContext::new(ChangeReason::ValueChange, ChangeSource::Programmatic),
    );
    flush_vdom(&mut dom);

    assert!(
        matches!(outcome, ChangeOutcome::Superseded(_)),
        "outer 50 proposal must be Superseded by re-entrant clamp-back to 10, got {outcome:?}"
    );
    assert_eq!(ctl.peek(), 10);
    assert!(
        !legacy_seen.borrow().contains(&50),
        "legacy on_change must never observe superseded value 50: {:?}",
        *legacy_seen.borrow()
    );
}

#[test]
fn slider_and_rating_group_bitwise_nan_equality_no_infinite_sync_loop() {
    let render_count = Rc::new(Cell::new(0_usize));
    let nan_sync_changed = Rc::new(Cell::new(true));

    #[component]
    fn NanHarness(render_count: Rc<Cell<usize>>, nan_sync_changed: Rc<Cell<bool>>) -> Element {
        render_count.set(render_count.get() + 1);
        let mut raw_sig = use_signal(|| f64::NAN);
        let changed = sync_f64_signal(&mut raw_sig, f64::NAN);
        nan_sync_changed.set(changed);

        rsx! {
            SliderRoot {
                value: Some(SliderValue::Single(f64::NAN)),
                min: 0.0,
                max: 100.0,
                div {}
            }
            RatingGroupRoot {
                value: Some(f64::NAN),
                max: 5,
            }
        }
    }

    let mut dom = mount_with_props(
        NanHarness,
        NanHarnessProps {
            render_count: Rc::clone(&render_count),
            nan_sync_changed: Rc::clone(&nan_sync_changed),
        },
    );
    flush_vdom(&mut dom);
    flush_vdom(&mut dom);

    assert!(
        !nan_sync_changed.get(),
        "sync_f64_signal must treat NaN == NaN bitwise"
    );
    assert!(
        render_count.get() <= 3,
        "NaN controlled props must not cause infinite sync loops (renders={})",
        render_count.get()
    );
}
