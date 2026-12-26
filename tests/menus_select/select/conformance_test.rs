//! Archetype 1 (ScrollableList) conformance tests for `Select`.

use blitz_test_harness::Harness;
use dioxus::prelude::*;
use dioxus_native_dom::DioxusDocument;
use monoxus::Select;

use crate::common::conformance::scrollable_list::{
    ActiveItemAttr, ScrollableListControlledSpec, ScrollableListSpec,
    declare_scrollable_list_conformance_tests,
};
use crate::common::native_fixture::*;

fn select_conformance_app() -> Element {
    let items: Vec<(String, bool)> = (0..12)
        .map(|i| (format!("opt-{i:02}"), i == 2))
        .collect();
    rsx! {
        div {
            style: "padding: 40px; width: 640px; height: 480px;",
            Select {
                id: Some("sel-conf".to_string()),
                modal: false,
                Select::Trigger {
                    id: Some("sel-conf-trigger".to_string()),
                    style: Some("width: 180px; height: 32px;".to_string()),
                    "Pick"
                }
                Select::Portal {
                    Select::Positioner {
                        id: Some("sel-conf-pos".to_string()),
                        align_item_with_trigger: false,
                        Select::Popup {
                            id: Some("sel-conf-popup".to_string()),
                            style: Some("width: 180px; height: 160px; scale: 0.98;".to_string()),
                            Select::List {
                                id: Some("sel-conf-list".to_string()),
                                style: Some(
                                    "width: 180px; height: 160px; overflow: auto; padding: 4px; scroll-padding-block: 24px; box-sizing: border-box;"
                                        .to_string(),
                                ),
                                for (val, disabled) in items {
                                    Select::Item {
                                        key: "{val}",
                                        id: Some(format!("sel-conf-{val}")),
                                        value: val.clone(),
                                        disabled,
                                        style: Some(
                                            "width: 280px; height: 32px; box-sizing: border-box; flex-shrink: 0;"
                                                .to_string(),
                                        ),
                                        "{val}"
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

fn select_controlled_app() -> Element {
    let mut open = use_signal(|| false);
    let mut changes = use_signal(|| 0usize);
    rsx! {
        div {
            style: "padding: 24px; display: flex; flex-direction: column; gap: 12px;",
            button {
                id: "sel-ctrl-open",
                style: "width: 80px; height: 24px;",
                onclick: move |_| open.set(true),
                "Open"
            }
            button {
                id: "sel-ctrl-close",
                style: "width: 80px; height: 24px;",
                onclick: move |_| open.set(false),
                "Close"
            }
            span { id: "sel-ctrl-count", "{changes}" }
            Select {
                id: Some("sel-ctrl".to_string()),
                open: open(),
                on_open_change: move |next| {
                    changes += 1;
                    open.set(next);
                },
                modal: false,
                Select::Trigger {
                    id: Some("sel-ctrl-trigger".to_string()),
                    style: Some("width: 140px; height: 28px;".to_string()),
                    "Controlled"
                }
                Select::Portal {
                    Select::Positioner {
                        align_item_with_trigger: false,
                        Select::Popup {
                            id: Some("sel-ctrl-popup".to_string()),
                            Select::List {
                                Select::Item { value: "a".to_string(), "Alpha" }
                            }
                        }
                    }
                }
            }
            Select {
                id: Some("sel-unctrl".to_string()),
                default_open: false,
                modal: false,
                Select::Trigger {
                    id: Some("sel-unctrl-trigger".to_string()),
                    style: Some("width: 140px; height: 28px;".to_string()),
                    "Uncontrolled"
                }
                Select::Portal {
                    Select::Positioner {
                        align_item_with_trigger: false,
                        Select::Popup {
                            id: Some("sel-unctrl-popup".to_string()),
                            Select::List {
                                Select::Item { value: "a".to_string(), "Alpha" }
                            }
                        }
                    }
                }
            }
        }
    }
}

fn open_select(harness: &mut Harness<DioxusDocument>) {
    focus_node(harness, "#sel-conf-trigger");
    click_and_pump(harness, "#sel-conf-trigger");
    for _ in 0..4 {
        advance_frame_and_pump(harness, 0.02);
    }
    focus_node(harness, "#sel-conf-list");
}

fn open_uncontrolled_select(harness: &mut Harness<DioxusDocument>) {
    click_and_pump(harness, "#sel-unctrl-trigger");
}

fn select_spec() -> ScrollableListSpec {
    ScrollableListSpec {
        component: "select",
        app: select_conformance_app,
        open: open_select,
        arrow_up_open: None,
        trigger_sel: "#sel-conf-trigger",
        popup_sel: "#sel-conf-popup",
        list_role_sel: "#sel-conf-list",
        scroll_container_sel: "#sel-conf-list",
        scroll_padding_y: 24.0,
        down_steps_for_scroll: 7,
        up_steps_for_scroll: 4,
        item_sel: "#sel-conf-list [role=\"option\"]",
        first_enabled_item_sel: "#sel-conf-opt-00",
        disabled_item_sel: "#sel-conf-opt-02",
        after_disabled_item_sel: "#sel-conf-opt-03",
        last_enabled_item_sel: "#sel-conf-opt-11",
        supports_home_end: true,
        expected_list_role: "listbox",
        expected_item_role: "option",
        active_attr: ActiveItemAttr::DataHighlighted,
        trigger_has_aria_expanded: true,
        focus_return_id: "sel-conf-trigger",
        outside_point: (5.0, 5.0),
        reopen_expected_item_sel: None,
        controlled: ScrollableListControlledSpec {
            app: select_controlled_app,
            controlled_popup_sel: "#sel-ctrl-popup",
            controlled_open_btn: "#sel-ctrl-open",
            controlled_close_btn: "#sel-ctrl-close",
            controlled_change_count_sel: "#sel-ctrl-count",
            uncontrolled_popup_sel: "#sel-unctrl-popup",
            open_uncontrolled: open_uncontrolled_select,
        },
    }
}

declare_scrollable_list_conformance_tests!(select_spec);
