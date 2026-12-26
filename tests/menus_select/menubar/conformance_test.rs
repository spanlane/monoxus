//! Archetype 1 (ScrollableList) conformance tests for `Menubar`.

use blitz_test_harness::Harness;
use dioxus::prelude::*;
use dioxus_native_dom::DioxusDocument;
use keyboard_types::{Code, Key, NamedKey};
use monoxus::{Menu, Menubar};

use crate::common::conformance::scrollable_list::{
    ActiveItemAttr, ScrollableListControlledSpec, ScrollableListSpec,
    declare_scrollable_list_conformance_tests,
};
use crate::common::native_fixture::*;

fn menubar_conformance_app() -> Element {
    let items: Vec<(String, bool)> = (0..12)
        .map(|i| (format!("item-{i:02}"), i == 2))
        .collect();
    rsx! {
        div {
            style: "padding: 40px; width: 640px; height: 480px;",
            Menubar {
                id: Some("mb-conf".to_string()),
                modal: false,
                Menu {
                    Menu::Trigger {
                        id: Some("mb-conf-trigger".to_string()),
                        style: Some("width: 80px; height: 32px;".to_string()),
                        "File"
                    }
                    Menu::Portal {
                        Menu::Positioner {
                            id: Some("mb-conf-pos".to_string()),
                            style: Some("scale: 0.98;".to_string()),
                            Menu::Popup {
                                id: Some("mb-conf-popup".to_string()),
                                style: Some(
                                    "width: 180px; height: 160px; overflow: auto; padding: 4px; scroll-padding-block: 24px; box-sizing: border-box;"
                                        .to_string(),
                                ),
                                for (val, disabled) in items {
                                    Menu::Item {
                                        key: "{val}",
                                        id: Some(format!("mb-conf-{val}")),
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
                Menu {
                    Menu::Trigger {
                        id: Some("mb-conf-edit-trigger".to_string()),
                        style: Some("width: 80px; height: 32px;".to_string()),
                        "Edit"
                    }
                    Menu::Portal {
                        Menu::Positioner {
                            Menu::Popup {
                                id: Some("mb-conf-edit-popup".to_string()),
                                Menu::Item { "Cut" }
                            }
                        }
                    }
                }
            }
        }
    }
}

fn menubar_controlled_app() -> Element {
    let mut open = use_signal(|| false);
    let mut changes = use_signal(|| 0usize);
    rsx! {
        div {
            style: "padding: 24px; display: flex; flex-direction: column; gap: 12px;",
            button {
                id: "mb-ctrl-open",
                style: "width: 80px; height: 24px;",
                onclick: move |_| open.set(true),
                "Open"
            }
            button {
                id: "mb-ctrl-close",
                style: "width: 80px; height: 24px;",
                onclick: move |_| open.set(false),
                "Close"
            }
            span { id: "mb-ctrl-count", "{changes}" }
            Menubar {
                id: Some("mb-ctrl".to_string()),
                on_value_change: move |_next: String| {
                    changes += 1;
                },
                modal: false,
                Menu {
                    open: Some(open()),
                    on_open_change: move |next| {
                        changes += 1;
                        open.set(next);
                    },
                    Menu::Trigger {
                        id: Some("mb-ctrl-trigger".to_string()),
                        style: Some("width: 80px; height: 28px;".to_string()),
                        "File"
                    }
                    Menu::Portal {
                        Menu::Positioner {
                            Menu::Popup {
                                id: Some("mb-ctrl-popup".to_string()),
                                Menu::Item { "New" }
                            }
                        }
                    }
                }
            }
            Menubar {
                id: Some("mb-unctrl".to_string()),
                default_value: Some(String::new()),
                modal: false,
                Menu {
                    Menu::Trigger {
                        id: Some("mb-unctrl-trigger".to_string()),
                        style: Some("width: 80px; height: 28px;".to_string()),
                        "File"
                    }
                    Menu::Portal {
                        Menu::Positioner {
                            Menu::Popup {
                                id: Some("mb-unctrl-popup".to_string()),
                                Menu::Item { "New" }
                            }
                        }
                    }
                }
            }
        }
    }
}

fn open_menubar(harness: &mut Harness<DioxusDocument>) {
    focus_node(harness, "#mb-conf-trigger");
    click_and_pump(harness, "#mb-conf-trigger");
    for _ in 0..4 {
        advance_frame_and_pump(harness, 0.02);
    }
}

fn open_menubar_arrow_up(harness: &mut Harness<DioxusDocument>) {
    focus_node(harness, "#mb-conf-trigger");
    send_key_and_pump(harness, Key::Named(NamedKey::ArrowUp), Code::ArrowUp);
    for _ in 0..4 {
        advance_frame_and_pump(harness, 0.02);
    }
}

fn open_uncontrolled_menubar(harness: &mut Harness<DioxusDocument>) {
    click_and_pump(harness, "#mb-unctrl-trigger");
}

fn menubar_spec() -> ScrollableListSpec {
    ScrollableListSpec {
        component: "menubar",
        app: menubar_conformance_app,
        open: open_menubar,
        arrow_up_open: Some(open_menubar_arrow_up),
        trigger_sel: "#mb-conf-trigger",
        popup_sel: "#mb-conf-popup",
        list_role_sel: "#mb-conf-popup",
        scroll_container_sel: "#mb-conf-popup",
        scroll_padding_y: 24.0,
        down_steps_for_scroll: 7,
        up_steps_for_scroll: 4,
        item_sel: "#mb-conf-popup [role=\"menuitem\"]",
        first_enabled_item_sel: "#mb-conf-item-00",
        disabled_item_sel: "#mb-conf-item-02",
        after_disabled_item_sel: "#mb-conf-item-03",
        last_enabled_item_sel: "#mb-conf-item-11",
        supports_home_end: true,
        expected_list_role: "menu",
        expected_item_role: "menuitem",
        active_attr: ActiveItemAttr::DataHighlighted,
        trigger_has_aria_expanded: true,
        focus_return_id: "mb-conf-trigger",
        outside_point: (5.0, 5.0),
        reopen_expected_item_sel: None,
        controlled: ScrollableListControlledSpec {
            app: menubar_controlled_app,
            controlled_popup_sel: "#mb-ctrl-popup",
            controlled_open_btn: "#mb-ctrl-open",
            controlled_close_btn: "#mb-ctrl-close",
            controlled_change_count_sel: "#mb-ctrl-count",
            uncontrolled_popup_sel: "#mb-unctrl-popup",
            open_uncontrolled: open_uncontrolled_menubar,
        },
    }
}

declare_scrollable_list_conformance_tests!(menubar_spec);
