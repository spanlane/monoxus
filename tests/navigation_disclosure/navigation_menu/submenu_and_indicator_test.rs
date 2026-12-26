#[allow(unused_imports)]
use std::{cell::RefCell, rc::Rc};

#[allow(unused_imports)]
use dioxus::prelude::*;
#[allow(unused_imports)]
use keyboard_types::{Code, Key, NamedKey};
#[allow(unused_imports)]
use monoxus::foundation::shared::{Direction, Orientation};
#[allow(unused_imports)]
use monoxus_dom_navigation::navigation_menu::{
    NavigationMenu, NavigationMenuActivationMode, NavigationMenuArrow, NavigationMenuBackdrop,
    NavigationMenuChangeEventDetails, NavigationMenuContent, NavigationMenuIcon,
    NavigationMenuIndicator, NavigationMenuItem, NavigationMenuLink,
    NavigationMenuLinkSelectEvent, NavigationMenuList, NavigationMenuOpenChangeReason,
    NavigationMenuPopup, NavigationMenuPortal, NavigationMenuPositioner, NavigationMenuRoot,
    NavigationMenuSub, NavigationMenuTrigger, NavigationMenuViewport, PlacementAlign,
    PlacementSide,
};

#[allow(unused_imports)]
use crate::common::native_fixture::*;
#[allow(unused_imports)]
use super::fixtures::NativeNavMenuViewportScenario;

#[test]
fn w8a_root_data_open_and_list_track_display_contents_without_indicator_loop() {
    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let _orient_check = monoxus::NavigationMenu::Orientation::Horizontal;
    let _reason_check = monoxus::NavigationMenu::OpenChangeReason::EscapeKey;

    #[component]
    fn RootDataOpenAndTrackScenario() -> Element {
        let mut show_indicator = use_signal(|| false);
        rsx! {
            div { style: "padding: 20px;",
                button {
                    id: "w8a-toggle-indicator",
                    r#type: "button",
                    style: "width: 120px; height: 28px;",
                    onclick: move |_| show_indicator.set(!show_indicator()),
                    "Toggle Indicator"
                }
                NavigationMenuRoot {
                    id: "w8a-root",
                    activation_mode: NavigationMenuActivationMode::Manual,
                    NavigationMenuList {
                        id: "w8a-list",
                        style: "display: flex; flex-direction: row; gap: 8px; list-style: none; padding: 0; margin: 0;",
                        NavigationMenuItem {
                            value: Some("a".to_string()),
                            NavigationMenuTrigger {
                                id: "w8a-trig-a",
                                style: "width: 80px; height: 28px;",
                                "Item A"
                            }
                            NavigationMenuContent {
                                id: "w8a-content-a",
                                style: "width: 200px; height: 100px;",
                                NavigationMenuLink {
                                    id: "w8a-link-a",
                                    href: "#a",
                                    "Link A"
                                }
                            }
                        }
                        if show_indicator() {
                            NavigationMenuIndicator {
                                id: "w8a-indicator",
                                style: "height: 4px; background: blue;",
                            }
                        }
                    }
                    NavigationMenuPortal {
                        NavigationMenuPositioner {
                            id: "w8a-pos",
                            side: PlacementSide::Bottom,
                            align: PlacementAlign::Start,
                            NavigationMenuPopup {
                                id: "w8a-popup",
                                NavigationMenuViewport { id: "w8a-vp" }
                            }
                        }
                    }
                }
            }
        }
    }

    let mut harness = mount_native_scenario(RootDataOpenAndTrackScenario);
    advance_frame_and_pump(&mut harness, 0.02);

    // Closed root omits data-open.
    assert_eq!(harness.attr("#w8a-root", "data-open"), None);

    // Without Indicator: track div uses display: contents and omits track marker.
    assert!(
        harness.query("[data-monoxus-navigation-menu-track]").is_none(),
        "Track marker must be omitted when no Indicator is mounted"
    );
    let list_parent_style = harness
        .attr("div:has(> #w8a-list)", "style")
        .unwrap_or_default();
    assert_eq!(
        list_parent_style, "display: contents;",
        "Track wrapper must emit display: contents; when no Indicator is mounted"
    );

    // Open menu -> Root emits data-open="", Popup emits explicit 4-side flow resets.
    click_and_pump(&mut harness, "#w8a-trig-a");
    advance_frame_and_pump(&mut harness, 0.02);
    assert_eq!(harness.attr("#w8a-root", "data-open").as_deref(), Some(""));
    let popup_style = harness.attr("#w8a-popup", "style").unwrap_or_default();
    assert!(
        popup_style.contains(
            "position: relative; top: auto; bottom: auto; left: auto; right: auto;"
        ),
        "Bottom popup must emit explicit 4-side resets, got: {popup_style}"
    );

    // Mount Indicator dynamically -> outer track div stays mounted (no loop), switches to
    // display: block; position: relative; with data-monoxus-navigation-menu-track="".
    click_and_pump(&mut harness, "#w8a-toggle-indicator");
    advance_frame_and_pump(&mut harness, 0.02);
    // Re-open menu (clicking the outside toggle button dismissed it via PointerDownOutside).
    click_and_pump(&mut harness, "#w8a-trig-a");
    advance_frame_and_pump(&mut harness, 0.02);
    assert!(
        harness.query("#w8a-indicator").is_some(),
        "Indicator must mount stably without remount loop"
    );
    assert!(
        harness.query("[data-monoxus-navigation-menu-track]").is_some(),
        "Track marker must be emitted when Indicator is mounted"
    );
    let track_style = harness
        .attr("[data-monoxus-navigation-menu-track]", "style")
        .unwrap_or_default();
    assert_eq!(
        track_style, "display: block; position: relative;",
        "Track wrapper must explicitly overwrite display when Indicator is mounted"
    );

    // Close menu -> Root omits data-open again.
    send_key_and_pump(&mut harness, Key::Named(NamedKey::Escape), Code::Escape);
    advance_frame_and_pump(&mut harness, 0.02);
    assert_eq!(harness.attr("#w8a-root", "data-open"), None);
}

