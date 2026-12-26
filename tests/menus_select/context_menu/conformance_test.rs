//! Archetype 1 (ScrollableList) conformance tests for `ContextMenu`.

use blitz_test_harness::Harness;
use dioxus::prelude::*;
use dioxus_native_dom::DioxusDocument;
use monoxus::ContextMenu;

use crate::common::conformance::scrollable_list::{
    ActiveItemAttr, ScrollableListControlledSpec, ScrollableListSpec,
    declare_scrollable_list_conformance_tests,
};
use crate::common::native_fixture::*;

fn context_menu_conformance_app() -> Element {
    let items: Vec<(String, bool)> = (0..12)
        .map(|i| (format!("item-{i:02}"), i == 2))
        .collect();
    rsx! {
        div {
            style: "padding: 40px; width: 640px; height: 480px; display: flex; flex-direction: column; gap: 12px;",
            button {
                id: "cm-conf-pre-focus",
                style: "width: 120px; height: 28px;",
                "Pre-Focus"
            }
            ContextMenu {
                modal: false,
                ContextMenu::Trigger {
                    id: Some("cm-conf-trigger".to_string()),
                    style: Some("width: 200px; height: 80px;".to_string()),
                    "Right Click Target"
                }
                ContextMenu::Portal {
                    ContextMenu::Positioner {
                        id: Some("cm-conf-pos".to_string()),
                        style: Some("scale: 0.98;".to_string()),
                        ContextMenu::Popup {
                            id: Some("cm-conf-popup".to_string()),
                            style: Some(
                                "width: 180px; height: 160px; overflow: auto; padding: 4px; scroll-padding-block: 24px; box-sizing: border-box;"
                                    .to_string(),
                            ),
                            for (val, disabled) in items {
                                ContextMenu::Item {
                                    key: "{val}",
                                    id: Some(format!("cm-conf-{val}")),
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

fn context_menu_controlled_app() -> Element {
    let mut open = use_signal(|| false);
    let mut changes = use_signal(|| 0usize);
    rsx! {
        div {
            style: "padding: 24px; display: flex; flex-direction: column; gap: 12px;",
            button {
                id: "cm-ctrl-open",
                style: "width: 80px; height: 24px;",
                onclick: move |_| open.set(true),
                "Open"
            }
            button {
                id: "cm-ctrl-close",
                style: "width: 80px; height: 24px;",
                onclick: move |_| open.set(false),
                "Close"
            }
            span { id: "cm-ctrl-count", "{changes}" }
            ContextMenu {
                open: Some(open()),
                on_open_change: move |next| {
                    changes += 1;
                    open.set(next);
                },
                modal: false,
                ContextMenu::Trigger {
                    id: Some("cm-ctrl-trigger".to_string()),
                    style: Some("width: 140px; height: 40px;".to_string()),
                    "Controlled"
                }
                ContextMenu::Portal {
                    ContextMenu::Positioner {
                        ContextMenu::Popup {
                            id: Some("cm-ctrl-popup".to_string()),
                            ContextMenu::Item { "One" }
                        }
                    }
                }
            }
            ContextMenu {
                default_open: false,
                modal: false,
                ContextMenu::Trigger {
                    id: Some("cm-unctrl-trigger".to_string()),
                    style: Some("width: 140px; height: 40px;".to_string()),
                    "Uncontrolled"
                }
                ContextMenu::Portal {
                    ContextMenu::Positioner {
                        ContextMenu::Popup {
                            id: Some("cm-unctrl-popup".to_string()),
                            ContextMenu::Item { "One" }
                        }
                    }
                }
            }
        }
    }
}

fn open_context_menu(harness: &mut Harness<DioxusDocument>) {
    focus_node(harness, "#cm-conf-pre-focus");
    right_click_and_pump(harness, "#cm-conf-trigger");
    for _ in 0..4 {
        advance_frame_and_pump(harness, 0.02);
    }
}

fn open_uncontrolled_context_menu(harness: &mut Harness<DioxusDocument>) {
    right_click_and_pump(harness, "#cm-unctrl-trigger");
}

fn context_menu_spec() -> ScrollableListSpec {
    ScrollableListSpec {
        component: "context_menu",
        app: context_menu_conformance_app,
        open: open_context_menu,
        arrow_up_open: None,
        trigger_sel: "#cm-conf-trigger",
        popup_sel: "#cm-conf-popup",
        list_role_sel: "#cm-conf-popup",
        scroll_container_sel: "#cm-conf-popup",
        scroll_padding_y: 24.0,
        down_steps_for_scroll: 7,
        up_steps_for_scroll: 4,
        item_sel: "#cm-conf-popup [role=\"menuitem\"]",
        first_enabled_item_sel: "#cm-conf-item-00",
        disabled_item_sel: "#cm-conf-item-02",
        after_disabled_item_sel: "#cm-conf-item-03",
        last_enabled_item_sel: "#cm-conf-item-11",
        supports_home_end: true,
        expected_list_role: "menu",
        expected_item_role: "menuitem",
        active_attr: ActiveItemAttr::DataHighlighted,
        trigger_has_aria_expanded: false,
        focus_return_id: "cm-conf-pre-focus",
        outside_point: (5.0, 5.0),
        reopen_expected_item_sel: None,
        controlled: ScrollableListControlledSpec {
            app: context_menu_controlled_app,
            controlled_popup_sel: "#cm-ctrl-popup",
            controlled_open_btn: "#cm-ctrl-open",
            controlled_close_btn: "#cm-ctrl-close",
            controlled_change_count_sel: "#cm-ctrl-count",
            uncontrolled_popup_sel: "#cm-unctrl-popup",
            open_uncontrolled: open_uncontrolled_context_menu,
        },
    }
}

declare_scrollable_list_conformance_tests!(context_menu_spec);
