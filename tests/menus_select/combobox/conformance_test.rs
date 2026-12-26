//! Archetype 1 (ScrollableList) conformance tests for `Combobox`.

use blitz_test_harness::Harness;
use dioxus::prelude::*;
use dioxus_native_dom::DioxusDocument;
use monoxus::Combobox;

use crate::common::conformance::scrollable_list::{
    ActiveItemAttr, ScrollableListControlledSpec, ScrollableListSpec,
    declare_scrollable_list_conformance_tests,
};
use crate::common::native_fixture::*;

fn combobox_conformance_app() -> Element {
    let items: Vec<(String, bool)> = (0..12)
        .map(|i| (format!("opt-{i:02}"), i == 2))
        .collect();
    rsx! {
        div {
            style: "padding: 40px; width: 640px; height: 480px;",
            Combobox {
                id: Some("cbx-conf".to_string()),
                modal: false,
                Combobox::Input {
                    id: Some("cbx-conf-input".to_string()),
                    style: Some("width: 140px; height: 32px;".to_string()),
                }
                Combobox::Trigger {
                    id: Some("cbx-conf-trigger".to_string()),
                    style: Some("width: 40px; height: 32px;".to_string()),
                    "v"
                }
                Combobox::Portal {
                    Combobox::Positioner {
                        id: Some("cbx-conf-pos".to_string()),
                        Combobox::Popup {
                            id: Some("cbx-conf-popup".to_string()),
                            style: Some("width: 180px; height: 160px; scale: 0.98;".to_string()),
                            Combobox::List {
                                id: Some("cbx-conf-list".to_string()),
                                style: Some(
                                    "width: 180px; height: 160px; overflow: auto; padding: 4px; scroll-padding-block: 24px; box-sizing: border-box;"
                                        .to_string(),
                                ),
                                for (val, disabled) in items {
                                    Combobox::Item {
                                        key: "{val}",
                                        id: Some(format!("cbx-conf-{val}")),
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

fn combobox_controlled_app() -> Element {
    let mut open = use_signal(|| false);
    let mut changes = use_signal(|| 0usize);
    rsx! {
        div {
            style: "padding: 24px; display: flex; flex-direction: column; gap: 12px;",
            button {
                id: "cbx-ctrl-open",
                style: "width: 80px; height: 24px;",
                onclick: move |_| open.set(true),
                "Open"
            }
            button {
                id: "cbx-ctrl-close",
                style: "width: 80px; height: 24px;",
                onclick: move |_| open.set(false),
                "Close"
            }
            span { id: "cbx-ctrl-count", "{changes}" }
            Combobox {
                id: Some("cbx-ctrl".to_string()),
                open: Some(open()),
                on_open_change: move |next| {
                    changes += 1;
                    open.set(next);
                },
                modal: false,
                Combobox::Input {
                    id: Some("cbx-ctrl-input".to_string()),
                    style: Some("width: 140px; height: 28px;".to_string()),
                }
                Combobox::Portal {
                    Combobox::Positioner {
                        Combobox::Popup {
                            id: Some("cbx-ctrl-popup".to_string()),
                            Combobox::List {
                                Combobox::Item { value: "a".to_string(), "Alpha" }
                            }
                        }
                    }
                }
            }
            Combobox {
                id: Some("cbx-unctrl".to_string()),
                default_open: false,
                modal: false,
                Combobox::Input {
                    id: Some("cbx-unctrl-input".to_string()),
                    style: Some("width: 140px; height: 28px;".to_string()),
                }
                Combobox::Trigger {
                    id: Some("cbx-unctrl-trigger".to_string()),
                    style: Some("width: 40px; height: 28px;".to_string()),
                    "v"
                }
                Combobox::Portal {
                    Combobox::Positioner {
                        Combobox::Popup {
                            id: Some("cbx-unctrl-popup".to_string()),
                            Combobox::List {
                                Combobox::Item { value: "a".to_string(), "Alpha" }
                            }
                        }
                    }
                }
            }
        }
    }
}

fn open_combobox(harness: &mut Harness<DioxusDocument>) {
    click_and_pump(harness, "#cbx-conf-trigger");
    for _ in 0..4 {
        advance_frame_and_pump(harness, 0.02);
    }
    focus_node(harness, "#cbx-conf-input");
}

fn open_uncontrolled_combobox(harness: &mut Harness<DioxusDocument>) {
    click_and_pump(harness, "#cbx-unctrl-trigger");
    focus_node(harness, "#cbx-unctrl-input");
}

fn combobox_spec() -> ScrollableListSpec {
    ScrollableListSpec {
        component: "combobox",
        app: combobox_conformance_app,
        open: open_combobox,
        arrow_up_open: None,
        trigger_sel: "#cbx-conf-input",
        popup_sel: "#cbx-conf-popup",
        list_role_sel: "#cbx-conf-list",
        scroll_container_sel: "#cbx-conf-list",
        scroll_padding_y: 24.0,
        down_steps_for_scroll: 7,
        up_steps_for_scroll: 4,
        item_sel: "#cbx-conf-list [role=\"option\"]",
        first_enabled_item_sel: "#cbx-conf-opt-00",
        disabled_item_sel: "#cbx-conf-opt-02",
        after_disabled_item_sel: "#cbx-conf-opt-03",
        last_enabled_item_sel: "#cbx-conf-opt-11",
        supports_home_end: false,
        expected_list_role: "listbox",
        expected_item_role: "option",
        active_attr: ActiveItemAttr::DataHighlighted,
        trigger_has_aria_expanded: true,
        focus_return_id: "cbx-conf-input",
        outside_point: (5.0, 5.0),
        reopen_expected_item_sel: None,
        controlled: ScrollableListControlledSpec {
            app: combobox_controlled_app,
            controlled_popup_sel: "#cbx-ctrl-popup",
            controlled_open_btn: "#cbx-ctrl-open",
            controlled_close_btn: "#cbx-ctrl-close",
            controlled_change_count_sel: "#cbx-ctrl-count",
            uncontrolled_popup_sel: "#cbx-unctrl-popup",
            open_uncontrolled: open_uncontrolled_combobox,
        },
    }
}

declare_scrollable_list_conformance_tests!(combobox_spec);
