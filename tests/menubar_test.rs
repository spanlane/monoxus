use std::{cell::RefCell, rc::Rc};

use dioxus::prelude::*;
use monoxus::foundation::shared::Direction;
use monoxus::menubar::{
    CheckedState, Menubar, MenubarCheckboxGroup, MenubarCheckboxItem, MenubarContent,
    MenubarContentStatic, MenubarItem, MenubarItemIndicator, MenubarMenu, MenubarPortal,
    MenubarRadioGroup, MenubarRadioItem, MenubarRoot, MenubarRuntimeContext, MenubarSub,
    MenubarSubContent, MenubarSubContentStatic, MenubarSubTrigger, MenubarTrigger,
};

#[derive(Clone, Default, PartialEq)]
struct MenubarProbeSnapshot {
    active_value: Option<String>,
    menu_count: usize,
}

#[component]
fn MenubarProbe(out: Rc<RefCell<MenubarProbeSnapshot>>) -> Element {
    let runtime = use_context::<MenubarRuntimeContext>();
    *out.borrow_mut() = MenubarProbeSnapshot {
        active_value: runtime.active_value(),
        menu_count: runtime.state.read().menus().len(),
    };
    rsx! {}
}

#[component]
fn MenubarVdomSample(
    default_value: Option<String>,
    out: Rc<RefCell<MenubarProbeSnapshot>>,
) -> Element {
    rsx! {
        MenubarRoot {
            id: "mb-vdom-root",
            default_value: default_value,
            MenubarMenu {
                value: Some("file".to_string()),
                MenubarTrigger { id: "mb-vdom-file", "File" }
                MenubarPortal {
                    MenubarContent {
                        id: "mb-vdom-file-content",
                        MenubarItem { id: "mb-vdom-new", "New Tab" }
                    }
                }
            }
            MenubarMenu {
                value: Some("edit".to_string()),
                MenubarTrigger { id: "mb-vdom-edit", "Edit" }
                MenubarPortal {
                    MenubarContent {
                        id: "mb-vdom-edit-content",
                        MenubarItem { id: "mb-vdom-undo", "Undo" }
                    }
                }
            }
            MenubarProbe { out: out }
        }
    }
}

#[test]
fn test_menubar_root_registers_menus_and_default_value() {
    let probe = Rc::new(RefCell::new(MenubarProbeSnapshot::default()));
    let mut dom = VirtualDom::new_with_props(
        MenubarVdomSample,
        MenubarVdomSampleProps {
            default_value: Some("file".to_string()),
            out: probe.clone(),
        },
    );
    dom.rebuild_in_place();

    let snap = probe.borrow();
    assert_eq!(snap.active_value.as_deref(), Some("file"));
    assert_eq!(snap.menu_count, 2);
}

#[component]
fn MenubarAsChildAndStaticSample() -> Element {
    rsx! {
        Menubar {
            id: "mb-ac-root",
            default_value: Some("view".to_string()),
            child: move |props: Vec<Attribute>| rsx! {
                nav {
                    ..props,
                    MenubarMenu {
                        value: Some("view".to_string()),
                        MenubarTrigger {
                            id: "mb-ac-trig",
                            child: move |trig_props: Vec<Attribute>| rsx! {
                                button {
                                    r#type: "button",
                                    ..trig_props,
                                    "View"
                                }
                            },
                        }
                        MenubarContentStatic {
                            id: "mb-ac-static-content",
                            MenubarItem { "Zoom In" }
                        }
                    }
                }
            },
        }
    }
}

#[test]
fn test_menubar_as_child_and_static_content_render_cleanly() {
    let mut dom = VirtualDom::new(MenubarAsChildAndStaticSample);
    dom.rebuild_in_place();
}

#[cfg(feature = "native")]
mod native_tests {
    use super::*;
    use crate::common::native_fixture::*;
    use keyboard_types::{Code, Key, NamedKey};

