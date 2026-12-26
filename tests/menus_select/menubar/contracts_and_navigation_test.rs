use std::{cell::RefCell, rc::Rc};

use dioxus::prelude::*;
use monoxus::foundation::shared::Direction;
use monoxus_dom_menus::menu::*;
use monoxus_dom_menus::menubar::{Menubar, MenubarRoot};

use super::fixtures::{MenubarProbe, MenubarProbeSnapshot};

#[component]
fn MenubarVdomSample(
    default_value: Option<String>,
    out: Rc<RefCell<MenubarProbeSnapshot>>,
) -> Element {
    rsx! {
        MenubarRoot {
            id: "mb-vdom-root",
            MenuRoot {
                default_open: default_value.as_deref() == Some("file"),
                MenuTrigger { id: "mb-vdom-file", "File" }
                MenuPortal {
                    MenuPositioner { MenuPopup {
                        id: "mb-vdom-file-content",
                        MenuItem { id: "mb-vdom-new", "New Tab" }
                    } }
                }
            }
            MenuRoot {
                default_open: default_value.as_deref() == Some("edit"),
                MenuTrigger { id: "mb-vdom-edit", "Edit" }
                MenuPortal {
                    MenuPositioner { MenuPopup {
                        id: "mb-vdom-edit-content",
                        MenuItem { id: "mb-vdom-undo", "Undo" }
                    } }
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
    assert!(snap.active_value.is_some());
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
                    MenuRoot {
                        default_open: true,
                        MenuTrigger {
                            id: "mb-ac-trig",
                            child: move |trig_props: Vec<Attribute>| rsx! {
                                button {
                                    r#type: "button",
                                    ..trig_props,
                                    "View"
                                }
                            },
                        }
                        MenuPopup {
                            id: "mb-ac-static-content",
                            MenuItem { "Zoom In" }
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
    use super::super::fixtures::NativeMenubarScenario;
    use super::*;
    use crate::common::native_fixture::*;
    use keyboard_types::{Code, Key, NamedKey};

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
        let active_after_hover = harness.attr("#mb-probe", "data-active").unwrap_or_default();
        assert!(
            !active_after_hover.is_empty(),
            "expected active menubar value after hovering View"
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
                    MenuRoot {
                        MenuTrigger {
                            id: "mb-rtl-trig-file",
                            style: "box-sizing: border-box; width: 70px; height: 28px;",
                            "File"
                        }
                        MenuPortal {
                            MenuPositioner { MenuPopup {
                                id: "mb-rtl-content-file",
                                style: "width: 150px; padding: 4px; background: white;",
                                MenuItem { id: "mb-rtl-item-1", "New Tab" }
                                MenuSubmenuRoot {
                                    MenuSubmenuTrigger {
                                        id: "mb-rtl-sub-trig",
                                        "Share"
                                    }
                                    MenuPortal {
                                        MenuPositioner { MenuPopup {
                                            id: "mb-rtl-sub-content",
                                            style: "width: 120px; padding: 4px; background: white;",
                                            MenuItem { id: "mb-rtl-sub-item", "Email" }
                                        } }
                                    }
                                }
                                MenuItem { id: "mb-rtl-item-2", "Print" }
                            } }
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
                    MenuRoot {
                        MenuTrigger {
                            id: "mb-flip-trig-file",
                            style: "box-sizing: border-box; width: 64px; height: 28px;",
                            "File"
                        }
                        MenuPortal {
                            MenuPositioner { MenuPopup {
                                id: "mb-flip-content-file",
                                style: "box-sizing: border-box; width: 160px; padding: 8px; background: white;",
                                MenuItem {
                                    id: "mb-flip-file-new",
                                    style: "box-sizing: border-box; height: 28px;",
                                    "New Tab"
                                }
                                MenuSubmenuRoot {
                                    open_delay_ms: Some(0),
                                    MenuSubmenuTrigger {
                                        id: "mb-flip-file-share",
                                        style: "box-sizing: border-box; height: 28px;",
                                        "Share"
                                    }
                                    MenuPortal {
                                        MenuPositioner {
                                            side_offset: 6.0,
    MenuPopup {
                                            id: "mb-flip-file-share-sub",
                                            style: "box-sizing: border-box; width: 140px; padding: 6px; background: white;",
                                            MenuItem {
                                                id: "mb-flip-share-email",
                                                style: "box-sizing: border-box; height: 28px;",
                                                "Email"
                                            }
                                            MenuItem {
                                                id: "mb-flip-share-link",
                                                style: "box-sizing: border-box; height: 28px;",
                                                "Copy Link"
                                            }
                                        }
}
                                    }
                                }
                                MenuItem {
                                    id: "mb-flip-file-print",
                                    style: "box-sizing: border-box; height: 28px;",
                                    "Print"
                                }
                            } }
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
    fn NativeMenubarEscapeFocusScenario() -> Element {
        rsx! {
            div {
                style: "padding: 24px;",
                MenubarRoot {
                    id: "mb-esc-root",
                    style: "display: flex; gap: 8px;",
                    MenuRoot {
                        MenuTrigger {
                            id: "mb-esc-trig-file",
                            style: "box-sizing: border-box; width: 60px; height: 28px;",
                            "File"
                        }
                        MenuPortal {
                            MenuPositioner { MenuPopup {
                                id: "mb-esc-content-file",
                                style: "width: 140px; padding: 4px; background: white;",
                                MenuItem { id: "mb-esc-file-new", "New" }
                            } }
                        }
                    }
                    MenuRoot {
                        MenuTrigger {
                            id: "mb-esc-trig-edit",
                            style: "box-sizing: border-box; width: 60px; height: 28px;",
                            "Edit"
                        }
                        MenuPortal {
                            MenuPositioner { MenuPopup {
                                id: "mb-esc-content-edit",
                                style: "width: 140px; padding: 4px; background: white;",
                                MenuItem { id: "mb-esc-edit-undo", "Undo" }
                            } }
                        }
                    }
                    MenuRoot {
                        MenuTrigger {
                            id: "mb-esc-trig-view",
                            style: "box-sizing: border-box; width: 60px; height: 28px;",
                            "View"
                        }
                        MenuPortal {
                            MenuPositioner { MenuPopup {
                                id: "mb-esc-content-view",
                                style: "width: 140px; padding: 4px; background: white;",
                                MenuItem { id: "mb-esc-view-zoom", "Zoom" }
                            } }
                        }
                    }
                }
                button {
                    id: "mb-esc-outside-btn",
                    r#type: "button",
                    style: "margin-top: 120px;",
                    "Outside"
                }
            }
        }
    }

    #[test]
    fn native_menubar_escape_restores_focus_to_each_clicked_trigger() {
        let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let mut harness = mount_native_scenario(NativeMenubarEscapeFocusScenario);

        // Click File -> Esc -> focus restores to File
        click_and_pump(&mut harness, "#mb-esc-trig-file");
        advance_frame_and_pump(&mut harness, 0.02);
        assert!(harness.query("#mb-esc-content-file").is_some());
        send_key_and_pump(&mut harness, Key::Named(NamedKey::Escape), Code::Escape);
        advance_frame_and_pump(&mut harness, 0.02);
        assert!(harness.query("#mb-esc-content-file").is_none());
        assert_native_focus_id(&harness, "mb-esc-trig-file");

        // Click Edit -> Esc -> focus restores to Edit (NOT File)
        click_and_pump(&mut harness, "#mb-esc-trig-edit");
        advance_frame_and_pump(&mut harness, 0.02);
        assert!(harness.query("#mb-esc-content-edit").is_some());
        send_key_and_pump(&mut harness, Key::Named(NamedKey::Escape), Code::Escape);
        advance_frame_and_pump(&mut harness, 0.02);
        assert!(harness.query("#mb-esc-content-edit").is_none());
        assert_native_focus_id(&harness, "mb-esc-trig-edit");

        // Click View -> Esc -> focus restores to View
        click_and_pump(&mut harness, "#mb-esc-trig-view");
        advance_frame_and_pump(&mut harness, 0.02);
        assert!(harness.query("#mb-esc-content-view").is_some());
        send_key_and_pump(&mut harness, Key::Named(NamedKey::Escape), Code::Escape);
        advance_frame_and_pump(&mut harness, 0.02);
        assert!(harness.query("#mb-esc-content-view").is_none());
        assert_native_focus_id(&harness, "mb-esc-trig-view");
    }

    #[test]
    fn native_menubar_hover_switch_escape_restores_focus_to_switched_trigger() {
        let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let mut harness = mount_native_scenario(NativeMenubarEscapeFocusScenario);

        // Click File to open
        click_and_pump(&mut harness, "#mb-esc-trig-file");
        advance_frame_and_pump(&mut harness, 0.02);
        assert!(harness.query("#mb-esc-content-file").is_some());

        // Hover Edit to switch open menu
        let (fx, fy) = harness.center_of("#mb-esc-trig-file");
        let (ex, ey) = harness.center_of("#mb-esc-trig-edit");
        harness.move_mouse_to(fx, fy);
        drain_polls_and_resolve(&mut harness);
        advance_frame_and_pump(&mut harness, 0.01);
        harness.move_mouse_to(ex, ey);
        drain_polls_and_resolve(&mut harness);
        advance_frame_and_pump(&mut harness, 0.02);
        drain_polls_and_resolve(&mut harness);
        assert!(harness.query("#mb-esc-content-file").is_none());
        assert!(harness.query("#mb-esc-content-edit").is_some());

        // Press Escape -> focus restores to Edit trigger
        send_key_and_pump(&mut harness, Key::Named(NamedKey::Escape), Code::Escape);
        advance_frame_and_pump(&mut harness, 0.02);
        assert!(harness.query("#mb-esc-content-edit").is_none());
        assert_native_focus_id(&harness, "mb-esc-trig-edit");
    }

    #[component]
    fn NativeMenubarProgrammaticOpenScenario() -> Element {
        let mut file_open = use_signal(|| false);

        rsx! {
            div {
                style: "padding: 24px;",
                MenubarRoot {
                    id: "mb-prog-root",
                    style: "display: flex; gap: 8px;",
                    MenuRoot {
                        open: Some(file_open()),
                        on_open_change: move |next| file_open.set(next),
                        MenuTrigger {
                            id: "mb-prog-trig-file",
                            style: "box-sizing: border-box; width: 60px; height: 28px;",
                            "File"
                        }
                        MenuPortal {
                            MenuPositioner { MenuPopup {
                                id: "mb-prog-content-file",
                                style: "width: 140px; padding: 4px; background: white;",
                                MenuItem { id: "mb-prog-file-new", "New" }
                            } }
                        }
                    }
                }
                button {
                    id: "mb-prog-outside-btn",
                    r#type: "button",
                    style: "margin-top: 120px; width: 120px; height: 28px;",
                    onclick: move |_| file_open.set(true),
                    "Open File Programmatically"
                }
            }
        }
    }

    #[test]
    fn native_menubar_controlled_programmatic_open_escape_preserves_outside_focus() {
        let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let mut harness = mount_native_scenario(NativeMenubarProgrammaticOpenScenario);

        // Focus external button and open File menu programmatically via controlled open=Some(true)
        focus_node(&mut harness, "#mb-prog-outside-btn");
        assert_native_focus_id(&harness, "mb-prog-outside-btn");
        click_and_pump(&mut harness, "#mb-prog-outside-btn");
        advance_frame_and_pump(&mut harness, 0.02);
        assert!(harness.query("#mb-prog-content-file").is_some());

        // Press Escape -> triggerless programmatic open preserves external button focus
        send_key_and_pump(&mut harness, Key::Named(NamedKey::Escape), Code::Escape);
        advance_frame_and_pump(&mut harness, 0.02);
        assert!(harness.query("#mb-prog-content-file").is_none());
        assert_native_focus_id(&harness, "mb-prog-outside-btn");
    }

}
