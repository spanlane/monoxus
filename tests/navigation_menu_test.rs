use std::{cell::RefCell, rc::Rc};

use dioxus::prelude::*;
use monoxus::foundation::shared::{Direction, Orientation};
use monoxus::navigation_menu::{
    NavigationMenu, NavigationMenuActivationMode, NavigationMenuArrow, NavigationMenuBackdrop,
    NavigationMenuChangeEventDetails, NavigationMenuContent, NavigationMenuIcon,
    NavigationMenuIndicator, NavigationMenuItem, NavigationMenuLink,
    NavigationMenuLinkSelectEvent, NavigationMenuList, NavigationMenuOpenChangeReason,
    NavigationMenuPopup, NavigationMenuPortal, NavigationMenuPositioner, NavigationMenuRoot,
    NavigationMenuSub, NavigationMenuTrigger, NavigationMenuViewport, PlacementAlign,
    PlacementSide,
};

#[derive(Clone, Default, PartialEq)]
struct NavProbeSnapshot {
    value: String,
    previous_value: String,
    has_viewport: bool,
    dir: Direction,
    orientation: Orientation,
    activation_mode: NavigationMenuActivationMode,
    trigger_count: usize,
}

#[component]
fn NavProbe(out: Rc<RefCell<NavProbeSnapshot>>) -> Element {
    let ctx = use_context::<monoxus::navigation_menu::NavigationMenuContext>();
    *out.borrow_mut() = NavProbeSnapshot {
        value: ctx.current_value(),
        previous_value: ctx.previous_value_str(),
        has_viewport: ctx.has_viewport(),
        dir: ctx.current_dir(),
        orientation: ctx.current_orientation(),
        activation_mode: ctx.current_activation_mode(),
        trigger_count: ctx.triggers.read().len(),
    };
    rsx! {}
}

#[component]
fn NavViewportSample(
    default_value: Option<String>,
    probe_out: Rc<RefCell<NavProbeSnapshot>>,
) -> Element {
    rsx! {
        NavigationMenuRoot {
            id: "nm-vp-sample",
            default_value: default_value,
            NavigationMenuList {
                id: "nm-vp-list",
                NavigationMenuItem {
                    value: Some("learn".to_string()),
                    NavigationMenuTrigger {
                        id: "nm-vp-trig-learn",
                        "Learn"
                    }
                    NavigationMenuContent {
                        id: "nm-vp-content-learn",
                        NavigationMenuLink {
                            id: "nm-vp-link-docs",
                            href: "/docs",
                            active: true,
                            "Docs"
                        }
                    }
                }
                NavigationMenuItem {
                    value: Some("build".to_string()),
                    NavigationMenuTrigger {
                        id: "nm-vp-trig-build",
                        disabled: true,
                        "Build"
                    }
                    NavigationMenuContent {
                        id: "nm-vp-content-build",
                        NavigationMenuLink {
                            href: "/build",
                            "Build Link"
                        }
                    }
                }
                NavigationMenuIndicator { id: "nm-vp-indicator" }
            }
            NavigationMenuViewport { id: "nm-vp-viewport" }
            NavProbe { out: probe_out }
        }
    }
}

#[test]
fn test_navigation_menu_viewport_mode_and_alias_mount() {
    let probe = Rc::new(RefCell::new(NavProbeSnapshot::default()));
    let mut dom = VirtualDom::new_with_props(
        NavViewportSample,
        NavViewportSampleProps {
            default_value: Some("learn".to_string()),
            probe_out: probe.clone(),
        },
    );
    dom.rebuild_in_place();

    let snap = probe.borrow();
    assert_eq!(snap.value, "learn");
    assert_eq!(snap.previous_value, "");
    assert_eq!(snap.dir, Direction::Ltr);
    assert_eq!(snap.orientation, Orientation::Horizontal);
    assert_eq!(
        snap.activation_mode,
        NavigationMenuActivationMode::Automatic
    );
    assert_eq!(snap.trigger_count, 2);
}

#[component]
fn NavInlineAndControlledSample(
    controlled_out: Rc<RefCell<Option<Signal<String>>>>,
    probe_out: Rc<RefCell<NavProbeSnapshot>>,
    changes_out: Rc<RefCell<Vec<String>>>,
) -> Element {
    let mut val = use_signal(|| "one".to_string());
    *controlled_out.borrow_mut() = Some(val);
    let changes = changes_out.clone();

    rsx! {
        NavigationMenu {
            id: "nm-inline-root",
            value: Some(val()),
            orientation: Orientation::Vertical,
            dir: Direction::Rtl,
            activation_mode: NavigationMenuActivationMode::Manual,
            on_value_change: move |next: String| {
                val.set(next.clone());
                changes.borrow_mut().push(next);
            },
            NavigationMenuList {
                NavigationMenuItem {
                    value: Some("one".to_string()),
                    NavigationMenuTrigger {
                        id: "nm-inline-trig-1",
                        "One"
                    }
                    NavigationMenuContent {
                        id: "nm-inline-content-1",
                        force_mount: true,
                        NavigationMenuSub {
                            id: "nm-sub",
                            default_value: Some("sub-a".to_string()),
                            NavigationMenuList {
                                NavigationMenuItem {
                                    value: Some("sub-a".to_string()),
                                    NavigationMenuTrigger { "Sub A" }
                                    NavigationMenuContent {
                                        NavigationMenuLink { href: "#sub-a", "Sub A Link" }
                                    }
                                }
                            }
                        }
                    }
                }
            }
            NavProbe { out: probe_out }
        }
    }
}

#[test]
fn test_navigation_menu_inline_controlled_and_nested_sub() {
    let controlled = Rc::new(RefCell::new(None::<Signal<String>>));
    let probe = Rc::new(RefCell::new(NavProbeSnapshot::default()));
    let changes = Rc::new(RefCell::new(Vec::new()));

    let mut dom = VirtualDom::new_with_props(
        NavInlineAndControlledSample,
        NavInlineAndControlledSampleProps {
            controlled_out: controlled.clone(),
            probe_out: probe.clone(),
            changes_out: changes.clone(),
        },
    );
    dom.rebuild_in_place();

    {
        let snap = probe.borrow();
        assert_eq!(snap.value, "one");
        assert!(!snap.has_viewport);
        assert_eq!(snap.dir, Direction::Rtl);
        assert_eq!(snap.orientation, Orientation::Vertical);
        assert_eq!(snap.activation_mode, NavigationMenuActivationMode::Manual);
    }

    let mut sig = controlled.borrow().unwrap();
    sig.set(String::new());
    dom.render_immediate(&mut dioxus::core::NoOpMutations);

    let snap2 = probe.borrow();
    assert_eq!(snap2.value, "");
    assert_eq!(snap2.previous_value, "one");
}

#[component]
fn NavAsChildSample() -> Element {
    rsx! {
        NavigationMenuRoot {
            id: "nm-as-child",
            default_value: Some("a".to_string()),
            child: move |props: Vec<Attribute>| rsx! {
                article {
                    "data-custom-root": "true",
                    ..props,
                    NavigationMenuList {
                        NavigationMenuItem {
                            value: Some("a".to_string()),
                            NavigationMenuTrigger {
                                child: move |trig_props: Vec<Attribute>| rsx! {
                                    button {
                                        r#type: "button",
                                        "data-custom-trigger": "true",
                                        ..trig_props,
                                        "A"
                                    }
                                },
                            }
                            NavigationMenuContent {
                                child: move |content_props: Vec<Attribute>| rsx! {
                                    section {
                                        "data-custom-content": "true",
                                        ..content_props,
                                        NavigationMenuLink { href: "#a", "Link A" }
                                    }
                                },
                            }
                        }
                    }
                }
            },
        }
    }
}

#[test]
fn test_navigation_menu_as_child_renders_cleanly() {
    let mut dom = VirtualDom::new(NavAsChildSample);
    dom.rebuild_in_place();
}

#[cfg(feature = "native")]
mod native_tests {
    use super::*;
    use crate::common::native_fixture::*;
    use keyboard_types::{Code, Key, Modifiers, NamedKey};