    #[component]
    fn NativeMenubarScenario() -> Element {
        let mut active_val = use_signal(String::new);

        rsx! {
            div {
                style: "padding: 24px;",
                MenubarRoot {
                    id: "mb-root",
                    on_value_change: move |v| active_val.set(v),
                    style: "display: flex; gap: 8px;",
                    MenubarMenu {
                        value: Some("file".to_string()),
                        MenubarTrigger {
                            id: "mb-trig-file",
                            style: "box-sizing: border-box; width: 60px; height: 28px;",
                            "File"
                        }
                        MenubarPortal {
                            MenubarContent {
                                id: "mb-content-file",
                                style: "width: 160px; padding: 4px; background: white;",
                                MenubarItem { id: "mb-file-new", "New Tab" }
                                MenubarSub {
                                    MenubarSubTrigger {
                                        id: "mb-file-share",
                                        "Share"
                                    }
                                    MenubarPortal {
                                        MenubarSubContent {
                                            id: "mb-file-share-sub",
                                            style: "width: 130px; padding: 4px; background: white;",
                                            MenubarItem { id: "mb-share-email", "Email" }
                                        }
                                    }
                                }
                                MenubarItem { id: "mb-file-print", "Print" }
                            }
                        }
                    }
                    MenubarMenu {
                        value: Some("edit".to_string()),
                        MenubarTrigger {
                            id: "mb-trig-edit",
                            disabled: true,
                            style: "width: 60px; height: 28px;",
                            "Edit"
                        }
                        MenubarPortal {
                            MenubarContent {
                                id: "mb-content-edit",
                                MenubarItem { "Undo" }
                            }
                        }
                    }
                    MenubarMenu {
                        value: Some("view".to_string()),
                        MenubarTrigger {
                            id: "mb-trig-view",
                            style: "box-sizing: border-box; width: 60px; height: 28px;",
                            "View"
                        }
                        MenubarPortal {
                            MenubarContent {
                                id: "mb-content-view",
                                style: "width: 160px; padding: 4px; background: white;",
                                MenubarItem { id: "mb-view-zoom", "Zoom In" }
                                MenubarItem { id: "mb-view-reset", "Reset Zoom" }
                            }
                        }
                    }
                }
                button {
                    id: "mb-outside-btn",
                    r#type: "button",
                    style: "margin-top: 120px;",
                    "Outside"
                }
                div {
                    id: "mb-probe",
                    "data-active": "{active_val}",
                }
            }
        }
    }

    #[test]
    fn native_menubar_apg_attrs_roving_arrows_and_hover_swap() {
        let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let mut harness = mount_native_scenario(NativeMenubarScenario);

        // WAI-ARIA APG menubar root & roving trigger tabindex
        assert_eq!(harness.attr("#mb-root", "role").as_deref(), Some("menubar"));
        assert_eq!(
            harness.attr("#mb-root", "aria-orientation").as_deref(),
            Some("horizontal")
        );
        assert_eq!(
            harness.attr("#mb-trig-file", "role").as_deref(),
            Some("menuitem")
        );
        assert_eq!(
            harness.attr("#mb-trig-file", "tabindex").as_deref(),
            Some("0")
        );
        assert_eq!(
            harness.attr("#mb-trig-view", "tabindex").as_deref(),
            Some("-1")
        );
        assert_eq!(harness.attr("#mb-trig-file", "aria-controls"), None);

        // Hovering View while closed does NOT open View (`MB-3`)
        let (vx, vy) = harness.center_of("#mb-trig-view");
        harness.move_mouse_to(vx, vy);
        advance_frame_and_pump(&mut harness, 0.02);
        assert!(harness.query("#mb-content-view").is_none());

        // Closed horizontal ArrowRight skips disabled Edit trigger and moves focus to View WITHOUT opening (`MB-2`)
        focus_node(&mut harness, "#mb-trig-file");
        send_key_and_pump(
            &mut harness,
            Key::Named(NamedKey::ArrowRight),
            Code::ArrowRight,
        );
        assert_native_focus_id(&harness, "mb-trig-view");
        assert!(harness.query("#mb-content-view").is_none());

        // ArrowRight wraps back to File trigger (`loop_focus: true`, `3B D-5`)
        send_key_and_pump(
            &mut harness,
            Key::Named(NamedKey::ArrowRight),
            Code::ArrowRight,
        );
        assert_native_focus_id(&harness, "mb-trig-file");

        // ArrowDown opens File and focuses first item (`MB-2`)
        send_key_and_pump(
            &mut harness,
            Key::Named(NamedKey::ArrowDown),
            Code::ArrowDown,
        );
        advance_frame_and_pump(&mut harness, 0.02);
        assert!(harness.query("#mb-content-file").is_some());
        assert_relative_below(&harness, "#mb-trig-file", "#mb-content-file", 2.0);
        assert_native_focus_id(&harness, "mb-file-new");
        assert_eq!(
            harness.attr("#mb-trig-file", "aria-controls").as_deref(),
            Some("mb-content-file")
        );

        // Hovering View while File is open switches immediately (`MB-3`, `MB-5`)
        let (fx, fy) = harness.center_of("#mb-trig-file");
        harness.move_mouse_to(fx, fy);
        drain_polls_and_resolve(&mut harness);
        advance_frame_and_pump(&mut harness, 0.01);
        harness.move_mouse_to(vx, vy);
        drain_polls_and_resolve(&mut harness);
        advance_frame_and_pump(&mut harness, 0.02);
        drain_polls_and_resolve(&mut harness);
        assert!(harness.query("#mb-content-file").is_none());
        assert!(harness.query("#mb-content-view").is_some());
        assert_eq!(
            harness.attr("#mb-probe", "data-active").as_deref(),
            Some("view")
        );

        // Clicking outside dismisses open menu (`MB-4`)
        click_and_pump(&mut harness, "#mb-outside-btn");
        advance_frame_and_pump(&mut harness, 0.02);
        assert!(harness.query("#mb-content-view").is_none());
        assert_eq!(
            harness.attr("#mb-probe", "data-active").as_deref(),
            Some("")
        );
    }

