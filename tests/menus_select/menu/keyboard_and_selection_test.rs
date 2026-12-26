#![allow(unused_imports)]

use std::{cell::RefCell, rc::Rc};

use crate::common::native_fixture::*;
use dioxus::prelude::*;
use keyboard_types::{Code, Key, NamedKey};
use monoxus::foundation::shared::Direction;
use monoxus_dom_menus::menu::{CheckedState, Menu, MenuArrow, MenuCheckboxItem, MenuPopup, MenuPositioner, MenuGroup, MenuGroupLabel, MenuItem, MenuCheckboxItemIndicator, MenuRadioItemIndicator, MenuPortal, MenuRadioGroup, MenuRadioItem, MenuRoot, MenuRootContext, MenuSelectEvent, MenuSeparator, MenuSubmenuRoot, MenuSubmenuTrigger, MenuTrigger};

use super::fixtures::NativeDropdownFullScenario;

#[test]
fn native_menu_pointer_open_placement_css_vars_and_aria() {
    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut harness = mount_native_scenario(NativeDropdownFullScenario);

    // Closed ARIA state
    assert_eq!(
        harness.attr("#dm-trig", "aria-haspopup").as_deref(),
        Some("menu")
    );
    assert_eq!(
        harness.attr("#dm-trig", "aria-expanded").as_deref(),
        Some("false")
    );
    assert_eq!(harness.attr("#dm-trig", "aria-controls"), None);
    assert_eq!(
        harness
            .attr("#dm-trig", "data-monoxus-menu-trigger")
            .as_deref(),
        Some("")
    );
    assert!(harness.query("#dm-content").is_none());

    // Click trigger -> opens on pointerdown below trigger with canonical + radix CSS vars
    click_and_pump(&mut harness, "#dm-trig");
    advance_frame_and_pump(&mut harness, 0.02);

    assert_eq!(
        harness.attr("#dm-trig", "aria-expanded").as_deref(),
        Some("true")
    );
    assert_eq!(
        harness.attr("#dm-trig", "aria-controls").as_deref(),
        Some("dm-content")
    );
    assert!(harness.query("#dm-content").is_some());
    assert_relative_below(&harness, "#dm-trig", "#dm-content", 2.0);

    let pos_style = harness.attr("#dm-pos", "style").unwrap_or_default();
    assert!(
        pos_style.contains("--monoxus-menu-content-transform-origin:"),
        "pos_style={pos_style}"
    );
    assert!(
        pos_style.contains("--monoxus-menu-anchor-width: 120px;"),
        "pos_style={pos_style}"
    );
    assert!(
        pos_style.contains("--radix-menu-trigger-width: 120px;"),
        "pos_style={pos_style}"
    );
    assert!(
        pos_style.contains("--radix-menu-content-available-height:"),
        "pos_style={pos_style}"
    );
    assert!(
        pos_style.contains("--transform-origin:"),
        "Menu must emit Base UI unprefixed --transform-origin, pos_style={pos_style}"
    );
    assert!(
        pos_style.contains("--anchor-width: 120px;"),
        "Menu must emit Base UI unprefixed --anchor-width, pos_style={pos_style}"
    );
    assert!(
        pos_style.contains("--available-height:"),
        "Menu must emit Base UI unprefixed --available-height, pos_style={pos_style}"
    );

    // Clicking trigger while open closes cleanly (trigger_id is in MenuVariant::Menu dismiss boundaries)
    click_and_pump(&mut harness, "#dm-trig");
    advance_frame_and_pump(&mut harness, 0.02);
    assert!(
        harness.query("#dm-content").is_none(),
        "Clicking MenuTrigger while open must toggle Menu closed via dismiss boundary"
    );
    assert_eq!(
        harness.attr("#dm-trig", "data-state").as_deref(),
        Some("closed")
    );

    // Re-open via trigger click before testing group ARIA + outside click
    click_and_pump(&mut harness, "#dm-trig");
    advance_frame_and_pump(&mut harness, 0.02);
    assert!(harness.query("#dm-content").is_some());

    // Group heading automatically linked via aria-labelledby (3B D-6)
    assert_eq!(
        harness.attr("#dm-grp", "aria-labelledby").as_deref(),
        Some("dm-grp-heading")
    );
    assert_eq!(harness.attr("#dm-grp", "role").as_deref(), Some("group"));
    assert_eq!(
        harness.attr("#dm-sep", "role").as_deref(),
        Some("separator")
    );

    // Modal outside click closes menu without clicking outside button (`DM-3`)
    click_and_pump(&mut harness, "#dm-next-focus");
    advance_frame_and_pump(&mut harness, 0.02);
    assert!(harness.query("#dm-content").is_none());
    assert_eq!(
        harness
            .attr("#dm-probe-state", "data-outside-clicks")
            .as_deref(),
        Some("0")
    );
}