#[test]
fn w8a_nested_inline_submenu_gates_dismiss_toggle_and_morphs_parent_popup() {
    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());

    #[component]
    fn NestedInlineScenario() -> Element {
        rsx! {
            div { style: "padding: 20px;",
                NavigationMenuRoot {
                    id: "w8a-ni-outer",
                    activation_mode: NavigationMenuActivationMode::Manual,
                    NavigationMenuList {
                        id: "w8a-ni-outer-list",
                        style: "display: flex; flex-direction: row; gap: 8px; list-style: none; padding: 0; margin: 0;",
                        NavigationMenuItem {
                            value: Some("product".to_string()),
                            NavigationMenuTrigger {
                                id: "w8a-ni-outer-trig",
                                style: "width: 100px; height: 30px;",
                                "Product"
                            }
                            NavigationMenuContent {
                                id: "w8a-ni-outer-content",
                                NavigationMenuRoot {
                                    id: "w8a-ni-inner",
                                    orientation: monoxus::NavigationMenu::Orientation::Vertical,
                                    default_value: Some("dev".to_string()),
                                    activation_mode: NavigationMenuActivationMode::Manual,
                                    div { style: "display: flex; flex-direction: row;",
                                        NavigationMenuList {
                                            id: "w8a-ni-inner-list",
                                            style: "display: flex; flex-direction: column; width: 120px; list-style: none; padding: 0; margin: 0;",
                                            NavigationMenuItem {
                                                value: Some("dev".to_string()),
                                                NavigationMenuTrigger {
                                                    id: "w8a-ni-inner-dev",
                                                    style: "width: 120px; height: 32px;",
                                                    "Developers"
                                                }
                                                NavigationMenuContent {
                                                    id: "w8a-ni-content-dev",
                                                    style: "box-sizing: border-box; width: 220px; height: 120px;",
                                                    NavigationMenuLink {
                                                        id: "w8a-ni-link-dev",
                                                        href: "#dev",
                                                        close_on_click: true,
                                                        "Dev Docs"
                                                    }
                                                }
                                            }
                                            NavigationMenuItem {
                                                value: Some("teams".to_string()),
                                                NavigationMenuTrigger {
                                                    id: "w8a-ni-inner-teams",
                                                    style: "width: 120px; height: 32px;",
                                                    "Teams"
                                                }
                                                NavigationMenuContent {
                                                    id: "w8a-ni-content-teams",
                                                    style: "box-sizing: border-box; width: 220px; height: 240px;",
                                                    NavigationMenuLink {
                                                        id: "w8a-ni-link-teams",
                                                        href: "#teams",
                                                        close_on_click: true,
                                                        "Team Guide"
                                                    }
                                                }
                                            }
                                        }
                                        NavigationMenuViewport { id: "w8a-ni-inner-vp" }
                                    }
                                }
                            }
                        }
                    }
                    NavigationMenuPortal {
                        NavigationMenuPositioner {
                            id: "w8a-ni-pos",
                            side: PlacementSide::Bottom,
                            align: PlacementAlign::Start,
                            side_offset: 8.0,
                            NavigationMenuPopup {
                                id: "w8a-ni-popup",
                                NavigationMenuViewport { id: "w8a-ni-vp" }
                            }
                        }
                    }
                }
            }
        }
    }

    let mut harness = mount_native_scenario(NestedInlineScenario);
    harness.set_viewport_size(1024, 900);
    advance_frame_and_pump(&mut harness, 0.02);

    // 1. Open outer menu -> nested inline starts on "dev" (120px tall).
    click_and_pump(&mut harness, "#w8a-ni-outer-trig");
    advance_frame_and_pump(&mut harness, 0.04);
    assert_eq!(harness.attr("#w8a-ni-outer", "data-open").as_deref(), Some(""));
    assert_eq!(
        harness.attr("#w8a-ni-inner-dev", "aria-expanded").as_deref(),
        Some("true")
    );
    let initial_pos_style = harness.attr("#w8a-ni-pos", "style").unwrap_or_default();
    assert!(
        initial_pos_style.contains("--positioner-height: 120px;"),
        "Outer positioner should initially measure ~120px for dev panel, got: {initial_pos_style}"
    );

    // 2. Clicking already-active inline trigger must NOT toggle nested selection closed.
    click_and_pump(&mut harness, "#w8a-ni-inner-dev");
    advance_frame_and_pump(&mut harness, 0.02);
    assert_eq!(
        harness.attr("#w8a-ni-inner-dev", "aria-expanded").as_deref(),
        Some("true"),
        "Active nested inline trigger click must not collapse nested selection"
    );
    assert!(harness.query("#w8a-ni-content-dev").is_some());

    // 3. Switching to sibling inline trigger "teams" updates selection and morphs outer Popup height to 240px.
    click_and_pump(&mut harness, "#w8a-ni-inner-teams");
    advance_frame_and_pump(&mut harness, 0.04);
    advance_frame_and_pump(&mut harness, 0.04);
    assert_eq!(
        harness
            .attr("#w8a-ni-inner-teams", "aria-expanded")
            .as_deref(),
        Some("true")
    );
    let morphed_pos_style = harness.attr("#w8a-ni-pos", "style").unwrap_or_default();
    assert!(
        morphed_pos_style.contains("--positioner-height: 240px;"),
        "Outer positioner must morph height to 240px on nested inline switch, got: {morphed_pos_style}"
    );

    // 4. Escape dismisses the OUTER menu rather than blanking the nested inline submenu.
    send_key_and_pump(&mut harness, Key::Named(NamedKey::Escape), Code::Escape);
    advance_frame_and_pump(&mut harness, 0.02);
    assert_eq!(
        harness.attr("#w8a-ni-outer", "data-open"),
        None,
        "Escape inside nested inline submenu must close the enclosing outer menu"
    );

    // 5. Re-open outer menu and click nested Link(close_on_click: true) -> cascades to close outer menu.
    click_and_pump(&mut harness, "#w8a-ni-outer-trig");
    advance_frame_and_pump(&mut harness, 0.04);
    assert_eq!(harness.attr("#w8a-ni-outer", "data-open").as_deref(), Some(""));
    click_and_pump(&mut harness, "#w8a-ni-link-dev");
    advance_frame_and_pump(&mut harness, 0.04);
    assert_eq!(
        harness.attr("#w8a-ni-outer", "data-open"),
        None,
        "Nested inline Link(close_on_click: true) must cascade close to outer root"
    );
}

