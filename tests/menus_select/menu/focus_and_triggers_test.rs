#![allow(unused_imports)]

use std::{cell::RefCell, rc::Rc};

use crate::common::native_fixture::*;
use dioxus::prelude::*;
use keyboard_types::{Code, Key, NamedKey};
use monoxus::foundation::shared::Direction;
use monoxus_dom_menus::menu::{CheckedState, Menu, MenuArrow, MenuCheckboxItem, MenuPopup, MenuPositioner, MenuGroup, MenuGroupLabel, MenuItem, MenuCheckboxItemIndicator, MenuRadioItemIndicator, MenuPortal, MenuRadioGroup, MenuRadioItem, MenuRoot, MenuRootContext, MenuSelectEvent, MenuSeparator, MenuSubmenuRoot, MenuSubmenuTrigger, MenuTrigger};

use super::fixtures::NativeDropdownFullScenario;

#[cfg(feature = "native")]
#[test]
fn native_menu_pointer_open_with_stale_external_focus_restores_trigger_while_programmatic_open_restores_before()
{
    use crate::common::native_fixture::*;
    use dioxus::prelude::keyboard_types::{Code, Key, NamedKey};

    #[component]
    fn DropdownStaleFocusScenario() -> Element {
        let mut open = use_signal(|| false);
        rsx! {
            div { style: "padding: 24px; display: flex; gap: 12px;",
                button { id: "dm-external-btn", "External" }
                button {
                    id: "dm-prog-open-btn",
                    onclick: move |_| open.set(true),
                    "ProgOpen"
                }
                MenuRoot {
                    open: open(),
                    on_open_change: move |next: bool| open.set(next),
                    MenuTrigger { id: "dm-s3-trigger", "Menu" }
                    MenuPositioner { MenuPopup {
                        id: "dm-s3-content",
                        MenuItem { id: "dm-s3-item-1", "Action One" }
                    } }
                }
            }
        }
    }

    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut harness = mount_native_scenario(DropdownStaleFocusScenario);

    // 1. Focus an unrelated external button, then pointer-click MenuTrigger,
    //    then select an item -> must restore focus to #dm-s3-trigger (focusVisible=false).
    focus_node(&mut harness, "#dm-external-btn");
    assert_native_focus_id(&harness, "dm-external-btn");

    click_and_pump(&mut harness, "#dm-s3-trigger");
    advance_frame_and_pump(&mut harness, 0.05);
    assert!(
        harness.query("#dm-s3-content").is_some(),
        "MenuPopup, MenuPositioner should open on trigger pointer click"
    );

    click_and_pump(&mut harness, "#dm-s3-item-1");
    advance_frame_and_pump(&mut harness, 0.10);
    assert!(
        harness.query("#dm-s3-content").is_none(),
        "MenuPopup, MenuPositioner should close after item selection"
    );
    assert_native_focus_visible(&harness, "#dm-s3-trigger", false);

    // 2. Focus #dm-prog-open-btn and open programmatically (without mark_trigger_open)
    //    -> Escape must restore focus to #dm-prog-open-btn (`before`), NOT #dm-s3-trigger.
    focus_node(&mut harness, "#dm-prog-open-btn");
    assert_native_focus_id(&harness, "dm-prog-open-btn");
    click_and_pump(&mut harness, "#dm-prog-open-btn");
    advance_frame_and_pump(&mut harness, 0.05);
    assert!(
        harness.query("#dm-s3-content").is_some(),
        "MenuPopup, MenuPositioner should open programmatically"
    );

    send_key_and_pump(&mut harness, Key::Named(NamedKey::Escape), Code::Escape);
    advance_frame_and_pump(&mut harness, 0.10);
    assert!(harness.query("#dm-s3-content").is_none());
    assert_native_focus_id(&harness, "dm-prog-open-btn");
}