#[test]
fn native_menu_keyboard_nav_typeahead_selection_and_escape() {
    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut harness = mount_native_scenario(NativeDropdownFullScenario);

    // Enter on trigger opens and focuses first enabled item (`DM-2`)
    focus_node(&mut harness, "#dm-trig");
    send_key_and_pump(&mut harness, Key::Named(NamedKey::Enter), Code::Enter);
    advance_frame_and_pump(&mut harness, 0.02);
    assert!(harness.query("#dm-content").is_some());
    assert_native_focus_id(&harness, "dm-item-cut");
    assert_eq!(
        harness.attr("#dm-item-cut", "data-highlighted").as_deref(),
        Some("")
    );

    // ArrowDown skips disabled item ("dm-item-disabled") and lands on "dm-item-paste" (`M-6`)
    send_key_and_pump(
        &mut harness,
        Key::Named(NamedKey::ArrowDown),
        Code::ArrowDown,
    );
    assert_native_focus_id(&harness, "dm-item-paste");

    // Enter on item with close_on_select = false fires on_select and keeps menu open (`M-10`)
    send_key_and_pump(&mut harness, Key::Named(NamedKey::Enter), Code::Enter);
    assert!(harness.query("#dm-content").is_some());
    assert_eq!(
        harness.attr("#dm-probe-state", "data-selected").as_deref(),
        Some("paste")
    );

    // ArrowDown to "dm-item-prevent" (Print) and Space activates with prevent_default() -> stays open (`M-10`)
    send_key_and_pump(
        &mut harness,
        Key::Named(NamedKey::ArrowDown),
        Code::ArrowDown,
    );
    assert_native_focus_id(&harness, "dm-item-prevent");
    send_key_and_pump(&mut harness, Key::Character(" ".into()), Code::Space);
    assert!(harness.query("#dm-content").is_some());
    assert_eq!(
        harness.attr("#dm-probe-state", "data-selected").as_deref(),
        Some("paste,prevent")
    );

    // Typeahead 'p' cycles from Print -> Paste (`M-13`)
    send_key_and_pump(&mut harness, Key::Character("p".into()), Code::KeyP);
    assert_native_focus_id(&harness, "dm-item-paste");

    // End highlights last enabled item ("dm-sub-trig"), ArrowDown wraps to first ("dm-item-cut") (`3B D-5`)
    send_key_and_pump(&mut harness, Key::Named(NamedKey::End), Code::End);
    assert_native_focus_id(&harness, "dm-sub-trig");
    send_key_and_pump(
        &mut harness,
        Key::Named(NamedKey::ArrowDown),
        Code::ArrowDown,
    );
    assert_native_focus_id(&harness, "dm-item-cut");

    // Escape closes menu and returns focus to trigger (`3B D-2`)
    send_key_and_pump(&mut harness, Key::Named(NamedKey::Escape), Code::Escape);
    advance_frame_and_pump(&mut harness, 0.02);
    assert!(harness.query("#dm-content").is_none());
    assert_native_focus_id(&harness, "dm-trig");
}

