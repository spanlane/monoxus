#![allow(non_snake_case)]

use std::cell::{Cell, RefCell};
use std::collections::BTreeSet;
use std::rc::Rc;

use dioxus::prelude::*;
use monoxus_dom_datetime::calendar::CalendarRoot;
use monoxus_dom_datetime::date_field::DateFieldRoot;
use monoxus_dom_datetime::date_picker::DatePickerRoot;
use monoxus_dom_datetime::date_range_field::DateRangeFieldRoot;
use monoxus_dom_datetime::date_range_picker::DateRangePickerRoot;
use monoxus_dom_datetime::range_calendar::RangeCalendarRoot;
use monoxus_dom_datetime::time_field::TimeFieldRoot;
use monoxus_dom_datetime::time_range_field::TimeRangeFieldRoot;
use monoxus_dom_forms::button::Button;
use monoxus_dom_forms::checkbox::CheckboxRoot;
use monoxus_dom_forms::field::FieldRoot;
use monoxus_dom_forms::label::Label;
use monoxus_dom_forms::otp_field::OtpFieldRoot;
use monoxus_dom_forms::radio_group::RadioGroupRoot;
use monoxus_dom_forms::rating_group::RatingGroupRoot;
use monoxus_dom_forms::slider::{SliderRoot, SliderValue};
use monoxus_dom_forms::switch::SwitchRoot;
use monoxus_dom_forms::toggle::Toggle;
use monoxus_dom_forms::toggle_group::ToggleGroupRoot;
use monoxus_dom_foundation::agent::{
    ActionCall, AgentBridgeHandle, AgentError, AgentHints, AgentProvider, AgentReply, AgentRequest,
    ApprovalDecision, REDACTED_PLACEHOLDER, SnapshotValue, StepOutcome, TargetQuery,
    WEBMCP_TOOL_NAMES, agent_tool_descriptors, use_agent_bridge, webmcp_tool_descriptors,
};
use monoxus_dom_foundation::visually_hidden::VisuallyHidden;
use monoxus_dom_menus::command::CommandRoot;
use monoxus_dom_menus::context_menu::ContextMenuRoot;
use monoxus_dom_menus::menu::MenuRoot;
use monoxus_dom_menus::menubar::MenubarRoot;
use monoxus_dom_navigation::accessible_icon::AccessibleIcon;
use monoxus_dom_navigation::accordion::{AccordionItem, AccordionRoot, AccordionTrigger};
use monoxus_dom_navigation::aspect_ratio::AspectRatio;
use monoxus_dom_navigation::avatar::AvatarRoot;
use monoxus_dom_navigation::collapsible::CollapsibleRoot;
use monoxus_dom_navigation::meter::MeterRoot;
use monoxus_dom_navigation::navigation_menu::{
    NavigationMenuItem, NavigationMenuList, NavigationMenuRoot, NavigationMenuTrigger,
};
use monoxus_dom_navigation::pagination::PaginationRoot;
use monoxus_dom_navigation::progress::ProgressRoot;
use monoxus_dom_navigation::scroll_area::ScrollAreaRoot;
use monoxus_dom_navigation::separator::Separator;
use monoxus_dom_navigation::tabs::{TabsList, TabsRoot, TabsTab};
use monoxus_dom_navigation::toolbar::ToolbarRoot;
use monoxus_dom_overlays::preview_card::PreviewCardRoot;
use monoxus_dom_overlays::toast::{ToastId, ToastRoot};
use monoxus_dom_overlays::tooltip::{TooltipProvider, TooltipRoot};
use monoxus_dom_overlays_core::alert_dialog::{
    AlertDialogRoot, DialogClose,
};
use monoxus_dom_overlays_core::dialog::{DialogPopup, DialogPortal, DialogRoot};
use monoxus_dom_overlays_core::popover::PopoverRoot;
use monoxus_dom_select::combobox::ComboboxRoot;
use monoxus_dom_select::select::{SelectItem, SelectRoot};

use super::fixtures::{args_one, label_hint};
use crate::common::vdom::{flush_vdom, mount_vdom, mount_with_props};