#[cfg(feature = "native")]
#[test]
fn native_menu_wave6a_base_ui_parts_items_group_label_and_submenu_esc() {
    use crate::common::native_fixture::*;
    use dioxus::prelude::keyboard_types::{Code, Key, NamedKey};
    use monoxus::foundation::shared::Orientation;
    use monoxus::Menu;

    #[component]
    fn Wave6ABaseUiMenuScenario() -> Element {
        let mut link_clicks = use_signal(|| 0usize);
        let mut checked = use_signal(|| CheckedState::Unchecked);
        let mut radio = use_signal(|| "a".to_string());

        rsx! {
            div { style: "padding: 24px;",
                span { id: "w6a-link-clicks", "{link_clicks()}" }
                Menu {
                    Menu::Trigger {
                        id: "w6a-trigger",
                        style: "width: 100px; height: 32px;",
                        "Open Base UI Menu"
                    }
                    Menu::Portal {
                        Menu::Backdrop { id: "w6a-backdrop" }
                        Menu::Positioner {
                            id: "w6a-positioner",
                            side_offset: 6.0,
                            Menu::Popup {
                                id: "w6a-popup",
                                style: "width: 200px; padding: 4px; background: white;",
                                Menu::Arrow { id: "w6a-arrow", "▲" }
                                Menu::Viewport {
                                    id: "w6a-viewport",
                                    Menu::LinkItem {
                                        id: "w6a-link",
                                        href: "#docs",
                                        on_click: move |_| link_clicks.set(link_clicks() + 1),
                                        "Documentation"
                                    }
                                    Menu::CheckboxItem {
                                        id: "w6a-cb",
                                        checked: Some(checked()),
                                        on_checked_change: move |next| checked.set(next),
                                        Menu::CheckboxItemIndicator {
                                            id: "w6a-cb-ind",
                                            "✓"
                                        }
                                        "Show Minimap"
                                    }
                                    Menu::Separator {
                                        id: "w6a-sep",
                                        orientation: Orientation::Horizontal,
                                    }
                                    Menu::RadioGroup {
                                        id: "w6a-rg",
                                        value: Some(radio()),
                                        on_value_change: move |v| radio.set(v),
                                        Menu::GroupLabel {
                                            id: "w6a-rg-label",
                                            "Sort Order"
                                        }
                                        Menu::RadioItem {
                                            id: "w6a-r-a",
                                            value: "a",
                                            Menu::RadioItemIndicator {
                                                id: "w6a-r-a-ind",
                                                "●"
                                            }
                                            "Ascending"
                                        }
                                        Menu::RadioItem {
                                            id: "w6a-r-b",
                                            value: "b",
                                            Menu::RadioItemIndicator {
                                                id: "w6a-r-b-ind",
                                                "●"
                                            }
                                            "Descending"
                                        }
                                    }
                                    Menu::SubmenuRoot {
                                        Menu::SubmenuTrigger {
                                            id: "w6a-sub-trig",
                                            "More Actions"
                                        }
                                        Menu::Portal {
                                            Menu::Positioner {
                                                id: "w6a-sub-pos",
                                                Menu::Popup {
                                                    id: "w6a-sub-popup",
                                                    style: "width: 160px; padding: 4px; background: white;",
                                                    Menu::Item {
                                                        id: "w6a-sub-item",
                                                        "Nested Action"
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
            }
        }
    }

    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut harness = mount_native_scenario(Wave6ABaseUiMenuScenario);
    advance_frame_and_pump(&mut harness, 0.02);

    // Trigger starts closed with Base UI attrs
    assert_eq!(harness.attr("#w6a-trigger", "data-state").as_deref(), Some("closed"));
    assert_eq!(harness.attr("#w6a-trigger", "data-popup-open"), None);

    // Click trigger to open
    click_and_pump(&mut harness, "#w6a-trigger");
    advance_frame_and_pump(&mut harness, 0.03);
    advance_frame_and_pump(&mut harness, 0.03);

    assert_eq!(harness.attr("#w6a-trigger", "data-popup-open").as_deref(), Some(""));
    assert_eq!(harness.attr("#w6a-trigger", "data-pressed").as_deref(), Some(""));
    assert!(harness.query("#w6a-backdrop").is_some());
    assert!(harness.query("#w6a-positioner").is_some());
    assert!(harness.query("#w6a-popup").is_some());
    assert!(harness.query("#w6a-viewport").is_some());
    assert!(harness.query("#w6a-arrow").is_some());

    // Positioner / Popup Base UI data-* & role
    assert_eq!(harness.attr("#w6a-positioner", "data-open").as_deref(), Some(""));
    assert_eq!(harness.attr("#w6a-popup", "role").as_deref(), Some("menu"));
    assert_eq!(harness.attr("#w6a-popup", "data-open").as_deref(), Some(""));
    assert_eq!(harness.attr("#w6a-sep", "data-orientation").as_deref(), Some("horizontal"));

    // GroupLabel inside RadioGroup automatically wires aria-labelledby
    assert_eq!(
        harness.attr("#w6a-rg", "aria-labelledby").as_deref(),
        Some("w6a-rg-label")
    );
    assert_eq!(
        harness.attr("#w6a-rg-label", "role").as_deref(),
        Some("presentation")
    );

    // LinkItem default close_on_click == false keeps menu open
    assert_eq!(harness.attr("#w6a-link", "href").as_deref(), Some("#docs"));
    click_and_pump(&mut harness, "#w6a-link");
    advance_frame_and_pump(&mut harness, 0.02);
    assert_eq!(harness.text_content("#w6a-link-clicks"), "1");
    assert!(harness.query("#w6a-popup").is_some(), "LinkItem default close_on_click=false must keep menu open");

    // CheckboxItem default close_on_click == false keeps menu open & toggles indicator
    assert!(harness.query("#w6a-cb-ind").is_none());
    assert_eq!(harness.attr("#w6a-cb", "data-unchecked").as_deref(), Some(""));
    click_and_pump(&mut harness, "#w6a-cb");
    advance_frame_and_pump(&mut harness, 0.02);
    assert!(harness.query("#w6a-popup").is_some(), "CheckboxItem default close_on_click=false must keep menu open");
    assert_eq!(harness.attr("#w6a-cb", "data-checked").as_deref(), Some(""));
    assert!(harness.query("#w6a-cb-ind").is_some());

    // RadioItem default close_on_click == false keeps menu open & switches indicator
    assert!(harness.query("#w6a-r-a-ind").is_some());
    assert!(harness.query("#w6a-r-b-ind").is_none());
    click_and_pump(&mut harness, "#w6a-r-b");
    advance_frame_and_pump(&mut harness, 0.02);
    assert!(harness.query("#w6a-popup").is_some(), "RadioItem default close_on_click=false must keep menu open");
    assert!(harness.query("#w6a-r-a-ind").is_none());
    assert!(harness.query("#w6a-r-b-ind").is_some());
    assert_eq!(harness.attr("#w6a-r-b", "data-checked").as_deref(), Some(""));

    // Open Base UI SubmenuRoot via SubmenuTrigger click -> Escape closes ONLY submenu (close_parent_on_esc = false)
    click_and_pump(&mut harness, "#w6a-sub-trig");
    advance_frame_and_pump(&mut harness, 0.03);
    advance_frame_and_pump(&mut harness, 0.03);
    assert!(harness.query("#w6a-sub-popup").is_some());
    assert_eq!(harness.attr("#w6a-sub-trig", "data-popup-open").as_deref(), Some(""));
    assert_eq!(harness.attr("#w6a-sub-popup", "data-nested").as_deref(), Some(""));

    focus_node(&mut harness, "#w6a-sub-item");
    send_key_and_pump(&mut harness, Key::Named(NamedKey::Escape), Code::Escape);
    advance_frame_and_pump(&mut harness, 0.03);
    assert!(harness.query("#w6a-sub-popup").is_none(), "Escape inside SubmenuRoot must close submenu");
    assert!(harness.query("#w6a-popup").is_some(), "SubmenuRoot default close_parent_on_esc=false must keep parent menu open");
}

#[cfg(feature = "native")]
#[test]
fn native_menu_wave6a_detached_handle_payload_and_open_on_hover() {
    use crate::common::native_fixture::*;
    use monoxus::Menu;

    #[component]
    fn PayloadBanner() -> Element {
        let payload = Menu::use_payload::<String>().unwrap_or_else(|| "none".to_string());
        rsx! {
            span { id: "w6a-payload-text", "{payload}" }
        }
    }

    #[component]
    fn DetachedHandleMenuScenario() -> Element {
        let handle = Menu::use_handle::<String>();
        rsx! {
            div { style: "padding: 24px; display: flex; gap: 16px;",
                Menu::Trigger {
                    id: "w6a-det-trig-1",
                    handle: handle.clone(),
                    payload: Some(handle.trigger_payload("File".to_string())),
                    open_on_hover: true,
                    delay: 0,
                    style: "width: 80px; height: 32px;",
                    "File"
                }
                Menu::Trigger {
                    id: "w6a-det-trig-2",
                    handle: handle.clone(),
                    payload: Some(handle.trigger_payload("Edit".to_string())),
                    style: "width: 80px; height: 32px;",
                    "Edit"
                }
                Menu {
                    handle: handle.clone(),
                    modal: false,
                    Menu::Portal {
                        Menu::Positioner {
                            id: "w6a-det-pos",
                            Menu::Popup {
                                id: "w6a-det-popup",
                                style: "width: 180px; padding: 4px; background: white;",
                                Menu::Viewport {
                                    id: "w6a-det-vp",
                                    PayloadBanner {}
                                    Menu::Item { id: "w6a-det-item", "Action" }
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut harness = mount_native_scenario(DetachedHandleMenuScenario);
    advance_frame_and_pump(&mut harness, 0.02);

    assert!(harness.query("#w6a-det-popup").is_none());

    // Hover over trigger 1 (`open_on_hover: true, delay: 0`) opens menu with payload "File"
    let (x1, y1) = harness.center_of("#w6a-det-trig-1");
    harness.move_mouse_to(x1, y1);
    advance_frame_and_pump(&mut harness, 0.03);
    assert!(harness.query("#w6a-det-popup").is_some(), "open_on_hover with delay=0 must open detached menu");
    assert_eq!(harness.text_content("#w6a-payload-text"), "File");
    assert_eq!(harness.attr("#w6a-det-trig-1", "data-popup-open").as_deref(), Some(""));
    assert_eq!(harness.attr("#w6a-det-trig-2", "data-popup-open"), None);

    // Click trigger 2 switches active trigger and updates payload to "Edit"
    click_and_pump(&mut harness, "#w6a-det-trig-2");
    advance_frame_and_pump(&mut harness, 0.03);
    assert!(harness.query("#w6a-det-popup").is_some());
    assert_eq!(harness.text_content("#w6a-payload-text"), "Edit");
    assert_eq!(harness.attr("#w6a-det-trig-1", "data-popup-open"), None);
    assert_eq!(harness.attr("#w6a-det-trig-2", "data-popup-open").as_deref(), Some(""));
}

#[cfg(feature = "native")]
#[test]
fn native_menu_open_programmatically_outside_click_restores_invoking_button() {
    use crate::common::native_fixture::*;
    use monoxus::foundation::overlay::use_menu_handle;
    use monoxus::Menu;

    #[component]
    fn MenuOpenProgrammaticallyScenario() -> Element {
        let handle = use_menu_handle::<&'static str>();
        let mut open = use_signal(|| false);
        let mut trigger_id = use_signal(|| Option::<String>::None);
        let h_cb = handle.clone();

        rsx! {
            div {
                id: "w75-menu-stage",
                style: "width: 600px; height: 400px; padding: 24px; display: flex; gap: 12px; align-items: flex-start;",
                Menu::Trigger {
                    id: "w75-menu-trig-1",
                    style: "width: 90px; height: 32px;",
                    handle: handle.clone(),
                    payload: handle.trigger_payload("One"),
                    "Menu 1"
                }
                Menu::Trigger {
                    id: "w75-menu-trig-2",
                    style: "width: 90px; height: 32px;",
                    handle: handle.clone(),
                    payload: handle.trigger_payload("Two"),
                    "Menu 2"
                }
                button {
                    id: "w75-menu-prog-btn",
                    style: "width: 140px; height: 32px;",
                    onclick: move |_| {
                        trigger_id.set(Some("w75-menu-trig-2".to_string()));
                        open.set(true);
                    },
                    "Open programmatically"
                }
                Menu {
                    handle: handle.clone(),
                    open: Some(open()),
                    trigger_id: trigger_id(),
                    on_open_change: move |next| {
                        open.set(next);
                        if next {
                            trigger_id.set(h_cb.active_trigger_id());
                        }
                    },
                    Menu::Portal {
                        Menu::Positioner {
                            id: "w75-menu-pos",
                            Menu::Popup {
                                id: "w75-menu-popup",
                                style: "width: 160px; padding: 4px; background: white;",
                                Menu::Item { id: "w75-menu-item-1", "Play" }
                            }
                        }
                    }
                }
            }
        }
    }

    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut harness = mount_native_scenario(MenuOpenProgrammaticallyScenario);

    focus_node(&mut harness, "#w75-menu-prog-btn");
    click_and_pump(&mut harness, "#w75-menu-prog-btn");
    advance_frame_and_pump(&mut harness, 0.05);
    assert!(harness.query("#w75-menu-popup").is_some());

    // Dismiss modal Menu via pointer click on empty stage area (bottom-right).
    click_at_and_pump(&mut harness, 550.0, 360.0);
    advance_frame_and_pump(&mut harness, 0.15);
    assert!(harness.query("#w75-menu-popup").is_none());
    assert_native_focus_id(&harness, "#w75-menu-prog-btn");
}

#[cfg(feature = "native")]
#[test]
fn native_open_dialog_and_alert_dialog_from_menu_restores_menu_trigger_via_focus_history() {
    use crate::common::native_fixture::*;
    use dioxus::prelude::keyboard_types::{Code, Key, NamedKey};
    use monoxus::{AlertDialog, Dialog, Menu};

    #[component]
    fn OpenFromMenuScenario() -> Element {
        let mut dlg_open = use_signal(|| false);
        let mut alert_open = use_signal(|| false);

        rsx! {
            div { style: "padding: 24px;",
                Menu {
                    Menu::Trigger {
                        id: "w75-playlist-trigger",
                        style: "width: 120px; height: 32px;",
                        "Playlist"
                    }
                    Menu::Portal {
                        Menu::Positioner {
                            Menu::Popup {
                                id: "w75-playlist-popup",
                                style: "width: 160px; padding: 4px; background: white;",
                                Menu::Item {
                                    id: "w75-playlist-details",
                                    on_select: move |_| dlg_open.set(true),
                                    "Details..."
                                }
                                Menu::Item {
                                    id: "w75-playlist-delete",
                                    on_select: move |_| alert_open.set(true),
                                    "Delete..."
                                }
                            }
                        }
                    }
                }
                Dialog {
                    open: Some(dlg_open()),
                    on_open_change: move |next| dlg_open.set(next),
                    Dialog::Portal {
                        Dialog::Popup {
                            id: "w75-from-menu-dlg",
                            Dialog::Title { "Playlist Details" }
                            Dialog::Close { id: "w75-from-menu-dlg-close", "Close" }
                        }
                    }
                }
                AlertDialog {
                    open: Some(alert_open()),
                    on_open_change: move |next| alert_open.set(next),
                    AlertDialog::Portal {
                        AlertDialog::Popup {
                            id: "w75-from-menu-alert",
                            AlertDialog::Title { "Delete Playlist" }
                            AlertDialog::Close { id: "w75-from-menu-alert-cancel", "Cancel" }
                        }
                    }
                }
            }
        }
    }

    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut harness = mount_native_scenario(OpenFromMenuScenario);

    // 1. Open Menu via #w75-playlist-trigger -> click Details... -> closes Menu & opens Dialog -> Escape Dialog -> restores #w75-playlist-trigger!
    focus_node(&mut harness, "#w75-playlist-trigger");
    click_and_pump(&mut harness, "#w75-playlist-trigger");
    advance_frame_and_pump(&mut harness, 0.05);
    assert!(harness.query("#w75-playlist-popup").is_some());

    click_and_pump(&mut harness, "#w75-playlist-details");
    advance_frame_and_pump(&mut harness, 0.15);
    assert!(harness.query("#w75-playlist-popup").is_none());
    assert!(harness.query("#w75-from-menu-dlg").is_some());

    send_key_and_pump(&mut harness, Key::Named(NamedKey::Escape), Code::Escape);
    advance_frame_and_pump(&mut harness, 0.35);
    assert!(harness.query("#w75-from-menu-dlg").is_none());
    assert_native_focus_id(&harness, "#w75-playlist-trigger");

    // 2. Open Menu via #w75-playlist-trigger -> click Delete... -> opens AlertDialog -> Escape AlertDialog -> restores #w75-playlist-trigger!
    click_and_pump(&mut harness, "#w75-playlist-trigger");
    advance_frame_and_pump(&mut harness, 0.05);
    assert!(harness.query("#w75-playlist-popup").is_some());

    click_and_pump(&mut harness, "#w75-playlist-delete");
    advance_frame_and_pump(&mut harness, 0.15);
    assert!(harness.query("#w75-playlist-popup").is_none());
    assert!(harness.query("#w75-from-menu-alert").is_some());

    send_key_and_pump(&mut harness, Key::Named(NamedKey::Escape), Code::Escape);
    advance_frame_and_pump(&mut harness, 0.35);
    assert!(harness.query("#w75-from-menu-alert").is_none());
    assert_native_focus_id(&harness, "#w75-playlist-trigger");
}

#[cfg(feature = "native")]
#[test]
fn native_controlled_multi_trigger_menu_switches_while_open_without_snapping_back() {
    use crate::common::native_fixture::*;
    use monoxus::foundation::overlay::use_menu_handle;
    use monoxus::Menu;

    #[component]
    fn ControlledMultiTriggerMenuScenario() -> Element {
        let handle = use_menu_handle::<&'static str>();
        let mut open = use_signal(|| false);
        let mut trigger_id = use_signal(|| Option::<String>::None);
        let mut open_true_count = use_signal(|| 0usize);
        let h_cb = handle.clone();
        let payload_text = handle.payload().unwrap_or("None");

        rsx! {
            div { style: "padding: 24px; display: flex; gap: 16px;",
                span { id: "w75-cmenu-count", "{open_true_count()}" }
                span { id: "w75-cmenu-tid", "{trigger_id().unwrap_or_default()}" }
                Menu::Trigger {
                    id: "w75-cmenu-trig-1",
                    style: "width: 90px; height: 32px;",
                    handle: handle.clone(),
                    payload: handle.trigger_payload("File"),
                    "File"
                }
                Menu::Trigger {
                    id: "w75-cmenu-trig-2",
                    style: "width: 90px; height: 32px;",
                    handle: handle.clone(),
                    payload: handle.trigger_payload("Edit"),
                    "Edit"
                }
                Menu {
                    handle: handle.clone(),
                    modal: false,
                    open: Some(open()),
                    trigger_id: trigger_id(),
                    on_open_change: move |next| {
                        open.set(next);
                        if next {
                            open_true_count.set(open_true_count() + 1);
                            trigger_id.set(h_cb.active_trigger_id());
                        }
                    },
                    Menu::Portal {
                        Menu::Positioner {
                            Menu::Popup {
                                id: "w75-cmenu-popup",
                                style: "width: 160px; padding: 4px; background: white;",
                                span { id: "w75-cmenu-payload", "{payload_text}" }
                                Menu::Item { id: "w75-cmenu-item", "Action" }
                            }
                        }
                    }
                }
            }
        }
    }

    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut harness = mount_native_scenario(ControlledMultiTriggerMenuScenario);

    click_and_pump(&mut harness, "#w75-cmenu-trig-1");
    advance_frame_and_pump(&mut harness, 0.05);
    assert!(harness.query("#w75-cmenu-popup").is_some());
    assert_eq!(harness.text_content("#w75-cmenu-tid"), "w75-cmenu-trig-1");
    assert_eq!(harness.text_content("#w75-cmenu-payload"), "File");
    assert_eq!(harness.text_content("#w75-cmenu-count"), "1");

    // Click trigger 2 while open -> fires on_open_change(true) and updates trigger_id without snapping back.
    click_and_pump(&mut harness, "#w75-cmenu-trig-2");
    advance_frame_and_pump(&mut harness, 0.05);
    assert!(harness.query("#w75-cmenu-popup").is_some());
    assert_eq!(harness.text_content("#w75-cmenu-tid"), "w75-cmenu-trig-2");
    assert_eq!(harness.text_content("#w75-cmenu-payload"), "Edit");
    assert_eq!(harness.text_content("#w75-cmenu-count"), "2");
}