#[test]
fn native_menu_checkbox_radio_submenu_and_non_modal_tab_out() {
    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut harness = mount_native_scenario(NativeDropdownFullScenario);

    // Switch to non-modal first, then open via Enter
    click_and_pump(&mut harness, "#dm-toggle-modal");
    focus_node(&mut harness, "#dm-trig");
    send_key_and_pump(
        &mut harness,
        Key::Named(NamedKey::ArrowDown),
        Code::ArrowDown,
    );
    advance_frame_and_pump(&mut harness, 0.02);
    assert!(harness.query("#dm-content").is_some());

    // Indeterminate CheckboxItem transitions Indeterminate -> Checked (`M-8`, `3B D-4`)
    assert_eq!(
        harness.attr("#dm-item-tri", "aria-checked").as_deref(),
        Some("mixed")
    );
    assert_eq!(
        harness.attr("#dm-item-tri", "data-state").as_deref(),
        Some("indeterminate")
    );
    assert!(harness.query("#dm-tri-ind").is_some());

    click_and_pump(&mut harness, "#dm-item-tri");
    assert_eq!(
        harness.attr("#dm-item-tri", "aria-checked").as_deref(),
        Some("true")
    );

    // CheckboxGroup toggles bold/italic (`3B D-4`) and force_mount keeps italic indicator mounted (`M-10`)
    assert!(harness.query("#dm-italic-ind").is_some());
    assert_eq!(
        harness.attr("#dm-italic-ind", "data-state").as_deref(),
        Some("unchecked")
    );
    click_and_pump(&mut harness, "#dm-cb-italic");
    assert_eq!(
        harness.attr("#dm-probe-state", "data-group").as_deref(),
        Some("bold,italic")
    );

    // RadioGroup switches exclusive selection (`M-9`)
    click_and_pump(&mut harness, "#dm-rad-right");
    assert_eq!(
        harness.attr("#dm-probe-state", "data-radio").as_deref(),
        Some("right")
    );
    assert_eq!(
        harness.attr("#dm-rad-right", "aria-checked").as_deref(),
        Some("true")
    );
    assert_eq!(
        harness.attr("#dm-rad-left", "aria-checked").as_deref(),
        Some("false")
    );

    // Hover SubTrigger opens after 100ms delay (`3B D-1`)
    let (stx, sty) = harness.center_of("#dm-sub-trig");
    harness.move_mouse_to(stx, sty);
    std::thread::sleep(std::time::Duration::from_millis(130));
    advance_frame_and_pump(&mut harness, 0.02);
    assert!(harness.query("#dm-sub-content").is_some());

    // Focus sub-item then ArrowLeft closes submenu back to SubTrigger
    focus_node(&mut harness, "#dm-sub-email");
    send_key_and_pump(
        &mut harness,
        Key::Named(NamedKey::ArrowLeft),
        Code::ArrowLeft,
    );
    advance_frame_and_pump(&mut harness, 0.02);
    assert!(harness.query("#dm-sub-content").is_none());
    assert_native_focus_id(&harness, "dm-sub-trig");

    // Non-modal Tab moves focus to next tabbable element after trigger ("dm-next-focus") (`3B D-3`)
    send_key_and_pump(&mut harness, Key::Named(NamedKey::Tab), Code::Tab);
    advance_frame_and_pump(&mut harness, 0.02);
    assert!(harness.query("#dm-content").is_none());
    assert_native_focus_id(&harness, "dm-next-focus");

    // Re-open and Shift+Tab moves focus to previous tabbable element before trigger ("dm-prev-focus")
    focus_node(&mut harness, "#dm-trig");
    send_key_and_pump(&mut harness, Key::Named(NamedKey::Enter), Code::Enter);
    advance_frame_and_pump(&mut harness, 0.02);
    send_key_and_pump_with(
        &mut harness,
        Key::Named(NamedKey::Tab),
        Code::Tab,
        Modifiers::SHIFT,
    );
    advance_frame_and_pump(&mut harness, 0.02);
    assert!(harness.query("#dm-content").is_none());
    assert_native_focus_id(&harness, "dm-prev-focus");
}