#[test]
fn agent_concrete_primitive_behaviors_pin_reveals_alert_button_slider_readonly() {
    let bridge_slot: Rc<RefCell<Option<AgentBridgeHandle>>> = Rc::new(RefCell::new(None));
    let btn_pressed = Rc::new(Cell::new(0_usize));
    let slider_committed = Rc::new(RefCell::new(Vec::<SliderValue>::new()));

    #[component]
    fn ConcreteSurfaceApp(
        bridge_slot: Rc<RefCell<Option<AgentBridgeHandle>>>,
        btn_pressed: Rc<Cell<usize>>,
        slider_committed: Rc<RefCell<Vec<SliderValue>>>,
    ) -> Element {
        let slot = Rc::clone(&bridge_slot);
        let bp = Rc::clone(&btn_pressed);
        let sc = Rc::clone(&slider_committed);

        rsx! {
            AgentProvider {
                on_ready: move |h| {
                    *slot.borrow_mut() = Some(h);
                },

                // OtpField defaults to secret: true
                OtpFieldRoot {
                    default_value: "1234",
                    max_length: 4,
                    agent: Some(label_hint("otp-pin")),
                }

                // Reveals primitives: Tabs, Accordion, Collapsible, Pagination, NavigationMenu
                TabsRoot {
                    default_value: "tab-a",
                    agent: Some(label_hint("demo-tabs")),
                    TabsList {
                        TabsTab { value: "tab-a", "A" }
                        TabsTab { value: "tab-b", "B" }
                    }
                }
                AccordionRoot {
                    default_value: "acc-a",
                    agent: Some(label_hint("demo-accordion")),
                    AccordionItem {
                        value: "acc-a",
                        AccordionTrigger { "A" }
                    }
                    AccordionItem {
                        value: "acc-b",
                        AccordionTrigger { "B" }
                    }
                }
                CollapsibleRoot {
                    default_open: false,
                    agent: Some(label_hint("demo-collapsible")),
                }
                PaginationRoot {
                    count: 30,
                    per_page: 10,
                    agent: Some(label_hint("demo-pagination")),
                }
                NavigationMenuRoot {
                    agent: Some(label_hint("demo-nav")),
                    NavigationMenuList {
                        NavigationMenuItem {
                            value: "docs",
                            NavigationMenuTrigger { "Docs" }
                        }
                    }
                }

                // DialogClose carries confirm gate without blocking DialogClose
                AlertDialogRoot {
                    default_open: true,
                    agent: Some(label_hint("demo-alert")),
                    DialogPortal {
                        DialogPopup {
                            DialogClose {
                                agent: Some(AgentHints {
                                    label: Some(String::from("confirm-delete")),
                                    confirm: Some(String::from("Delete permanently?")),
                                    ..Default::default()
                                }),
                                "Delete"
                            }
                            DialogClose {
                                agent: Some(label_hint("cancel-delete")),
                                "Cancel"
                            }
                        }
                    }
                }

                // Button press invokes on_press in headless VirtualDom
                Button {
                    agent: Some(label_hint("headless-btn")),
                    on_press: move |_| bp.set(bp.get() + 1),
                    "Press me"
                }

                // Slider set fires on_value_commit
                SliderRoot {
                    default_value: Some(SliderValue::Single(10.0)),
                    min: 0.0,
                    max: 100.0,
                    step: 5.0,
                    agent: Some(label_hint("commit-slider")),
                    on_value_commit: move |v| sc.borrow_mut().push(v),
                    div {}
                }

                // Read-only controls omit mutating actions -> UnknownAction
                FieldRoot {
                    read_only: true,
                    SelectRoot {
                        default_value: "x",
                        agent: Some(label_hint("ro-select")),
                        SelectItem { value: "x", "X" }
                    }
                }
                CalendarRoot {
                    read_only: true,
                    agent: Some(label_hint("ro-calendar")),
                }
                RatingGroupRoot {
                    read_only: true,
                    agent: Some(label_hint("ro-rating")),
                }
            }
        }
    }

    let mut dom = mount_with_props(
        ConcreteSurfaceApp,
        ConcreteSurfaceAppProps {
            bridge_slot: Rc::clone(&bridge_slot),
            btn_pressed: Rc::clone(&btn_pressed),
            slider_committed: Rc::clone(&slider_committed),
        },
    );
    // One extra flush so roving items/triggers settle into reveals.
    flush_vdom(&mut dom);

    let bridge = bridge_slot.borrow().clone().expect("bridge ready");
    let snap = bridge.registry_snapshot();

    // 1. OtpField defaults to secret: true and is redacted in Snapshot, Query, and Act diff.
    let pin = snap
        .components
        .iter()
        .find(|c| c.meta.label == "otp-pin")
        .expect("otp-pin registered");
    assert!(pin.meta.secret, "OtpField must default secret: true");
    assert_eq!(
        pin.snapshot.fields.get("value"),
        Some(&SnapshotValue::Text(String::from(REDACTED_PLACEHOLDER)))
    );

    let pin_query = match bridge.handle_request(AgentRequest::Query {
        target: TargetQuery::parse("otp-pin"),
    }) {
        AgentReply::Component(c) => c,
        other => panic!("expected Component for otp-pin, got {other:?}"),
    };
    assert_eq!(
        pin_query.snapshot.fields.get("value"),
        Some(&SnapshotValue::Text(String::from(REDACTED_PLACEHOLDER)))
    );

    let pin_act = bridge.handle_request(AgentRequest::Act {
        target: TargetQuery::parse("otp-pin"),
        call: ActionCall::with_args("set", args_one("value", SnapshotValue::text("9876"))),
    });
    match pin_act {
        AgentReply::Step(StepOutcome::Applied { diff, .. }) => {
            let serialized = oxidase::serde_json::to_string(&diff).expect("serialize diff");
            assert!(
                !serialized.contains("1234") && !serialized.contains("9876"),
                "secret OtpField values must never leak in Act diff: {serialized}"
            );
        }
        other => panic!("expected Applied for otp-pin set, got {other:?}"),
    }

    // 2. Tabs, Accordion, Collapsible, Pagination, NavigationMenu populate `reveals`.
    for label in [
        "demo-tabs",
        "demo-accordion",
        "demo-collapsible",
        "demo-pagination",
        "demo-nav",
    ] {
        let entry = snap
            .components
            .iter()
            .find(|c| c.meta.label == label)
            .unwrap_or_else(|| panic!("{label} registered"));
        assert!(
            !entry.meta.reveals.is_empty(),
            "{label} must populate non-empty reveals"
        );
    }

    // 3. DialogClose carries confirm gate without blocking DialogClose.
    let action_approval_id = match bridge.handle_request(AgentRequest::Act {
        target: TargetQuery::parse("confirm-delete"),
        call: ActionCall::new("press"),
    }) {
        AgentReply::Step(StepOutcome::NeedsApproval { approval_id, .. }) => approval_id,
        other => panic!("expected NeedsApproval for DialogClose, got {other:?}"),
    };
    let denied = bridge.resume_approval(action_approval_id, ApprovalDecision::Deny);
    assert!(matches!(
        denied,
        AgentReply::Step(StepOutcome::Denied { .. })
    ));

    let cancel_res = bridge.handle_request(AgentRequest::Act {
        target: TargetQuery::parse("cancel-delete"),
        call: ActionCall::new("press"),
    });
    assert!(
        matches!(cancel_res, AgentReply::Step(StepOutcome::Applied { .. })),
        "DialogClose must not be blocked by DialogClose confirm gate: {cancel_res:?}"
    );

    // 4. Button `press` invokes `on_press` in headless VirtualDom.
    let btn_res = bridge.handle_request(AgentRequest::Act {
        target: TargetQuery::parse("headless-btn"),
        call: ActionCall::new("press"),
    });
    assert!(matches!(
        btn_res,
        AgentReply::Step(StepOutcome::Applied { .. })
    ));
    assert_eq!(btn_pressed.get(), 1);

    // 5. Slider `set` fires `on_value_commit`.
    let slider_res = bridge.handle_request(AgentRequest::Act {
        target: TargetQuery::parse("commit-slider"),
        call: ActionCall::with_args("set", args_one("value", SnapshotValue::Float(45.0))),
    });
    assert!(matches!(
        slider_res,
        AgentReply::Step(StepOutcome::Applied { .. })
    ));
    assert_eq!(*slider_committed.borrow(), vec![SliderValue::Single(45.0)]);

    // 6. Read-only controls omit mutating actions (`AgentError::UnknownAction`).
    let ro_select_res = bridge.handle_request(AgentRequest::Act {
        target: TargetQuery::parse("ro-select"),
        call: ActionCall::with_args("set", args_one("value", SnapshotValue::text("y"))),
    });
    assert_eq!(ro_select_res, AgentReply::Error(AgentError::UnknownAction));

    let ro_cal_res = bridge.handle_request(AgentRequest::Act {
        target: TargetQuery::parse("ro-calendar"),
        call: ActionCall::with_args("set", args_one("value", SnapshotValue::text("2026-05-01"))),
    });
    assert_eq!(ro_cal_res, AgentReply::Error(AgentError::UnknownAction));

    let ro_rating_res = bridge.handle_request(AgentRequest::Act {
        target: TargetQuery::parse("ro-rating"),
        call: ActionCall::with_args("set", args_one("value", SnapshotValue::Float(4.0))),
    });
    assert_eq!(ro_rating_res, AgentReply::Error(AgentError::UnknownAction));
}

