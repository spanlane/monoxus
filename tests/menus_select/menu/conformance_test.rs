//! Archetype 1 (ScrollableList) conformance tests for `Menu`.

use blitz_test_harness::Harness;
use dioxus::prelude::*;
use dioxus_native_dom::DioxusDocument;
use keyboard_types::{Code, Key, NamedKey};
use monoxus::Menu;

use crate::common::conformance::scrollable_list::{
    ActiveItemAttr, ScrollableListControlledSpec, ScrollableListSpec,
    declare_scrollable_list_conformance_tests,
};
use crate::common::native_fixture::*;

fn menu_conformance_app() -> Element {
    let items: Vec<(String, bool)> = (0..12)
        .map(|i| (format!("item-{i:02}"), i == 2))
        .collect();
    rsx! {
        div {
            style: "padding: 40px; width: 640px; height: 480px;",
            Menu {
                modal: false,
                Menu::Trigger {
                    id: Some("menu-conf-trigger".to_string()),
                    style: Some("width: 140px; height: 32px;".to_string()),
                    "Menu"
                }
                Menu::Portal {
                    Menu::Positioner {
                        id: Some("menu-conf-pos".to_string()),
                        style: Some("scale: 0.98;".to_string()),
                        Menu::Popup {
                            id: Some("menu-conf-popup".to_string()),
                            style: Some(
                                "width: 180px; height: 160px; overflow: auto; padding: 4px; scroll-padding-block: 24px; box-sizing: border-box;"
                                    .to_string(),
                            ),
                            for (val, disabled) in items {
                                Menu::Item {
                                    key: "{val}",
                                    id: Some(format!("menu-conf-{val}")),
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

fn menu_controlled_app() -> Element {
    let mut open = use_signal(|| false);
    let mut changes = use_signal(|| 0usize);
    rsx! {
        div {
            style: "padding: 24px; display: flex; flex-direction: column; gap: 12px;",
            button {
                id: "menu-ctrl-open",
                style: "width: 80px; height: 24px;",
                onclick: move |_| open.set(true),
                "Open"
            }
            button {
                id: "menu-ctrl-close",
                style: "width: 80px; height: 24px;",
                onclick: move |_| open.set(false),
                "Close"
            }
            span { id: "menu-ctrl-count", "{changes}" }
            Menu {
                open: Some(open()),
                on_open_change: move |next| {
                    changes += 1;
                    open.set(next);
                },
                modal: false,
                Menu::Trigger {
                    id: Some("menu-ctrl-trigger".to_string()),
                    style: Some("width: 120px; height: 28px;".to_string()),
                    "Controlled"
                }
                Menu::Portal {
                    Menu::Positioner {
                        Menu::Popup {
                            id: Some("menu-ctrl-popup".to_string()),
                            Menu::Item { "One" }
                        }
                    }
                }
            }
            Menu {
                default_open: false,
                modal: false,
                Menu::Trigger {
                    id: Some("menu-unctrl-trigger".to_string()),
                    style: Some("width: 120px; height: 28px;".to_string()),
                    "Uncontrolled"
                }
                Menu::Portal {
                    Menu::Positioner {
                        Menu::Popup {
                            id: Some("menu-unctrl-popup".to_string()),
                            Menu::Item { "One" }
                        }
                    }
                }
            }
        }
    }
}

fn open_menu(harness: &mut Harness<DioxusDocument>) {
    focus_node(harness, "#menu-conf-trigger");
    click_and_pump(harness, "#menu-conf-trigger");
    for _ in 0..4 {
        advance_frame_and_pump(harness, 0.02);
    }
}

fn open_menu_arrow_up(harness: &mut Harness<DioxusDocument>) {
    focus_node(harness, "#menu-conf-trigger");
    send_key_and_pump(harness, Key::Named(NamedKey::ArrowUp), Code::ArrowUp);
    for _ in 0..4 {
        advance_frame_and_pump(harness, 0.02);
    }
}

fn open_uncontrolled_menu(harness: &mut Harness<DioxusDocument>) {
    click_and_pump(harness, "#menu-unctrl-trigger");
}

fn menu_spec() -> ScrollableListSpec {
    ScrollableListSpec {
        component: "menu",
        app: menu_conformance_app,
        open: open_menu,
        arrow_up_open: Some(open_menu_arrow_up),
        trigger_sel: "#menu-conf-trigger",
        popup_sel: "#menu-conf-popup",
        list_role_sel: "#menu-conf-popup",
        scroll_container_sel: "#menu-conf-popup",
        scroll_padding_y: 24.0,
        down_steps_for_scroll: 7,
        up_steps_for_scroll: 4,
        item_sel: "#menu-conf-popup [role=\"menuitem\"]",
        first_enabled_item_sel: "#menu-conf-item-00",
        disabled_item_sel: "#menu-conf-item-02",
        after_disabled_item_sel: "#menu-conf-item-03",
        last_enabled_item_sel: "#menu-conf-item-11",
        supports_home_end: true,
        expected_list_role: "menu",
        expected_item_role: "menuitem",
        active_attr: ActiveItemAttr::DataHighlighted,
        trigger_has_aria_expanded: true,
        focus_return_id: "menu-conf-trigger",
        outside_point: (5.0, 5.0),
        reopen_expected_item_sel: None,
        controlled: ScrollableListControlledSpec {
            app: menu_controlled_app,
            controlled_popup_sel: "#menu-ctrl-popup",
            controlled_open_btn: "#menu-ctrl-open",
            controlled_close_btn: "#menu-ctrl-close",
            controlled_change_count_sel: "#menu-ctrl-count",
            uncontrolled_popup_sel: "#menu-unctrl-popup",
            open_uncontrolled: open_uncontrolled_menu,
        },
    }
}

declare_scrollable_list_conformance_tests!(menu_spec);
