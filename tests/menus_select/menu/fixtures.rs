#![allow(dead_code, unused_imports)]

use std::{cell::RefCell, rc::Rc};

use dioxus::prelude::*;
use monoxus_dom_menus::menu::{CheckedState, Menu, MenuArrow, MenuCheckboxItem, MenuPopup, MenuPositioner, MenuGroup, MenuGroupLabel, MenuItem, MenuCheckboxItemIndicator, MenuRadioItemIndicator, MenuPortal, MenuRadioGroup, MenuRadioItem, MenuRoot, MenuSeparator, MenuSubmenuRoot, MenuSubmenuTrigger, MenuTrigger, MenuRootContext, MenuSelectEvent};
use monoxus::foundation::shared::Direction;

#[derive(Clone, Default, PartialEq)]
pub(super) struct DropdownProbeSnapshot {
    pub(super) open: bool,
    pub(super) modal: bool,
    pub(super) dir: Direction,
    pub(super) trigger_id: String,
    pub(super) content_id: String,
}

#[component]
pub(super) fn DropdownProbe(out: Rc<RefCell<DropdownProbeSnapshot>>) -> Element {
    let root = use_context::<MenuRootContext>();
    *out.borrow_mut() = DropdownProbeSnapshot {
        open: root.is_open(),
        modal: root.is_modal(),
        dir: root.direction(),
        trigger_id: root.trigger_id.read().clone(),
        content_id: root.root_surface.current_content_id(),
    };
    rsx! {}
}


#[cfg(feature = "native")]
#[component]
pub(super) fn NativeDropdownFullScenario() -> Element {
    let mut selected_log = use_signal(Vec::<String>::new);
    let mut tri_checked = use_signal(|| CheckedState::Indeterminate);
    let mut group_values = use_signal(|| vec!["bold".to_string()]);
    let mut radio_value = use_signal(|| "left".to_string());
    let mut modal_mode = use_signal(|| true);
    let mut outside_clicks = use_signal(|| 0usize);

    rsx! {
        div {
            style: "padding: 24px; display: flex; align-items: center; gap: 8px;",
            button {
                id: "dm-prev-focus",
                r#type: "button",
                "Prev Focus"
            }
            MenuRoot {
                modal: modal_mode(),
                MenuTrigger {
                    id: "dm-trig",
                    style: "box-sizing: border-box; width: 120px; height: 32px;",
                    "Actions"
                }
                MenuPortal {
                    MenuPositioner {
                        id: "dm-pos",
                        MenuPopup {
                            id: "dm-content",
                        style: "width: 180px; padding: 6px; background: white;",
                        MenuGroup {
                            id: "dm-grp",
                            MenuGroupLabel { id: "dm-grp-heading", "Edit" }
                            MenuItem {
                                id: "dm-item-cut",
                                on_select: move |_| selected_log.write().push("cut".to_string()),
                                "Cut"
                            }
                            MenuItem {
                                id: "dm-item-disabled",
                                disabled: true,
                                on_select: move |_| selected_log.write().push("disabled".to_string()),
                                "Copy"
                            }
                            MenuItem {
                                id: "dm-item-paste",
                                close_on_select: false,
                                on_select: move |_| selected_log.write().push("paste".to_string()),
                                "Paste"
                            }
                            MenuItem {
                                id: "dm-item-prevent",
                                on_select: move |evt: MenuSelectEvent| {
                                    evt.prevent_default();
                                    selected_log.write().push("prevent".to_string());
                                },
                                "Print"
                            }
                        }
                        MenuSeparator { id: "dm-sep" }
                        MenuCheckboxItem {
                            id: "dm-item-tri",
                            checked: Some(tri_checked()),
                            close_on_select: false,
                            on_checked_change: move |next| tri_checked.set(next),
                            "Status"
                            MenuCheckboxItemIndicator {
                                id: "dm-tri-ind",
                                "*"
                            }
                        }
                        MenuGroup {
                            id: "dm-cb-grp",
                            MenuCheckboxItem {
                                id: "dm-cb-bold",
                                checked: Some(CheckedState::from(group_values.read().iter().any(|v| v == "bold"))),
                                on_checked_change: move |next: CheckedState| {
                                    let mut vals = group_values.read().clone();
                                    if matches!(next, CheckedState::Checked) {
                                        if !vals.iter().any(|v| v == "bold") {
                                            vals.push("bold".to_string());
                                        }
                                    } else {
                                        vals.retain(|v| v != "bold");
                                    }
                                    group_values.set(vals);
                                },
                                close_on_select: false,
                                "Bold"
                                MenuCheckboxItemIndicator { id: "dm-bold-ind", "B" }
                            }
                            MenuCheckboxItem {
                                id: "dm-cb-italic",
                                checked: Some(CheckedState::from(group_values.read().iter().any(|v| v == "italic"))),
                                on_checked_change: move |next: CheckedState| {
                                    let mut vals = group_values.read().clone();
                                    if matches!(next, CheckedState::Checked) {
                                        if !vals.iter().any(|v| v == "italic") {
                                            vals.push("italic".to_string());
                                        }
                                    } else {
                                        vals.retain(|v| v != "italic");
                                    }
                                    group_values.set(vals);
                                },
                                close_on_select: false,
                                "Italic"
                                MenuCheckboxItemIndicator {
                                    id: "dm-italic-ind",
                                    force_mount: true,
                                    "I"
                                }
                            }
                        }
                        MenuRadioGroup {
                            id: "dm-rg",
                            value: Some(radio_value()),
                            on_value_change: move |next| radio_value.set(next),
                            MenuRadioItem {
                                id: "dm-rad-left",
                                value: "left",
                                close_on_select: false,
                                "Left"
                                MenuRadioItemIndicator { id: "dm-rad-left-ind", "L" }
                            }
                            MenuRadioItem {
                                id: "dm-rad-right",
                                value: "right",
                                close_on_select: false,
                                "Right"
                                MenuRadioItemIndicator { id: "dm-rad-right-ind", "R" }
                            }
                        }
                        MenuSubmenuRoot {
                            MenuSubmenuTrigger {
                                id: "dm-sub-trig",
                                "Share"
                            }
                            MenuPortal {
                                MenuPositioner { MenuPopup {
                                    id: "dm-sub-content",
                                    style: "width: 140px; padding: 6px; background: white;",
                                    MenuItem {
                                        id: "dm-sub-email",
                                        on_select: move |_| selected_log.write().push("email".to_string()),
                                        "Email"
                                    }
                                    MenuItem {
                                        id: "dm-sub-slack",
                                        on_select: move |_| selected_log.write().push("slack".to_string()),
                                        "Slack"
                                    }
                                } }
                            }
                        }
                    } }
                }
            }
            button {
                id: "dm-next-focus",
                r#type: "button",
                onclick: move |_| {
                    let next = *outside_clicks.peek() + 1;
                    outside_clicks.set(next);
                },
                "Next Focus"
            }
            button {
                id: "dm-toggle-modal",
                r#type: "button",
                onclick: move |_| {
                    let cur = *modal_mode.peek();
                    modal_mode.set(!cur);
                },
                "Toggle Modal"
            }
            div {
                id: "dm-probe-state",
                "data-selected": "{selected_log.read().join(\",\")}",
                "data-outside-clicks": "{outside_clicks}",
                "data-group": "{group_values.read().join(\",\")}",
                "data-radio": "{radio_value}",
            }
        }
    }
}