#[component]
fn NativeDropdownScrollableScenario() -> Element {
    rsx! {
        div {
            style: "padding: 24px;",
            MenuRoot {
                MenuTrigger {
                    id: "dm-scroll-trig",
                    style: "box-sizing: border-box; width: 120px; height: 32px;",
                    "Scrollable"
                }
                MenuPortal {
                    MenuPositioner { MenuPopup {
                        id: "dm-scroll-content",
                        style: "box-sizing: border-box; width: 180px; max-height: 100px; overflow-y: auto; padding: 4px; display: flex; flex-direction: column; gap: 2px; background: white;",
                        MenuItem { id: "dm-scroll-alpha", style: "height: 28px; flex-shrink: 0;", "Alpha" }
                        MenuItem { id: "dm-scroll-bravo", style: "height: 28px; flex-shrink: 0;", "Bravo" }
                        MenuItem { id: "dm-scroll-charlie", style: "height: 28px; flex-shrink: 0;", "Charlie" }
                        MenuItem { id: "dm-scroll-delta", style: "height: 28px; flex-shrink: 0;", "Delta" }
                        MenuItem { id: "dm-scroll-echo", style: "height: 28px; flex-shrink: 0;", "Echo" }
                        MenuItem { id: "dm-scroll-foxtrot", style: "height: 28px; flex-shrink: 0;", "Foxtrot" }
                        MenuItem { id: "dm-scroll-golf", style: "height: 28px; flex-shrink: 0;", "Golf" }
                        MenuItem { id: "dm-scroll-zulu", style: "height: 28px; flex-shrink: 0;", "Zulu" }
                    } }
                }
            }
        }
    }
}

#[test]
fn native_menu_keyboard_and_typeahead_auto_scrolls_scrollable_content() {
    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut harness = mount_native_scenario(NativeDropdownScrollableScenario);

    focus_node(&mut harness, "#dm-scroll-trig");
    send_key_and_pump(&mut harness, Key::Named(NamedKey::Enter), Code::Enter);
    advance_frame_and_pump(&mut harness, 0.02);
    advance_frame_and_pump(&mut harness, 0.02);
    assert!(harness.query("#dm-scroll-content").is_some());
    assert_native_focus_id(&harness, "dm-scroll-alpha");

    let content_node = harness.node("#dm-scroll-content");
    let content_rect = harness.layout_rect("#dm-scroll-content");
    assert!(
        content_rect.height <= 102.0,
        "Scrollable menu content must honor max-height, got {}",
        content_rect.height
    );
    let initial_scroll_y = harness
        .base()
        .get_node(content_node)
        .expect("content node")
        .scroll_offset()
        .y;
    assert!(
        initial_scroll_y <= 1.0,
        "initial_scroll_y={initial_scroll_y}"
    );

    // ArrowDown down to offscreen Foxtrot must scroll container
    for expected in [
        "dm-scroll-bravo",
        "dm-scroll-charlie",
        "dm-scroll-delta",
        "dm-scroll-echo",
        "dm-scroll-foxtrot",
    ] {
        send_key_and_pump(
            &mut harness,
            Key::Named(NamedKey::ArrowDown),
            Code::ArrowDown,
        );
        assert_native_focus_id(&harness, expected);
    }
    advance_frame_and_pump(&mut harness, 0.02);

    let after_arrow_scroll_y = harness
        .base()
        .get_node(content_node)
        .expect("content node")
        .scroll_offset()
        .y;
    assert!(
        after_arrow_scroll_y > 0.0,
        "ArrowDown to offscreen item must scroll menu container"
    );
    let foxtrot_rect = harness.layout_rect("#dm-scroll-foxtrot");
    assert!(
        foxtrot_rect.y >= content_rect.y - 1.0
            && foxtrot_rect.y + foxtrot_rect.height
                <= content_rect.y + content_rect.height + 1.0,
        "Foxtrot {foxtrot_rect:?} must be visible inside {content_rect:?}"
    );

    // Pointer hover over visible sibling (Echo) must NOT scroll (`prevent_scroll = true`)
    let (ex, ey) = harness.center_of("#dm-scroll-echo");
    harness.move_mouse_to(ex, ey);
    harness.pump();
    let after_hover_scroll_y = harness
        .base()
        .get_node(content_node)
        .expect("content node")
        .scroll_offset()
        .y;
    assert!(
        (after_hover_scroll_y - after_arrow_scroll_y).abs() <= 1.0,
        "Pointer hover must not change scroll (before={after_arrow_scroll_y}, after={after_hover_scroll_y})"
    );

    // Typeahead 'z' jumps to Zulu at the bottom and scrolls it into view
    send_key_and_pump(&mut harness, Key::Character("z".into()), Code::KeyZ);
    advance_frame_and_pump(&mut harness, 0.02);
    assert_native_focus_id(&harness, "dm-scroll-zulu");
    let after_typeahead_scroll_y = harness
        .base()
        .get_node(content_node)
        .expect("content node")
        .scroll_offset()
        .y;
    assert!(
        after_typeahead_scroll_y > after_arrow_scroll_y,
        "Typeahead to Zulu must scroll further down (prev={after_arrow_scroll_y}, now={after_typeahead_scroll_y})"
    );
    let zulu_rect = harness.layout_rect("#dm-scroll-zulu");
    assert!(
        zulu_rect.y >= content_rect.y - 1.0
            && zulu_rect.y + zulu_rect.height <= content_rect.y + content_rect.height + 1.0,
        "Zulu {zulu_rect:?} must be visible inside {content_rect:?}"
    );

    // Home returns to Alpha at the top and scrolls back to top
    send_key_and_pump(&mut harness, Key::Named(NamedKey::Home), Code::Home);
    advance_frame_and_pump(&mut harness, 0.02);
    assert_native_focus_id(&harness, "dm-scroll-alpha");
    let after_home_scroll_y = harness
        .base()
        .get_node(content_node)
        .expect("content node")
        .scroll_offset()
        .y;
    assert!(
        after_home_scroll_y <= 5.0,
        "Home must scroll back to top (within 4px container padding), got {after_home_scroll_y}"
    );
    let alpha_rect = harness.layout_rect("#dm-scroll-alpha");
    assert!(
        alpha_rect.y >= content_rect.y - 1.0
            && alpha_rect.y + alpha_rect.height <= content_rect.y + content_rect.height + 1.0,
        "Alpha {alpha_rect:?} must be visible inside {content_rect:?}"
    );
}