#[test]
fn w8f_navigation_menu_nested_popup_tree_hover_bridge_and_cascade() {
    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());

    #[component]
    fn W8fNestedHoverScenario() -> Element {
        rsx! {
            div {
                style: "width: 1000px; height: 600px; padding: 40px;",
                NavigationMenuRoot {
                    id: "w8f-outer-root",
                    delay_duration: 0,
                    close_delay: 50,
                    NavigationMenuList {
                        NavigationMenuItem {
                            value: "overview",
                            NavigationMenuTrigger {
                                id: "w8f-outer-trig",
                                style: "width: 120px; height: 32px;",
                                "Overview"
                            }
                            NavigationMenuContent {
                                id: "w8f-outer-content",
                                style: "width: 240px; height: 140px; padding: 8px; display: flex; flex-direction: column; gap: 8px;",
                                div {
                                    id: "w8f-outer-safe-area",
                                    style: "width: 200px; height: 48px;",
                                    "Outer Safe Area"
                                }
                                NavigationMenuRoot {
                                    id: "w8f-nested-root",
                                    delay_duration: 0,
                                    close_delay: 50,
                                    NavigationMenuList {
                                        NavigationMenuItem {
                                            value: "handbook",
                                            NavigationMenuTrigger {
                                                id: "w8f-nested-trig",
                                                style: "width: 200px; height: 40px;",
                                                "Handbook"
                                            }
                                            NavigationMenuContent {
                                                id: "w8f-nested-content",
                                                style: "width: 240px; height: 120px; padding: 8px;",
                                                NavigationMenuLink {
                                                    id: "w8f-nested-link",
                                                    href: "#handbook",
                                                    "Handbook Guide"
                                                }
                                            }
                                        }
                                    }
                                    NavigationMenuPortal {
                                        NavigationMenuPositioner {
                                            id: "w8f-nested-pos",
                                            side: PlacementSide::Right,
                                            side_offset: 8.0,
                                            NavigationMenuPopup {
                                                id: "w8f-nested-popup",
                                                NavigationMenuViewport { id: "w8f-nested-vp" }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                    NavigationMenuPortal {
                        NavigationMenuPositioner {
                            id: "w8f-outer-pos",
                            side: PlacementSide::Bottom,
                            side_offset: 8.0,
                            NavigationMenuPopup {
                                id: "w8f-outer-popup",
                                NavigationMenuViewport { id: "w8f-outer-vp" }
                            }
                        }
                    }
                }
            }
        }
    }

    let mut harness = mount_native_scenario(W8fNestedHoverScenario);
    harness.set_viewport_size(1000, 600);
    advance_frame_and_pump(&mut harness, 0.02);

    // 1. Open outer menu via hover on outer trigger.
    let (ox, oy) = harness.center_of("#w8f-outer-trig");
    harness.move_mouse_to(ox, oy);
    advance_frame_and_pump(&mut harness, 0.02);
    advance_frame_and_pump(&mut harness, 0.02);
    assert_eq!(harness.attr("#w8f-outer-root", "data-open").as_deref(), Some(""));

    // 2. Move into outer popup and hover nested trigger -> nested menu opens.
    let (ntx, nty) = harness.center_of("#w8f-nested-trig");
    harness.move_mouse_to(ntx, nty);
    advance_frame_and_pump(&mut harness, 0.02);
    advance_frame_and_pump(&mut harness, 0.02);
    assert_eq!(harness.attr("#w8f-nested-root", "data-open").as_deref(), Some(""));

    // 3. Move pointer from nested trigger into nested Positioner (outer Positioner receives
    //    pointerleave, nested Positioner receives pointerenter). Wait well beyond close_delay (50ms)
    //    -> BOTH menus must remain open.
    let (npx, npy) = harness.center_of("#w8f-nested-pos");
    harness.move_mouse_to(npx, npy);
    advance_frame_and_pump(&mut harness, 0.02);
    std::thread::sleep(std::time::Duration::from_millis(100));
    advance_frame_and_pump(&mut harness, 0.02);
    assert_eq!(
        harness.attr("#w8f-outer-root", "data-open").as_deref(),
        Some(""),
        "W8F-1: outer NavigationMenu must stay open when pointer moves into nested Positioner"
    );
    assert_eq!(
        harness.attr("#w8f-nested-root", "data-open").as_deref(),
        Some(""),
        "W8F-1: nested NavigationMenu must stay open when pointer enters nested Positioner"
    );

    // 4. Move pointer back into outer Positioner (safe area away from nested trigger).
    //    Nested closes after close_delay, but outer must stay open (re-entering outer cancels cascade).
    let (sax, say) = harness.center_of("#w8f-outer-safe-area");
    harness.move_mouse_to(sax, say);
    advance_frame_and_pump(&mut harness, 0.02);
    std::thread::sleep(std::time::Duration::from_millis(120));
    advance_frame_and_pump(&mut harness, 0.02);
    assert_eq!(
        harness.attr("#w8f-nested-root", "data-open"),
        None,
        "W8F-1: nested NavigationMenu must close after pointer returns to outer safe area"
    );
    assert_eq!(
        harness.attr("#w8f-outer-root", "data-open").as_deref(),
        Some(""),
        "W8F-1: re-entering outer Positioner must cancel cascade close and keep outer menu open"
    );

    // 5. Re-open nested menu, enter nested Positioner, then move pointer to blank space ->
    //    BOTH nested and outer menus must cascade-close.
    let (ntx2, nty2) = harness.center_of("#w8f-nested-trig");
    harness.move_mouse_to(ntx2, nty2);
    advance_frame_and_pump(&mut harness, 0.02);
    advance_frame_and_pump(&mut harness, 0.02);
    assert_eq!(harness.attr("#w8f-nested-root", "data-open").as_deref(), Some(""));

    let (npx2, npy2) = harness.center_of("#w8f-nested-pos");
    harness.move_mouse_to(npx2, npy2);
    advance_frame_and_pump(&mut harness, 0.02);
    std::thread::sleep(std::time::Duration::from_millis(80));
    advance_frame_and_pump(&mut harness, 0.02);
    assert_eq!(harness.attr("#w8f-outer-root", "data-open").as_deref(), Some(""));
    assert_eq!(harness.attr("#w8f-nested-root", "data-open").as_deref(), Some(""));

    // Move pointer to blank space outside both menus.
    // Stage 1: nested close_delay (50ms) elapses -> nested closes and cascades hover-leave to outer.
    harness.move_mouse_to(5.0, 5.0);
    advance_frame_and_pump(&mut harness, 0.02);
    std::thread::sleep(std::time::Duration::from_millis(80));
    advance_frame_and_pump(&mut harness, 0.02);
    assert_eq!(
        harness.attr("#w8f-nested-root", "data-open"),
        None,
        "W8F-1: leaving nested Positioner to blank space must close nested NavigationMenu"
    );
    // Stage 2: outer close_delay (50ms) elapses -> outer closes.
    std::thread::sleep(std::time::Duration::from_millis(80));
    advance_frame_and_pump(&mut harness, 0.02);
    advance_frame_and_pump(&mut harness, 0.02);
    assert_eq!(
        harness.attr("#w8f-outer-root", "data-open"),
        None,
        "W8F-1: leaving nested Positioner to blank space must cascade-close outer NavigationMenu"
    );
}
