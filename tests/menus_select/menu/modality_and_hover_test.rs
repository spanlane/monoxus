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
fn native_w75_menu_positioner_emits_unprefixed_vars_and_trigger_change_lifecycle() {
    use crate::common::native_fixture::*;
    use dioxus::prelude::keyboard_types::{Code, Key, NamedKey};
    use monoxus::Menu;
    use monoxus::foundation::overlay::use_menu_handle;

    #[component]
    fn AnimatingMenuScenario() -> Element {
        let handle = use_menu_handle::<&'static str>();
        let payload = handle.payload().unwrap_or("file");

        rsx! {
            style {
                r#"
                #w75-anim-menu-pos {{
                    width: var(--positioner-width);
                    height: var(--positioner-height);
                    transition: left 180ms ease;
                }}
                #w75-anim-menu-popup {{
                    width: var(--popup-width, auto);
                    height: var(--popup-height, auto);
                }}
                "#
            }
            div { style: "width: 700px; height: 400px; padding: 24px; display: flex; gap: 100px;",
                Menu::Trigger {
                    id: "w75-anim-menu-t1",
                    style: "width: 80px; height: 32px;",
                    handle: handle.clone(),
                    payload: handle.trigger_payload("file"),
                    "File"
                }
                Menu::Trigger {
                    id: "w75-anim-menu-t2",
                    style: "width: 80px; height: 32px;",
                    handle: handle.clone(),
                    payload: handle.trigger_payload("view"),
                    "View"
                }
                Menu {
                    handle: handle.clone(),
                    modal: false,
                    Menu::Portal {
                        Menu::Positioner {
                            id: "w75-anim-menu-pos",
                            Menu::Popup {
                                id: "w75-anim-menu-popup",
                                Menu::Viewport {
                                    id: "w75-anim-menu-vp",
                                    if payload == "file" {
                                        div { style: "width: 130px; height: 44px;",
                                            Menu::Item { id: "w75-anim-menu-i1", "New" }
                                        }
                                    } else {
                                        div { style: "width: 230px; height: 76px;",
                                            Menu::Item { id: "w75-anim-menu-i2", "Toggle Sidebar" }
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
    let mut harness = mount_native_scenario(AnimatingMenuScenario);

    // 1. Open Menu on Trigger 1 -> MenuPositioner must emit unprefixed CSS vars + --positioner-width.
    click_and_pump(&mut harness, "#w75-anim-menu-t1");
    advance_frame_and_pump(&mut harness, 0.02);
    advance_frame_and_pump(&mut harness, 0.02);
    let pos_style_1 = harness.attr("#w75-anim-menu-pos", "style").unwrap_or_default();
    assert!(
        pos_style_1.contains("--available-width:"),
        "MenuPositioner must emit unprefixed --available-width, got: {pos_style_1}"
    );
    assert!(
        pos_style_1.contains("--transform-origin:"),
        "MenuPositioner must emit unprefixed --transform-origin, got: {pos_style_1}"
    );
    assert!(
        pos_style_1.contains("--positioner-width: 130px;"),
        "MenuPositioner must emit --positioner-width: 130px, got: {pos_style_1}"
    );
    assert!(
        !pos_style_1.contains("transition: none"),
        "MenuPositioner must never emit inline transition: none, got: {pos_style_1}"
    );
    assert!(
        !pos_style_1.contains("width: max-content") && !pos_style_1.contains("min-width: max-content"),
        "MenuPositioner must never emit width: max-content, got: {pos_style_1}"
    );

    // 2. Switch to Trigger 2 while open -> data-instant is None during switch and --positioner-width updates to 230px.
    click_and_pump(&mut harness, "#w75-anim-menu-t2");
    assert_eq!(
        harness.attr("#w75-anim-menu-pos", "data-instant"),
        None,
        "Menu data-instant must be None during active trigger switch"
    );
    advance_frame_and_pump(&mut harness, 0.02);
    let pos_style_2 = harness.attr("#w75-anim-menu-pos", "style").unwrap_or_default();
    assert!(
        pos_style_2.contains("--positioner-width: 230px;"),
        "MenuPositioner --positioner-width must resize to 230px, got: {pos_style_2}"
    );

    // 3. Close via Escape -> TriggerChange clears on close.
    send_key_and_pump(&mut harness, Key::Named(NamedKey::Escape), Code::Escape);
    advance_frame_and_pump(&mut harness, 0.25);
    assert!(harness.query("#w75-anim-menu-popup").is_none());
}

#[cfg(feature = "native")]
#[test]
fn native_w76_menu_focus_return_modal_cutout_and_hover_leave() {
    use crate::common::native_fixture::*;
    use dioxus::prelude::keyboard_types::{Code, Key, NamedKey};
    use monoxus::Menu;

    #[component]
    fn W76MenuScenario() -> Element {
        rsx! {
            div { style: "width: 700px; height: 500px; padding: 40px; display: flex; gap: 32px; align-items: flex-start;",
                div {
                    id: "w76-menu-bg",
                    style: "width: 40px; height: 40px;",
                    "bg"
                }
                button {
                    id: "w76-menu-other",
                    style: "width: 80px; height: 32px;",
                    "Other"
                }
                Menu {
                    modal: true,
                    Menu::Trigger {
                        id: "w76-modal-menu-trig",
                        style: "width: 90px; height: 32px;",
                        "Modal"
                    }
                    Menu::Portal {
                        keep_mounted: true,
                        Menu::Positioner {
                            id: "w76-modal-menu-pos",
                            Menu::Popup {
                                id: "w76-modal-menu-popup",
                                style: "width: 140px; background: white;",
                                Menu::Item {
                                    id: "w76-modal-menu-item-1",
                                    style: "height: 28px;",
                                    "Copy"
                                }
                            }
                        }
                    }
                }
                Menu {
                    modal: false,
                    Menu::Trigger {
                        id: "w76-nm-menu-trig",
                        style: "width: 90px; height: 32px;",
                        "NonModal"
                    }
                    Menu::Portal {
                        Menu::Positioner {
                            Menu::Popup {
                                id: "w76-nm-menu-popup",
                                style: "width: 140px; background: white;",
                                Menu::Item {
                                    id: "w76-nm-menu-item-1",
                                    style: "height: 28px;",
                                    "Paste"
                                }
                            }
                        }
                    }
                }
                Menu {
                    modal: false,
                    Menu::Trigger {
                        id: "w76-hover-menu-trig",
                        style: "width: 90px; height: 32px;",
                        open_on_hover: true,
                        delay: 0,
                        close_delay: 0,
                        "Hover"
                    }
                    Menu::Portal {
                        Menu::Positioner {
                            Menu::Popup {
                                id: "w76-hover-menu-popup",
                                style: "width: 140px; background: white;",
                                Menu::Item {
                                    id: "w76-hover-menu-item-1",
                                    style: "height: 28px;",
                                    "HoverItem"
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut harness = mount_native_scenario(W76MenuScenario);
    advance_frame_and_pump(&mut harness, 0.02);

    // 1. Modal trigger cutout: trigger emits `pointer-events: auto;` and is not `inert`.
    click_and_pump(&mut harness, "#w76-modal-menu-trig");
    advance_frame_and_pump(&mut harness, 0.02);
    assert_eq!(
        harness.attr("#w76-modal-menu-trig", "data-state").as_deref(),
        Some("open")
    );
    let trig_style = harness
        .attr("#w76-modal-menu-trig", "style")
        .unwrap_or_default();
    assert!(
        trig_style.contains("pointer-events: auto;"),
        "Modal MenuTrigger must emit pointer-events: auto while open, got: {trig_style}"
    );
    assert_eq!(
        harness.attr("#w76-modal-menu-trig", "inert"),
        None,
        "Modal MenuTrigger must be in modal_keep_ids and not inert"
    );

    // 2. Closing popup pointerleave must NOT steal focus back from trigger.
    let (ix, iy) = harness.center_of("#w76-modal-menu-item-1");
    harness.move_mouse_to(ix, iy);
    advance_frame_and_pump(&mut harness, 0.02);
    click_and_pump(&mut harness, "#w76-modal-menu-item-1");
    advance_frame_and_pump(&mut harness, 0.02);
    assert_eq!(
        harness.attr("#w76-modal-menu-trig", "data-state").as_deref(),
        Some("closed")
    );
    assert_native_focus_id(&harness, "w76-modal-menu-trig");
    harness.move_mouse_to(5.0, 5.0);
    advance_frame_and_pump(&mut harness, 0.02);
    assert_native_focus_id(&harness, "w76-modal-menu-trig");

    // 3. Non-modal non-focusable outside click restores trigger focus.
    click_and_pump(&mut harness, "#w76-nm-menu-trig");
    advance_frame_and_pump(&mut harness, 0.02);
    assert!(harness.query("#w76-nm-menu-popup").is_some());
    click_and_pump(&mut harness, "#w76-menu-bg");
    advance_frame_and_pump(&mut harness, 0.02);
    assert!(harness.query("#w76-nm-menu-popup").is_none());
    assert_native_focus_id(&harness, "w76-nm-menu-trig");

    // 4. Hover-leave suppresses focus theft while hover-open + Escape still works.
    focus_node(&mut harness, "#w76-menu-other");
    assert_native_focus_id(&harness, "w76-menu-other");
    let (hx, hy) = harness.center_of("#w76-hover-menu-trig");
    harness.move_mouse_to(hx, hy);
    advance_frame_and_pump(&mut harness, 0.03);
    assert!(harness.query("#w76-hover-menu-popup").is_some());
    assert_native_focus_id(&harness, "w76-menu-other");

    harness.move_mouse_to(5.0, 5.0);
    advance_frame_and_pump(&mut harness, 0.05);
    advance_frame_and_pump(&mut harness, 0.05);
    assert!(harness.query("#w76-hover-menu-popup").is_none());
    assert_native_focus_id(&harness, "w76-menu-other");

    // Hover open again and close via Escape.
    harness.move_mouse_to(hx, hy);
    advance_frame_and_pump(&mut harness, 0.03);
    assert!(harness.query("#w76-hover-menu-popup").is_some());
    send_key_and_pump(&mut harness, Key::Named(NamedKey::Escape), Code::Escape);
    advance_frame_and_pump(&mut harness, 0.03);
    assert!(harness.query("#w76-hover-menu-popup").is_none());
}

#[cfg(feature = "native")]
#[test]
fn native_menu_wave77_modal_single_trigger_cutout_and_non_modal_switch_focus_return() {
    use crate::common::native_fixture::*;
    use monoxus::Menu;

    #[component]
    fn W77MenuScenario() -> Element {
        let modal_handle = Menu::use_handle::<&'static str>();
        let nm_handle = Menu::use_handle::<&'static str>();
        rsx! {
            div {
                id: "w77-menu-stage",
                style: "width: 720px; height: 420px; padding: 24px; display: flex; flex-direction: column; gap: 20px;",
                div { style: "display: flex; gap: 16px;",
                    Menu::Trigger {
                        id: "w77-modal-menu-t1",
                        handle: modal_handle.clone(),
                        payload: modal_handle.trigger_payload("one"),
                        style: "width: 90px; height: 32px;",
                        "Modal 1"
                    }
                    Menu::Trigger {
                        id: "w77-modal-menu-t2",
                        handle: modal_handle.clone(),
                        payload: modal_handle.trigger_payload("two"),
                        style: "width: 90px; height: 32px;",
                        "Modal 2"
                    }
                    Menu {
                        handle: modal_handle.clone(),
                        Menu::Portal {
                            Menu::Positioner {
                                Menu::Popup {
                                    id: "w77-modal-menu-popup",
                                    style: "width: 140px; padding: 4px; background: white;",
                                    Menu::Item { id: "w77-modal-menu-item", "Modal Item" }
                                }
                            }
                        }
                    }
                }
                div { style: "display: flex; gap: 16px;",
                    Menu::Trigger {
                        id: "w77-nm-det-menu-t1",
                        handle: nm_handle.clone(),
                        payload: nm_handle.trigger_payload("one"),
                        style: "width: 90px; height: 32px;",
                        "Det 1"
                    }
                    Menu::Trigger {
                        id: "w77-nm-det-menu-t2",
                        handle: nm_handle.clone(),
                        payload: nm_handle.trigger_payload("two"),
                        style: "width: 90px; height: 32px;",
                        "Det 2"
                    }
                    Menu {
                        handle: nm_handle.clone(),
                        modal: false,
                        Menu::Portal {
                            Menu::Positioner {
                                Menu::Popup {
                                    id: "w77-nm-det-menu-popup",
                                    style: "width: 140px; padding: 4px; background: white;",
                                    Menu::Item { id: "w77-nm-det-menu-item", "Det Item" }
                                }
                            }
                        }
                    }
                }
                div { style: "display: flex; gap: 16px;",
                    Menu {
                        modal: false,
                        Menu::Trigger {
                            id: "w77-nm-inl-menu-t1",
                            style: "width: 90px; height: 32px;",
                            "Inl 1"
                        }
                        Menu::Trigger {
                            id: "w77-nm-inl-menu-t2",
                            style: "width: 90px; height: 32px;",
                            "Inl 2"
                        }
                        Menu::Portal {
                            Menu::Positioner {
                                Menu::Popup {
                                    id: "w77-nm-inl-menu-popup",
                                    style: "width: 140px; padding: 4px; background: white;",
                                    Menu::Item { id: "w77-nm-inl-menu-item", "Inl Item" }
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut harness = mount_native_scenario(W77MenuScenario);
    advance_frame_and_pump(&mut harness, 0.02);

    // (a) Modal multi-trigger menu keeps pointer-events: auto ONLY on active Trigger 1,
    // and clicking inactive Trigger 2 dismisses back to Trigger 1 instead of switching.
    click_and_pump(&mut harness, "#w77-modal-menu-t1");
    advance_frame_and_pump(&mut harness, 0.02);
    assert!(harness.query("#w77-modal-menu-popup").is_some());
    let t1_style = harness.attr("#w77-modal-menu-t1", "style").unwrap_or_default();
    let t2_style = harness.attr("#w77-modal-menu-t2", "style").unwrap_or_default();
    assert!(
        t1_style.contains("pointer-events: auto;"),
        "Active modal MenuTrigger 1 must emit pointer-events: auto;, got: {t1_style}"
    );
    assert!(
        !t2_style.contains("pointer-events: auto;"),
        "Inactive modal MenuTrigger 2 must NOT emit pointer-events: auto;, got: {t2_style}"
    );
    assert_eq!(harness.attr("#w77-modal-menu-t1", "inert"), None);
    click_and_pump(&mut harness, "#w77-modal-menu-t2");
    advance_frame_and_pump(&mut harness, 0.03);
    assert!(
        harness.query("#w77-modal-menu-popup").is_none(),
        "Clicking inactive Trigger 2 while modal Menu is open must dismiss instead of switching"
    );
    assert_native_focus_id(&harness, "w77-modal-menu-t1");

    // (b) Non-modal detached multi-trigger Menu switching T1 -> T2 -> Escape restores focus to T2.
    click_and_pump(&mut harness, "#w77-nm-det-menu-t1");
    advance_frame_and_pump(&mut harness, 0.02);
    assert!(harness.query("#w77-nm-det-menu-popup").is_some());
    click_and_pump(&mut harness, "#w77-nm-det-menu-t2");
    advance_frame_and_pump(&mut harness, 0.02);
    assert!(harness.query("#w77-nm-det-menu-popup").is_some());
    assert_eq!(
        harness.attr("#w77-nm-det-menu-t2", "data-popup-open").as_deref(),
        Some("")
    );
    send_key_and_pump(&mut harness, Key::Named(NamedKey::Escape), Code::Escape);
    advance_frame_and_pump(&mut harness, 0.03);
    assert!(harness.query("#w77-nm-det-menu-popup").is_none());
    assert_native_focus_id(&harness, "w77-nm-det-menu-t2");

    // (c) Non-modal inline multi-trigger Menu switching T1 -> T2 -> Escape restores focus to T2.
    click_and_pump(&mut harness, "#w77-nm-inl-menu-t1");
    advance_frame_and_pump(&mut harness, 0.02);
    assert!(harness.query("#w77-nm-inl-menu-popup").is_some());
    click_and_pump(&mut harness, "#w77-nm-inl-menu-t2");
    advance_frame_and_pump(&mut harness, 0.02);
    assert!(harness.query("#w77-nm-inl-menu-popup").is_some());
    assert_eq!(
        harness.attr("#w77-nm-inl-menu-t2", "data-popup-open").as_deref(),
        Some("")
    );
    send_key_and_pump(&mut harness, Key::Named(NamedKey::Escape), Code::Escape);
    advance_frame_and_pump(&mut harness, 0.03);
    assert!(harness.query("#w77-nm-inl-menu-popup").is_none());
    assert_native_focus_id(&harness, "w77-nm-inl-menu-t2");
}

#[cfg(feature = "native")]
#[test]
fn w78_menu_hover_bridge_stick_and_modal_promotion() {
    use crate::common::native_fixture::{NATIVE_TEST_LOCK, advance_frame_and_pump, click_and_pump, mount_native_scenario};
    use monoxus::Menu;
    use monoxus::foundation::overlay::PlacementSide;

    #[component]
    fn W78MenuScenario() -> Element {
        let detached_handle = Menu::use_handle::<()>();
        rsx! {
            div {
                style: "width: 900px; height: 600px; padding: 60px; display: flex; gap: 80px; align-items: flex-start;",
                button { id: "w78-outside", style: "width: 80px; height: 32px;", "Outside" }

                // (a) Inline open_on_hover Menu with modal: true
                Menu {
                    modal: true,
                    Menu::Trigger {
                        id: "w78-menu-trigger",
                        open_on_hover: true,
                        delay: 0,
                        close_delay: 0,
                        style: "width: 100px; height: 32px;",
                        "Hover Menu"
                    }
                    Menu::Portal {
                        Menu::Positioner {
                            side: PlacementSide::Bottom,
                            side_offset: 16.0,
                            Menu::Popup {
                                id: "w78-menu-popup",
                                style: "width: 180px; height: 80px; background: white;",
                                Menu::Item { id: "w78-menu-item-1", "Item 1" }
                            }
                        }
                    }
                }

                // (b) Detached handle open_on_hover Menu
                Menu::Trigger {
                    id: "w78-det-menu-trigger",
                    handle: detached_handle.clone(),
                    open_on_hover: true,
                    delay: 0,
                    close_delay: 0,
                    style: "width: 120px; height: 32px;",
                    "Detached Hover"
                }
                Menu {
                    handle: detached_handle,
                    modal: false,
                    Menu::Portal {
                        Menu::Positioner {
                            side: PlacementSide::Bottom,
                            side_offset: 16.0,
                            Menu::Popup {
                                id: "w78-det-menu-popup",
                                style: "width: 180px; height: 80px; background: white;",
                                Menu::Item { id: "w78-det-menu-item-1", "Detached Item" }
                            }
                        }
                    }
                }
            }
        }
    }

    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut harness = mount_native_scenario(W78MenuScenario);
    advance_frame_and_pump(&mut harness, 0.02);

    // (a) Inline open_on_hover modal Menu:
    // 1. Hover trigger -> opens; while hover-opened, outside button is NOT inert (non-modal while hovered).
    let (tx, ty) = harness.center_of("#w78-menu-trigger");
    harness.move_mouse_to(tx, ty);
    advance_frame_and_pump(&mut harness, 0.02);
    advance_frame_and_pump(&mut harness, 0.02);
    assert!(harness.query("#w78-menu-popup").is_some());
    assert_eq!(harness.attr("#w78-outside", "inert"), None);

    // 2. Move into trigger<->popup gap trough and pause > 300ms -> stays open (zero stall timer in trough).
    let trig_rect = harness.layout_rect("#w78-menu-trigger");
    let popup_rect = harness.layout_rect("#w78-menu-popup");
    let gap_x = trig_rect.x + trig_rect.width * 0.5;
    let gap_y = (trig_rect.y + trig_rect.height + popup_rect.y) * 0.5;
    harness.move_mouse_to(gap_x, gap_y);
    advance_frame_and_pump(&mut harness, 0.02);
    std::thread::sleep(std::time::Duration::from_millis(340));
    advance_frame_and_pump(&mut harness, 0.02);
    assert!(
        harness.query("#w78-menu-popup").is_some(),
        "LD-1: Stationary hover in Menu trough must remain open"
    );

    // 3. Re-enter trigger and click within < 500ms -> sticks open and promotes to click-owned modal!
    //    Re-open fresh first so elapsed < 500ms is guaranteed regardless of trough sleep.
    harness.move_mouse_to(5.0, 5.0);
    advance_frame_and_pump(&mut harness, 0.03);
    advance_frame_and_pump(&mut harness, 0.03);
    assert!(harness.query("#w78-menu-popup").is_none());

    harness.move_mouse_to(tx, ty);
    advance_frame_and_pump(&mut harness, 0.02);
    assert!(harness.query("#w78-menu-popup").is_some());

    click_and_pump(&mut harness, "#w78-menu-trigger");
    advance_frame_and_pump(&mut harness, 0.02);
    assert!(
        harness.query("#w78-menu-popup").is_some(),
        "LD-2: Impatient click (< 500ms) on hover-opened Menu trigger must stick open"
    );
    assert!(
        harness.attr("#w78-outside", "inert").is_some(),
        "LD-2: Promoting hover-opened modal Menu to click-owned must engage modal inert shield"
    );

    // Moving mouse away after promotion must NOT close the menu.
    harness.move_mouse_to(5.0, 5.0);
    advance_frame_and_pump(&mut harness, 0.03);
    advance_frame_and_pump(&mut harness, 0.03);
    assert!(
        harness.query("#w78-menu-popup").is_some(),
        "LD-2: Click-promoted Menu must ignore hover-leave"
    );

    // Second click on trigger closes it.
    click_and_pump(&mut harness, "#w78-menu-trigger");
    advance_frame_and_pump(&mut harness, 0.03);
    assert!(harness.query("#w78-menu-popup").is_none());

    // 4. Patient click (>= 500ms after hover open) closes the menu.
    harness.move_mouse_to(5.0, 5.0);
    advance_frame_and_pump(&mut harness, 0.02);
    harness.move_mouse_to(tx, ty);
    advance_frame_and_pump(&mut harness, 0.02);
    assert!(harness.query("#w78-menu-popup").is_some());
    std::thread::sleep(std::time::Duration::from_millis(530));
    advance_frame_and_pump(&mut harness, 0.02);
    click_and_pump(&mut harness, "#w78-menu-trigger");
    advance_frame_and_pump(&mut harness, 0.03);
    assert!(
        harness.query("#w78-menu-popup").is_none(),
        "LD-2: Patient click (>= 500ms) on hover-opened Menu trigger must close"
    );

    // (b) Detached handle open_on_hover Menu: hover -> < 500ms click sticks & survives leave -> 2nd click closes.
    let (dtx, dty) = harness.center_of("#w78-det-menu-trigger");
    harness.move_mouse_to(dtx, dty);
    advance_frame_and_pump(&mut harness, 0.02);
    advance_frame_and_pump(&mut harness, 0.02);
    assert!(harness.query("#w78-det-menu-popup").is_some());

    click_and_pump(&mut harness, "#w78-det-menu-trigger");
    advance_frame_and_pump(&mut harness, 0.02);
    assert!(
        harness.query("#w78-det-menu-popup").is_some(),
        "LD-2: Detached open_on_hover Menu trigger must stick open on < 500ms click"
    );
    harness.move_mouse_to(5.0, 5.0);
    advance_frame_and_pump(&mut harness, 0.03);
    advance_frame_and_pump(&mut harness, 0.03);
    assert!(
        harness.query("#w78-det-menu-popup").is_some(),
        "LD-2: Detached click-promoted Menu must ignore hover-leave"
    );
    click_and_pump(&mut harness, "#w78-det-menu-trigger");
    advance_frame_and_pump(&mut harness, 0.03);
    assert!(harness.query("#w78-det-menu-popup").is_none());
}