#[component]
pub(super) fn NativeDropdownLoopClampScenario() -> Element {
    rsx! {
        div {
            style: "padding: 24px;",
            MenuRoot {
                loop_focus: false,
                MenuTrigger {
                    id: "dm-clamp-trig",
                    style: "box-sizing: border-box; width: 120px; height: 32px;",
                    "Clamp"
                }
                MenuPortal {
                    MenuPositioner { MenuPopup {
                        id: "dm-clamp-content",
                        style: "width: 160px; padding: 4px; background: white;",
                        MenuItem { id: "dm-clamp-1", "First" }
                        MenuItem { id: "dm-clamp-2", "Second" }
                        MenuItem { id: "dm-clamp-3", "Third" }
                    } }
                }
            }
        }
    }
}

#[test]
fn native_menu_loop_focus_false_inherited_from_root_clamps_navigation() {
    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut harness = mount_native_scenario(NativeDropdownLoopClampScenario);

    focus_node(&mut harness, "#dm-clamp-trig");
    send_key_and_pump(&mut harness, Key::Named(NamedKey::Enter), Code::Enter);
    advance_frame_and_pump(&mut harness, 0.02);
    assert!(harness.query("#dm-clamp-content").is_some());
    assert_native_focus_id(&harness, "dm-clamp-1");

    // ArrowUp at first item must clamp at first item (no wrap to dm-clamp-3)
    send_key_and_pump(&mut harness, Key::Named(NamedKey::ArrowUp), Code::ArrowUp);
    assert_native_focus_id(&harness, "dm-clamp-1");

    // Jump to last item, ArrowDown at last item must clamp at last item (no wrap to dm-clamp-1)
    send_key_and_pump(&mut harness, Key::Named(NamedKey::End), Code::End);
    assert_native_focus_id(&harness, "dm-clamp-3");
    send_key_and_pump(
        &mut harness,
        Key::Named(NamedKey::ArrowDown),
        Code::ArrowDown,
    );
    assert_native_focus_id(&harness, "dm-clamp-3");
}