#[test]
fn agent_33_interactive_primitives_register_and_10_display_primitives_register_zero() {
    // Part A: Mount all interactive primitives inside <AgentProvider> and verify registration.
    let interactive_bridge: Rc<RefCell<Option<AgentBridgeHandle>>> = Rc::new(RefCell::new(None));

    #[component]
    fn AllInteractiveApp(bridge_slot: Rc<RefCell<Option<AgentBridgeHandle>>>) -> Element {
        let slot = Rc::clone(&bridge_slot);
        rsx! {
            AgentProvider {
                on_ready: move |h| {
                    *slot.borrow_mut() = Some(h);
                },
                AccordionRoot { agent: Some(label_hint("p-accordion")), div {} }
                AlertDialogRoot { agent: Some(label_hint("p-alert-dialog")), div {} }
                Button { agent: Some(label_hint("p-button")), "Btn" }
                CalendarRoot { agent: Some(label_hint("p-calendar")) }
                CheckboxRoot { agent: Some(label_hint("p-checkbox")), "Chk" }
                CollapsibleRoot { agent: Some(label_hint("p-collapsible")) }
                ComboboxRoot { agent: Some(label_hint("p-combobox")), div {} }
                CommandRoot { agent: Some(label_hint("p-command")) }
                ContextMenuRoot { agent: Some(label_hint("p-context-menu")), div {} }
                DateFieldRoot { agent: Some(label_hint("p-date-field")) }
                DatePickerRoot { agent: Some(label_hint("p-date-picker")) }
                DateRangeFieldRoot { agent: Some(label_hint("p-date-range-field")) }
                DateRangePickerRoot { agent: Some(label_hint("p-date-range-picker")) }
                DialogRoot { agent: Some(label_hint("p-dialog")), div {} }
                MenuRoot { agent: Some(label_hint("p-menu")), div {} }
                FieldRoot { invalid: true, agent: Some(label_hint("p-field")), div {} }
                PreviewCardRoot { agent: Some(label_hint("p-preview-card")), div {} }
                MenubarRoot { agent: Some(label_hint("p-menubar")), div {} }
                NavigationMenuRoot { agent: Some(label_hint("p-navigation-menu")), div {} }
                PaginationRoot { count: 20, per_page: 10, agent: Some(label_hint("p-pagination")) }
                OtpFieldRoot { agent: Some(label_hint("p-otp-field")) }
                PopoverRoot { agent: Some(label_hint("p-popover")), div {} }
                RadioGroupRoot { agent: Some(label_hint("p-radio-group")), div {} }
                RangeCalendarRoot { agent: Some(label_hint("p-range-calendar")) }
                RatingGroupRoot { agent: Some(label_hint("p-rating-group")) }
                SelectRoot { agent: Some(label_hint("p-select")), div {} }
                SliderRoot { agent: Some(label_hint("p-slider")), div {} }
                SwitchRoot { agent: Some(label_hint("p-switch")) }
                TabsRoot { agent: Some(label_hint("p-tabs")), div {} }
                TimeFieldRoot { agent: Some(label_hint("p-time-field")) }
                TimeRangeFieldRoot { agent: Some(label_hint("p-time-range-field")) }
                ToastRoot { id: ToastId(1), agent: Some(label_hint("p-toast")) }
                Toggle { agent: Some(label_hint("p-toggle")), "T" }
                ToggleGroupRoot { agent: Some(label_hint("p-toggle-group")), div {} }
                TooltipProvider {
                    TooltipRoot { agent: Some(label_hint("p-tooltip")), div {} }
                }
            }
        }
    }

    let _dom_interactive = mount_with_props(
        AllInteractiveApp,
        AllInteractiveAppProps {
            bridge_slot: Rc::clone(&interactive_bridge),
        },
    );
    let bridge = interactive_bridge.borrow().clone().expect("bridge ready");
    let snap = bridge.registry_snapshot();
    let registered_labels: BTreeSet<String> = snap
        .components
        .iter()
        .map(|c| c.meta.label.clone())
        .collect();

    let expected_interactive = [
        "p-accordion",
        "p-alert-dialog",
        "p-button",
        "p-calendar",
        "p-checkbox",
        "p-collapsible",
        "p-combobox",
        "p-command",
        "p-context-menu",
        "p-date-field",
        "p-date-picker",
        "p-date-range-field",
        "p-date-range-picker",
        "p-dialog",
        "p-menu",
        "p-field",
        "p-preview-card",
        "p-menubar",
        "p-navigation-menu",
        "p-pagination",
        "p-otp-field",
        "p-popover",
        "p-radio-group",
        "p-range-calendar",
        "p-rating-group",
        "p-select",
        "p-slider",
        "p-switch",
        "p-tabs",
        "p-time-field",
        "p-time-range-field",
        "p-toast",
        "p-toggle",
        "p-toggle-group",
        "p-tooltip",
    ];
    for label in expected_interactive {
        assert!(
            registered_labels.contains(label),
            "interactive primitive `{label}` must register an AgentSurface"
        );
    }
    assert!(
        snap.components.len() >= 33,
        "expected at least 33 registered interactive primitives, got {}",
        snap.components.len()
    );

    // Part B: Mount all 10 display/structural primitives inside <AgentProvider> -> 0 surfaces (S2-DIV-04).
    let display_bridge: Rc<RefCell<Option<AgentBridgeHandle>>> = Rc::new(RefCell::new(None));

    #[component]
    fn AllDisplayApp(bridge_slot: Rc<RefCell<Option<AgentBridgeHandle>>>) -> Element {
        let slot = Rc::clone(&bridge_slot);
        rsx! {
            AgentProvider {
                on_ready: move |h| {
                    *slot.borrow_mut() = Some(h);
                },
                AccessibleIcon { label: "Icon", span { "x" } }
                AspectRatio { ratio: 16.0 / 9.0, div {} }
                AvatarRoot { span { "AB" } }
                Label { "Field label" }
                Separator {}
                VisuallyHidden { "SR only" }
                ScrollAreaRoot { div {} }
                MeterRoot { value: 40.0 }
                ProgressRoot { value: Some(50.0) }
                ToolbarRoot { div {} }
            }
        }
    }

    let _dom_display = mount_with_props(
        AllDisplayApp,
        AllDisplayAppProps {
            bridge_slot: Rc::clone(&display_bridge),
        },
    );
    let disp_bridge = display_bridge
        .borrow()
        .clone()
        .expect("display bridge ready");
    assert!(
        disp_bridge.registry_snapshot().components.is_empty(),
        "10 display/structural primitives must register 0 agent surfaces (S2-DIV-04), got {:?}",
        disp_bridge.registry_snapshot().components
    );
}