    #[test]
    fn native_menubar_cross_menu_arrows_and_submenu_precedence() {
        let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let mut harness = mount_native_scenario(NativeMenubarScenario);

        // Open File via ArrowDown -> mb-file-new
        focus_node(&mut harness, "#mb-trig-file");
        send_key_and_pump(
            &mut harness,
            Key::Named(NamedKey::ArrowDown),
            Code::ArrowDown,
        );
        advance_frame_and_pump(&mut harness, 0.02);
        assert_native_focus_id(&harness, "mb-file-new");

        // Navigate down to SubTrigger (mb-file-share), ArrowRight opens submenu (`MB-6`)
        send_key_and_pump(
            &mut harness,
            Key::Named(NamedKey::ArrowDown),
            Code::ArrowDown,
        );
        assert_native_focus_id(&harness, "mb-file-share");
        send_key_and_pump(
            &mut harness,
            Key::Named(NamedKey::ArrowRight),
            Code::ArrowRight,
        );
        advance_frame_and_pump(&mut harness, 0.02);
        assert!(harness.query("#mb-file-share-sub").is_some());
        assert!(harness.query("#mb-content-file").is_some());
        assert_native_focus_id(&harness, "mb-share-email");

        // Inside SubContent, ArrowLeft closes ONLY submenu back to SubTrigger (does NOT switch menubar menu) (`MB-6`)
        send_key_and_pump(
            &mut harness,
            Key::Named(NamedKey::ArrowLeft),
            Code::ArrowLeft,
        );
        advance_frame_and_pump(&mut harness, 0.02);
        assert!(harness.query("#mb-file-share-sub").is_none());
        assert!(harness.query("#mb-content-file").is_some());
        assert_native_focus_id(&harness, "mb-file-share");

        // Re-open submenu and test ArrowRight on leaf item inside SubContent -> switches to next Menubar menu ("view") (`MB-6`)
        send_key_and_pump(
            &mut harness,
            Key::Named(NamedKey::ArrowRight),
            Code::ArrowRight,
        );
        advance_frame_and_pump(&mut harness, 0.02);
        assert_native_focus_id(&harness, "mb-share-email");
        send_key_and_pump(
            &mut harness,
            Key::Named(NamedKey::ArrowRight),
            Code::ArrowRight,
        );
        advance_frame_and_pump(&mut harness, 0.02);
        assert!(harness.query("#mb-content-file").is_none());
        assert!(harness.query("#mb-content-view").is_some());
        assert_native_focus_id(&harness, "mb-view-zoom");

        // Inside top-level View content, ArrowLeft switches back to File (`MB-6`)
        send_key_and_pump(
            &mut harness,
            Key::Named(NamedKey::ArrowLeft),
            Code::ArrowLeft,
        );
        advance_frame_and_pump(&mut harness, 0.02);
        assert!(harness.query("#mb-content-view").is_none());
        assert!(harness.query("#mb-content-file").is_some());
        assert_native_focus_id(&harness, "mb-file-new");
    }

    #[component]
    fn NativeMenubarRtlScrollableScenario() -> Element {
        rsx! {
            div {
                id: "mb-rtl-scroll-parent",
                style: "margin-left: 260px; width: 520px; height: 220px; overflow-y: auto; padding: 24px 24px 24px 120px; box-sizing: border-box;",
                MenubarRoot {
                    id: "mb-rtl-root",
                    dir: Some(Direction::Rtl),
                    style: "display: inline-flex; margin-left: 80px; gap: 8px;",
                    MenubarMenu {
                        value: Some("file".to_string()),
                        MenubarTrigger {
                            id: "mb-rtl-trig-file",
                            style: "box-sizing: border-box; width: 70px; height: 28px;",
                            "File"
                        }
                        MenubarPortal {
                            MenubarContent {
                                id: "mb-rtl-content-file",
                                style: "width: 150px; padding: 4px; background: white;",
                                MenubarItem { id: "mb-rtl-item-1", "New Tab" }
                                MenubarSub {
                                    MenubarSubTrigger {
                                        id: "mb-rtl-sub-trig",
                                        "Share"
                                    }
                                    MenubarPortal {
                                        MenubarSubContent {
                                            id: "mb-rtl-sub-content",
                                            style: "width: 120px; padding: 4px; background: white;",
                                            MenubarItem { id: "mb-rtl-sub-item", "Email" }
                                        }
                                    }
                                }
                                MenubarItem { id: "mb-rtl-item-2", "Print" }
                            }
                        }
                    }
                }
                div { style: "height: 240px;" }
            }
        }
    }