#[component]
fn NativeDropdownReactiveIndicatorScenario() -> Element {
    let mut group_disabled = use_signal(|| false);
    let mut standalone_disabled = use_signal(|| false);
    let mut radio_disabled = use_signal(|| false);
    let mut swap_callbacks = use_signal(|| false);
    let mut cb_group_log1 = use_signal(Vec::<String>::new);
    let mut cb_group_log2 = use_signal(Vec::<String>::new);
    let mut cb_vals = use_signal(|| vec!["bold".to_string()]);
    let mut radio_log1 = use_signal(Vec::<String>::new);
    let mut radio_log2 = use_signal(Vec::<String>::new);

    let cb_on_change = if swap_callbacks() {
        EventHandler::new(move |vals: Vec<String>| cb_group_log2.write().push(vals.join("+")))
    } else {
        EventHandler::new(move |vals: Vec<String>| cb_group_log1.write().push(vals.join("+")))
    };
    let radio_on_change = if swap_callbacks() {
        EventHandler::new(move |val: String| radio_log2.write().push(val))
    } else {
        EventHandler::new(move |val: String| radio_log1.write().push(val))
    };

    rsx! {
        div { style: "padding: 20px;",
            span { id: "dm-d6-cbg-log1", "{cb_group_log1.read().join(\",\")}" }
            span { id: "dm-d6-cbg-log2", "{cb_group_log2.read().join(\",\")}" }
            span { id: "dm-d6-rg-log1", "{radio_log1.read().join(\",\")}" }
            span { id: "dm-d6-rg-log2", "{radio_log2.read().join(\",\")}" }

            MenuRoot {
                modal: false,
                default_open: true,
                MenuTrigger { id: "dm-d6-trig", "Open" }
                MenuPopup {
                    id: "dm-d6-content",
                    button {
                        id: "dm-d6-toggle-disabled",
                        r#type: "button",
                        onclick: move |_| {
                            let next = !group_disabled();
                            group_disabled.set(next);
                            standalone_disabled.set(next);
                            radio_disabled.set(next);
                        },
                        "Toggle Disabled"
                    }
                    button {
                        id: "dm-d6-swap-cb",
                        r#type: "button",
                        onclick: move |_| swap_callbacks.set(true),
                        "Swap Callbacks"
                    }
                    MenuCheckboxItem {
                        id: "dm-d6-tri",
                        default_checked: CheckedState::Indeterminate,
                        disabled: standalone_disabled(),
                        close_on_select: false,
                        MenuCheckboxItemIndicator { id: "dm-d6-tri-ind", "*" }
                        "Tri-state"
                    }
                    MenuGroup {
                        MenuCheckboxItem {
                            id: "dm-d6-bold",
                            checked: Some(CheckedState::from(cb_vals.read().iter().any(|v| v == "bold"))),
                            disabled: group_disabled(),
                            on_checked_change: move |next: CheckedState| {
                                let mut vals = cb_vals.read().clone();
                                if matches!(next, CheckedState::Checked) {
                                    if !vals.iter().any(|v| v == "bold") {
                                        vals.push("bold".to_string());
                                    }
                                } else {
                                    vals.retain(|v| v != "bold");
                                }
                                cb_vals.set(vals.clone());
                                cb_on_change.call(vals);
                            },
                            close_on_select: false,
                            MenuCheckboxItemIndicator { id: "dm-d6-bold-ind", "✓" }
                            "Bold"
                        }
                        MenuCheckboxItem {
                            id: "dm-d6-italic",
                            checked: Some(CheckedState::from(cb_vals.read().iter().any(|v| v == "italic"))),
                            disabled: group_disabled(),
                            on_checked_change: move |next: CheckedState| {
                                let mut vals = cb_vals.read().clone();
                                if matches!(next, CheckedState::Checked) {
                                    if !vals.iter().any(|v| v == "italic") {
                                        vals.push("italic".to_string());
                                    }
                                } else {
                                    vals.retain(|v| v != "italic");
                                }
                                cb_vals.set(vals.clone());
                                cb_on_change.call(vals);
                            },
                            close_on_select: false,
                            MenuCheckboxItemIndicator {
                                id: "dm-d6-italic-ind",
                                force_mount: true,
                                "✓"
                            }
                            "Italic"
                        }
                    }
                    MenuRadioGroup {
                        default_value: Some("a".to_string()),
                        on_value_change: Some(radio_on_change),
                        MenuRadioItem {
                            id: "dm-d6-r-a",
                            value: "a".to_string(),
                            disabled: radio_disabled(),
                            close_on_select: false,
                            MenuRadioItemIndicator { id: "dm-d6-r-a-ind", "●" }
                            "Alpha"
                        }
                        MenuRadioItem {
                            id: "dm-d6-r-b",
                            value: "b".to_string(),
                            close_on_select: false,
                            MenuRadioItemIndicator {
                                id: "dm-d6-r-b-ind",
                                force_mount: true,
                                "●"
                            }
                            "Beta"
                        }
                    }
                }
            }
        }
    }
}

