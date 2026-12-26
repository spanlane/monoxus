#![allow(unused_imports)]

use crate::common::native_fixture::*;
use dioxus::prelude::*;
use keyboard_types::{Code, Key, NamedKey};
use monoxus::foundation::{compose::Slottable, shared::ScopeHandle};
use monoxus_dom_menus::command::*;

#[component]
fn NativeCommandScenario() -> Element {
    let mut selected_log = use_signal(String::new);
    let mut show_dynamic_item = use_signal(|| true);
    let mut search_val = use_signal(String::new);

    rsx! {
        div {
            button {
                id: "toggle-dynamic",
                onclick: move |_| show_dynamic_item.toggle(),
                "Toggle"
            }
            button {
                id: "set-search-prof",
                onclick: move |_| search_val.set("Profile".to_string()),
                "Filter Profile"
            }
            button {
                id: "set-search-empty",
                onclick: move |_| search_val.set("zzzzzz".to_string()),
                "Filter Empty"
            }
            button {
                id: "clear-search",
                onclick: move |_| search_val.set(String::new()),
                "Clear"
            }
            div { id: "selected-log", "data-selected-log": "{selected_log}", "{selected_log}" }
            CommandRoot {
                id: "native-cmd",
                label: "Palette",
                loop_focus: true,
                vim_bindings: true,
                CommandInput {
                    id: "native-cmd-input",
                    value: Some(search_val()),
                    on_value_change: move |v: String| search_val.set(v),
                    placeholder: "Type...",
                }
                CommandList { id: "native-cmd-list",
                    CommandViewport { id: "native-cmd-viewport",
                        CommandEmpty { id: "native-cmd-empty", "Nothing found" }
                        CommandGroup { id: "native-g1", value: "Suggestions",
                            CommandGroupHeading { id: "native-h1", "Suggestions" }
                            CommandGroupItems { id: "native-gi1",
                                CommandItem {
                                    id: "item-cal",
                                    value: "Calendar",
                                    on_select: move |_| selected_log.set("Calendar".to_string()),
                                    "Calendar"
                                }
                                CommandItem {
                                    id: "item-dis",
                                    value: "Disabled",
                                    disabled: true,
                                    on_select: move |_| selected_log.set("Disabled".to_string()),
                                    "Disabled"
                                }
                                if show_dynamic_item() {
                                    CommandItem {
                                        id: "item-dyn",
                                        value: "Dynamic",
                                        on_select: move |_| selected_log.set("Dynamic".to_string()),
                                        "Dynamic"
                                    }
                                }
                            }
                        }
                        CommandSeparator { id: "native-sep" }
                        CommandGroup { id: "native-g2", value: "Settings",
                            CommandGroupHeading { id: "native-h2", "Settings" }
                            CommandGroupItems { id: "native-gi2",
                                CommandItem {
                                    id: "item-prof",
                                    value: "Profile",
                                    on_select: move |_| selected_log.set("Profile".to_string()),
                                    "Profile"
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

#[test]
fn test_native_command_virtual_focus_keyboard_filtering_and_drop_cleanup() {
    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut harness = mount_native_scenario(NativeCommandScenario);

    // Input role & ARIA attributes
    assert_eq!(
        harness.attr("#native-cmd-input", "role").as_deref(),
        Some("combobox")
    );
    assert_eq!(
        harness
            .attr("#native-cmd-input", "aria-expanded")
            .as_deref(),
        Some("true")
    );
    assert_eq!(
        harness
            .attr("#native-cmd-input", "aria-controls")
            .as_deref(),
        Some("native-cmd-viewport")
    );
    assert_eq!(
        harness
            .attr("#native-cmd-input", "aria-activedescendant")
            .as_deref(),
        Some("item-cal")
    );
    assert_eq!(
        harness.attr("#native-gi1", "aria-labelledby").as_deref(),
        Some("native-h1")
    );

    // Focus input and navigate with ArrowDown (skips disabled item-dis -> item-dyn)
    focus_node(&mut harness, "#native-cmd-input");
    assert_native_focus_id(&harness, "native-cmd-input");

    send_key_and_pump(
        &mut harness,
        Key::Named(NamedKey::ArrowDown),
        Code::ArrowDown,
    );
    assert_eq!(
        harness
            .attr("#native-cmd-input", "aria-activedescendant")
            .as_deref(),
        Some("item-dyn")
    );
    assert_eq!(
        harness.attr("#item-dyn", "data-selected").as_deref(),
        Some("")
    );
    assert_eq!(harness.attr("#item-cal", "data-selected"), None);
    assert_native_focus_id(&harness, "native-cmd-input");

    // Vim Ctrl+n moves to item-prof
    send_key_and_pump_with(
        &mut harness,
        Key::Character("n".into()),
        Code::KeyN,
        Modifiers::CONTROL,
    );
    assert_eq!(
        harness
            .attr("#native-cmd-input", "aria-activedescendant")
            .as_deref(),
        Some("item-prof")
    );

    // Enter selects active item ("Profile")
    send_key_and_pump(&mut harness, Key::Named(NamedKey::Enter), Code::Enter);
    assert_eq!(
        harness
            .attr("#selected-log", "data-selected-log")
            .as_deref(),
        Some("Profile")
    );

    // Alt+ArrowUp jumps to previous group ("Suggestions" -> item-cal)
    send_key_and_pump_with(
        &mut harness,
        Key::Named(NamedKey::ArrowUp),
        Code::ArrowUp,
        Modifiers::ALT,
    );
    assert_eq!(
        harness
            .attr("#native-cmd-input", "aria-activedescendant")
            .as_deref(),
        Some("item-cal")
    );

    // Dynamic unmount (use_drop cleanup): move to item-dyn then unmount it
    send_key_and_pump(
        &mut harness,
        Key::Named(NamedKey::ArrowDown),
        Code::ArrowDown,
    );
    assert_eq!(
        harness
            .attr("#native-cmd-input", "aria-activedescendant")
            .as_deref(),
        Some("item-dyn")
    );
    click_and_pump(&mut harness, "#toggle-dynamic");
    assert!(harness.query("#item-dyn").is_none());
    assert_eq!(
        harness
            .attr("#native-cmd-input", "aria-activedescendant")
            .as_deref(),
        Some("item-cal")
    );

    // Filtering hides empty group and separator, keeps matching group
    click_and_pump(&mut harness, "#set-search-prof");
    assert!(harness.query("#native-sep").is_none());
    assert!(harness.attr("#native-g1", "hidden").is_some());
    assert!(harness.attr("#native-g2", "hidden").is_none());
    assert_eq!(
        harness
            .attr("#native-cmd-input", "aria-activedescendant")
            .as_deref(),
        Some("item-prof")
    );

    // Non-matching search shows CommandEmpty
    click_and_pump(&mut harness, "#set-search-empty");
    assert!(harness.query("#native-cmd-empty").is_some());
}

#[component]
fn NativeCommandVisualOrderAndManualScenario() -> Element {
    let mut search_val = use_signal(String::new);
    let mut manual_search = use_signal(String::new);
    rsx! {
        div {
            button { id: "q-d", onclick: move |_| search_val.set("d".to_string()), "Search d" }
            button { id: "q-clear", onclick: move |_| search_val.set(String::new()), "Clear" }
            button { id: "m-a", onclick: move |_| manual_search.set("a".to_string()), "Manual a" }

            CommandRoot {
                id: "fm-cmd-order",
                label: "Order Test",
                CommandInput {
                    id: "fm-cmd-order-input",
                    value: Some(search_val()),
                    on_value_change: move |v: String| search_val.set(v),
                }
                CommandList {
                    CommandViewport { id: "fm-cmd-order-vp",
                        CommandGroup {
                            id: "fm-g-docs",
                            value: "docs",
                            style: "display: flex; flex-direction: column;",
                            CommandGroupHeading { "Docs" }
                            CommandGroupItems {
                                CommandItem { id: "fm-i-intro", value: "Introduction", "Introduction" }
                                CommandItem { id: "fm-i-del", value: "Delegation", "Delegation" }
                            }
                        }
                        CommandGroup {
                            id: "fm-g-other",
                            value: "other",
                            style: "display: flex; flex-direction: column;",
                            CommandGroupHeading { "Other" }
                            CommandGroupItems {
                                CommandItem { id: "fm-i-prof", value: "Profile", "Profile" }
                            }
                        }
                    }
                }
            }

            CommandRoot {
                id: "fm-cmd-manual",
                label: "Manual Test",
                should_filter: false,
                CommandInput {
                    id: "fm-cmd-manual-input",
                    value: Some(manual_search()),
                    on_value_change: move |v: String| manual_search.set(v),
                }
                CommandList {
                    CommandViewport {
                        CommandItem { id: "fm-m1", value: "m1", "M1" }
                        CommandItem { id: "fm-m2", value: "m2", "M2" }
                        CommandItem { id: "fm-m3", value: "m3", "M3" }
                    }
                }
            }
        }
    }
}

#[test]
fn test_native_command_visual_order_force_select_first_and_group_hidden() {
    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut harness = mount_native_scenario(NativeCommandVisualOrderAndManualScenario);

    // Initial: Introduction precedes Delegation
    assert_eq!(
        harness
            .attr("#fm-cmd-order-input", "aria-activedescendant")
            .as_deref(),
        Some("fm-i-intro")
    );
    assert!(harness.layout_rect("#fm-i-intro").y < harness.layout_rect("#fm-i-del").y);

    // FM-CMD-3 & FM-CMD-6: Search "d" -> Delegation outranks Introduction visually & by keyboard; Other group hidden with height 0
    click_and_pump(&mut harness, "#q-d");
    assert_eq!(
        harness
            .attr("#fm-cmd-order-input", "aria-activedescendant")
            .as_deref(),
        Some("fm-i-del")
    );
    assert!(
        harness.layout_rect("#fm-i-del").y < harness.layout_rect("#fm-i-intro").y,
        "Delegation must render above Introduction when ranked higher"
    );
    assert!(harness.attr("#fm-g-other", "hidden").is_some());
    assert_eq!(harness.layout_rect("#fm-g-other").height, 0.0);

    focus_node(&mut harness, "#fm-cmd-order-input");
    send_key_and_pump(
        &mut harness,
        Key::Named(NamedKey::ArrowDown),
        Code::ArrowDown,
    );
    assert_eq!(
        harness
            .attr("#fm-cmd-order-input", "aria-activedescendant")
            .as_deref(),
        Some("fm-i-intro")
    );

    // Clear search -> resets selection to Introduction and restores visual order
    click_and_pump(&mut harness, "#q-clear");
    assert_eq!(
        harness
            .attr("#fm-cmd-order-input", "aria-activedescendant")
            .as_deref(),
        Some("fm-i-intro")
    );
    assert!(harness.layout_rect("#fm-i-intro").y < harness.layout_rect("#fm-i-del").y);

    // FM-CMD-4: should_filter: false resets to first item on search change while keeping items mounted
    focus_node(&mut harness, "#fm-cmd-manual-input");
    send_key_and_pump(
        &mut harness,
        Key::Named(NamedKey::ArrowDown),
        Code::ArrowDown,
    );
    send_key_and_pump(
        &mut harness,
        Key::Named(NamedKey::ArrowDown),
        Code::ArrowDown,
    );
    assert_eq!(
        harness
            .attr("#fm-cmd-manual-input", "aria-activedescendant")
            .as_deref(),
        Some("fm-m3")
    );
    click_and_pump(&mut harness, "#m-a");
    assert_eq!(
        harness
            .attr("#fm-cmd-manual-input", "aria-activedescendant")
            .as_deref(),
        Some("fm-m1")
    );
    assert!(harness.query("#fm-m3").is_some());
}

#[component]
fn NativeCommandLinkAndImeScenario() -> Element {
    let mut select_count = use_signal(|| 0usize);
    let mut click_count = use_signal(|| 0usize);
    rsx! {
        div {
            div {
                id: "link-counts",
                "data-select": "{select_count}",
                "data-click": "{click_count}",
            }
            CommandRoot {
                id: "fm-cmd-link",
                label: "Link Test",
                CommandInput { id: "fm-cmd-link-input" }
                CommandList {
                    CommandViewport {
                        CommandLinkItem {
                            id: "fm-link-docs",
                            value: "docs",
                            href: "#docs",
                            on_select: move |_| select_count += 1,
                            on_click: move |_| click_count += 1,
                            "Docs"
                        }
                    }
                }
            }
        }
    }
}

#[test]
fn test_native_command_link_item_enter_and_ime_composing_guard() {
    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut harness = mount_native_scenario(NativeCommandLinkAndImeScenario);

    focus_node(&mut harness, "#fm-cmd-link-input");

    // IME composing Enter must NOT activate item
    let composing_down = blitz_traits::events::BlitzKeyEvent {
        key: Key::Named(NamedKey::Enter),
        code: Code::Enter,
        modifiers: Modifiers::default(),
        location: keyboard_types::Location::Standard,
        is_auto_repeating: false,
        is_composing: true,
        state: blitz_traits::events::KeyState::Pressed,
        text: None,
    };
    harness.dispatch(blitz_traits::events::UiEvent::untimed(
        blitz_traits::events::UiEventData::KeyDown(composing_down),
    ));
    drain_polls_and_resolve(&mut harness);
    assert_eq!(
        harness.attr("#link-counts", "data-select").as_deref(),
        Some("0")
    );

    // FM-CMD-5: Non-composing Enter dispatches DOM click on <a> and fires on_select exactly once
    send_key_and_pump(&mut harness, Key::Named(NamedKey::Enter), Code::Enter);
    assert_eq!(
        harness.attr("#link-counts", "data-select").as_deref(),
        Some("1")
    );
    assert_eq!(
        harness.attr("#link-counts", "data-click").as_deref(),
        Some("1")
    );
}

#[test]
fn p1_command_container_only_scroll_and_skip_unexplicit_mount_scroll() {
    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());

    #[component]
    fn CommandScrollScenario() -> Element {
        rsx! {
            div {
                id: "p1-cmd-outer-scroll",
                style: "width: 400px; height: 220px; overflow-y: auto;",
                div { style: "height: 360px;", "Top page spacer" }
                CommandRoot {
                    id: "p1-cmd-root",
                    CommandInput {
                        id: "p1-cmd-input",
                        style: "width: 300px; height: 28px;",
                    }
                    CommandList {
                        id: "p1-cmd-list",
                        style: "width: 300px; height: 120px; overflow-y: auto;",
                        CommandViewport {
                            id: "p1-cmd-viewport",
                            CommandGroup {
                                value: "items",
                                CommandGroupHeading {
                                    id: "p1-cmd-heading",
                                    style: "height: 24px;",
                                    "Items"
                                }
                                CommandGroupItems {
                                    for idx in 1..=12 {
                                        CommandItem {
                                            key: "{idx}",
                                            id: format!("p1-cmd-item-{idx}"),
                                            value: format!("item-{idx}"),
                                            style: "height: 30px; box-sizing: border-box;",
                                            "Item {idx}"
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
                div { style: "height: 360px;", "Bottom page spacer" }
            }
        }
    }

    let mut harness = mount_native_scenario(CommandScrollScenario);
    advance_frame_and_pump(&mut harness, 0.05);

    let outer_scroll_y = harness
        .base()
        .get_node(harness.node("#p1-cmd-outer-scroll"))
        .unwrap()
        .scroll_offset()
        .y;
    let list_scroll_y_initial = harness
        .base()
        .get_node(harness.node("#p1-cmd-list"))
        .unwrap()
        .scroll_offset()
        .y;
    assert!(
        outer_scroll_y <= 0.5,
        "CommandRoot without explicit value/default_value must not scroll outer page on mount, got outer_scroll_y={outer_scroll_y}"
    );
    assert!(
        list_scroll_y_initial <= 0.5,
        "CommandRoot without explicit value/default_value must not scroll list on mount, got list_scroll_y={list_scroll_y_initial}"
    );

    // Navigate down past the visible 120px list height -> scrolls CommandList only, never outer container
    focus_node(&mut harness, "#p1-cmd-input");
    let outer_scroll_before_arrows = harness
        .base()
        .get_node(harness.node("#p1-cmd-outer-scroll"))
        .unwrap()
        .scroll_offset()
        .y;
    for _ in 0..8 {
        send_key_and_pump(
            &mut harness,
            Key::Named(NamedKey::ArrowDown),
            Code::ArrowDown,
        );
    }
    advance_frame_and_pump(&mut harness, 0.05);

    let outer_scroll_after = harness
        .base()
        .get_node(harness.node("#p1-cmd-outer-scroll"))
        .unwrap()
        .scroll_offset()
        .y;
    let list_scroll_after = harness
        .base()
        .get_node(harness.node("#p1-cmd-list"))
        .unwrap()
        .scroll_offset()
        .y;
    assert!(
        (outer_scroll_after - outer_scroll_before_arrows).abs() <= 0.5,
        "Command container-only scroll must never scroll outer ancestor, before={outer_scroll_before_arrows} after={outer_scroll_after}"
    );
    assert!(
        list_scroll_after > 20.0,
        "Command ArrowDown navigation must scroll overflowing CommandList container, got list_scroll_after={list_scroll_after}"
    );
}

#[cfg(feature = "native")]
#[test]
fn p4_dec_06_command_viewport_passive_resize_observer_tracks_height_and_preserves_on_mounted() {
    use crate::common::native_fixture::*;

    let _guard = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());

    #[component]
    fn PassiveViewportScenario() -> Element {
        let mut mounted_count = use_signal(|| 0usize);
        let mut tall = use_signal(|| false);
        let height_style = if tall() {
            "height: 180px; box-sizing: border-box;"
        } else {
            "height: 96px; box-sizing: border-box;"
        };

        rsx! {
            div { style: "padding: 16px;",
                span { id: "p4-cmd-vp-mounted", "{mounted_count()}" }
                button {
                    id: "p4-cmd-vp-grow",
                    r#type: "button",
                    style: "width: 90px; height: 24px;",
                    onclick: move |_| tall.set(true),
                    "Grow"
                }
                CommandRoot {
                    id: "p4-cmd-vp-root",
                    CommandInput { id: "p4-cmd-vp-input" }
                    CommandList {
                        id: "p4-cmd-vp-list",
                        CommandViewport {
                            id: "p4-cmd-vp",
                            style: height_style,
                            on_mounted: move |_| mounted_count += 1,
                            CommandItem { value: "alpha", "Alpha" }
                            CommandItem { value: "beta", "Beta" }
                        }
                    }
                }
            }
        }
    }

    let mut harness = mount_native_scenario(PassiveViewportScenario);
    advance_frame_and_pump(&mut harness, 0.05);

    assert_eq!(
        harness.text_content("#p4-cmd-vp-mounted"),
        "1",
        "CommandViewport must invoke user on_mounted once without mount_rev observer churn"
    );

    // Resizing viewport height from 96px -> 180px fires passive ResizeObserver and updates
    // `--monoxus-command-list-height` on CommandList.
    click_and_pump(&mut harness, "#p4-cmd-vp-grow");
    advance_frame_and_pump(&mut harness, 0.05);

    let list_style = harness
        .attr("#p4-cmd-vp-list", "style")
        .unwrap_or_default();
    assert!(
        list_style.contains("--monoxus-command-list-height: 180px"),
        "CommandViewport passive ResizeObserver must propagate updated height to CommandList, got: {list_style}"
    );
}