    #[test]
    fn native_menubar_rtl_submenu_opens_left_inside_scrollable_container() {
        let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let mut harness = mount_native_scenario(NativeMenubarRtlScrollableScenario);

        // Open File via ArrowDown -> mb-rtl-item-1, then ArrowDown -> mb-rtl-sub-trig
        focus_node(&mut harness, "#mb-rtl-trig-file");
        send_key_and_pump(
            &mut harness,
            Key::Named(NamedKey::ArrowDown),
            Code::ArrowDown,
        );
        advance_frame_and_pump(&mut harness, 0.02);
        assert!(harness.query("#mb-rtl-content-file").is_some());
        assert_native_focus_id(&harness, "mb-rtl-item-1");

        send_key_and_pump(
            &mut harness,
            Key::Named(NamedKey::ArrowDown),
            Code::ArrowDown,
        );
        assert_native_focus_id(&harness, "mb-rtl-sub-trig");

        // In RTL, ArrowLeft opens the submenu to the LEFT of SubTrigger
        send_key_and_pump(
            &mut harness,
            Key::Named(NamedKey::ArrowLeft),
            Code::ArrowLeft,
        );
        advance_frame_and_pump(&mut harness, 0.02);
        advance_frame_and_pump(&mut harness, 0.02);

        assert!(harness.query("#mb-rtl-sub-content").is_some());
        assert!(harness.query("[data-portal-host='default']").is_some());
        let trigger_rect = harness.layout_rect("#mb-rtl-sub-trig");
        let content_rect = harness.layout_rect("#mb-rtl-content-file");
        let sub_rect = harness.layout_rect("#mb-rtl-sub-content");
        let vp = harness.base().viewport().window_size;
        assert_eq!(
            harness.attr("#mb-rtl-sub-content", "data-side").as_deref(),
            Some("left"),
            "sub_rect={sub_rect:?}, trigger_rect={trigger_rect:?}, content_rect={content_rect:?}, vp={vp:?}"
        );
        assert!(
            sub_rect.x < trigger_rect.x && sub_rect.x + sub_rect.width <= trigger_rect.x + 2.0,
            "RTL SubContent must open to the left of SubTrigger: sub={sub_rect:?}, trigger={trigger_rect:?}"
        );
    }