#[test]
fn agent_webmcp_tool_list_strictly_exposes_three_tools_and_zero_bloat_fast_path() {
    // 1. WebMCP allowlist strictly exposes ["snapshot", "query", "act"] and excludes "resume_approval".
    assert_eq!(WEBMCP_TOOL_NAMES, ["snapshot", "query", "act"]);
    let webmcp_names: Vec<&str> = webmcp_tool_descriptors().iter().map(|d| d.name).collect();
    assert_eq!(webmcp_names, vec!["snapshot", "query", "act"]);
    assert!(!webmcp_names.contains(&"resume_approval"));

    // Trusted host descriptors include resume_approval, confirming explicit filtering.
    let all_names: Vec<&str> = agent_tool_descriptors().iter().map(|d| d.name).collect();
    assert!(all_names.contains(&"resume_approval"));

    // Mounting <AgentProvider webmcp: true> on host/native must not panic or fail with NoOpDocument.
    fn WebMcpEnabledApp() -> Element {
        rsx! {
            AgentProvider {
                webmcp: true,
                Button { "OK" }
            }
        }
    }
    let _dom_webmcp = mount_vdom(WebMcpEnabledApp);

    // 2. Zero-bloat fast path: mounting interactive primitives outside <AgentProvider> succeeds cleanly.
    let saw_bridge = Rc::new(Cell::new(true));

    #[component]
    fn NoProviderApp(saw_bridge: Rc<Cell<bool>>) -> Element {
        saw_bridge.set(use_agent_bridge().is_some());
        rsx! {
            Button { "No provider" }
            DialogRoot { div {} }
            SwitchRoot {}
            SliderRoot { div {} }
            TabsRoot { div {} }
            AccordionRoot { div {} }
            SelectRoot { div {} }
            OtpFieldRoot {}
            PopoverRoot { div {} }
            TooltipProvider {
                TooltipRoot { div {} }
            }
        }
    }

    let _dom_no_provider = mount_with_props(
        NoProviderApp,
        NoProviderAppProps {
            saw_bridge: Rc::clone(&saw_bridge),
        },
    );
    assert!(
        !saw_bridge.get(),
        "use_agent_bridge() must be None outside AgentProvider"
    );
}

// ============================================================================
// 3. Dev-Only Diagnostics
// ============================================================================