    #[component]
    fn NativeNavMenuViewportScenario() -> Element {
        let prevent_close_next = use_signal(|| false);
        let mut p_flag = prevent_close_next;
        rsx! {
            div {
                style: "padding: 20px;",
                button {
                    id: "nm-prev-btn",
                    r#type: "button",
                    "Prev"
                }
                NavigationMenuRoot {
                    id: "native-nm",
                    delay_duration: 60,
                    skip_delay_duration: 160,
                    NavigationMenuList {
                        id: "native-nm-list",
                        style: "display: flex; flex-direction: row; gap: 12px; list-style: none; padding: 0; margin: 0;",
                        NavigationMenuItem {
                            value: Some("one".to_string()),
                            NavigationMenuTrigger {
                                id: "trig-one",
                                style: "box-sizing: border-box; width: 100px; height: 32px;",
                                "One"
                            }
                            NavigationMenuContent {
                                id: "content-one",
                                style: "width: 240px; height: 120px; padding: 8px;",
                                NavigationMenuLink {
                                    id: "link-one-a",
                                    href: "#one-a",
                                    style: "display: inline-block; width: 70px; height: 24px;",
                                    active: true,
                                    close_on_click: true,
                                    "One A"
                                }
                                button {
                                    id: "btn-one-b",
                                    r#type: "button",
                                    "One B"
                                }
                                NavigationMenuLink {
                                    id: "link-one-prevent",
                                    href: "#keep-open",
                                    style: "display: inline-block; width: 90px; height: 24px;",
                                    close_on_click: true,
                                    on_select: move |evt: NavigationMenuLinkSelectEvent| {
                                        if *p_flag.peek() {
                                            evt.prevent_default();
                                        }
                                    },
                                    "Prevent Link"
                                }
                            }
                        }
                        NavigationMenuItem {
                            value: Some("two".to_string()),
                            NavigationMenuTrigger {
                                id: "trig-two",
                                style: "box-sizing: border-box; width: 140px; height: 32px;",
                                "Two"
                            }
                            NavigationMenuContent {
                                id: "content-two",
                                style: "width: 320px; height: 180px; padding: 8px;",
                                NavigationMenuLink {
                                    id: "link-two-a",
                                    href: "#two-a",
                                    style: "display: inline-block; width: 70px; height: 24px;",
                                    "Two A"
                                }
                                input { id: "input-two", r#type: "text" }
                                NavigationMenuLink {
                                    id: "link-two-b",
                                    href: "#two-b",
                                    style: "display: inline-block; width: 70px; height: 24px;",
                                    "Two B"
                                }
                            }
                        }
                        NavigationMenuItem {
                            value: Some("disabled-item".to_string()),
                            NavigationMenuTrigger {
                                id: "trig-disabled",
                                disabled: true,
                                style: "width: 80px; height: 32px;",
                                "Disabled"
                            }
                        }
                        NavigationMenuItem {
                            value: Some("direct-link-item".to_string()),
                            NavigationMenuLink {
                                id: "direct-list-link",
                                href: "#docs",
                                style: "display: inline-block; width: 80px; height: 32px;",
                                "Direct"
                            }
                        }
                        NavigationMenuIndicator { id: "native-nm-indicator" }
                    }
                    NavigationMenuViewport {
                        id: "native-nm-viewport",
                        style: "margin-top: 8px;",
                    }
                }
                button {
                    id: "nm-next-btn",
                    r#type: "button",
                    "Next"
                }
                button {
                    id: "nm-toggle-prevent",
                    r#type: "button",
                    onclick: move |_| {
                        let cur = *p_flag.peek();
                        p_flag.set(!cur);
                    },
                    "Toggle Prevent"
                }
            }
        }
    }

    #[test]
    fn native_navigation_menu_aria_controls_disabled_and_viewport_sizing_indicator() {
        let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let mut harness = mount_native_scenario(NativeNavMenuViewportScenario);

        // Closed state: aria-controls omitted, aria-expanded="false", data-disabled omitted on enabled and "" on disabled
        assert_eq!(
            harness.attr("#native-nm", "aria-label").as_deref(),
            Some("Main")
        );
        assert_eq!(
            harness.attr("#trig-one", "aria-expanded").as_deref(),
            Some("false")
        );
        assert_eq!(harness.attr("#trig-one", "aria-controls"), None);
        assert_eq!(harness.attr("#trig-one", "data-disabled"), None);
        assert_eq!(
            harness.attr("#trig-disabled", "data-disabled").as_deref(),
            Some("")
        );
        assert!(harness.query("#native-nm-viewport").is_none());
        assert!(harness.query("#native-nm-indicator").is_none());

        // Click trig-one -> opens viewport, sets aria-controls to mounted content-one, sizes viewport & positions indicator
        click_and_pump(&mut harness, "#trig-one");
        advance_frame_and_pump(&mut harness, 0.02);

        assert_eq!(
            harness.attr("#trig-one", "aria-expanded").as_deref(),
            Some("true")
        );
        let controls_id = harness
            .attr("#trig-one", "aria-controls")
            .expect("open trigger must expose aria-controls");
        assert_eq!(controls_id, "content-one");
        assert!(harness.query("#content-one").is_some());
        assert!(harness.query("#native-nm-viewport").is_some());

        // content-one has width: 240px; height: 120px; padding: 8px; (content-box -> 256px x 136px offset_rect)
        let vp_style = harness
            .attr("#native-nm-viewport", "style")
            .unwrap_or_default();
        assert!(
            vp_style.contains("--monoxus-navigation-menu-viewport-width: 256px;"),
            "vp_style={vp_style}"
        );
        assert!(
            vp_style.contains("--radix-navigation-menu-viewport-height: 136px;"),
            "vp_style={vp_style}"
        );

        assert!(harness.query("#native-nm-indicator").is_some());
        assert_eq!(
            harness
                .attr("#native-nm-indicator", "data-state")
                .as_deref(),
            Some("visible")
        );
        let ind_style = harness
            .attr("#native-nm-indicator", "style")
            .unwrap_or_default();
        assert!(ind_style.contains("width: 100px;"), "ind_style={ind_style}");
        assert!(
            ind_style.contains("--radix-navigation-menu-indicator-translate-x:"),
            "ind_style={ind_style}"
        );

        // Initial open must omit data-motion
        assert_eq!(harness.attr("#content-one", "data-motion"), None);
        assert_eq!(
            harness.attr("#link-one-a", "aria-current").as_deref(),
            Some("page")
        );
        assert_eq!(
            harness.attr("#link-one-a", "data-active").as_deref(),
            Some("")
        );

        // Switch to trig-two -> indicator tracks offset 112px (100px + 12px gap) and width 140px
        click_and_pump(&mut harness, "#trig-two");
        advance_frame_and_pump(&mut harness, 0.02);
        let ind_style_two = harness
            .attr("#native-nm-indicator", "style")
            .unwrap_or_default();
        assert!(
            ind_style_two.contains("width: 140px;"),
            "ind_style_two={ind_style_two}"
        );
        assert!(
            ind_style_two.contains("--radix-navigation-menu-indicator-translate-x: 112px;"),
            "ind_style_two={ind_style_two}"
        );
    }

    #[test]
    fn native_navigation_menu_hover_delay_grace_skip_delay_and_motion_direction() {
        let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let mut harness = mount_native_scenario(NativeNavMenuViewportScenario);

        // Hover trig-one -> wait 20ms (not open yet), wait past 60ms -> opens
        let (t1x, t1y) = harness.center_of("#trig-one");
        harness.move_mouse_to(t1x, t1y);
        advance_frame_and_pump(&mut harness, 0.02);
        assert!(harness.query("#content-one").is_none());

        std::thread::sleep(std::time::Duration::from_millis(80));
        advance_frame_and_pump(&mut harness, 0.02);
        assert!(harness.query("#content-one").is_some());

        // Immediate click right after hover-open within 300ms guard keeps content-one open (3C D-5)
        click_and_pump(&mut harness, "#trig-one");
        assert!(
            harness.query("#content-one").is_some(),
            "has_pointer_move_opened guard must keep hover-opened menu open on immediate click"
        );

        // Hover trig-two while open -> immediate switch without delay, and data-motion="from-end"
        let (t2x, t2y) = harness.center_of("#trig-two");
        harness.move_mouse_to(t2x, t2y);
        advance_frame_and_pump(&mut harness, 0.02);
        assert!(harness.query("#content-two").is_some());
        assert_eq!(
            harness.attr("#content-two", "data-motion").as_deref(),
            Some("from-end")
        );

        // Switch back to trig-one -> data-motion="from-start"
        harness.move_mouse_to(t1x, t1y);
        advance_frame_and_pump(&mut harness, 0.02);
        assert_eq!(
            harness.attr("#content-one", "data-motion").as_deref(),
            Some("from-start")
        );

        // Move into viewport -> stays open past 150ms close grace
        let (vx, vy) = harness.center_of("#native-nm-viewport");
        harness.move_mouse_to(vx, vy);
        std::thread::sleep(std::time::Duration::from_millis(180));
        advance_frame_and_pump(&mut harness, 0.02);
        assert!(harness.query("#content-one").is_some());

        // Hover direct list link -> dismisses open hover menu immediately (3C D-5)
        let (dlx, dly) = harness.center_of("#direct-list-link");
        harness.move_mouse_to(dlx, dly);
        advance_frame_and_pump(&mut harness, 0.02);
        assert!(harness.query("#content-one").is_none());

        // Re-enter trig-one within skipDelayDuration (160ms) -> opens immediately without 60ms delay
        harness.move_mouse_to(t1x, t1y);
        advance_frame_and_pump(&mut harness, 0.02);
        assert!(harness.query("#content-one").is_some());

        // Leave outside and wait past 150ms close grace -> closes
        harness.move_mouse_to(2.0, 2.0);
        std::thread::sleep(std::time::Duration::from_millis(180));
        advance_frame_and_pump(&mut harness, 0.02);
        advance_frame_and_pump(&mut harness, 0.02);
        assert!(harness.query("#content-one").is_none());
    }

    #[test]
    fn native_navigation_menu_roving_arrows_entry_key_focus_proxy_and_content_arrows() {
        let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let mut harness = mount_native_scenario(NativeNavMenuViewportScenario);

        // List roving arrows skip disabled trigger and stop at boundary (non-looping)
        focus_node(&mut harness, "#trig-one");
        send_key_and_pump(
            &mut harness,
            Key::Named(NamedKey::ArrowRight),
            Code::ArrowRight,
        );
        assert_native_focus_id(&harness, "trig-two");

        send_key_and_pump(
            &mut harness,
            Key::Named(NamedKey::ArrowRight),
            Code::ArrowRight,
        );
        assert_native_focus_id(&harness, "direct-list-link");

        // Clamped at end (no wrap)
        send_key_and_pump(
            &mut harness,
            Key::Named(NamedKey::ArrowRight),
            Code::ArrowRight,
        );
        assert_native_focus_id(&harness, "direct-list-link");

        send_key_and_pump(&mut harness, Key::Named(NamedKey::Home), Code::Home);
        assert_native_focus_id(&harness, "trig-one");

        // Open trig-one via Enter, then press ArrowDown entry key -> focuses first tabbable inside content-one
        send_key_and_pump(&mut harness, Key::Named(NamedKey::Enter), Code::Enter);
        assert!(harness.query("#content-one").is_some());
        send_key_and_pump(
            &mut harness,
            Key::Named(NamedKey::ArrowDown),
            Code::ArrowDown,
        );
        assert_native_focus_id(&harness, "link-one-a");

        // 4-way arrow navigation inside content-one
        send_key_and_pump(
            &mut harness,
            Key::Named(NamedKey::ArrowDown),
            Code::ArrowDown,
        );
        assert_native_focus_id(&harness, "btn-one-b");
        send_key_and_pump(&mut harness, Key::Named(NamedKey::ArrowUp), Code::ArrowUp);
        assert_native_focus_id(&harness, "link-one-a");

        // Escape inside content closes menu and restores focus to trig-one
        send_key_and_pump(&mut harness, Key::Named(NamedKey::Escape), Code::Escape);
        advance_frame_and_pump(&mut harness, 0.02);
        assert!(harness.query("#content-one").is_none());
        assert_native_focus_id(&harness, "trig-one");

        // Open trig-two via Enter, press Tab -> FocusProxy routes focus into content-two
        send_key_and_pump(
            &mut harness,
            Key::Named(NamedKey::ArrowRight),
            Code::ArrowRight,
        );
        assert_native_focus_id(&harness, "trig-two");
        send_key_and_pump(&mut harness, Key::Named(NamedKey::Enter), Code::Enter);
        assert!(harness.query("#content-two").is_some());
        send_key_and_pump(&mut harness, Key::Named(NamedKey::Tab), Code::Tab);
        assert_native_focus_id(&harness, "link-two-a");

        // Tab through content-two -> input-two -> link-two-b
        send_key_and_pump(&mut harness, Key::Named(NamedKey::Tab), Code::Tab);
        assert_native_focus_id(&harness, "input-two");
        // ArrowRight inside <input> is ignored (enable_ignored_element)
        send_key_and_pump(
            &mut harness,
            Key::Named(NamedKey::ArrowRight),
            Code::ArrowRight,
        );
        assert_native_focus_id(&harness, "input-two");

        send_key_and_pump(&mut harness, Key::Named(NamedKey::Tab), Code::Tab);
        assert_native_focus_id(&harness, "link-two-b");

        // Shift+Tab walks backward inside content-two -> input-two -> link-two-a
        send_key_and_pump_with(
            &mut harness,
            Key::Named(NamedKey::Tab),
            Code::Tab,
            Modifiers::SHIFT,
        );
        assert_native_focus_id(&harness, "input-two");
    }

    #[test]
    fn native_navigation_menu_link_select_and_focus_outside_guard() {
        let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let mut harness = mount_native_scenario(NativeNavMenuViewportScenario);

        // Open trig-one without focusing inside menu
        click_and_pump(&mut harness, "#trig-one");
        assert!(harness.query("#content-one").is_some());

        // Focusing #nm-prev-btn when focus came from trig-one (inside menu) dismisses menu
        focus_node(&mut harness, "#nm-prev-btn");
        advance_frame_and_pump(&mut harness, 0.02);
        assert!(harness.query("#content-one").is_none());

        // Enable prevent_default on link-one-prevent, reopen trig-one, click link -> stays open
        click_and_pump(&mut harness, "#nm-toggle-prevent");
        click_and_pump(&mut harness, "#trig-one");
        assert!(harness.query("#content-one").is_some());
        click_and_pump(&mut harness, "#link-one-prevent");
        assert!(
            harness.query("#content-one").is_some(),
            "prevent_default on NavigationMenuLink.on_select must keep menu open"
        );

        // Click link-one-a without prevent_default -> dismisses menu
        click_and_pump(&mut harness, "#link-one-a");
        advance_frame_and_pump(&mut harness, 0.02);
        assert!(
            harness.query("#content-one").is_none(),
            "default NavigationMenuLink click without prevent_default must dismiss menu"
        );

        // Reopen and click outside #nm-prev-btn -> dismisses
        click_and_pump(&mut harness, "#trig-one");
        assert!(harness.query("#content-one").is_some());
        click_and_pump(&mut harness, "#nm-prev-btn");
        advance_frame_and_pump(&mut harness, 0.02);
        assert!(harness.query("#content-one").is_none());
    }

    #[component]
    fn NativeNavManualSubAndRtlScenario() -> Element {
        rsx! {
            div {
                style: "padding: 20px;",
                button { id: "outside-a", r#type: "button", "Out A" }
                button { id: "outside-b", r#type: "button", "Out B" }
                NavigationMenuRoot {
                    id: "manual-nm",
                    default_value: Some("group".to_string()),
                    activation_mode: NavigationMenuActivationMode::Manual,
                    dir: Direction::Rtl,
                    NavigationMenuList {
                        NavigationMenuItem {
                            value: Some("group".to_string()),
                            NavigationMenuTrigger { id: "m-trig-1", "Group" }
                            NavigationMenuContent {
                                id: "m-content-1",
                                NavigationMenuSub {
                                    id: "m-sub",
                                    default_value: Some("s1".to_string()),
                                    NavigationMenuList {
                                        NavigationMenuItem {
                                            value: Some("s1".to_string()),
                                            NavigationMenuTrigger { id: "sub-t1", "S1" }
                                            NavigationMenuContent {
                                                id: "sub-c1",
                                                NavigationMenuLink { id: "sub-l1", href: "#s1", "L1" }
                                            }
                                        }
                                        NavigationMenuItem {
                                            value: Some("s2".to_string()),
                                            NavigationMenuTrigger { id: "sub-t2", "S2" }
                                            NavigationMenuContent {
                                                id: "sub-c2",
                                                NavigationMenuLink { id: "sub-l2", href: "#s2", "L2" }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                        NavigationMenuItem {
                            value: Some("click-only".to_string()),
                            open_on_hover: Some(false),
                            NavigationMenuTrigger { id: "m-trig-2", "Click Only" }
                            NavigationMenuContent {
                                id: "m-content-2",
                                NavigationMenuLink { id: "m-link-2", href: "#2", "M2" }
                            }
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn native_navigation_menu_manual_sub_disable_toggle_and_focus_outside_3473() {
        let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let mut harness = mount_native_scenario(NativeNavManualSubAndRtlScenario);

        // Inline mode: content renders inside item, no viewport
        assert!(harness.query("#m-content-1").is_some());
        assert!(harness.query("#sub-c1").is_some());

        // #3473 guard: moving focus between outside-a and outside-b never originated in menu -> stays open
        focus_node(&mut harness, "#outside-a");
        focus_node(&mut harness, "#outside-b");
        advance_frame_and_pump(&mut harness, 0.02);
        assert!(
            harness.query("#m-content-1").is_some(),
            "#3473: focus never originated in menu, so external focus move must not dismiss"
        );

        // Manual mode inherited by Sub: hovering sub-t2 must NOT switch sub-c1 -> sub-c2
        let (s2x, s2y) = harness.center_of("#sub-t2");
        harness.move_mouse_to(s2x, s2y);
        std::thread::sleep(std::time::Duration::from_millis(80));
        advance_frame_and_pump(&mut harness, 0.02);
        assert!(harness.query("#sub-c1").is_some());
        assert!(harness.query("#sub-c2").is_none());

        // Clicking sub-t2 switches to sub-c2, and re-clicking sub-t2 keeps it open (disable_toggle=true)
        click_and_pump(&mut harness, "#sub-t2");
        assert!(harness.query("#sub-c2").is_some());
        click_and_pump(&mut harness, "#sub-t2");
        assert!(harness.query("#sub-c2").is_some());

        // RTL ArrowLeft on m-trig-1 moves forward to m-trig-2
        focus_node(&mut harness, "#m-trig-1");
        send_key_and_pump(
            &mut harness,
            Key::Named(NamedKey::ArrowLeft),
            Code::ArrowLeft,
        );
        assert_native_focus_id(&harness, "m-trig-2");

        // Manual mode click toggles m-trig-2 open and closed
        click_and_pump(&mut harness, "#m-trig-2");
        assert!(harness.query("#m-content-2").is_some());
        click_and_pump(&mut harness, "#m-trig-2");
        assert!(harness.query("#m-content-2").is_none());
    }

    #[test]
    fn native_navigation_menu_escape_inside_content_restores_focus_visible() {
        let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let mut harness = mount_native_scenario(NativeNavMenuViewportScenario);

        focus_node(&mut harness, "#trig-one");
        send_key_and_pump(&mut harness, Key::Named(NamedKey::Enter), Code::Enter);
        assert!(harness.query("#content-one").is_some());

        send_key_and_pump(
            &mut harness,
            Key::Named(NamedKey::ArrowDown),
            Code::ArrowDown,
        );
        assert_native_focus_id(&harness, "link-one-a");

        send_key_and_pump(&mut harness, Key::Named(NamedKey::Escape), Code::Escape);
        advance_frame_and_pump(&mut harness, 0.02);
        assert!(harness.query("#content-one").is_none());
        assert_native_focus_visible(&harness, "trig-one", true);
    }

    #[component]
    fn NativeNavMenuWithNestedPopoverScenario() -> Element {
        use monoxus::popover::{PopoverContent, PopoverPortal, PopoverRoot, PopoverTrigger};

        let mut nav_val = use_signal(|| "products".to_string());
        let mut pop_open = use_signal(|| false);

        rsx! {
            div {
                id: "nav-nested-wrapper",
                NavigationMenuRoot {
                    id: "nav-nested-root",
                    value: Some(nav_val()),
                    on_value_change: move |v| nav_val.set(v),
                    NavigationMenuList {
                        NavigationMenuItem {
                            value: Some("products".to_string()),
                            NavigationMenuTrigger { id: "nav-nested-trig", "Products" }
                            NavigationMenuContent {
                                id: "nav-nested-content",
                                PopoverRoot {
                                    id: "nav-inner-popover",
                                    open: pop_open(),
                                    on_open_change: move |v| pop_open.set(v),
                                    PopoverTrigger { id: "nav-inner-pop-trig", "Nested Popover" }
                                    PopoverPortal {
                                        PopoverContent {
                                            id: "nav-inner-pop-content",
                                            button { id: "nav-inner-pop-btn", "Pop Action" }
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

    #[test]
    fn fm_ovl_1_and_fm_ovl_8_navigation_menu_ime_escape_and_nested_popover_escape_coordination() {
        use blitz_traits::events::{BlitzKeyEvent, KeyState, UiEvent};
        use keyboard_types::{Location, Modifiers};

        let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let mut harness = mount_native_scenario(NativeNavMenuWithNestedPopoverScenario);
        advance_frame_and_pump(&mut harness, 0.02);

        assert!(harness.query("#nav-nested-content").is_some());

        // Open nested Popover inside NavigationMenuContent
        click_and_pump(&mut harness, "#nav-inner-pop-trig");
        advance_frame_and_pump(&mut harness, 0.02);
        assert!(harness.query("#nav-inner-pop-content").is_some());
        assert!(harness.query("#nav-nested-content").is_some());

        // FM-OVL-1: IME composing Escape must dismiss neither nested Popover nor NavigationMenu
        let ime_down = BlitzKeyEvent {
            key: Key::Named(NamedKey::Escape),
            code: Code::Escape,
            modifiers: Modifiers::default(),
            location: Location::Standard,
            is_auto_repeating: false,
            is_composing: true,
            state: KeyState::Pressed,
            text: None,
        };
        let ime_up = BlitzKeyEvent {
            key: Key::Named(NamedKey::Escape),
            code: Code::Escape,
            modifiers: Modifiers::default(),
            location: Location::Standard,
            is_auto_repeating: false,
            is_composing: true,
            state: KeyState::Released,
            text: None,
        };
        harness.dispatch(UiEvent::untimed(blitz_traits::events::UiEventData::KeyDown(ime_down)));
        harness.dispatch(UiEvent::untimed(blitz_traits::events::UiEventData::KeyUp(ime_up)));
        drain_polls_and_resolve(&mut harness);
        advance_frame_and_pump(&mut harness, 0.02);
        assert!(harness.query("#nav-inner-pop-content").is_some());
        assert!(harness.query("#nav-nested-content").is_some());

        // FM-OVL-8: First normal Escape closes ONLY nested Popover; NavigationMenu stays open
        send_key_and_pump(&mut harness, Key::Named(NamedKey::Escape), Code::Escape);
        advance_frame_and_pump(&mut harness, 0.02);
        assert!(
            harness.query("#nav-inner-pop-content").is_none(),
            "First Escape must close nested Popover"
        );
        assert!(
            harness.query("#nav-nested-content").is_some(),
            "NavigationMenu must remain open when nested Popover consumes Escape"
        );

        // Second normal Escape closes NavigationMenu
        send_key_and_pump(&mut harness, Key::Named(NamedKey::Escape), Code::Escape);
        advance_frame_and_pump(&mut harness, 0.02);
        assert!(
            harness.query("#nav-nested-content").is_none(),
            "Second Escape must close NavigationMenu"
        );
    }

    #[component]
    fn NativeNavSubDismissAndDialogChainScenario() -> Element {
        use monoxus::dialog::{DialogContent, DialogPortal, DialogRoot};
        use monoxus::popover::{PopoverContent, PopoverPortal, PopoverRoot, PopoverTrigger};

        let mut sub_root_val = use_signal(|| "docs".to_string());
        let mut dlg_open = use_signal(|| true);
        let mut dlg_nav_val = use_signal(|| "menu-a".to_string());
        let mut nested_pop_open = use_signal(|| false);
        let mut pop_action_clicks = use_signal(|| 0_u32);

        #[component]
        fn DialogBranchesProbe() -> Element {
            use monoxus::dialog::DialogContext;
            let ctx = use_context::<DialogContext>();
            let branches = ctx.runtime.read().branches().join(",");
            rsx! {
                span { id: "w1-nav-dlg-branches", "{branches}" }
            }
        }

        rsx! {
            div { style: "padding: 24px;",
                // Part 1 (H-4a): NavigationMenuSub link click must dismiss enclosing NavigationMenuRoot
                NavigationMenuRoot {
                    id: "w1-sub-root",
                    value: Some(sub_root_val()),
                    on_value_change: move |v| sub_root_val.set(v),
                    NavigationMenuList {
                        NavigationMenuItem {
                            value: Some("docs".to_string()),
                            NavigationMenuTrigger { id: "w1-sub-root-trig", "Docs" }
                            NavigationMenuContent {
                                id: "w1-sub-root-content",
                                NavigationMenuSub {
                                    id: "w1-inner-sub",
                                    default_value: Some("guides".to_string()),
                                    NavigationMenuList {
                                        NavigationMenuItem {
                                            value: Some("guides".to_string()),
                                            NavigationMenuTrigger { id: "w1-inner-sub-trig", "Guides" }
                                            NavigationMenuContent {
                                                id: "w1-inner-sub-content",
                                                NavigationMenuLink {
                                                    id: "w1-inner-sub-link",
                                                    href: "#guides",
                                                    close_on_click: true,
                                                    style: "display: inline-block; width: 100px; height: 28px;",
                                                    "Getting Started"
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }

                // Part 2 (H-4b, M-2): Dialog > NavigationMenu > Popover branch chaining
                DialogRoot {
                    id: "w1-nav-dlg",
                    open: Some(dlg_open()),
                    on_open_change: move |v| dlg_open.set(v),
                    DialogPortal {
                        DialogContent {
                            id: "w1-nav-dlg-content",
                            style: "width: 480px; height: 320px; padding: 16px; background: white;",
                            DialogBranchesProbe {}
                            span { id: "w1-nav-pop-clicks", "{pop_action_clicks()}" }
                            NavigationMenuRoot {
                                id: "w1-dlg-nav-root",
                                value: Some(dlg_nav_val()),
                                on_value_change: move |v| dlg_nav_val.set(v),
                                NavigationMenuList {
                                    NavigationMenuItem {
                                        value: Some("menu-a".to_string()),
                                        NavigationMenuTrigger { id: "w1-dlg-nav-trig", "Menu A" }
                                        NavigationMenuContent {
                                            id: "w1-dlg-nav-content",
                                            force_mount: true,
                                            PopoverRoot {
                                                id: "w1-dlg-nav-pop",
                                                open: Some(nested_pop_open()),
                                                on_open_change: move |v| nested_pop_open.set(v),
                                                PopoverTrigger {
                                                    id: "w1-dlg-nav-pop-trig",
                                                    style: "width: 120px; height: 28px;",
                                                    "Open Inner Popover"
                                                }
                                                PopoverPortal {
                                                    PopoverContent {
                                                        id: "w1-dlg-nav-pop-content",
                                                        style: "width: 160px; padding: 8px; background: white;",
                                                        button {
                                                            id: "w1-dlg-nav-pop-btn",
                                                            r#type: "button",
                                                            style: "width: 120px; height: 28px;",
                                                            onclick: move |_| pop_action_clicks.set(pop_action_clicks() + 1),
                                                            "Inner Action"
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
    }

    #[test]
    fn fm_w1_nav_sub_link_dismisses_root_and_dialog_nav_popover_keeps_dialog_open() {
        let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let mut harness = mount_native_scenario(NativeNavSubDismissAndDialogChainScenario);
        advance_frame_and_pump(&mut harness, 0.02);

        // H-4b: Dialog > NavigationMenu > Popover keeps Dialog open on Popover interaction
        assert!(harness.query("#w1-nav-dlg-content").is_some());
        assert!(harness.query("#w1-dlg-nav-content").is_some());
        click_and_pump(&mut harness, "#w1-dlg-nav-pop-trig");
        advance_frame_and_pump(&mut harness, 0.02);
        assert!(harness.query("#w1-dlg-nav-pop-content").is_some());

        // Clicking inside portalled Popover must NOT dismiss enclosing Dialog or NavigationMenu
        click_and_pump(&mut harness, "#w1-dlg-nav-pop-btn");
        advance_frame_and_pump(&mut harness, 0.02);
        assert_eq!(harness.text_content("#w1-nav-pop-clicks"), "1");
        assert!(
            harness.query("#w1-nav-dlg-content").is_some(),
            "H-4b: Dialog must remain open when clicking inside Dialog > NavigationMenu > Popover"
        );
        assert!(
            harness.query("#w1-dlg-nav-content").is_some(),
            "H-4b: NavigationMenu must remain open when clicking inside nested Popover"
        );

        // M-2: Close inner Popover & NavigationMenu (force_mount: true) -> branch must unregister from Dialog
        send_key_and_pump(&mut harness, Key::Named(NamedKey::Escape), Code::Escape);
        advance_frame_and_pump(&mut harness, 0.02);
        assert!(harness.query("#w1-dlg-nav-pop-content").is_none());
        send_key_and_pump(&mut harness, Key::Named(NamedKey::Escape), Code::Escape);
        advance_frame_and_pump(&mut harness, 0.02);
        assert!(
            !harness
                .text_content("#w1-nav-dlg-branches")
                .contains("w1-dlg-nav-content"),
            "M-2: closed force_mount NavigationMenuContent must unregister from parent Dialog OverlayBranchContext"
        );

        // Close Dialog so Part 1 sub-menu is unshielded and interactive
        send_key_and_pump(&mut harness, Key::Named(NamedKey::Escape), Code::Escape);
        advance_frame_and_pump(&mut harness, 0.02);
        assert!(harness.query("#w1-nav-dlg-content").is_none());

        // H-4a: Clicking NavigationMenuLink inside NavigationMenuSub dismisses enclosing NavigationMenuRoot
        assert!(harness.query("#w1-sub-root-content").is_some());
        assert!(harness.query("#w1-inner-sub-link").is_some());
        click_and_pump(&mut harness, "#w1-inner-sub-link");
        advance_frame_and_pump(&mut harness, 0.02);
        assert!(
            harness.query("#w1-sub-root-content").is_none(),
            "H-4a: Clicking NavigationMenuLink inside NavigationMenuSub must dismiss enclosing NavigationMenuRoot"
        );
    }

    #[test]
    fn p1_navigation_menu_content_and_viewport_reopen_clears_pointer_events() {
        let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());

        #[component]
        fn NavPointerEventsScenario() -> Element {
            let mut val = use_signal(String::new);
            let mut vp_val = use_signal(String::new);
            rsx! {
                div { style: "padding: 16px;",
                    button {
                        id: "p1-nm-toggle-inline",
                        r#type: "button",
                        style: "width: 80px; height: 24px;",
                        onclick: move |_| {
                            if val().is_empty() {
                                val.set("one".to_string());
                            } else {
                                val.set(String::new());
                            }
                        },
                        "Toggle Inline"
                    }
                    button {
                        id: "p1-nm-toggle-vp",
                        r#type: "button",
                        style: "width: 80px; height: 24px;",
                        onclick: move |_| {
                            if vp_val().is_empty() {
                                vp_val.set("vp1".to_string());
                            } else {
                                vp_val.set(String::new());
                            }
                        },
                        "Toggle VP"
                    }
                    NavigationMenuRoot {
                        id: "p1-nm-inline-root",
                        value: Some(val()),
                        on_value_change: move |next| val.set(next),
                        NavigationMenuList {
                            NavigationMenuItem {
                                value: Some("one".to_string()),
                                NavigationMenuTrigger { id: "p1-nm-inline-trig", "One" }
                                NavigationMenuContent {
                                    id: "p1-nm-inline-content",
                                    force_mount: true,
                                    style: "width: 180px; height: 80px;",
                                    NavigationMenuLink { href: "#a", "Link A" }
                                }
                            }
                        }
                    }
                    NavigationMenuRoot {
                        id: "p1-nm-vp-root",
                        value: Some(vp_val()),
                        on_value_change: move |next| vp_val.set(next),
                        NavigationMenuList {
                            NavigationMenuItem {
                                value: Some("vp1".to_string()),
                                NavigationMenuTrigger { id: "p1-nm-vp-trig", "VP" }
                                NavigationMenuContent {
                                    id: "p1-nm-vp-content",
                                    style: "width: 180px; height: 80px;",
                                    NavigationMenuLink { href: "#b", "Link B" }
                                }
                            }
                        }
                        NavigationMenuViewport {
                            id: "p1-nm-viewport",
                            force_mount: true,
                            style: "background: white;",
                        }
                    }
                }
            }
        }

        let mut harness = mount_native_scenario(NavPointerEventsScenario);
        advance_frame_and_pump(&mut harness, 0.02);

        // Initially closed: both inline content and viewport emit pointer-events: none via Some("style")
        let inline_closed = harness
            .attr("#p1-nm-inline-content", "style")
            .unwrap_or_default();
        assert!(
            inline_closed.contains("pointer-events: none"),
            "closed inline NavigationMenuContent must emit pointer-events: none, got: {inline_closed}"
        );
        let vp_closed = harness
            .attr("#p1-nm-viewport", "style")
            .unwrap_or_default();
        assert!(
            vp_closed.contains("pointer-events: none"),
            "closed NavigationMenuViewport must emit pointer-events: none, got: {vp_closed}"
        );

        // Open inline menu -> pointer-events: none flips to pointer-events: auto (N-P0-05)
        click_and_pump(&mut harness, "#p1-nm-toggle-inline");
        advance_frame_and_pump(&mut harness, 0.02);

        let inline_open = harness
            .attr("#p1-nm-inline-content", "style")
            .unwrap_or_default();
        assert!(
            inline_open.contains("pointer-events: auto") && !inline_open.contains("pointer-events: none"),
            "reopened inline NavigationMenuContent must emit pointer-events: auto, got: {inline_open}"
        );

        // Open viewport menu -> pointer-events: none flips to pointer-events: auto (N-P0-05)
        click_and_pump(&mut harness, "#p1-nm-toggle-vp");
        advance_frame_and_pump(&mut harness, 0.02);

        let vp_open = harness
            .attr("#p1-nm-viewport", "style")
            .unwrap_or_default();
        assert!(
            vp_open.contains("pointer-events: auto") && !vp_open.contains("pointer-events: none"),
            "reopened NavigationMenuViewport must emit pointer-events: auto, got: {vp_open}"
        );
    }

    #[test]
    fn p2_navigation_menu_viewport_frame0_suppression_data_instant_and_resize_observer() {
        use blitz_traits::events::{UiEvent, UiEventData};

        let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());

        #[component]
        fn NavViewportFrame0Scenario() -> Element {
            let mut expanded_two = use_signal(|| false);
            let item_two_height = if expanded_two() { 260 } else { 180 };
            let content_two_style =
                format!("box-sizing: border-box; width: 340px; height: {item_two_height}px;");
            rsx! {
                div { style: "padding: 20px;",
                    NavigationMenuRoot {
                        id: "p2-nm-root",
                        activation_mode: NavigationMenuActivationMode::Manual,
                        NavigationMenuList {
                            id: "p2-nm-list",
                            style: "display: flex; flex-direction: row; gap: 12px; list-style: none; padding: 0; margin: 0;",
                            NavigationMenuItem {
                                value: Some("one".to_string()),
                                NavigationMenuTrigger {
                                    id: "p2-nm-trig-one",
                                    style: "box-sizing: border-box; width: 90px; height: 28px;",
                                    "One"
                                }
                                NavigationMenuContent {
                                    id: "p2-nm-content-one",
                                    style: "box-sizing: border-box; width: 220px; height: 110px;",
                                    NavigationMenuLink {
                                        id: "p2-nm-link-one",
                                        href: "#one",
                                        "One Link"
                                    }
                                }
                            }
                            NavigationMenuItem {
                                value: Some("two".to_string()),
                                NavigationMenuTrigger {
                                    id: "p2-nm-trig-two",
                                    style: "box-sizing: border-box; width: 90px; height: 28px;",
                                    "Two"
                                }
                                NavigationMenuContent {
                                    id: "p2-nm-content-two",
                                    style: content_two_style,
                                    button {
                                        id: "p2-nm-expand-two",
                                        r#type: "button",
                                        style: "width: 100px; height: 28px;",
                                        onclick: move |_| expanded_two.set(true),
                                        "Expand Two"
                                    }
                                    NavigationMenuLink {
                                        id: "p2-nm-link-two",
                                        href: "#two",
                                        "Two Link"
                                    }
                                }
                            }
                        }
                        NavigationMenuViewport {
                            id: "p2-nm-viewport",
                            style: "background: white;",
                        }
                    }
                }
            }
        }

        let mut harness = mount_native_scenario(NavViewportFrame0Scenario);
        assert!(harness.query("#p2-nm-viewport").is_none());

        // (a) Frame 0 (open triggered, polls & initial layout resolved, NO frame tick yet):
        // viewport is unmeasured (size == None) -> visibility: hidden + pointer-events: none + data-starting-style.
        let (t1x, t1y) = harness.center_of("#p2-nm-trig-one");
        let ptr_one = blitz_test_harness::mouse_pointer_event(t1x, t1y);
        harness.dispatch(UiEvent::untimed(UiEventData::PointerDown(ptr_one.clone())));
        harness.dispatch(UiEvent::untimed(UiEventData::PointerUp(ptr_one)));
        drain_polls_and_resolve(&mut harness);

        assert!(harness.query("#p2-nm-viewport").is_some());
        let frame0_style = harness
            .attr("#p2-nm-viewport", "style")
            .unwrap_or_default();
        assert!(
            frame0_style.contains("visibility: hidden;")
                && !frame0_style.contains("visibility: visible;"),
            "Frame-0 unmeasured viewport must emit visibility: hidden, got: {frame0_style}"
        );
        assert!(
            frame0_style.contains("pointer-events: none;")
                && !frame0_style.contains("pointer-events: auto;"),
            "Frame-0 unmeasured viewport must emit pointer-events: none, got: {frame0_style}"
        );
        assert!(
            !frame0_style.contains("--radix-navigation-menu-viewport-width:"),
            "Frame-0 unmeasured viewport must omit width var before measurement, got: {frame0_style}"
        );
        assert_eq!(
            harness
                .attr("#p2-nm-viewport", "data-starting-style")
                .as_deref(),
            Some(""),
            "Frame-0 unmeasured viewport must hold data-starting-style"
        );
        assert_eq!(
            harness.attr("#p2-nm-viewport", "data-instant").as_deref(),
            Some(""),
            "Frame-0 unmeasured viewport must emit data-instant to suppress initial size transition"
        );

        // (b-1) Frame 1 (None -> Some(220, 110)): emits data-instant="" + visibility: visible + pointer-events: auto + measured vars.
        oxidase::frame::tick(std::time::Duration::from_millis(16));
        drain_polls_and_resolve(&mut harness);

        let frame1_style = harness
            .attr("#p2-nm-viewport", "style")
            .unwrap_or_default();
        assert!(
            frame1_style.contains("visibility: visible;")
                && !frame1_style.contains("visibility: hidden;"),
            "Measured viewport must flip visibility to visible, got: {frame1_style}"
        );
        assert!(
            frame1_style.contains("pointer-events: auto;")
                && !frame1_style.contains("pointer-events: none;"),
            "Measured open viewport must flip pointer-events to auto, got: {frame1_style}"
        );
        assert!(
            frame1_style.contains("--radix-navigation-menu-viewport-width: 220px;")
                && frame1_style.contains("--radix-navigation-menu-viewport-height: 110px;"),
            "Measured viewport must expose 220x110 vars, got: {frame1_style}"
        );
        assert_eq!(
            harness.attr("#p2-nm-viewport", "data-instant").as_deref(),
            Some(""),
            "Initial None -> Some(W, H) must emit data-instant for 1 frame"
        );

        // (b-2) Frame 2: next frame clears data-instant and data-starting-style while staying visible & interactive.
        advance_frame_and_pump(&mut harness, 0.02);

        assert_eq!(
            harness.attr("#p2-nm-viewport", "data-instant"),
            None,
            "data-instant must clear on the next frame"
        );
        assert_eq!(
            harness.attr("#p2-nm-viewport", "data-starting-style"),
            None,
            "data-starting-style must clear after measurement frame"
        );
        let frame2_style = harness
            .attr("#p2-nm-viewport", "style")
            .unwrap_or_default();
        assert!(
            frame2_style.contains("visibility: visible;")
                && frame2_style.contains("pointer-events: auto;"),
            "Settled open viewport must retain visibility: visible and pointer-events: auto, got: {frame2_style}"
        );

        // (c) Switching from item one (220x110) to item two (340x180) updates vars WITHOUT data-instant.
        click_and_pump(&mut harness, "#p2-nm-trig-two");

        let switch_style = harness
            .attr("#p2-nm-viewport", "style")
            .unwrap_or_default();
        assert!(
            switch_style.contains("--radix-navigation-menu-viewport-width: 340px;")
                && switch_style.contains("--radix-navigation-menu-viewport-height: 180px;"),
            "Switching to item two must update viewport vars to 340x180, got: {switch_style}"
        );
        assert!(
            switch_style.contains("visibility: visible;")
                && switch_style.contains("pointer-events: auto;"),
            "Switching items must preserve visibility: visible and pointer-events: auto, got: {switch_style}"
        );
        assert_eq!(
            harness.attr("#p2-nm-viewport", "data-instant"),
            None,
            "Switching between items (Some -> Some) must NOT emit data-instant"
        );

        // (d) Live ResizeObserver updates viewport dimensions when active content resizes (180 -> 260px) WITHOUT data-instant.
        click_and_pump(&mut harness, "#p2-nm-expand-two");
        advance_frame_and_pump(&mut harness, 0.02);

        let resized_style = harness
            .attr("#p2-nm-viewport", "style")
            .unwrap_or_default();
        assert!(
            resized_style.contains("--radix-navigation-menu-viewport-width: 340px;")
                && resized_style.contains("--radix-navigation-menu-viewport-height: 260px;"),
            "ResizeObserver must update viewport height to 260px on active content resize, got: {resized_style}"
        );
        assert_eq!(
            harness.attr("#p2-nm-viewport", "data-instant"),
            None,
            "Active content resize (Some -> Some) must NOT emit data-instant"
        );
    }

    #[test]
    fn p4_navigation_menu_viewport_mid_exit_reopen_suppresses_starting_style() {
        let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());

        #[component]
        fn NavViewportMidExitScenario() -> Element {
            rsx! {
                style {
                    "#p4-nm-viewport {{ background: white; transition: opacity 200ms ease; }} #p4-nm-viewport[data-ending-style] {{ opacity: 0; }}"
                }
                div { style: "padding: 20px;",
                    NavigationMenuRoot {
                        id: "p4-nm-root",
                        activation_mode: NavigationMenuActivationMode::Manual,
                        NavigationMenuList {
                            id: "p4-nm-list",
                            style: "display: flex; flex-direction: row; gap: 12px; list-style: none; padding: 0; margin: 0;",
                            NavigationMenuItem {
                                value: Some("one".to_string()),
                                NavigationMenuTrigger {
                                    id: "p4-nm-trig-one",
                                    style: "box-sizing: border-box; width: 90px; height: 28px;",
                                    "One"
                                }
                                NavigationMenuContent {
                                    id: "p4-nm-content-one",
                                    style: "box-sizing: border-box; width: 220px; height: 110px;",
                                    NavigationMenuLink {
                                        id: "p4-nm-link-one",
                                        href: "#one",
                                        "One Link"
                                    }
                                }
                            }
                        }
                        NavigationMenuViewport {
                            id: "p4-nm-viewport",
                        }
                    }
                }
            }
        }

        let mut harness = mount_native_scenario(NavViewportMidExitScenario);
        assert!(harness.query("#p4-nm-viewport").is_none());

        // 1. Open and settle (Frame 0 -> Frame 1 -> Frame 2).
        click_and_pump(&mut harness, "#p4-nm-trig-one");
        advance_frame_and_pump(&mut harness, 0.02);
        assert!(harness.query("#p4-nm-viewport").is_some());
        assert_eq!(
            harness.attr("#p4-nm-viewport", "data-state").as_deref(),
            Some("open")
        );
        assert_eq!(harness.attr("#p4-nm-viewport", "data-starting-style"), None);
        assert_eq!(harness.attr("#p4-nm-viewport", "data-instant"), None);

        // 2. Close via Escape -> enters Suspended exit transition (still mounted with data-ending-style).
        send_key_and_pump(&mut harness, Key::Named(NamedKey::Escape), Code::Escape);
        assert!(
            harness.query("#p4-nm-viewport").is_some(),
            "Viewport must stay mounted during exit transition"
        );
        assert_eq!(
            harness.attr("#p4-nm-viewport", "data-state").as_deref(),
            Some("closed")
        );
        assert_eq!(
            harness
                .attr("#p4-nm-viewport", "data-ending-style")
                .as_deref(),
            Some(""),
            "Closing viewport must emit data-ending-style while exiting"
        );

        // 3. Reopen mid-exit before transition completes -> MUST NOT snap back to data-starting-style or data-instant.
        let (tx, ty) = harness.center_of("#p4-nm-trig-one");
        let ptr = blitz_test_harness::mouse_pointer_event(tx, ty);
        harness.dispatch(blitz_traits::events::UiEvent::untimed(
            blitz_traits::events::UiEventData::PointerDown(ptr.clone()),
        ));
        harness.dispatch(blitz_traits::events::UiEvent::untimed(
            blitz_traits::events::UiEventData::PointerUp(ptr),
        ));
        drain_polls_and_resolve(&mut harness);

        assert_eq!(
            harness.attr("#p4-nm-viewport", "data-state").as_deref(),
            Some("open")
        );
        assert_eq!(
            harness.attr("#p4-nm-viewport", "data-starting-style"),
            None,
            "Mid-exit reopen must suppress data-starting-style so CSS transition reverses smoothly"
        );
        assert_eq!(
            harness.attr("#p4-nm-viewport", "data-ending-style"),
            None,
            "Mid-exit reopen must clear data-ending-style"
        );
        assert_eq!(
            harness.attr("#p4-nm-viewport", "data-instant"),
            None,
            "Mid-exit reopen with retained size must not emit data-instant"
        );

        // 4. Close fully past transition duration -> unmounts, then fresh reopen emits data-starting-style + data-instant on Frame 0 again.
        advance_frame_and_pump(&mut harness, 0.02);
        send_key_and_pump(&mut harness, Key::Named(NamedKey::Escape), Code::Escape);
        advance_frame_and_pump(&mut harness, 0.30);
        assert!(
            harness.query("#p4-nm-viewport").is_none(),
            "Viewport must unmount once exit transition finishes"
        );

        let (tx, ty) = harness.center_of("#p4-nm-trig-one");
        let ptr2 = blitz_test_harness::mouse_pointer_event(tx, ty);
        harness.dispatch(blitz_traits::events::UiEvent::untimed(
            blitz_traits::events::UiEventData::PointerDown(ptr2.clone()),
        ));
        harness.dispatch(blitz_traits::events::UiEvent::untimed(
            blitz_traits::events::UiEventData::PointerUp(ptr2),
        ));
        drain_polls_and_resolve(&mut harness);
        assert_eq!(
            harness
                .attr("#p4-nm-viewport", "data-starting-style")
                .as_deref(),
            Some(""),
            "Fresh open after full close must restore Frame-0 data-starting-style"
        );
        assert_eq!(
            harness.attr("#p4-nm-viewport", "data-instant").as_deref(),
            Some(""),
            "Fresh open after full close must emit Frame-0 data-instant"
        );
    }

    #[test]
    fn fm_nm_1_and_2_positioner_inset_adaptive_origin_data_instant_and_window_resize() {
        use blitz_traits::events::{UiEvent, UiEventData};

        let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());

        #[component]
        fn NavPositionerScenario() -> Element {
            rsx! {
                div { style: "padding: 24px;",
                    NavigationMenuRoot {
                        id: "fm1-nm-root",
                        activation_mode: NavigationMenuActivationMode::Manual,
                        NavigationMenuList {
                            id: "fm1-nm-list",
                            style: "display: flex; flex-direction: row; gap: 12px; list-style: none; padding: 0; margin: 0;",
                            NavigationMenuItem {
                                value: Some("guides".to_string()),
                                NavigationMenuTrigger {
                                    id: "fm1-trig-guides",
                                    style: "box-sizing: border-box; width: 110px; height: 32px;",
                                    "Guides"
                                    NavigationMenuIcon { id: "fm1-icon-guides" }
                                }
                                NavigationMenuContent {
                                    id: "fm1-content-guides",
                                    style: "box-sizing: border-box; width: 260px; height: 140px;",
                                    NavigationMenuLink {
                                        id: "fm1-link-intro",
                                        href: "#intro",
                                        "Intro"
                                    }
                                }
                            }
                        }
                        NavigationMenuPortal {
                            id: "fm1-portal",
                            NavigationMenuBackdrop { id: "fm1-backdrop" }
                            NavigationMenuPositioner {
                                id: "fm1-positioner",
                                side: PlacementSide::Bottom,
                                align: PlacementAlign::Start,
                                side_offset: 8.0,
                                NavigationMenuPopup {
                                    id: "fm1-popup",
                                    style: "box-sizing: border-box; width: 260px; height: 140px; background: white;",
                                    NavigationMenuArrow {
                                        id: "fm1-arrow",
                                        style: "width: 10px; height: 6px;",
                                    }
                                    NavigationMenuViewport {
                                        id: "fm1-viewport",
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }

        let mut harness = mount_native_scenario(NavPositionerScenario);
        assert!(harness.query("#fm1-positioner").is_none());
        assert_eq!(harness.attr("#fm1-trig-guides", "data-popup-open"), None);
        assert_eq!(harness.attr("#fm1-icon-guides", "data-popup-open"), None);
        assert_eq!(
            harness.attr("#fm1-icon-guides", "aria-hidden").as_deref(),
            Some("true")
        );
        assert_eq!(harness.text_content("#fm1-icon-guides").trim(), "▼");
        assert_eq!(
            harness
                .attr("#fm1-trig-guides", "data-navigation-menu-trigger")
                .as_deref(),
            Some("")
        );

        // FM-NM-1 Frame 0: click trigger without advancing animation frame yet.
        let (tx, ty) = harness.center_of("#fm1-trig-guides");
        let ptr = blitz_test_harness::mouse_pointer_event(tx, ty);
        harness.dispatch(UiEvent::untimed(UiEventData::PointerDown(ptr.clone())));
        harness.dispatch(UiEvent::untimed(UiEventData::PointerUp(ptr)));
        drain_polls_and_resolve(&mut harness);

        assert!(harness.query("#fm1-positioner").is_some());
        assert!(harness.query("#fm1-popup").is_some());
        assert!(harness.query("#fm1-backdrop").is_some());
        assert!(harness.query("#fm1-arrow").is_some());

        assert_eq!(
            harness.attr("#fm1-trig-guides", "data-popup-open").as_deref(),
            Some("")
        );
        assert_eq!(
            harness.attr("#fm1-trig-guides", "data-pressed").as_deref(),
            Some("")
        );
        assert_eq!(
            harness.attr("#fm1-trig-guides", "aria-controls").as_deref(),
            Some("fm1-popup")
        );
        assert_eq!(
            harness.attr("#fm1-icon-guides", "data-popup-open").as_deref(),
            Some("")
        );
        assert_eq!(
            harness.attr("#fm1-positioner", "data-open").as_deref(),
            Some("")
        );
        assert_eq!(harness.attr("#fm1-positioner", "data-closed"), None);
        assert_eq!(
            harness.attr("#fm1-positioner", "data-instant").as_deref(),
            Some(""),
            "FM-NM-1: Initial open must mount Positioner with data-instant=\"\""
        );
        assert_eq!(
            harness.attr("#fm1-backdrop", "role").as_deref(),
            Some("presentation")
        );
        assert_eq!(
            harness.attr("#fm1-backdrop", "data-open").as_deref(),
            Some("")
        );
        assert_eq!(
            harness.attr("#fm1-arrow", "aria-hidden").as_deref(),
            Some("true")
        );

        // Advance past coordinate lock frame -> inset left/top without transform: translate,
        // unprefixed CSS vars populated, and data-instant removed.
        advance_frame_and_pump(&mut harness, 0.02);
        advance_frame_and_pump(&mut harness, 0.02);

        let pos_style = harness
            .attr("#fm1-positioner", "style")
            .unwrap_or_default();
        assert!(
            pos_style.contains("left:") && pos_style.contains("top:"),
            "FM-NM-1: InsetAdaptiveOrigin must use inset left/top coordinates, got: {pos_style}"
        );
        assert!(
            !pos_style.contains("transform: translate"),
            "FM-NM-1: InsetAdaptiveOrigin must not emit transform: translate, got: {pos_style}"
        );
        assert!(
            pos_style.contains("--available-width:")
                && pos_style.contains("--available-height:")
                && pos_style.contains("--anchor-width:")
                && pos_style.contains("--anchor-height:")
                && pos_style.contains("--transform-origin:"),
            "Positioner must publish unprefixed floating CSS vars, got: {pos_style}"
        );
        assert_eq!(
            harness.attr("#fm1-positioner", "data-instant"),
            None,
            "FM-NM-1: data-instant must clear after coordinate lock (pos_style={pos_style})"
        );

        // FM-NM-2: Window resize via dispatch_window_resize() arms data-instant for 100ms.
        oxidase::dom::document().dispatch_window_resize();
        drain_polls_and_resolve(&mut harness);
        assert_eq!(
            harness.attr("#fm1-positioner", "data-instant").as_deref(),
            Some(""),
            "FM-NM-2: dispatch_window_resize() must arm data-instant synchronously"
        );

        std::thread::sleep(std::time::Duration::from_millis(120));
        advance_frame_and_pump(&mut harness, 0.02);
        assert_eq!(
            harness.attr("#fm1-positioner", "data-instant"),
            None,
            "FM-NM-2: data-instant must clear after 100ms resize timeout"
        );
    }

    #[test]
    fn fm_nm_3_diagonal_hover_grace_corridor_across_side_offset_gap() {
        let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());

        #[component]
        fn NavGraceScenario() -> Element {
            rsx! {
                div { style: "padding: 40px;",
                    NavigationMenuRoot {
                        id: "fm3-nm-root",
                        delay: Some(40),
                        close_delay: 50,
                        NavigationMenuList {
                            id: "fm3-nm-list",
                            style: "display: flex; flex-direction: row; gap: 12px; list-style: none; padding: 0; margin: 0;",
                            NavigationMenuItem {
                                value: Some("products".to_string()),
                                NavigationMenuTrigger {
                                    id: "fm3-trig-products",
                                    style: "box-sizing: border-box; width: 100px; height: 32px;",
                                    "Products"
                                }
                                NavigationMenuContent {
                                    id: "fm3-content-products",
                                    style: "box-sizing: border-box; width: 320px; height: 140px;",
                                    NavigationMenuLink {
                                        id: "fm3-link-a",
                                        href: "#a",
                                        "Product A"
                                    }
                                }
                            }
                        }
                        NavigationMenuPortal {
                            NavigationMenuPositioner {
                                id: "fm3-positioner",
                                side: PlacementSide::Bottom,
                                align: PlacementAlign::Start,
                                side_offset: 8.0,
                                NavigationMenuPopup {
                                    id: "fm3-popup",
                                    style: "box-sizing: border-box; width: 320px; height: 140px; background: white;",
                                    NavigationMenuViewport { id: "fm3-viewport" }
                                }
                            }
                        }
                    }
                }
            }
        }

        let mut harness = mount_native_scenario(NavGraceScenario);
        let (t_x, t_y) = harness.center_of("#fm3-trig-products");
        harness.move_mouse_to(t_x, t_y);
        std::thread::sleep(std::time::Duration::from_millis(60));
        advance_frame_and_pump(&mut harness, 0.02);
        advance_frame_and_pump(&mut harness, 0.02);
        assert!(harness.query("#fm3-positioner").is_some());

        let trig_rect = harness.layout_rect("#fm3-trig-products");
        let pos_rect = harness.layout_rect("#fm3-positioner");

        // Move diagonally across the 8px gap from trigger bottom toward wider positioner right side.
        let gap_y = (trig_rect.y + trig_rect.height) + 4.0;
        let diag_x = trig_rect.x + trig_rect.width + 20.0;
        harness.move_mouse_to(diag_x as f32, gap_y as f32);
        std::thread::sleep(std::time::Duration::from_millis(70));
        advance_frame_and_pump(&mut harness, 0.02);
        assert!(
            harness.query("#fm3-positioner").is_some(),
            "FM-NM-3: Diagonal pointer transit inside safe-polygon corridor across 8px gap must keep menu open"
        );

        // Land inside positioner and wait past close_delay -> stays open.
        harness.move_mouse_to(
            (pos_rect.x + pos_rect.width * 0.5) as f32,
            (pos_rect.y + pos_rect.height * 0.5) as f32,
        );
        std::thread::sleep(std::time::Duration::from_millis(80));
        advance_frame_and_pump(&mut harness, 0.02);
        assert!(harness.query("#fm3-positioner").is_some());

        // Move far outside -> closes after close_delay.
        harness.move_mouse_to(2.0, 2.0);
        std::thread::sleep(std::time::Duration::from_millis(90));
        advance_frame_and_pump(&mut harness, 0.02);
        advance_frame_and_pump(&mut harness, 0.02);
        assert!(harness.query("#fm3-positioner").is_none());
    }

    #[test]
    fn fm_nm_4_rapid_trigger_switch_cancels_stale_popup_auto_size_reset() {
        let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());

        #[component]
        fn NavSizingCancelScenario() -> Element {
            rsx! {
                style {
                    "#fm4-popup {{ width: var(--popup-width); height: var(--popup-height); background: white; transition: width 180ms ease, height 180ms ease; }}"
                }
                div { style: "padding: 20px;",
                    NavigationMenuRoot {
                        id: "fm4-root",
                        activation_mode: NavigationMenuActivationMode::Manual,
                        NavigationMenuList {
                            style: "display: flex; flex-direction: row; gap: 12px; list-style: none; padding: 0; margin: 0;",
                            NavigationMenuItem {
                                value: Some("a".to_string()),
                                NavigationMenuTrigger {
                                    id: "fm4-trig-a",
                                    style: "width: 90px; height: 28px;",
                                    "A"
                                }
                                NavigationMenuContent {
                                    id: "fm4-content-a",
                                    style: "box-sizing: border-box; width: 220px; height: 110px;",
                                    NavigationMenuLink { href: "#a", "A Link" }
                                }
                            }
                            NavigationMenuItem {
                                value: Some("b".to_string()),
                                NavigationMenuTrigger {
                                    id: "fm4-trig-b",
                                    style: "width: 90px; height: 28px;",
                                    "B"
                                }
                                NavigationMenuContent {
                                    id: "fm4-content-b",
                                    style: "box-sizing: border-box; width: 360px; height: 190px;",
                                    NavigationMenuLink { href: "#b", "B Link" }
                                }
                            }
                        }
                        NavigationMenuPortal {
                            NavigationMenuPositioner {
                                id: "fm4-positioner",
                                side_offset: 8.0,
                                NavigationMenuPopup {
                                    id: "fm4-popup",
                                    NavigationMenuViewport { id: "fm4-viewport" }
                                }
                            }
                        }
                    }
                }
            }
        }

        let mut harness = mount_native_scenario(NavSizingCancelScenario);

        // Open A -> commits 220x110 and arms transition watcher for A.
        click_and_pump(&mut harness, "#fm4-trig-a");
        advance_frame_and_pump(&mut harness, 0.02);
        let pos_a = harness.attr("#fm4-positioner", "style").unwrap_or_default();
        assert!(
            pos_a.contains("--positioner-width: 220px;")
                && pos_a.contains("--positioner-height: 110px;"),
            "FM-NM-4: Trigger A must measure 220x110, got: {pos_a}"
        );

        // Rapidly switch to B before A's 180ms transition finishes.
        click_and_pump(&mut harness, "#fm4-trig-b");
        advance_frame_and_pump(&mut harness, 0.02);
        let pos_b = harness.attr("#fm4-positioner", "style").unwrap_or_default();
        let pop_b = harness.attr("#fm4-popup", "style").unwrap_or_default();
        assert!(
            pos_b.contains("--positioner-width: 360px;")
                && pos_b.contains("--positioner-height: 190px;"),
            "FM-NM-4: Trigger B must update positioner vars to 360x190, got: {pos_b}"
        );
        assert!(
            pop_b.contains("--popup-width: 360px;") && pop_b.contains("--popup-height: 190px;"),
            "FM-NM-4: Trigger B must lock popup vars to 360x190 without stale A reset clobbering to auto, got: {pop_b}"
        );

        // After B's transition finishes, popup resets to auto while positioner retains 360x190.
        advance_frame_and_pump(&mut harness, 0.02);
        advance_frame_and_pump(&mut harness, 0.25);
        let pop_settled = harness.attr("#fm4-popup", "style").unwrap_or_default();
        let pos_settled = harness.attr("#fm4-positioner", "style").unwrap_or_default();
        assert!(
            pop_settled.contains("--popup-width: auto;")
                && pop_settled.contains("--popup-height: auto;"),
            "FM-NM-4: Settled popup must reset to auto after B's transition ends, got: {pop_settled}"
        );
        assert!(
            pos_settled.contains("--positioner-width: 360px;")
                && pos_settled.contains("--positioner-height: 190px;"),
            "FM-NM-4: Settled positioner must retain 360x190, got: {pos_settled}"
        );
    }

    #[test]
    fn fm_nm_5_and_6_controlled_close_size_freeze_and_mid_exit_reopen_suppresses_starting_style() {
        let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());

        #[component]
        fn NavControlledCloseScenario() -> Element {
            let mut val = use_signal(String::new);
            rsx! {
                style {
                    "#fm5-popup {{ background: white; transition: opacity 200ms ease; }} #fm5-popup[data-ending-style] {{ opacity: 0; }}"
                }
                div { style: "padding: 20px;",
                    button {
                        id: "fm5-open-btn",
                        r#type: "button",
                        onclick: move |_| val.set("one".to_string()),
                        "Open Controlled"
                    }
                    button {
                        id: "fm5-close-btn",
                        r#type: "button",
                        onclick: move |_| val.set(String::new()),
                        "Close Controlled"
                    }
                    NavigationMenuRoot {
                        id: "fm5-root",
                        value: Some(val()),
                        on_value_change: move |next| val.set(next),
                        activation_mode: NavigationMenuActivationMode::Manual,
                        NavigationMenuList {
                            style: "display: flex; flex-direction: row; gap: 12px; list-style: none; padding: 0; margin: 0;",
                            NavigationMenuItem {
                                value: Some("one".to_string()),
                                NavigationMenuTrigger {
                                    id: "fm5-trig-one",
                                    style: "width: 90px; height: 28px;",
                                    "One"
                                }
                                NavigationMenuContent {
                                    id: "fm5-content-one",
                                    style: "box-sizing: border-box; width: 240px; height: 130px;",
                                    NavigationMenuLink { href: "#one", "One Link" }
                                }
                            }
                        }
                        NavigationMenuPortal {
                            NavigationMenuPositioner {
                                id: "fm5-positioner",
                                side_offset: 8.0,
                                NavigationMenuPopup {
                                    id: "fm5-popup",
                                    NavigationMenuViewport { id: "fm5-viewport" }
                                }
                            }
                        }
                    }
                }
            }
        }

        let mut harness = mount_native_scenario(NavControlledCloseScenario);

        // Open controlled and settle past transition so --popup-width/height reset to auto.
        click_and_pump(&mut harness, "#fm5-open-btn");
        advance_frame_and_pump(&mut harness, 0.25);
        assert!(harness.query("#fm5-popup").is_some());
        let open_pos_style = harness.attr("#fm5-positioner", "style").unwrap_or_default();
        assert!(
            open_pos_style.contains("--positioner-width: 240px;")
                && open_pos_style.contains("--positioner-height: 130px;"),
            "Settled positioner must hold 240x130, got: {open_pos_style}"
        );

        // FM-NM-5: Controlled close sets value = "" -> freezes last valid positioner size (240x130)
        // into --popup-width / --popup-height during exit transition.
        click_and_pump(&mut harness, "#fm5-close-btn");
        assert!(
            harness.query("#fm5-popup").is_some(),
            "Popup must remain mounted during exit transition"
        );
        assert_eq!(
            harness.attr("#fm5-popup", "data-closed").as_deref(),
            Some("")
        );
        assert_eq!(
            harness.attr("#fm5-popup", "data-ending-style").as_deref(),
            Some("")
        );
        let frozen_popup_style = harness.attr("#fm5-popup", "style").unwrap_or_default();
        assert!(
            frozen_popup_style.contains("--popup-width: 240px;")
                && frozen_popup_style.contains("--popup-height: 130px;"),
            "FM-NM-5: Controlled close must freeze last valid positioner size into --popup-*, got: {frozen_popup_style}"
        );

        // FM-NM-6: Mid-exit re-entry suppresses data-starting-style replay on Popup.
        click_and_pump(&mut harness, "#fm5-open-btn");
        assert_eq!(
            harness.attr("#fm5-popup", "data-open").as_deref(),
            Some("")
        );
        assert_eq!(harness.attr("#fm5-popup", "data-ending-style"), None);
        assert_eq!(
            harness.attr("#fm5-popup", "data-starting-style"),
            None,
            "FM-NM-6: Re-entering mid-exit must suppress data-starting-style replay"
        );
    }

    #[test]
    fn fm_nm_7_9_10_rtl_activation_direction_portaled_click_patient_click_and_link_close_on_click()
    {
        let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());

        #[component]
        fn NavBehaviorScenario() -> Element {
            let mut reasons = use_signal(Vec::<String>::new);
            let mut popup_btn_clicks = use_signal(|| 0_u32);
            rsx! {
                div { style: "padding: 24px;",
                    span { id: "fm7-reasons", "{reasons().join(\",\")}" }
                    span { id: "fm9-popup-clicks", "{popup_btn_clicks()}" }
                    NavigationMenuRoot {
                        id: "fm7-root",
                        dir: Direction::Rtl,
                        delay: Some(30),
                        close_delay: 50,
                        on_value_change_event: move |evt: NavigationMenuChangeEventDetails| {
                            reasons.write().push(evt.reason().as_str().to_string());
                        },
                        NavigationMenuList {
                            id: "fm7-list",
                            style: "display: flex; flex-direction: row; gap: 12px; list-style: none; padding: 0; margin: 0; direction: rtl;",
                            NavigationMenuItem {
                                value: Some("first".to_string()),
                                NavigationMenuTrigger {
                                    id: "fm7-trig-first",
                                    style: "box-sizing: border-box; width: 100px; height: 32px;",
                                    "First"
                                }
                                NavigationMenuContent {
                                    id: "fm7-content-first",
                                    style: "box-sizing: border-box; width: 280px; height: 150px;",
                                    button {
                                        id: "fm9-inner-popup-btn",
                                        r#type: "button",
                                        style: "width: 100px; height: 28px;",
                                        onclick: move |_| popup_btn_clicks.set(popup_btn_clicks() + 1),
                                        "Popup Action"
                                    }
                                    NavigationMenuLink {
                                        id: "fm10-link-default",
                                        href: "#stay",
                                        style: "display: inline-block; width: 80px; height: 24px;",
                                        "Default Stay"
                                    }
                                    // Nested NavigationMenuRoot auto-detects nesting -> renders <div> with data-nested=""
                                    NavigationMenuRoot {
                                        id: "fm10-nested-root",
                                        default_value: Some("sub-one".to_string()),
                                        NavigationMenuList {
                                            NavigationMenuItem {
                                                value: Some("sub-one".to_string()),
                                                NavigationMenuTrigger {
                                                    id: "fm10-nested-trig",
                                                    "Sub One"
                                                }
                                                NavigationMenuContent {
                                                    id: "fm10-nested-content",
                                                    NavigationMenuLink {
                                                        id: "fm10-nested-link-close",
                                                        href: "#cascade-close",
                                                        close_on_click: true,
                                                        style: "display: inline-block; width: 90px; height: 24px;",
                                                        "Close Cascade"
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                            NavigationMenuItem {
                                value: Some("second".to_string()),
                                NavigationMenuTrigger {
                                    id: "fm7-trig-second",
                                    style: "box-sizing: border-box; width: 100px; height: 32px;",
                                    "Second"
                                }
                                NavigationMenuContent {
                                    id: "fm7-content-second",
                                    style: "box-sizing: border-box; width: 280px; height: 150px;",
                                    NavigationMenuLink {
                                        id: "fm7-link-second",
                                        href: "#second",
                                        "Second Link"
                                    }
                                }
                            }
                        }
                        NavigationMenuPortal {
                            NavigationMenuPositioner {
                                id: "fm7-positioner",
                                side_offset: 8.0,
                                NavigationMenuPopup {
                                    id: "fm7-popup",
                                    style: "background: white;",
                                    NavigationMenuViewport { id: "fm7-viewport" }
                                }
                            }
                        }
                    }
                }
            }
        }

        let mut harness = mount_native_scenario(NavBehaviorScenario);

        // FM-NM-10 (Patient click): Hover-open trig-first (30ms delay), click at ~120ms (<500ms) -> STAYS OPEN;
        // then wait past 550ms -> click closes it!
        let (f_x, f_y) = harness.center_of("#fm7-trig-first");
        harness.move_mouse_to(f_x, f_y);
        std::thread::sleep(std::time::Duration::from_millis(50));
        advance_frame_and_pump(&mut harness, 0.02);
        assert!(harness.query("#fm7-content-first").is_some());

        std::thread::sleep(std::time::Duration::from_millis(120));
        click_and_pump(&mut harness, "#fm7-trig-first");
        assert!(
            harness.query("#fm7-content-first").is_some(),
            "FM-NM-10: Clicking hover-opened trigger at 120ms (<500ms patient-click threshold) must keep menu open"
        );

        // FM-NM-9: Clicking inside portaled Popup must NOT trigger outside-press dismissal.
        click_and_pump(&mut harness, "#fm9-inner-popup-btn");
        advance_frame_and_pump(&mut harness, 0.02);
        assert_eq!(harness.text_content("#fm9-popup-clicks"), "1");
        assert!(
            harness.query("#fm7-content-first").is_some(),
            "FM-NM-9: Click inside portaled Popup must not dismiss menu"
        );

        // FM-NM-10 (Link default close_on_click = false): Clicking default Link keeps menu open.
        click_and_pump(&mut harness, "#fm10-link-default");
        advance_frame_and_pump(&mut harness, 0.02);
        assert!(
            harness.query("#fm7-content-first").is_some(),
            "FM-NM-10: NavigationMenuLink with default close_on_click=false must keep menu open"
        );

        // Nested NavigationMenuRoot auto-detects nesting -> emits data-nested="" and renders <div>.
        assert_eq!(
            harness.attr("#fm10-nested-root", "data-nested").as_deref(),
            Some("")
        );

        // FM-NM-7: RTL physical-rect data-activation-direction.
        // In RTL flex row, trig-first is physically RIGHT of trig-second, so switching first -> second
        // moves physically LEFT (data-activation-direction="left"), and back moves RIGHT ("right").
        let r_first = harness.layout_rect("#fm7-trig-first");
        let r_second = harness.layout_rect("#fm7-trig-second");
        let expected_first_to_second = if r_second.x < r_first.x {
            "left"
        } else {
            "right"
        };
        let expected_second_to_first = if r_first.x < r_second.x {
            "left"
        } else {
            "right"
        };

        click_and_pump(&mut harness, "#fm7-trig-second");
        advance_frame_and_pump(&mut harness, 0.02);
        assert_eq!(
            harness
                .attr("#fm7-content-second", "data-activation-direction")
                .as_deref(),
            Some(expected_first_to_second),
            "FM-NM-7: RTL activation direction must match physical rect delta"
        );

        click_and_pump(&mut harness, "#fm7-trig-first");
        advance_frame_and_pump(&mut harness, 0.02);
        assert_eq!(
            harness
                .attr("#fm7-content-first", "data-activation-direction")
                .as_deref(),
            Some(expected_second_to_first),
            "FM-NM-7: Reverse switch must match physical rect delta"
        );

        // Wait past 550ms patient-click threshold -> clicking active trigger now closes it.
        std::thread::sleep(std::time::Duration::from_millis(450));
        click_and_pump(&mut harness, "#fm7-trig-first");
        advance_frame_and_pump(&mut harness, 0.02);
        assert!(
            harness.query("#fm7-content-first").is_none(),
            "FM-NM-10: Clicking active trigger after >=500ms must close menu"
        );

        // Reopen and click nested Link with close_on_click=true -> cascades LinkPress close to parent root!
        click_and_pump(&mut harness, "#fm7-trig-first");
        advance_frame_and_pump(&mut harness, 0.02);
        assert!(harness.query("#fm10-nested-link-close").is_some());
        click_and_pump(&mut harness, "#fm10-nested-link-close");
        advance_frame_and_pump(&mut harness, 0.02);
        assert!(
            harness.query("#fm7-content-first").is_none(),
            "FM-NM-10: Nested Link with close_on_click=true must cascade LinkPress close to parent root"
        );
        let logged_reasons = harness.text_content("#fm7-reasons");
        assert!(
            logged_reasons.contains(NavigationMenuOpenChangeReason::LinkPress.as_str()),
            "on_value_change_event must report link-press reason, got: {logged_reasons}"
        );
    }
}