#[test]
fn fm_w3_d6_menu_reactive_item_indicator_and_group_callbacks() {
    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut harness = mount_native_scenario(NativeDropdownReactiveIndicatorScenario);
    advance_frame_and_pump(&mut harness, 0.02);

    // Standalone tri-state CheckboxItem: Indeterminate -> Checked -> Unchecked while open
    assert_eq!(
        harness.attr("#dm-d6-tri-ind", "data-state").as_deref(),
        Some("indeterminate")
    );
    click_and_pump(&mut harness, "#dm-d6-tri");
    assert!(harness.query("#dm-d6-content").is_some());
    assert_eq!(
        harness.attr("#dm-d6-tri-ind", "data-state").as_deref(),
        Some("checked")
    );
    click_and_pump(&mut harness, "#dm-d6-tri");
    assert!(
        harness.query("#dm-d6-tri-ind").is_none(),
        "Unchecked standalone CheckboxItem indicator must unmount live"
    );
    click_and_pump(&mut harness, "#dm-d6-tri");
    assert_eq!(
        harness.attr("#dm-d6-tri-ind", "data-state").as_deref(),
        Some("checked")
    );

    // CheckboxGroup default & force_mount indicators + post-mount callback swap
    assert_eq!(
        harness.attr("#dm-d6-bold-ind", "data-state").as_deref(),
        Some("checked")
    );
    assert_eq!(
        harness.attr("#dm-d6-italic-ind", "data-state").as_deref(),
        Some("unchecked")
    );
    click_and_pump(&mut harness, "#dm-d6-swap-cb");
    click_and_pump(&mut harness, "#dm-d6-bold");
    assert!(
        harness.query("#dm-d6-bold-ind").is_none(),
        "Unchecked CheckboxGroup item indicator must unmount live"
    );
    click_and_pump(&mut harness, "#dm-d6-italic");
    assert_eq!(
        harness.attr("#dm-d6-italic-ind", "data-state").as_deref(),
        Some("checked")
    );
    assert_eq!(harness.text_content("#dm-d6-cbg-log1"), "");
    assert_eq!(harness.text_content("#dm-d6-cbg-log2"), ",italic");

    // RadioGroup default & force_mount indicators + post-mount callback swap
    assert_eq!(
        harness.attr("#dm-d6-r-a-ind", "data-state").as_deref(),
        Some("checked")
    );
    assert_eq!(
        harness.attr("#dm-d6-r-b-ind", "data-state").as_deref(),
        Some("unchecked")
    );
    click_and_pump(&mut harness, "#dm-d6-r-b");
    assert!(
        harness.query("#dm-d6-r-a-ind").is_none(),
        "Deselected RadioItem indicator must unmount live"
    );
    assert_eq!(
        harness.attr("#dm-d6-r-b-ind", "data-state").as_deref(),
        Some("checked")
    );
    assert_eq!(harness.text_content("#dm-d6-rg-log1"), "");
    assert_eq!(harness.text_content("#dm-d6-rg-log2"), "b");

    // Dynamic disabled propagation to mounted indicators
    click_and_pump(&mut harness, "#dm-d6-r-a");
    assert!(harness.query("#dm-d6-r-a-ind").is_some());
    assert_eq!(harness.attr("#dm-d6-tri-ind", "data-disabled"), None);
    assert_eq!(harness.attr("#dm-d6-italic-ind", "data-disabled"), None);
    assert_eq!(harness.attr("#dm-d6-r-a-ind", "data-disabled"), None);

    click_and_pump(&mut harness, "#dm-d6-toggle-disabled");
    assert_eq!(
        harness.attr("#dm-d6-tri-ind", "data-disabled").as_deref(),
        Some("")
    );
    assert_eq!(
        harness
            .attr("#dm-d6-italic-ind", "data-disabled")
            .as_deref(),
        Some("")
    );
    assert_eq!(
        harness.attr("#dm-d6-r-a-ind", "data-disabled").as_deref(),
        Some("")
    );
}

