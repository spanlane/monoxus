#![allow(unused_imports)]

use std::{cell::RefCell, rc::Rc};

use dioxus::prelude::*;
use monoxus_dom_overlays_core::popover::{PopoverAnchor, PopoverArrow, PopoverClose, PopoverPopup, PopoverPositioner, PopoverContext, PopoverDescription, PopoverPortal, PopoverRoot, PopoverTitle, PopoverTrigger};

#[test]
fn test_popover_wave4a_canonical_base_ui_parts_and_data_attrs() {
    use monoxus::Popover;

    #[component]
    fn CanonicalBaseUiPopover() -> Element {
        rsx! {
            Popover {
                id: "w4a-canonical",
                default_open: true,
                Popover::Trigger {
                    id: "w4a-trigger",
                    style: "width: 100px; height: 32px;",
                    "Open"
                }
                Popover::Portal {
                    Popover::Backdrop {
                        id: "w4a-backdrop",
                    }
                    Popover::Positioner {
                        id: "w4a-positioner",
                        side_offset: 8.0,
                        Popover::Popup {
                            id: "w4a-popup",
                            style: "width: 200px; height: 90px;",
                            Popover::Arrow {
                                id: "w4a-arrow",
                            }
                            Popover::Viewport {
                                id: "w4a-viewport",
                                Popover::Title {
                                    id: "w4a-title",
                                    "Notifications"
                                }
                                Popover::Description {
                                    id: "w4a-desc",
                                    "You are all caught up."
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    let mut dom = VirtualDom::new(CanonicalBaseUiPopover);
    dom.rebuild_in_place();

    #[cfg(feature = "native")]
    {
        use crate::common::native_fixture::{NATIVE_TEST_LOCK, advance_frame_and_pump, mount_native_scenario};

        let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let mut harness = mount_native_scenario(CanonicalBaseUiPopover);
        advance_frame_and_pump(&mut harness, 0.02);
        advance_frame_and_pump(&mut harness, 0.02);

        // Trigger emits Base UI data attributes
        assert_eq!(harness.attr("#w4a-trigger", "data-state").as_deref(), Some("open"));
        assert!(harness.attr("#w4a-trigger", "data-open").is_some());
        assert!(harness.attr("#w4a-trigger", "data-popup-open").is_some());
        assert!(harness.attr("#w4a-trigger", "data-pressed").is_some());

        // Backdrop renders role="presentation" with user-select: none
        assert_eq!(harness.attr("#w4a-backdrop", "role").as_deref(), Some("presentation"));
        assert!(
            harness
                .attr("#w4a-backdrop", "style")
                .is_some_and(|s| s.contains("user-select: none"))
        );
        assert!(harness.attr("#w4a-backdrop", "data-open").is_some());

        // Positioner emits unprefixed floating CSS custom properties + positioner size vars
        let pos_style = harness.attr("#w4a-positioner", "style").unwrap_or_default();
        assert!(pos_style.contains("--available-width:"), "pos_style: {pos_style}");
        assert!(pos_style.contains("--available-height:"), "pos_style: {pos_style}");
        assert!(pos_style.contains("--anchor-width:"), "pos_style: {pos_style}");
        assert!(pos_style.contains("--anchor-height:"), "pos_style: {pos_style}");
        assert!(pos_style.contains("--transform-origin:"), "pos_style: {pos_style}");
        assert!(!pos_style.contains("--positioner-width: 0px"), "pos_style: {pos_style}");
        assert!(harness.attr("#w4a-positioner", "data-open").is_some());

        // Popup renders role="dialog" with aria-labelledby/describedby and --popup-width/height
        assert_eq!(harness.attr("#w4a-popup", "role").as_deref(), Some("dialog"));
        assert_eq!(
            harness.attr("#w4a-popup", "aria-labelledby").as_deref(),
            Some("w4a-title")
        );
        assert_eq!(
            harness.attr("#w4a-popup", "aria-describedby").as_deref(),
            Some("w4a-desc")
        );
        assert!(harness.attr("#w4a-popup", "data-open").is_some());

        // Arrow inside Positioner renders a single <div aria-hidden="true"> without SVG fallback
        assert_eq!(harness.attr("#w4a-arrow", "aria-hidden").as_deref(), Some("true"));
        assert!(harness.attr("#w4a-arrow", "data-open").is_some());
        assert!(harness.query("#w4a-arrow svg").is_none());

        // Viewport wraps children inside [data-current]
        assert!(harness.query("#w4a-viewport [data-current]").is_some());
    }
}

#[test]
fn test_popover_wave4a_modal_mode_trap_focus_and_option_bool_compat() {
    use monoxus::Popover;

    #[component]
    fn ModalTrapFocusProbe(
        traps_focus: Rc<RefCell<bool>>,
        is_modal: Rc<RefCell<bool>>,
        locks_scroll: Rc<RefCell<bool>>,
    ) -> Element {
        let ctx = use_context::<PopoverContext>();
        let rt = ctx.runtime.read();
        *traps_focus.borrow_mut() = rt.lifecycle().focus_scope().traps_focus();
        *is_modal.borrow_mut() = rt.lifecycle().is_modal();
        *locks_scroll.borrow_mut() = rt.lifecycle().scroll_lock_policy().is_enabled();
        rsx! {}
    }

    #[component]
    fn ModalTrapFocusApp(
        traps_focus: Rc<RefCell<bool>>,
        is_modal: Rc<RefCell<bool>>,
        locks_scroll: Rc<RefCell<bool>>,
    ) -> Element {
        let opt_modal: Option<bool> = Some(true);
        rsx! {
            // Verify Option<bool> compat compiles identically to shadcn-dioxus
            Popover {
                modal: opt_modal,
                Popover::Trigger { "Compat" }
            }
            // Verify Popover::ModalMode::TrapFocus
            Popover {
                default_open: true,
                modal: Popover::ModalMode::TrapFocus,
                ModalTrapFocusProbe { traps_focus, is_modal, locks_scroll }
                Popover::Trigger { "TrapFocus" }
                Popover::Portal {
                    Popover::Positioner {
                        Popover::Popup { "Body" }
                    }
                }
            }
        }
    }

    let traps_focus = Rc::new(RefCell::new(false));
    let is_modal = Rc::new(RefCell::new(true));
    let locks_scroll = Rc::new(RefCell::new(true));

    let mut dom = VirtualDom::new_with_props(
        ModalTrapFocusApp,
        ModalTrapFocusAppProps {
            traps_focus: traps_focus.clone(),
            is_modal: is_modal.clone(),
            locks_scroll: locks_scroll.clone(),
        },
    );
    dom.rebuild_in_place();

    assert!(*traps_focus.borrow(), "TrapFocus must enable focus trapping");
    assert!(!*is_modal.borrow(), "TrapFocus must not set full modal=true");
    assert!(!*locks_scroll.borrow(), "TrapFocus must not lock body scroll");
}

#[test]
fn test_popover_wave4a_portal_keep_mounted_and_hover_props() {
    use monoxus::Popover;

    #[component]
    fn KeepMountedHoverApp() -> Element {
        rsx! {
            Popover {
                default_open: false,
                Popover::Trigger {
                    id: "km-trigger",
                    open_on_hover: true,
                    delay: 150,
                    close_delay: 50,
                    "Hover me"
                }
                Popover::Portal {
                    keep_mounted: true,
                    Popover::Backdrop {
                        id: "km-backdrop",
                    }
                    Popover::Positioner {
                        id: "km-positioner",
                        Popover::Popup {
                            id: "km-popup",
                            "Kept mounted"
                        }
                    }
                }
            }
        }
    }

    let mut dom = VirtualDom::new(KeepMountedHoverApp);
    dom.rebuild_in_place();

    #[cfg(feature = "native")]
    {
        use crate::common::native_fixture::{NATIVE_TEST_LOCK, advance_frame_and_pump, mount_native_scenario};

        let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let mut harness = mount_native_scenario(KeepMountedHoverApp);
        advance_frame_and_pump(&mut harness, 0.02);

        assert!(harness.query("#km-backdrop").is_some(), "keep_mounted Backdrop must render");
        assert!(harness.query("#km-positioner").is_some(), "keep_mounted Positioner must render");
        assert!(harness.query("#km-popup").is_some(), "keep_mounted Popup must render");
        assert!(harness.attr("#km-popup", "data-closed").is_some());
        assert!(harness.attr("#km-popup", "hidden").is_some());
    }
}

#[test]
fn test_popover_wave4a_detached_trigger_id_aria_controls_and_use_payload() {
    use monoxus::Popover;

    #[component]
    fn PayloadReader(captured: Rc<RefCell<Option<String>>>) -> Element {
        let payload = Popover::use_payload::<String>();
        *captured.borrow_mut() = payload;
        rsx! {}
    }

    #[component]
    fn DetachedApp(captured: Rc<RefCell<Option<String>>>) -> Element {
        let handle = Popover::use_handle::<String>();
        rsx! {
            Popover::Trigger {
                id: "det-t1",
                handle: handle.clone(),
                payload: monoxus::foundation::overlay::OverlayPayload::new("alpha".to_string()),
                "Alpha"
            }
            Popover::Trigger {
                id: "det-t2",
                handle: handle.clone(),
                payload: monoxus::foundation::overlay::OverlayPayload::new("beta".to_string()),
                "Beta"
            }
            Popover {
                handle: handle.clone(),
                open: true,
                trigger_id: "det-t2",
                Popover::Portal {
                    Popover::Positioner {
                        Popover::Popup {
                            id: "det-popup",
                            PayloadReader { captured }
                            "Detached Body"
                        }
                    }
                }
            }
        }
    }

    let captured = Rc::new(RefCell::new(None));
    let mut dom = VirtualDom::new_with_props(
        DetachedApp,
        DetachedAppProps {
            captured: captured.clone(),
        },
    );
    dom.rebuild_in_place();
    let _ = dom.render_immediate_to_vec();
    assert_eq!(captured.borrow().as_deref(), Some("beta"));

    #[cfg(feature = "native")]
    {
        use crate::common::native_fixture::{NATIVE_TEST_LOCK, advance_frame_and_pump, mount_native_scenario_with_props};

        let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let native_captured = Rc::new(RefCell::new(None));
        let mut harness = mount_native_scenario_with_props(
            DetachedApp,
            DetachedAppProps {
                captured: native_captured.clone(),
            },
        );
        advance_frame_and_pump(&mut harness, 0.02);
        advance_frame_and_pump(&mut harness, 0.02);

        assert_eq!(native_captured.borrow().as_deref(), Some("beta"));
        assert_eq!(
            harness.attr("#det-t2", "aria-controls").as_deref(),
            Some("det-popup"),
            "detached active trigger must expose aria-controls pointing to attached popup id"
        );
        assert_eq!(harness.attr("#det-t1", "aria-controls"), None);
    }
}
