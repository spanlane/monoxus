#[cfg(feature = "native")]
mod native_wave3_tests {
    use dioxus::prelude::*;
    use monoxus::{AlertDialog, Dialog};

    use crate::common::native_fixture::{NATIVE_TEST_LOCK, advance_frame_and_pump, click_and_pump, click_at_and_pump, mount_native_scenario};

    fn has_el(id: &str) -> bool {
        oxidase::dom::Document::current()
            .and_then(|d| d.element_by_id(id))
            .is_some()
    }

    #[test]
    fn wave3_detached_trigger_aria_controls_set_and_cleared_on_unmount() {
        let _guard = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());

        #[component]
        fn DetachedAriaControlsScenario() -> Element {
            let handle = Dialog::use_handle::<()>();
            let mut mount_root = use_signal(|| true);

            rsx! {
                div {
                    Dialog::Trigger {
                        id: "w3-detached-trigger",
                        handle: handle.clone(),
                        "Open Detached"
                    }
                    button {
                        id: "w3-unmount-root",
                        onclick: move |_| mount_root.set(false),
                        "Unmount Root"
                    }
                    if mount_root() {
                        Dialog {
                            id: "w3-detached-root",
                            handle: handle.clone(),
                            Dialog::Portal {
                                Dialog::Backdrop { id: "w3-detached-backdrop" }
                                Dialog::Viewport {
                                    id: "w3-detached-viewport",
                                    Dialog::Popup {
                                        id: "w3-detached-popup",
                                        Dialog::Title { "Detached Title" }
                                        Dialog::Close { id: "w3-detached-close", "Close" }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }

        let mut harness = mount_native_scenario(DetachedAriaControlsScenario);

        // Closed: no aria-controls, data-closed present, data-popup-open absent.
        {
            let trig_id = harness.node("#w3-detached-trigger");
            let base = harness.base();
            let trig = base.get_node(trig_id).unwrap();
            assert_eq!(trig.attr("aria-expanded".into()), Some("false"));
            assert_eq!(trig.attr("aria-controls".into()), None);
            assert!(trig.attr("data-closed".into()).is_some());
            assert!(trig.attr("data-open".into()).is_none());
            assert!(trig.attr("data-popup-open".into()).is_none());
        }

        // Open via detached trigger: aria-controls equals custom popup ID.
        click_and_pump(&mut harness, "#w3-detached-trigger");
        advance_frame_and_pump(&mut harness, 0.02);
        {
            let trig_id = harness.node("#w3-detached-trigger");
            let base = harness.base();
            let trig = base.get_node(trig_id).unwrap();
            assert_eq!(trig.attr("aria-expanded".into()), Some("true"));
            assert_eq!(
                trig.attr("aria-controls".into()),
                Some("w3-detached-popup")
            );
            assert!(trig.attr("data-open".into()).is_some());
            assert!(trig.attr("data-popup-open".into()).is_some());
            assert!(trig.attr("data-closed".into()).is_none());
        }

        // Unmount root: handle clears attached popup ID so aria-controls is cleared.
        click_and_pump(&mut harness, "#w3-unmount-root");
        advance_frame_and_pump(&mut harness, 0.02);
        {
            let trig_id = harness.node("#w3-detached-trigger");
            let base = harness.base();
            let trig = base.get_node(trig_id).unwrap();
            assert_eq!(trig.attr("aria-controls".into()), None);
        }
    }

    #[test]
    fn wave3_viewport_outside_click_dismissal_nesting_and_inert_exclusion() {
        let _guard = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());

        #[component]
        fn ViewportScenario() -> Element {
            let mut outer_open = use_signal(|| false);
            let mut inner_open = use_signal(|| false);
            let mut alert_open = use_signal(|| false);

            rsx! {
                div {
                    id: "w3-app-shell",
                    div { id: "w3-bg-sibling", "Background" }

                    Dialog {
                        id: "w3-outer-dialog",
                        open: outer_open(),
                        on_open_change: move |v| outer_open.set(v),
                        Dialog::Trigger { id: "w3-outer-trigger", "Open Outer" }
                        Dialog::Portal {
                            Dialog::Backdrop { id: "w3-outer-backdrop" }
                            Dialog::Viewport {
                                id: "w3-outer-viewport",
                                style: "position: fixed; left: 0; top: 0; width: 400px; height: 400px; padding: 100px;",
                                Dialog::Popup {
                                    id: "w3-outer-popup",
                                    style: "width: 120px; height: 120px;",
                                    Dialog::Title { "Outer" }
                                    Dialog {
                                        id: "w3-inner-dialog",
                                        open: inner_open(),
                                        on_open_change: move |v| inner_open.set(v),
                                        Dialog::Trigger { id: "w3-inner-trigger", "Open Inner" }
                                        Dialog::Portal {
                                            Dialog::Backdrop { id: "w3-inner-backdrop" }
                                            Dialog::Viewport {
                                                id: "w3-inner-viewport",
                                                style: "position: fixed; left: 0; top: 0; width: 400px; height: 400px; padding: 100px;",
                                                Dialog::Popup {
                                                    id: "w3-inner-popup",
                                                    style: "width: 120px; height: 120px;",
                                                    Dialog::Title { "Inner" }
                                                    Dialog::Close { id: "w3-inner-close", "Close Inner" }
                                                }
                                            }
                                        }
                                    }
                                    Dialog::Close { id: "w3-outer-close", "Close Outer" }
                                }
                            }
                        }
                    }

                    AlertDialog {
                        id: "w3-alert-dialog",
                        open: alert_open(),
                        on_open_change: move |v| alert_open.set(v),
                        AlertDialog::Trigger { id: "w3-alert-trigger", "Open Alert" }
                        AlertDialog::Portal {
                            AlertDialog::Backdrop { id: "w3-alert-backdrop" }
                            AlertDialog::Viewport {
                                id: "w3-alert-viewport",
                                style: "position: fixed; left: 0; top: 0; width: 400px; height: 400px; padding: 100px;",
                                AlertDialog::Popup {
                                    id: "w3-alert-popup",
                                    style: "width: 120px; height: 120px;",
                                    AlertDialog::Title { "Alert" }
                                    AlertDialog::Close { id: "w3-alert-close", "Dismiss" }
                                }
                            }
                        }
                    }
                }
            }
        }

        let mut harness = mount_native_scenario(ViewportScenario);

        // 1. Open outer Dialog: Viewport is NOT inert; top-level app wrapper IS inert
        //    (so `#w3-bg-sibling` is ancestor-inclusively shielded).
        click_and_pump(&mut harness, "#w3-outer-trigger");
        advance_frame_and_pump(&mut harness, 0.02);
        {
            let shell_id = harness.node("#w3-app-shell");
            let bg_id = harness.node("#w3-bg-sibling");
            let vp_id = harness.node("#w3-outer-viewport");
            let base = harness.base();
            let shell = base.get_node(shell_id).unwrap();
            assert_eq!(shell.attr("aria-hidden".into()), Some("true"));
            assert!(shell.attr("inert".into()).is_some());
            let mut cur = Some(bg_id);
            let mut bg_is_inert = false;
            while let Some(nid) = cur {
                if let Some(node) = base.get_node(nid) {
                    if node.attr("inert".into()).is_some() {
                        bg_is_inert = true;
                        break;
                    }
                    cur = node.parent;
                } else {
                    break;
                }
            }
            assert!(bg_is_inert, "#w3-bg-sibling must be inert via top-level wrapper");
            let vp = base.get_node(vp_id).unwrap();
            assert_eq!(vp.attr("inert".into()), None);
            assert_eq!(vp.attr("role".into()), Some("presentation"));
            assert!(vp.attr("data-open".into()).is_some());
        }

        // 2. Open nested inner Dialog and click inner Viewport: inner closes, outer stays open!
        click_and_pump(&mut harness, "#w3-inner-trigger");
        advance_frame_and_pump(&mut harness, 0.02);
        assert!(has_el("w3-inner-popup"));
        {
            let outer_vp = harness.node("#w3-outer-viewport");
            let inner_vp = harness.node("#w3-inner-viewport");
            let base = harness.base();
            assert!(
                base.get_node(outer_vp)
                    .unwrap()
                    .attr("data-nested-dialog-open".into())
                    .is_some()
            );
            assert!(
                base.get_node(inner_vp)
                    .unwrap()
                    .attr("data-nested".into())
                    .is_some()
            );
        }

        // Click top-left corner of inner Viewport (outside Popup).
        click_at_and_pump(&mut harness, 10.0, 10.0);
        advance_frame_and_pump(&mut harness, 0.02);
        assert!(
            !has_el("w3-inner-popup"),
            "Clicking nested Viewport must dismiss nested Dialog"
        );
        assert!(
            has_el("w3-outer-popup"),
            "Clicking nested Viewport must NOT dismiss parent Dialog"
        );

        // 3. Click outer Viewport (outside Popup): outer Dialog dismisses.
        click_at_and_pump(&mut harness, 10.0, 10.0);
        advance_frame_and_pump(&mut harness, 0.02);
        assert!(
            !has_el("w3-outer-popup"),
            "Clicking outer Viewport must dismiss Dialog"
        );

        // 4. Open AlertDialog and click its Viewport (outside Popup): AlertDialog stays open.
        click_and_pump(&mut harness, "#w3-alert-trigger");
        advance_frame_and_pump(&mut harness, 0.02);
        assert!(has_el("w3-alert-popup"));

        click_at_and_pump(&mut harness, 10.0, 10.0);
        advance_frame_and_pump(&mut harness, 0.02);
        assert!(
            has_el("w3-alert-popup"),
            "Clicking AlertDialog Viewport must NOT dismiss AlertDialog"
        );
    }

    #[test]
    fn wave3_popup_pointer_events_none_class_and_trap_focus_and_disable_pointer_dismissal() {
        let _guard = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());

        #[component]
        fn PolicyScenario() -> Element {
            rsx! {
                div {
                    Dialog {
                        id: "w3-uncontained-dialog",
                        default_open: true,
                        modal: Dialog::Mode::TrapFocus,
                        disable_pointer_dismissal: true,
                        Dialog::Portal {
                            Dialog::Backdrop { id: "w3-uncontained-backdrop" }
                            Dialog::Viewport {
                                id: "w3-uncontained-viewport",
                                Dialog::Popup {
                                    id: "w3-uncontained-popup",
                                    class: "group/popup pointer-events-none",
                                    Dialog::Title { "Uncontained" }
                                    Dialog::Close { id: "w3-uncontained-close", "Close" }
                                }
                            }
                        }
                    }
                }
            }
        }

        let mut harness = mount_native_scenario(PolicyScenario);
        advance_frame_and_pump(&mut harness, 0.02);

        // TrapFocus does NOT lock scroll, and Backdrop renders even when not Modal.
        assert!(
            !oxidase::dom::is_scroll_locked(),
            "DialogMode::TrapFocus must not lock body scroll"
        );
        assert!(
            has_el("w3-uncontained-backdrop"),
            "Dialog::Backdrop must render for TrapFocus/NonModal dialogs"
        );

        {
            let popup_id = harness.node("#w3-uncontained-popup");
            let backdrop_id = harness.node("#w3-uncontained-backdrop");
            let base = harness.base();

            let popup = base.get_node(popup_id).unwrap();
            let style = popup.attr("style".into()).unwrap_or("");
            assert!(
                !style.contains("pointer-events: auto"),
                "Popup with class `pointer-events-none` must not inject inline `pointer-events: auto`, got: {style}"
            );
            assert_eq!(popup.attr("aria-modal".into()), Some("false"));
            assert_eq!(popup.attr("tabindex".into()), Some("-1"));

            let backdrop = base.get_node(backdrop_id).unwrap();
            assert_eq!(backdrop.attr("role".into()), Some("presentation"));
            let b_style = backdrop.attr("style".into()).unwrap_or("");
            assert!(
                b_style.contains("user-select: none"),
                "Dialog::Backdrop must emit `user-select: none`, got: {b_style}"
            );
        }

        // disable_pointer_dismissal blocks outside click on both Viewport and Backdrop.
        click_and_pump(&mut harness, "#w3-uncontained-viewport");
        advance_frame_and_pump(&mut harness, 0.02);
        assert!(
            has_el("w3-uncontained-popup"),
            "disable_pointer_dismissal must prevent Viewport outside click dismissal"
        );
        click_and_pump(&mut harness, "#w3-uncontained-backdrop");
        advance_frame_and_pump(&mut harness, 0.02);
        assert!(
            has_el("w3-uncontained-popup"),
            "disable_pointer_dismissal must prevent Backdrop outside click dismissal"
        );
    }

    #[test]
    fn wave3_trigger_id_payload_and_portal_keep_mounted_and_non_modal_backdrop() {
        let _guard = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());

        #[component]
        fn PayloadReadout() -> Element {
            let payload = Dialog::use_payload::<String>().unwrap_or_else(|| String::from("none"));
            rsx! {
                span { id: "w3-payload-text", "{payload}" }
            }
        }

        #[component]
        fn KeepMountedAndPayloadScenario() -> Element {
            let handle = Dialog::use_handle::<String>();
            let mut open = use_signal(|| false);
            let mut active_trig = use_signal(|| Some(String::from("w3-trig-b")));

            rsx! {
                div {
                    Dialog::Trigger {
                        id: "w3-trig-a",
                        handle: handle.clone(),
                        payload: monoxus::foundation::overlay::OverlayPayload::new(String::from("Alpha")),
                        "Trigger A"
                    }
                    Dialog::Trigger {
                        id: "w3-trig-b",
                        handle: handle.clone(),
                        payload: monoxus::foundation::overlay::OverlayPayload::new(String::from("Beta")),
                        "Trigger B"
                    }
                    button {
                        id: "w3-open-controlled",
                        onclick: move |_| open.set(true),
                        "Open Controlled"
                    }
                    button {
                        id: "w3-switch-to-a",
                        onclick: move |_| active_trig.set(Some(String::from("w3-trig-a"))),
                        "Switch A"
                    }
                    Dialog {
                        id: "w3-km-dialog",
                        open: open(),
                        on_open_change: move |v| open.set(v),
                        modal: Dialog::Mode::NonModal,
                        handle: handle.clone(),
                        trigger_id: active_trig(),
                        Dialog::Portal {
                            keep_mounted: true,
                            Dialog::Backdrop { id: "w3-km-backdrop" }
                            Dialog::Viewport {
                                id: "w3-km-viewport",
                                Dialog::Popup {
                                    id: "w3-km-popup",
                                    Dialog::Title { "Keep Mounted" }
                                    PayloadReadout {}
                                    Dialog::Close { id: "w3-km-close", "Close" }
                                }
                            }
                        }
                    }
                }
            }
        }

        let mut harness = mount_native_scenario(KeepMountedAndPayloadScenario);
        advance_frame_and_pump(&mut harness, 0.02);

        // When closed with Portal { keep_mounted: true }, Backdrop/Viewport/Popup stay mounted with `hidden`.
        {
            let bd_id = harness.node("#w3-km-backdrop");
            let vp_id = harness.node("#w3-km-viewport");
            let pop_id = harness.node("#w3-km-popup");
            let base = harness.base();
            assert!(base.get_node(bd_id).unwrap().attr("hidden".into()).is_some());
            assert!(base.get_node(vp_id).unwrap().attr("hidden".into()).is_some());
            assert!(base.get_node(pop_id).unwrap().attr("hidden".into()).is_some());
        }

        // Open controlled: trigger_id="w3-trig-b" drives payload "Beta" and removes `hidden`.
        click_and_pump(&mut harness, "#w3-open-controlled");
        advance_frame_and_pump(&mut harness, 0.02);
        {
            let bd_id = harness.node("#w3-km-backdrop");
            let vp_id = harness.node("#w3-km-viewport");
            let pop_id = harness.node("#w3-km-popup");
            let payload_id = harness.node("#w3-payload-text");
            let base = harness.base();
            assert_eq!(base.get_node(bd_id).unwrap().attr("hidden".into()), None);
            assert_eq!(base.get_node(vp_id).unwrap().attr("hidden".into()), None);
            assert_eq!(base.get_node(pop_id).unwrap().attr("hidden".into()), None);
            assert_eq!(base.get_node(payload_id).unwrap().text_content(), "Beta");
        }

        // Switch controlled trigger_id to "w3-trig-a": payload updates reactively to "Alpha".
        click_and_pump(&mut harness, "#w3-switch-to-a");
        advance_frame_and_pump(&mut harness, 0.02);
        {
            let payload_id = harness.node("#w3-payload-text");
            let base = harness.base();
            assert_eq!(base.get_node(payload_id).unwrap().text_content(), "Alpha");
        }
    }

    #[test]
    fn wave3_alert_dialog_close_fallback_focus_and_popup_open_focus_policy() {
        let _guard = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());

        #[component]
        fn FocusScenario() -> Element {
            let mut alert_open = use_signal(|| false);
            let mut popup_focus_open = use_signal(|| false);

            rsx! {
                div {
                    AlertDialog {
                        id: "w3-focus-alert",
                        open: alert_open(),
                        on_open_change: move |v| alert_open.set(v),
                        AlertDialog::Trigger { id: "w3-focus-alert-trigger", "Open Alert" }
                        AlertDialog::Portal {
                            AlertDialog::Backdrop {}
                            AlertDialog::Viewport {
                                AlertDialog::Popup {
                                    id: "w3-focus-alert-popup",
                                    AlertDialog::Title { "Confirm" }
                                    AlertDialog::Close { id: "w3-focus-alert-close", "Cancel" }
                                }
                            }
                        }
                    }

                    Dialog {
                        id: "w3-popup-focus-dialog",
                        open: popup_focus_open(),
                        on_open_change: move |v| popup_focus_open.set(v),
                        Dialog::Trigger { id: "w3-popup-focus-trigger", "Open Popup Focus" }
                        Dialog::Portal {
                            Dialog::Viewport {
                                Dialog::Popup {
                                    id: "w3-popup-focus-surface",
                                    initial_focus: Dialog::OpenFocusPolicy::Popup,
                                    Dialog::Title { "Scroll Dialog" }
                                    Dialog::Close { id: "w3-popup-focus-close", "Close" }
                                }
                            }
                        }
                    }
                }
            }
        }

        let mut harness = mount_native_scenario(FocusScenario);

        // 1. AlertDialog with AlertDialog::Close (no Cancel) focuses first focusable button.
        click_and_pump(&mut harness, "#w3-focus-alert-trigger");
        advance_frame_and_pump(&mut harness, 0.05);
        assert_eq!(
            oxidase::dom::Document::current()
                .and_then(|d| d.active_element())
                .and_then(|el| el.get_attribute("id")),
            Some(String::from("w3-focus-alert-close")),
            "AlertDialog without Cancel must fall back to focusing first focusable button (Close)"
        );

        click_and_pump(&mut harness, "#w3-focus-alert-close");
        advance_frame_and_pump(&mut harness, 0.05);

        // 2. Dialog with initial_focus: OpenFocusPolicy::Popup focuses the popup container itself.
        click_and_pump(&mut harness, "#w3-popup-focus-trigger");
        advance_frame_and_pump(&mut harness, 0.05);
        assert_eq!(
            oxidase::dom::Document::current()
                .and_then(|d| d.active_element())
                .and_then(|el| el.get_attribute("id")),
            Some(String::from("w3-popup-focus-surface")),
            "DialogOpenFocusPolicy::Popup must focus the Popup container directly"
        );
    }
}