#[test]
fn native_menu_nested_submenu_moves_keyboard_focus_into_submenu() {
    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());

    #[component]
    fn NestedSubmenuFocusScenario() -> Element {
        let mut last_selected = use_signal(String::new);
        rsx! {
            div { style: "padding: 24px;",
                span { id: "a4-sub-selected", "{last_selected}" }
                MenuRoot {
                    MenuTrigger {
                        id: Some("a4-trig".to_string()),
                        style: Some("width: 120px; height: 32px;".to_string()),
                        "Actions"
                    }
                    MenuPortal {
                        MenuPositioner {
                            id: Some("a4-pos".to_string()),
                            MenuPopup {
                                id: Some("a4-popup".to_string()),
                                style: Some("width: 180px;".to_string()),
                                MenuItem {
                                    id: Some("a4-item-top".to_string()),
                                    style: Some("height: 28px;".to_string()),
                                    on_select: move |_| last_selected.set("top".to_string()),
                                    "Top Item"
                                }
                                MenuSubmenuRoot {
                                    MenuSubmenuTrigger {
                                        id: Some("a4-sub-trig".to_string()),
                                        style: Some("height: 28px;".to_string()),
                                        "Share"
                                    }
                                    MenuPortal {
                                        MenuPositioner {
                                            id: Some("a4-sub-pos".to_string()),
                                            MenuPopup {
                                                id: Some("a4-sub-popup".to_string()),
                                                style: Some("width: 160px;".to_string()),
                                                MenuItem {
                                                    id: Some("a4-sub-email".to_string()),
                                                    style: Some("height: 28px;".to_string()),
                                                    on_select: move |_| last_selected.set("email".to_string()),
                                                    "Email"
                                                }
                                                MenuItem {
                                                    id: Some("a4-sub-copy".to_string()),
                                                    style: Some("height: 28px;".to_string()),
                                                    on_select: move |_| last_selected.set("copy".to_string()),
                                                    "Copy Link"
                                                }
                                            }
                                        }
                                    }
                                }
                                MenuItem {
                                    id: Some("a4-item-bottom".to_string()),
                                    style: Some("height: 28px;".to_string()),
                                    on_select: move |_| last_selected.set("bottom".to_string()),
                                    "Bottom Item"
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    let mut harness = mount_native_scenario(NestedSubmenuFocusScenario);

    // 1. Focus trigger and open parent menu via ArrowDown -> highlights first parent item.
    focus_node(&mut harness, "#a4-trig");
    send_key_and_pump(
        &mut harness,
        Key::Named(NamedKey::ArrowDown),
        Code::ArrowDown,
    );
    advance_frame_and_pump(&mut harness, 0.02);
    assert!(harness.query("#a4-popup").is_some());
    assert_native_focus_id(&harness, "#a4-item-top");

    // 2. ArrowDown to submenu trigger, then ArrowRight to open nested submenu.
    send_key_and_pump(
        &mut harness,
        Key::Named(NamedKey::ArrowDown),
        Code::ArrowDown,
    );
    assert_native_focus_id(&harness, "#a4-sub-trig");

    send_key_and_pump(
        &mut harness,
        Key::Named(NamedKey::ArrowRight),
        Code::ArrowRight,
    );
    advance_frame_and_pump(&mut harness, 0.02);
    assert!(
        harness.query("#a4-sub-popup").is_some(),
        "ArrowRight on MenuSubmenuTrigger must open submenu popup"
    );
    assert_native_focus_id(&harness, "#a4-sub-email");

    // 3. ArrowDown / ArrowUp must navigate INSIDE the submenu (not parent menu!).
    send_key_and_pump(
        &mut harness,
        Key::Named(NamedKey::ArrowDown),
        Code::ArrowDown,
    );
    assert_native_focus_id(&harness, "#a4-sub-copy");

    send_key_and_pump(&mut harness, Key::Named(NamedKey::ArrowUp), Code::ArrowUp);
    assert_native_focus_id(&harness, "#a4-sub-email");
}
