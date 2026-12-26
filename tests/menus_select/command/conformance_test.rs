//! Archetype 1 (ScrollableList) conformance tests for `Command`.

use blitz_test_harness::Harness;
use dioxus::prelude::*;
use dioxus_native_dom::DioxusDocument;
use monoxus::Command;

use crate::common::conformance::scrollable_list::{
    ActiveItemAttr, ScrollableListControlledSpec, ScrollableListSpec,
    declare_scrollable_list_conformance_tests,
};
use crate::common::native_fixture::*;

fn command_conformance_app() -> Element {
    let mut open = use_signal(|| false);
    let items: Vec<(String, bool)> = (0..12)
        .map(|i| (format!("item-{i:02}"), i == 2))
        .collect();
    rsx! {
        div {
            style: "padding: 40px; width: 640px; height: 480px;",
            button {
                id: "cmd-conf-open-btn",
                style: "width: 140px; height: 32px;",
                onclick: move |_| open.set(true),
                "Open Command"
            }
            Command::Dialog {
                id: Some("cmd-conf".to_string()),
                content_id: Some("cmd-conf-popup".to_string()),
                open: Some(open()),
                on_open_change: move |next| open.set(next),
                content_style: Some("width: 220px; scale: 0.98;".to_string()),
                Command::Input {
                    id: Some("cmd-conf-input".to_string()),
                    style: Some("width: 200px; height: 28px;".to_string()),
                }
                Command::List {
                    id: Some("cmd-conf-list".to_string()),
                    style: Some(
                        "width: 200px; height: 160px; overflow: auto; padding: 4px; scroll-padding-block: 24px; box-sizing: border-box;"
                            .to_string(),
                    ),
                    for (val, disabled) in items {
                        Command::Item {
                            key: "{val}",
                            id: Some(format!("cmd-conf-{val}")),
                            value: val.clone(),
                            disabled,
                            style: Some(
                                "width: 320px; height: 32px; box-sizing: border-box; flex-shrink: 0;"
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

fn command_controlled_app() -> Element {
    let mut open = use_signal(|| false);
    let mut changes = use_signal(|| 0usize);
    let mut unctrl_open = use_signal(|| false);
    rsx! {
        div {
            style: "padding: 24px; display: flex; flex-direction: column; gap: 12px;",
            button {
                id: "cmd-ctrl-open",
                style: "width: 80px; height: 24px;",
                onclick: move |_| open.set(true),
                "Open"
            }
            button {
                id: "cmd-ctrl-close",
                style: "width: 80px; height: 24px;",
                onclick: move |_| open.set(false),
                "Close"
            }
            span { id: "cmd-ctrl-count", "{changes}" }
            Command::Dialog {
                id: Some("cmd-ctrl".to_string()),
                open: Some(open()),
                on_open_change: move |next| {
                    changes += 1;
                    open.set(next);
                },
                Command::Input { id: Some("cmd-ctrl-input".to_string()) }
                Command::List {
                    id: Some("cmd-ctrl-popup".to_string()),
                    Command::Item { value: "one".to_string(), "One" }
                }
            }
            button {
                id: "cmd-unctrl-trigger",
                style: "width: 120px; height: 28px;",
                onclick: move |_| unctrl_open.set(true),
                "Open Uncontrolled"
            }
            if unctrl_open() {
                Command::Dialog {
                    id: Some("cmd-unctrl".to_string()),
                    default_open: true,
                    on_open_change: move |next: bool| {
                        if !next {
                            unctrl_open.set(false);
                        }
                    },
                    Command::Input { id: Some("cmd-unctrl-input".to_string()) }
                    Command::List {
                        id: Some("cmd-unctrl-popup".to_string()),
                        Command::Item { value: "one".to_string(), "One" }
                    }
                }
            }
        }
    }
}

fn open_command(harness: &mut Harness<DioxusDocument>) {
    focus_node(harness, "#cmd-conf-open-btn");
    click_and_pump(harness, "#cmd-conf-open-btn");
    for _ in 0..4 {
        advance_frame_and_pump(harness, 0.02);
    }
    focus_node(harness, "#cmd-conf-input");
}

fn open_uncontrolled_command(harness: &mut Harness<DioxusDocument>) {
    click_and_pump(harness, "#cmd-unctrl-trigger");
    for _ in 0..4 {
        advance_frame_and_pump(harness, 0.02);
    }
}

fn command_spec() -> ScrollableListSpec {
    ScrollableListSpec {
        component: "command",
        app: command_conformance_app,
        open: open_command,
        arrow_up_open: None,
        trigger_sel: "#cmd-conf-open-btn",
        popup_sel: "#cmd-conf-popup",
        list_role_sel: "#cmd-conf-list",
        scroll_container_sel: "#cmd-conf-list",
        scroll_padding_y: 24.0,
        down_steps_for_scroll: 7,
        up_steps_for_scroll: 4,
        item_sel: "#cmd-conf-list [role=\"option\"]",
        first_enabled_item_sel: "#cmd-conf-item-00",
        disabled_item_sel: "#cmd-conf-item-02",
        after_disabled_item_sel: "#cmd-conf-item-03",
        last_enabled_item_sel: "#cmd-conf-item-11",
        supports_home_end: true,
        expected_list_role: "listbox",
        expected_item_role: "option",
        active_attr: ActiveItemAttr::DataSelected,
        trigger_has_aria_expanded: false,
        focus_return_id: "cmd-conf-open-btn",
        outside_point: (5.0, 5.0),
        reopen_expected_item_sel: None,
        controlled: ScrollableListControlledSpec {
            app: command_controlled_app,
            controlled_popup_sel: "#cmd-ctrl-popup",
            controlled_open_btn: "#cmd-ctrl-open",
            controlled_close_btn: "#cmd-ctrl-close",
            controlled_change_count_sel: "#cmd-ctrl-count",
            uncontrolled_popup_sel: "#cmd-unctrl-popup",
            open_uncontrolled: open_uncontrolled_command,
        },
    }
}

declare_scrollable_list_conformance_tests!(command_spec);