    #[component]
    fn NativeMenubarRightEdgeFlippedSubmenuScenario() -> Element {
        rsx! {
            div {
                style: "width: 100%; height: 100%; padding: 24px 120px 24px 0; box-sizing: border-box; display: flex; justify-content: flex-end; align-items: flex-start;",
                MenubarRoot {
                    id: "mb-flip-root",
                    dir: Some(Direction::Ltr),
                    style: "display: inline-flex; gap: 8px;",
                    MenubarMenu {
                        value: Some("file".to_string()),
                        MenubarTrigger {
                            id: "mb-flip-trig-file",
                            style: "box-sizing: border-box; width: 64px; height: 28px;",
                            "File"
                        }
                        MenubarPortal {
                            MenubarContent {
                                id: "mb-flip-content-file",
                                style: "box-sizing: border-box; width: 160px; padding: 8px; background: white;",
                                MenubarItem {
                                    id: "mb-flip-file-new",
                                    style: "box-sizing: border-box; height: 28px;",
                                    "New Tab"
                                }
                                MenubarSub {
                                    open_delay_ms: Some(0),
                                    MenubarSubTrigger {
                                        id: "mb-flip-file-share",
                                        style: "box-sizing: border-box; height: 28px;",
                                        "Share"
                                    }
                                    MenubarPortal {
                                        MenubarSubContent {
                                            id: "mb-flip-file-share-sub",
                                            side_offset: Some(6.0),
                                            style: "box-sizing: border-box; width: 140px; padding: 6px; background: white;",
                                            MenubarItem {
                                                id: "mb-flip-share-email",
                                                style: "box-sizing: border-box; height: 28px;",
                                                "Email"
                                            }
                                            MenubarItem {
                                                id: "mb-flip-share-link",
                                                style: "box-sizing: border-box; height: 28px;",
                                                "Copy Link"
                                            }
                                        }
                                    }
                                }
                                MenubarItem {
                                    id: "mb-flip-file-print",
                                    style: "box-sizing: border-box; height: 28px;",
                                    "Print"
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn native_menubar_flipped_left_submenu_corridor_and_dismiss_cleanup() {
        let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let mut harness = mount_native_scenario(NativeMenubarRightEdgeFlippedSubmenuScenario);

        // Open File menu and settle floating geometry
        click_and_pump(&mut harness, "#mb-flip-trig-file");
        advance_frame_and_pump(&mut harness, 0.02);
        advance_frame_and_pump(&mut harness, 0.02);
        assert!(harness.query("#mb-flip-content-file").is_some());

        // Hover Share trigger so LTR submenu opens near right viewport edge and flips to data-side="left"
        let (share_cx, share_cy) = harness.center_of("#mb-flip-file-share");
        harness.move_mouse_to(share_cx, share_cy);
        drain_polls_and_resolve(&mut harness);
        advance_frame_and_pump(&mut harness, 0.02);
        advance_frame_and_pump(&mut harness, 0.02);

        assert!(harness.query("#mb-flip-file-share-sub").is_some());
        let trigger_rect = harness.layout_rect("#mb-flip-file-share");
        let sub_rect = harness.layout_rect("#mb-flip-file-share-sub");
        let vp = harness.base().viewport().window_size;
        assert_eq!(
            harness
                .attr("#mb-flip-file-share-sub", "data-side")
                .as_deref(),
            Some("left"),
            "LTR right-edge submenu must flip to data-side=\"left\": sub={sub_rect:?}, trigger={trigger_rect:?}, vp={vp:?}"
        );
        assert!(
            sub_rect.x + sub_rect.width <= trigger_rect.x + 2.0,
            "Flipped-left SubContent must sit left of Share trigger: sub={sub_rect:?}, trigger={trigger_rect:?}"
        );
        assert_eq!(
            harness.attr("#mb-flip-file-share", "data-state").as_deref(),
            Some("open")
        );
        assert_eq!(
            harness
                .attr("#mb-flip-file-share", "data-highlighted")
                .as_deref(),
            Some("")
        );

        let gap_x = (sub_rect.x + sub_rect.width + trigger_rect.x) * 0.5;
        let sub_cx = sub_rect.x + sub_rect.width * 0.5;
        let sub_y = share_cy.clamp(sub_rect.y + 4.0, sub_rect.y + sub_rect.height - 4.0);

        // (a) Move leftward from Share toward and into flipped-left SubContent, then stay motionless >150ms
        harness.move_mouse_to(gap_x, share_cy);
        drain_polls_and_resolve(&mut harness);
        assert_eq!(
            harness
                .attr("#mb-flip-file-share-sub", "data-state")
                .as_deref(),
            Some("open"),
            "Moving leftward across gap toward flipped-left SubContent must keep submenu open"
        );
        assert_eq!(
            harness.attr("#mb-flip-file-share", "data-state").as_deref(),
            Some("open")
        );

        harness.move_mouse_to(sub_cx, sub_y);
        drain_polls_and_resolve(&mut harness);
        std::thread::sleep(std::time::Duration::from_millis(170));
        drain_polls_and_resolve(&mut harness);
        advance_frame_and_pump(&mut harness, 0.02);
        drain_polls_and_resolve(&mut harness);
        assert!(
            harness.query("#mb-flip-file-share-sub").is_some(),
            "Submenu must remain mounted after waiting >150ms motionless inside flipped-left SubContent"
        );
        assert_eq!(
            harness
                .attr("#mb-flip-file-share-sub", "data-state")
                .as_deref(),
            Some("open")
        );
        assert_eq!(
            harness.attr("#mb-flip-file-share", "data-state").as_deref(),
            Some("open")
        );

        // (b) Move rightward from flipped-left SubContent back onto Share (Side::Left return corridor)
        harness.move_mouse_to(gap_x, share_cy);
        drain_polls_and_resolve(&mut harness);
        assert_eq!(
            harness
                .attr("#mb-flip-file-share-sub", "data-state")
                .as_deref(),
            Some("open"),
            "Return corridor moving rightward from flipped-left SubContent toward Share must keep submenu open"
        );

        harness.move_mouse_to(share_cx, share_cy);
        drain_polls_and_resolve(&mut harness);
        std::thread::sleep(std::time::Duration::from_millis(160));
        drain_polls_and_resolve(&mut harness);
        advance_frame_and_pump(&mut harness, 0.02);
        drain_polls_and_resolve(&mut harness);
        assert_eq!(
            harness
                .attr("#mb-flip-file-share-sub", "data-state")
                .as_deref(),
            Some("open"),
            "Returning onto Share from flipped-left SubContent must keep submenu open cleanly"
        );
        assert_eq!(
            harness.attr("#mb-flip-file-share", "data-state").as_deref(),
            Some("open")
        );
        assert_eq!(
            harness
                .attr("#mb-flip-file-share", "data-highlighted")
                .as_deref(),
            Some("")
        );

        // (c) Move strictly rightward away from Share into padding/empty area -> closes submenu & clears stale highlight
        let away_x = trigger_rect.x + trigger_rect.width + 4.0;
        harness.move_mouse_to(away_x, share_cy);
        drain_polls_and_resolve(&mut harness);
        advance_frame_and_pump(&mut harness, 0.02);
        drain_polls_and_resolve(&mut harness);
        assert!(
            harness.query("#mb-flip-file-share-sub").is_none(),
            "Moving strictly rightward away from flipped-left submenu must close SubContent"
        );
        assert!(
            harness.query("#mb-flip-content-file").is_some(),
            "Parent File menu content should remain open when only submenu dismisses"
        );
        assert_eq!(
            harness.attr("#mb-flip-file-share", "data-state").as_deref(),
            Some("closed")
        );
        assert_eq!(
            harness.attr("#mb-flip-file-share", "data-highlighted"),
            None,
            "Closing submenu via corridor disengage into empty area/padding must clear stale data-highlighted on Share"
        );
    }

    #[component]
    fn NativeMenubarReactiveCallbackAndCustomIdScenario() -> Element {
        let mut use_cb2 = use_signal(|| false);
        let mut cb1_log = use_signal(Vec::<String>::new);
        let mut cb2_log = use_signal(Vec::<String>::new);
        let mut mount_sub = use_signal(|| true);

        let on_change = if use_cb2() {
            EventHandler::new(move |val: String| cb2_log.write().push(val))
        } else {
            EventHandler::new(move |val: String| cb1_log.write().push(val))
        };

        #[component]
        fn SubcontentsProbe() -> Element {
            use monoxus::menu::MenuRootContext;
            let root = use_context::<MenuRootContext>();
            let joined = root.root_surface.child_subcontents.read().join(",");
            rsx! {
                span { id: "w1-mb-subcontents", "{joined}" }
            }
        }

        rsx! {
            div { style: "padding: 24px;",
                button {
                    id: "w1-mb-swap-cb",
                    r#type: "button",
                    style: "width: 90px; height: 24px;",
                    onclick: move |_| use_cb2.set(true),
                    "Swap CB"
                }
                span { id: "w1-mb-cb1", "{cb1_log.read().join(\",\")}" }
                span { id: "w1-mb-cb2", "{cb2_log.read().join(\",\")}" }

                MenubarRoot {
                    id: Some("w1-custom-menubar-root".to_string()),
                    on_value_change: on_change,
                    style: "display: flex; gap: 8px;",
                    MenubarMenu {
                        value: Some("file".to_string()),
                        SubcontentsProbe {}
                        MenubarTrigger {
                            id: "w1-mb-trig-file",
                            style: "width: 60px; height: 28px;",
                            "File"
                        }
                        MenubarContentStatic {
                            id: "w1-mb-content-file",
                            button {
                                id: "w1-mb-unmount-sub",
                                r#type: "button",
                                style: "width: 110px; height: 24px;",
                                onclick: move |_| mount_sub.set(false),
                                "Unmount Sub"
                            }
                            MenubarItem { id: "w1-mb-file-new", "New" }
                            if mount_sub() {
                                MenubarSub {
                                    default_open: true,
                                    MenubarSubTrigger {
                                        id: "w1-mb-sub-trig",
                                        "More"
                                    }
                                    MenubarSubContentStatic {
                                        id: "w1-custom-mb-sub-drop",
                                        MenubarItem { id: "w1-mb-sub-item", "Sub Item" }
                                    }
                                }
                            }
                        }
                    }
                    MenubarMenu {
                        value: Some("edit".to_string()),
                        MenubarTrigger {
                            id: "w1-mb-trig-edit",
                            style: "width: 60px; height: 28px;",
                            "Edit"
                        }
                        MenubarContentStatic {
                            id: "w1-mb-content-edit",
                            MenubarItem { id: "w1-mb-edit-undo", "Undo" }
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn fm_w1_ctx_menubar_post_mount_on_value_change_and_custom_id_dom_order() {
        let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let mut harness = mount_native_scenario(NativeMenubarReactiveCallbackAndCustomIdScenario);
        advance_frame_and_pump(&mut harness, 0.02);

        // H-6: Swap on_value_change post-mount before interacting
        click_and_pump(&mut harness, "#w1-mb-swap-cb");

        // Open File menu -> cb2 fires (not stale cb1)
        click_and_pump(&mut harness, "#w1-mb-trig-file");
        advance_frame_and_pump(&mut harness, 0.02);
        assert_eq!(harness.text_content("#w1-mb-cb1"), "");
        assert_eq!(harness.text_content("#w1-mb-cb2"), "file");

        // H-6: ArrowRight with custom MenubarRoot id queries live DOM order and switches to Edit
        send_key_and_pump(
            &mut harness,
            Key::Named(NamedKey::ArrowRight),
            Code::ArrowRight,
        );
        advance_frame_and_pump(&mut harness, 0.02);
        assert!(harness.query("#w1-mb-content-edit").is_some());
        assert_eq!(harness.text_content("#w1-mb-cb1"), "");
        assert_eq!(harness.text_content("#w1-mb-cb2"), "file,edit");
    }

    #[test]
    fn fm_w1_guard_menubar_ime_trigger_and_submenu_custom_id_drop_cleanup() {
        use blitz_traits::events::{BlitzKeyEvent, KeyState, UiEvent};
        use keyboard_types::{Location, Modifiers};

        let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let mut harness = mount_native_scenario(NativeMenubarReactiveCallbackAndCustomIdScenario);
        advance_frame_and_pump(&mut harness, 0.02);

        // M-1: IME composing Enter & ArrowDown on MenubarTrigger must NOT open menu
        focus_node(&mut harness, "#w1-mb-trig-file");
        for (key, code) in [
            (Key::Named(NamedKey::Enter), Code::Enter),
            (Key::Named(NamedKey::ArrowDown), Code::ArrowDown),
        ] {
            let down = BlitzKeyEvent {
                key: key.clone(),
                code,
                modifiers: Modifiers::default(),
                location: Location::Standard,
                is_auto_repeating: false,
                is_composing: true,
                state: KeyState::Pressed,
                text: None,
            };
            let up = BlitzKeyEvent {
                key,
                code,
                modifiers: Modifiers::default(),
                location: Location::Standard,
                is_auto_repeating: false,
                is_composing: true,
                state: KeyState::Released,
                text: None,
            };
            harness.dispatch(UiEvent::untimed(blitz_traits::events::UiEventData::KeyDown(down)));
            harness.dispatch(UiEvent::untimed(blitz_traits::events::UiEventData::KeyUp(up)));
            drain_polls_and_resolve(&mut harness);
            advance_frame_and_pump(&mut harness, 0.02);
            assert!(
                harness.query("#w1-mb-content-file").is_none(),
                "M-1: IME composing key on MenubarTrigger must NOT open menu"
            );
        }

        // M-6: Open File menu -> custom MenubarSubContentStatic id registers in parent child_subcontents
        click_and_pump(&mut harness, "#w1-mb-trig-file");
        advance_frame_and_pump(&mut harness, 0.02);
        assert!(
            harness
                .text_content("#w1-mb-subcontents")
                .contains("w1-custom-mb-sub-drop"),
            "Expected custom submenu content id in parent child_subcontents"
        );

        // Unmount MenubarSub while open -> use_drop must unregister live custom content_id
        click_and_pump(&mut harness, "#w1-mb-unmount-sub");
        advance_frame_and_pump(&mut harness, 0.02);
        assert!(
            !harness
                .text_content("#w1-mb-subcontents")
                .contains("w1-custom-mb-sub-drop"),
            "M-6: Dropping MenubarSub must unregister live custom surface.content_id, left: {}",
            harness.text_content("#w1-mb-subcontents")
        );
    }

    #[component]
    fn NativeMenubarReactiveIndicatorScenario() -> Element {
        let mut disabled_flag = use_signal(|| false);
        let mut swap_cb = use_signal(|| false);
        let mut cb_log1 = use_signal(Vec::<String>::new);
        let mut cb_log2 = use_signal(Vec::<String>::new);
        let mut radio_log1 = use_signal(Vec::<String>::new);
        let mut radio_log2 = use_signal(Vec::<String>::new);

        let cb_on_change = if swap_cb() {
            EventHandler::new(move |vals: Vec<String>| cb_log2.write().push(vals.join("+")))
        } else {
            EventHandler::new(move |vals: Vec<String>| cb_log1.write().push(vals.join("+")))
        };
        let radio_on_change = if swap_cb() {
            EventHandler::new(move |val: String| radio_log2.write().push(val))
        } else {
            EventHandler::new(move |val: String| radio_log1.write().push(val))
        };

        rsx! {
            div { style: "padding: 20px;",
                span { id: "mb-d6-cbg-log1", "{cb_log1.read().join(\",\")}" }
                span { id: "mb-d6-cbg-log2", "{cb_log2.read().join(\",\")}" }
                span { id: "mb-d6-rg-log1", "{radio_log1.read().join(\",\")}" }
                span { id: "mb-d6-rg-log2", "{radio_log2.read().join(\",\")}" }

                MenubarRoot {
                    default_value: Some("view".to_string()),
                    MenubarMenu {
                        value: Some("view".to_string()),
                        MenubarTrigger { id: "mb-d6-trig", "View" }
                        MenubarContentStatic {
                            id: "mb-d6-content",
                            button {
                                id: "mb-d6-toggle-disabled",
                                r#type: "button",
                                onclick: move |_| disabled_flag.toggle(),
                                "Toggle Disabled"
                            }
                            button {
                                id: "mb-d6-swap-cb",
                                r#type: "button",
                                onclick: move |_| swap_cb.set(true),
                                "Swap Callbacks"
                            }
                            MenubarCheckboxItem {
                                id: "mb-d6-tri",
                                default_checked: CheckedState::Indeterminate,
                                disabled: disabled_flag(),
                                close_on_select: false,
                                MenubarItemIndicator { id: "mb-d6-tri-ind", "*" }
                                "Minimap"
                            }
                            MenubarCheckboxGroup {
                                default_value: Some(vec!["wrap".to_string()]),
                                disabled: disabled_flag(),
                                on_value_change: Some(cb_on_change),
                                MenubarCheckboxItem {
                                    id: "mb-d6-wrap",
                                    value: Some("wrap".to_string()),
                                    close_on_select: false,
                                    MenubarItemIndicator { id: "mb-d6-wrap-ind", "✓" }
                                    "Word Wrap"
                                }
                                MenubarCheckboxItem {
                                    id: "mb-d6-status",
                                    value: Some("status".to_string()),
                                    close_on_select: false,
                                    MenubarItemIndicator {
                                        id: "mb-d6-status-ind",
                                        force_mount: true,
                                        "✓"
                                    }
                                    "Status Bar"
                                }
                            }
                            MenubarRadioGroup {
                                default_value: Some("tabs".to_string()),
                                on_value_change: Some(radio_on_change),
                                MenubarRadioItem {
                                    id: "mb-d6-r-tabs",
                                    value: "tabs".to_string(),
                                    disabled: disabled_flag(),
                                    close_on_select: false,
                                    MenubarItemIndicator { id: "mb-d6-r-tabs-ind", "●" }
                                    "Tabs"
                                }
                                MenubarRadioItem {
                                    id: "mb-d6-r-spaces",
                                    value: "spaces".to_string(),
                                    close_on_select: false,
                                    MenubarItemIndicator {
                                        id: "mb-d6-r-spaces-ind",
                                        force_mount: true,
                                        "●"
                                    }
                                    "Spaces"
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn fm_w3_d6_menubar_reactive_item_indicator_and_group_callbacks() {
        let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let mut harness = mount_native_scenario(NativeMenubarReactiveIndicatorScenario);
        advance_frame_and_pump(&mut harness, 0.02);

        // Standalone tri-state CheckboxItem
        assert_eq!(
            harness.attr("#mb-d6-tri-ind", "data-state").as_deref(),
            Some("indeterminate")
        );
        click_and_pump(&mut harness, "#mb-d6-tri");
        assert_eq!(
            harness.attr("#mb-d6-tri-ind", "data-state").as_deref(),
            Some("checked")
        );
        click_and_pump(&mut harness, "#mb-d6-tri");
        assert!(harness.query("#mb-d6-tri-ind").is_none());
        click_and_pump(&mut harness, "#mb-d6-tri");
        assert_eq!(
            harness.attr("#mb-d6-tri-ind", "data-state").as_deref(),
            Some("checked")
        );

        // Swap callbacks post-mount then exercise CheckboxGroup & RadioGroup
        click_and_pump(&mut harness, "#mb-d6-swap-cb");
        click_and_pump(&mut harness, "#mb-d6-wrap");
        assert!(harness.query("#mb-d6-wrap-ind").is_none());
        click_and_pump(&mut harness, "#mb-d6-status");
        assert_eq!(
            harness.attr("#mb-d6-status-ind", "data-state").as_deref(),
            Some("checked")
        );
        assert_eq!(harness.text_content("#mb-d6-cbg-log1"), "");
        assert_eq!(harness.text_content("#mb-d6-cbg-log2"), ",status");

        click_and_pump(&mut harness, "#mb-d6-r-spaces");
        assert!(harness.query("#mb-d6-r-tabs-ind").is_none());
        assert_eq!(
            harness.attr("#mb-d6-r-spaces-ind", "data-state").as_deref(),
            Some("checked")
        );
        assert_eq!(harness.text_content("#mb-d6-rg-log1"), "");
        assert_eq!(harness.text_content("#mb-d6-rg-log2"), "spaces");

        // Dynamic disabled propagation
        click_and_pump(&mut harness, "#mb-d6-r-tabs");
        assert!(harness.query("#mb-d6-r-tabs-ind").is_some());
        click_and_pump(&mut harness, "#mb-d6-toggle-disabled");
        assert_eq!(
            harness.attr("#mb-d6-tri-ind", "data-disabled").as_deref(),
            Some("")
        );
        assert_eq!(
            harness
                .attr("#mb-d6-status-ind", "data-disabled")
                .as_deref(),
            Some("")
        );
        assert_eq!(
            harness
                .attr("#mb-d6-r-tabs-ind", "data-disabled")
                .as_deref(),
            Some("")
        );
    }

    #[test]
    fn p4_dec_03_menubar_window_blur_policy() {
        let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());

        #[component]
        fn MenubarBlurScenario(dismiss_on_window_blur: bool) -> Element {
            rsx! {
                div { style: "padding: 40px;",
                    MenubarRoot {
                        default_value: "file",
                        dismiss_on_window_blur,
                        MenubarMenu {
                            value: "file",
                            MenubarTrigger {
                                id: "p4-mb-trigger",
                                style: "width: 80px; height: 28px;",
                                "File"
                            }
                            MenubarPortal {
                                MenubarContent {
                                    id: "p4-mb-content",
                                    style: "width: 160px; background: white;",
                                    MenubarItem { id: "p4-mb-item-1", "New Tab" }
                                }
                            }
                        }
                    }
                }
            }
        }

        // Default `dismiss_on_window_blur = false` stays open on window blur.
        let mut harness = mount_native_scenario_with_props(
            MenubarBlurScenario,
            MenubarBlurScenarioProps {
                dismiss_on_window_blur: false,
            },
        );
        advance_frame_and_pump(&mut harness, 0.02);
        assert_eq!(
            harness.attr("#p4-mb-trigger", "data-state").as_deref(),
            Some("open")
        );
        oxidase::dom::document().dispatch_window_blur();
        drain_polls_and_resolve(&mut harness);
        assert_eq!(
            harness.attr("#p4-mb-trigger", "data-state").as_deref(),
            Some("open"),
            "Default MenubarRoot (dismiss_on_window_blur = false) must stay open on window blur"
        );

        // Opt-in `dismiss_on_window_blur = true` closes on window blur.
        let mut harness_opt_in = mount_native_scenario_with_props(
            MenubarBlurScenario,
            MenubarBlurScenarioProps {
                dismiss_on_window_blur: true,
            },
        );
        advance_frame_and_pump(&mut harness_opt_in, 0.02);
        assert_eq!(
            harness_opt_in
                .attr("#p4-mb-trigger", "data-state")
                .as_deref(),
            Some("open")
        );
        oxidase::dom::document().dispatch_window_blur();
        drain_polls_and_resolve(&mut harness_opt_in);
        advance_frame_and_pump(&mut harness_opt_in, 0.02);
        assert_eq!(
            harness_opt_in
                .attr("#p4-mb-trigger", "data-state")
                .as_deref(),
            Some("closed"),
            "MenubarRoot with dismiss_on_window_blur = true must close on window blur"
        );
    }
}
