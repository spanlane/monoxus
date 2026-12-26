#![allow(unused_imports)]

use dioxus::prelude::*;
use monoxus::foundation;
use monoxus_dom_overlays_core::dialog::{self, DialogClose, DialogPopup, DialogBackdrop, DialogPortal, DialogRoot, DialogTitle, DialogTrigger};

use crate::common;
use crate::common::native_fixture::*;
use crate::common::vdom::clear_active_overlay_stack;

use common::native_fixture::*;
use monoxus_dom_overlays_core::popover::{PopoverClose, PopoverPopup, PopoverPositioner, PopoverPortal, PopoverRoot, PopoverTrigger};
use monoxus_dom_select::select::{SelectPopup, SelectPositioner, SelectItem, SelectRoot, SelectTrigger, SelectValue, SelectList};

#[component]
pub(super) fn ModalShieldScenario() -> Element {
    let mut open = use_signal(|| false);
    rsx! {
        div {
            id: "shield-scenario-wrapper",
            style: "display: contents;",
            div {
                id: "external-sibling",
                button { id: "external-btn", "Background Action" }
            }
            div {
                id: "pre-existing-hidden",
                "aria-hidden": "true",
                "Decorative icon"
            }
            div {
                id: "live-toast-region",
                "aria-live": "polite",
                "Live Toast Notification"
            }
            DialogRoot {
                id: "shield-dialog",
                open: open(),
                on_open_change: move |v| open.set(v),
                DialogTrigger { id: "shield-trigger", "Open Modal" }
                DialogPortal {
                    DialogBackdrop { id: "shield-overlay" }
                    DialogPopup {
                        id: "shield-content",
                        DialogTitle { "Modal Title" }
                        DialogClose { id: "shield-close", "Close" }
                    }
                }
            }
        }
    }
}

#[test]
fn test_native_dialog_modal_shield_aria_live_exemption_and_uncontrolled_restore() {
    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut harness = mount_native_scenario(ModalShieldScenario);

    let ext_id = harness.node("#external-sibling");
    let pre_id = harness.node("#pre-existing-hidden");
    let live_id = harness.node("#live-toast-region");

    {
        let base = harness.base();
        assert_eq!(
            base.get_node(ext_id).unwrap().attr("aria-hidden".into()),
            None
        );
        assert_eq!(base.get_node(ext_id).unwrap().attr("inert".into()), None);
        assert_eq!(
            base.get_node(pre_id).unwrap().attr("aria-hidden".into()),
            Some("true")
        );
        assert_eq!(
            base.get_node(live_id).unwrap().attr("aria-hidden".into()),
            None
        );
    }

    // Open modal Dialog
    click_and_pump(&mut harness, "#shield-trigger");
    advance_frame_and_pump(&mut harness, 0.02);

    {
        let content_node_id = harness.node("#shield-content");
        let overlay_node_id = harness.node("#shield-overlay");
        let base = harness.base();

        // External sibling is shielded with both aria-hidden="true" and inert=""
        let ext_node = base.get_node(ext_id).unwrap();
        assert_eq!(ext_node.attr("aria-hidden".into()), Some("true"));
        assert!(ext_node.attr("inert".into()).is_some());

        // [aria-live] region is exempt from shielding
        let live_node = base.get_node(live_id).unwrap();
        assert_eq!(live_node.attr("aria-hidden".into()), None);
        assert_eq!(live_node.attr("inert".into()), None);

        // Modal content & overlay carry first-frame pointer-events: auto and are not inert
        let node_style_css = |node: &blitz_dom::Node| -> String {
            if let Some(block) = node
                .element_data()
                .and_then(|el| el.style_attribute.as_ref())
            {
                let mut css = String::new();
                let _ = block.read_with(&node.guard().read()).to_css(&mut css);
                css
            } else {
                node.attr("style".into()).unwrap_or_default().to_string()
            }
        };
        let content_node = base.get_node(content_node_id).unwrap();
        assert_eq!(content_node.attr("inert".into()), None);
        let content_style = node_style_css(content_node);
        assert!(
            content_style.contains("pointer-events: auto"),
            "Expected pointer-events: auto on open DialogPopup, got: {content_style}"
        );

        let overlay_node = base.get_node(overlay_node_id).unwrap();
        assert_eq!(overlay_node.attr("inert".into()), None);
        let overlay_style = node_style_css(overlay_node);
        assert!(
            overlay_style.contains("pointer-events: auto"),
            "Expected pointer-events: auto on open DialogBackdrop, got: {overlay_style}"
        );
    }

    // Close modal Dialog
    click_and_pump(&mut harness, "#shield-close");
    advance_frame_and_pump(&mut harness, 0.25);

    {
        let base = harness.base();
        let ext_node = base.get_node(ext_id).unwrap();
        assert_eq!(ext_node.attr("aria-hidden".into()), None);
        assert_eq!(ext_node.attr("inert".into()), None);

        // Pre-existing consumer aria-hidden="true" is preserved intact
        let pre_node = base.get_node(pre_id).unwrap();
        assert_eq!(pre_node.attr("aria-hidden".into()), Some("true"));
    }
}

#[component]
fn ModalPopoverAndScrollLockedSelectScenario() -> Element {
    let mut select_open = use_signal(|| false);

    rsx! {
        div {
            style: "display: contents;",
            div { id: "popover-external-sibling", "Outside sibling" }
            div { id: "popover-live-region", "aria-live": "assertive", "Alert region" }
            PopoverRoot {
                id: "modal-popover",
                modal: true,
                PopoverTrigger { id: "modal-popover-trigger", "Open Modal Popover" }
                PopoverPortal {
                    PopoverPositioner { PopoverPopup {
                        id: "modal-popover-content",
                        PopoverClose { id: "modal-popover-close", "Close" }
                    } }
                }
            }
            SelectRoot {
                open: select_open(),
                on_open_change: move |next: bool| select_open.set(next),
                SelectTrigger {
                    id: "shield-test-select-trigger",
                    SelectValue { placeholder: "Pick...".to_string() }
                }
                SelectPositioner { SelectPopup {
                    id: "shield-test-select-content",
                    SelectList {
                        SelectItem { value: "a".to_string(), text: "Alpha".to_string(), "Alpha" }
                    }
                } }
            }
        }
    }
}

#[test]
fn test_native_modal_popover_shield_and_select_prevent_scroll_pointer_events() {
    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut harness = mount_native_scenario(ModalPopoverAndScrollLockedSelectScenario);

    let ext_id = harness.node("#popover-external-sibling");
    let live_id = harness.node("#popover-live-region");

    click_and_pump(&mut harness, "#modal-popover-trigger");
    advance_frame_and_pump(&mut harness, 0.02);

    {
        let pop_cid = harness.node("#modal-popover-content");
        let base = harness.base();
        assert_eq!(
            base.get_node(ext_id).unwrap().attr("aria-hidden".into()),
            Some("true")
        );
        assert!(
            base.get_node(ext_id)
                .unwrap()
                .attr("inert".into())
                .is_some()
        );
        assert_eq!(
            base.get_node(live_id).unwrap().attr("aria-hidden".into()),
            None
        );

        let pop_node = base.get_node(pop_cid).unwrap();
        let pop_style = if let Some(block) = pop_node
            .element_data()
            .and_then(|el| el.style_attribute.as_ref())
        {
            let mut css = String::new();
            let _ = block.read_with(&pop_node.guard().read()).to_css(&mut css);
            css
        } else {
            pop_node.attr("style".into()).unwrap_or_default().to_string()
        };
        assert!(
            pop_style.contains("pointer-events: auto"),
            "Expected pointer-events: auto on modal PopoverPopup, PopoverPositioner, got: {pop_style}"
        );
    }

    click_and_pump(&mut harness, "#modal-popover-close");
    advance_frame_and_pump(&mut harness, 0.35);

    {
        let base = harness.base();
        assert_eq!(
            base.get_node(ext_id).unwrap().attr("aria-hidden".into()),
            None
        );
        assert_eq!(base.get_node(ext_id).unwrap().attr("inert".into()), None);
    }

    // Open Select with prevent_scroll: true -> SelectPopup, SelectPositioner gets pointer-events: auto
    click_and_pump(&mut harness, "#shield-test-select-trigger");
    advance_frame_and_pump(&mut harness, 0.02);

    {
        let sel_cid = harness.node("#shield-test-select-content");
        let base = harness.base();
        let sel_node = base.get_node(sel_cid).unwrap();
        let sel_style = if let Some(block) = sel_node
            .element_data()
            .and_then(|el| el.style_attribute.as_ref())
        {
            let mut css = String::new();
            let _ = block.read_with(&sel_node.guard().read()).to_css(&mut css);
            css
        } else {
            sel_node.attr("style".into()).unwrap_or_default().to_string()
        };
        assert!(
            sel_style.contains("pointer-events: auto"),
            "Expected pointer-events: auto on prevent_scroll SelectPopup, SelectPositioner, got: {sel_style}"
        );
    }
}

fn dispatch_ime_key_and_pump(
    harness: &mut blitz_test_harness::Harness<dioxus_native_dom::DioxusDocument>,
    key: keyboard_types::Key,
    code: keyboard_types::Code,
    is_composing: bool,
) {
    use blitz_traits::events::{BlitzKeyEvent, KeyState, UiEvent};
    use keyboard_types::{Location, Modifiers};

    let down = BlitzKeyEvent {
        key: key.clone(),
        code,
        modifiers: Modifiers::default(),
        location: Location::Standard,
        is_auto_repeating: false,
        is_composing,
        state: KeyState::Pressed,
        text: None,
    };
    let up = BlitzKeyEvent {
        key,
        code,
        modifiers: Modifiers::default(),
        location: Location::Standard,
        is_auto_repeating: false,
        is_composing,
        state: KeyState::Released,
        text: None,
    };
    harness.dispatch(UiEvent::untimed(blitz_traits::events::UiEventData::KeyDown(down)));
    harness.dispatch(UiEvent::untimed(blitz_traits::events::UiEventData::KeyUp(up)));
    drain_polls_and_resolve(harness);
    oxidase::frame::tick(std::time::Duration::from_millis(16));
    drain_polls_and_resolve(harness);
    harness.tick(0.01);
}

#[component]
fn NestedDialogPopoverLifoScenario() -> Element {
    let mut dialog_open = use_signal(|| false);
    let mut popover_open = use_signal(|| false);
    let mut parent_tick = use_signal(|| 0_u32);
    let tick_val = parent_tick();

    rsx! {
        div {
            id: "lifo-host",
            "data-tick": "{tick_val}",
            button {
                id: "bump-parent-tick",
                onclick: move |_| parent_tick += 1,
                "Bump {tick_val}"
            }
            DialogRoot {
                id: "lifo-dialog",
                open: dialog_open(),
                on_open_change: move |v| dialog_open.set(v),
                DialogTrigger { id: "lifo-dialog-trigger", "Open Dialog" }
                DialogPortal {
                    DialogBackdrop { id: "lifo-dialog-overlay" }
                    DialogPopup {
                        id: "lifo-dialog-content",
                        class: Some(format!("tick-{tick_val}")),
                        DialogTitle { "Nested LIFO Dialog" }
                        button {
                            id: "bump-inside-dialog",
                            onclick: move |_| parent_tick += 1,
                            "Re-render Parent ({tick_val})"
                        }
                        PopoverRoot {
                            id: "lifo-popover",
                            open: popover_open(),
                            on_open_change: move |v| popover_open.set(v),
                            PopoverTrigger { id: "lifo-popover-trigger", "Open Popover" }
                            PopoverPortal {
                                PopoverPositioner { PopoverPopup {
                                    id: "lifo-popover-content",
                                    button {
                                        id: "lifo-popover-btn",
                                        onclick: move |_| parent_tick += 1,
                                        "Popover Action ({tick_val})"
                                    }
                                } }
                            }
                        }
                    }
                }
            }
        }
    }
}

#[test]
fn fm_ovl_1_and_fm_ovl_2_dialog_popover_ime_escape_lifo_stability_and_frame0_pointer_events() {
    use keyboard_types::{Code, Key, NamedKey};

    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut harness = mount_native_scenario(NestedDialogPopoverLifoScenario);

    // 1. Open Dialog -> frame-0 render immediately carries pointer-events: auto (`radix#4105`)
    click_and_pump(&mut harness, "#lifo-dialog-trigger");
    {
        let base = harness.base();
        let node_style_css = |node: &blitz_dom::Node| -> String {
            if let Some(block) = node
                .element_data()
                .and_then(|el| el.style_attribute.as_ref())
            {
                let mut css = String::new();
                let _ = block.read_with(&node.guard().read()).to_css(&mut css);
                css
            } else {
                node.attr("style".into()).unwrap_or_default().to_string()
            }
        };
        let content_style = node_style_css(
            base.get_node(harness.node("#lifo-dialog-content"))
                .unwrap(),
        );
        let overlay_style = node_style_css(
            base.get_node(harness.node("#lifo-dialog-overlay"))
                .unwrap(),
        );
        assert!(
            content_style.contains("pointer-events: auto"),
            "DialogPopup must emit pointer-events: auto on frame 0, got: {content_style}"
        );
        assert!(
            overlay_style.contains("pointer-events: auto"),
            "DialogBackdrop must emit pointer-events: auto on frame 0, got: {overlay_style}"
        );
    }

    // 2. Open nested Popover inside Dialog
    click_and_pump(&mut harness, "#lifo-popover-trigger");
    advance_frame_and_pump(&mut harness, 0.02);
    assert!(harness.query("#lifo-popover-content").is_some());

    // 3. Re-render parent Dialog with non-open prop change (triggered from inside Popover so
    //    outside-pointer dismiss is not fired) -> must NOT reorder LIFO stack
    click_and_pump(&mut harness, "#lifo-popover-btn");
    advance_frame_and_pump(&mut harness, 0.02);
    assert!(harness.query("#lifo-dialog-content").is_some());
    assert!(harness.query("#lifo-popover-content").is_some());

    // 4. FM-OVL-1: IME Escape (is_composing=true) & Process key must NOT dismiss Popover or Dialog
    dispatch_ime_key_and_pump(
        &mut harness,
        Key::Named(NamedKey::Escape),
        Code::Escape,
        true,
    );
    dispatch_ime_key_and_pump(
        &mut harness,
        Key::Named(NamedKey::Process),
        Code::Escape,
        false,
    );
    assert!(
        harness.query("#lifo-popover-content").is_some(),
        "IME Escape/Process must not dismiss nested Popover"
    );
    assert!(
        harness.query("#lifo-dialog-content").is_some(),
        "IME Escape/Process must not dismiss parent Dialog"
    );

    // 5. Normal Escape closes ONLY inner Popover; parent Dialog stays open
    send_key_and_pump(&mut harness, Key::Named(NamedKey::Escape), Code::Escape);
    advance_frame_and_pump(&mut harness, 0.02);
    assert!(
        harness.query("#lifo-popover-content").is_none(),
        "First Escape must close nested Popover"
    );
    assert!(
        harness.query("#lifo-dialog-content").is_some(),
        "Parent Dialog must remain open after nested Popover closes"
    );

    // 6. IME Escape on Dialog itself still must not dismiss
    dispatch_ime_key_and_pump(
        &mut harness,
        Key::Named(NamedKey::Escape),
        Code::Escape,
        true,
    );
    assert!(
        harness.query("#lifo-dialog-content").is_some(),
        "IME Escape must not dismiss Dialog"
    );

    // 7. Second normal Escape closes parent Dialog
    send_key_and_pump(&mut harness, Key::Named(NamedKey::Escape), Code::Escape);
    advance_frame_and_pump(&mut harness, 0.05);
    assert!(
        harness.query("#lifo-dialog-content").is_none(),
        "Second Escape must close parent Dialog"
    );
}

#[component]
fn ModalDialogWithNestedTeleportedPopoverScenario() -> Element {
    let mut dialog_open = use_signal(|| false);
    let mut popover_open = use_signal(|| false);

    rsx! {
        div {
            id: "nested-reshield-host",
            style: "display: contents;",
            div { id: "nested-reshield-external", "Outside background" }
            DialogRoot {
                id: "nested-reshield-dialog",
                open: dialog_open(),
                on_open_change: move |v| dialog_open.set(v),
                DialogTrigger { id: "nested-reshield-dialog-trigger", "Open Dialog" }
                DialogPortal {
                    DialogBackdrop { id: "nested-reshield-dialog-overlay" }
                    DialogPopup {
                        id: "nested-reshield-dialog-content",
                        DialogTitle { "Outer Modal Dialog" }
                        PopoverRoot {
                            id: "nested-reshield-popover",
                            modal: true,
                            open: popover_open(),
                            on_open_change: move |v| popover_open.set(v),
                            PopoverTrigger { id: "nested-reshield-popover-trigger", "Open Popover" }
                            PopoverPortal {
                                PopoverPositioner { PopoverPopup {
                                    id: "nested-reshield-popover-content",
                                    PopoverClose { id: "nested-reshield-popover-close", "Close Popover" }
                                } }
                            }
                        }
                        DialogClose { id: "nested-reshield-dialog-close", "Close Dialog" }
                    }
                }
            }
        }
    }
}

fn has_ancestor_or_self_attr(
    base: &blitz_dom::BaseDocument,
    mut node_id: blitz_dom::NodeId,
    name: &str,
) -> bool {
    loop {
        let Some(node) = base.get_node(node_id) else {
            return false;
        };
        if node.attr(name.into()).is_some() {
            return true;
        }
        let Some(parent) = node.parent else {
            return false;
        };
        node_id = parent;
    }
}

#[test]
fn test_native_modal_dialog_with_nested_teleported_popover_reshields_without_leaks() {
    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut harness = mount_native_scenario(ModalDialogWithNestedTeleportedPopoverScenario);

    let host_id = harness.node("#nested-reshield-host");
    let ext_id = harness.node("#nested-reshield-external");

    // 1. Open outer modal Dialog -> top-level wrapper is shielded (shielding external sibling).
    click_and_pump(&mut harness, "#nested-reshield-dialog-trigger");
    advance_frame_and_pump(&mut harness, 0.02);
    {
        let base = harness.base();
        let host = base.get_node(host_id).unwrap();
        assert_eq!(host.attr("aria-hidden".into()), Some("true"));
        assert!(host.attr("inert".into()).is_some());
        assert!(has_ancestor_or_self_attr(&base, ext_id, "inert"));
    }

    // 2. Open nested modal Popover whose PopoverPortal teleports to <body> ->
    //    PortalTeleportReshieldContext brackets teleport; popover content remains
    //    unshielded while top-level wrapper / external sibling stays shielded.
    click_and_pump(&mut harness, "#nested-reshield-popover-trigger");
    advance_frame_and_pump(&mut harness, 0.02);
    {
        let pop_cid = harness.node("#nested-reshield-popover-content");
        let base = harness.base();
        let host = base.get_node(host_id).unwrap();
        assert_eq!(host.attr("aria-hidden".into()), Some("true"));
        assert!(host.attr("inert".into()).is_some());
        assert!(has_ancestor_or_self_attr(&base, ext_id, "inert"));

        let pop = base.get_node(pop_cid).unwrap();
        assert_eq!(pop.attr("aria-hidden".into()), None);
        assert_eq!(pop.attr("inert".into()), None);
    }

    // 3. Close nested Popover -> outer Dialog shield still protects top-level wrapper / sibling.
    click_and_pump(&mut harness, "#nested-reshield-popover-close");
    advance_frame_and_pump(&mut harness, 0.25);
    {
        let base = harness.base();
        let host = base.get_node(host_id).unwrap();
        assert_eq!(host.attr("aria-hidden".into()), Some("true"));
        assert!(host.attr("inert".into()).is_some());
        assert!(has_ancestor_or_self_attr(&base, ext_id, "inert"));
    }

    // 4. Close outer Dialog -> top-level wrapper & external sibling are completely restored.
    click_and_pump(&mut harness, "#nested-reshield-dialog-close");
    advance_frame_and_pump(&mut harness, 0.25);
    {
        let base = harness.base();
        let host = base.get_node(host_id).unwrap();
        assert_eq!(host.attr("aria-hidden".into()), None);
        assert_eq!(host.attr("inert".into()), None);
        assert!(!has_ancestor_or_self_attr(&base, ext_id, "inert"));
    }
}

#[component]
fn DeepNestedTeleportAndInlinePortalScenario() -> Element {
    let mut teleport_open = use_signal(|| false);
    let mut inline_open = use_signal(|| false);

    rsx! {
        div {
            id: "p4-app-shell",
            div { id: "p4-top-sidebar", "Sidebar" }
            div {
                id: "p4-deep-container",
                div { id: "p4-deep-sibling", "Deep sibling" }
                DialogRoot {
                    id: "p4-teleport-dlg",
                    open: teleport_open(),
                    on_open_change: move |v| teleport_open.set(v),
                    DialogTrigger {
                        id: "p4-teleport-trigger",
                        style: "width: 100px; height: 28px;",
                        "Open Teleported"
                    }
                    DialogPortal {
                        DialogBackdrop { id: "p4-teleport-overlay" }
                        DialogPopup {
                            id: "p4-teleport-content",
                            DialogTitle { "Teleported Dialog" }
                            DialogClose { id: "p4-teleport-close", "Close" }
                        }
                    }
                }
                DialogRoot {
                    id: "p4-inline-dlg",
                    open: inline_open(),
                    on_open_change: move |v| inline_open.set(v),
                    DialogTrigger {
                        id: "p4-inline-trigger",
                        style: "width: 100px; height: 28px;",
                        "Open Inline"
                    }
                    DialogPortal {
                        disabled: true,
                        DialogBackdrop { id: "p4-inline-overlay" }
                        DialogPopup {
                            id: "p4-inline-content",
                            DialogTitle { "Inline Dialog" }
                            DialogClose { id: "p4-inline-close", "Close" }
                        }
                    }
                }
            }
        }
    }
}

#[test]
fn p4_dec_06_dialog_defers_shield_until_after_portal_teleport_and_keeps_inline_shield() {
    use monoxus::foundation::overlay::{PortalOp, start_portal_op_recording, stop_portal_op_recording, take_portal_ops};

    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut harness = mount_native_scenario(DeepNestedTeleportAndInlinePortalScenario);

    let app_shell_id = harness.node("#p4-app-shell");
    let sidebar_id = harness.node("#p4-top-sidebar");
    let deep_sibling_id = harness.node("#p4-deep-sibling");

    // 1. Opening a teleported DialogPortal defers initial shielding until after
    //    `use_portal_teleport` runs (`PortalOp::Teleport`), acquires scroll/pointer locks,
    //    shields top-level `#p4-app-shell` (ancestor-inclusively shielding external siblings),
    //    and keeps dialog content/overlay unshielded.
    start_portal_op_recording();
    click_and_pump(&mut harness, "#p4-teleport-trigger");
    advance_frame_and_pump(&mut harness, 0.02);
    let teleport_ops = take_portal_ops();
    stop_portal_op_recording();
    assert!(
        teleport_ops
            .iter()
            .any(|op| matches!(op, PortalOp::Teleport { .. })),
        "Teleported DialogPortal must emit PortalOp::Teleport before reshielding, got: {teleport_ops:?}"
    );
    assert!(oxidase::dom::is_scroll_locked());
    assert!(oxidase::dom::is_body_pointer_events_locked());
    {
        let content_id = harness.node("#p4-teleport-content");
        let overlay_id = harness.node("#p4-teleport-overlay");
        let base = harness.base();

        let app_shell = base.get_node(app_shell_id).unwrap();
        assert_eq!(app_shell.attr("aria-hidden".into()), Some("true"));
        assert!(app_shell.attr("inert".into()).is_some());
        assert!(has_ancestor_or_self_attr(&base, sidebar_id, "inert"));
        assert!(has_ancestor_or_self_attr(&base, deep_sibling_id, "inert"));

        let content = base.get_node(content_id).unwrap();
        assert_eq!(content.attr("aria-hidden".into()), None);
        assert_eq!(content.attr("inert".into()), None);

        let overlay = base.get_node(overlay_id).unwrap();
        assert_eq!(overlay.attr("aria-hidden".into()), Some("true"));
        assert_eq!(overlay.attr("inert".into()), None);
    }

    click_and_pump(&mut harness, "#p4-teleport-close");
    advance_frame_and_pump(&mut harness, 0.25);
    {
        let base = harness.base();
        let app_shell = base.get_node(app_shell_id).unwrap();
        assert_eq!(app_shell.attr("aria-hidden".into()), None);
        assert_eq!(app_shell.attr("inert".into()), None);
        assert!(!has_ancestor_or_self_attr(&base, sidebar_id, "inert"));
        assert!(!has_ancestor_or_self_attr(&base, deep_sibling_id, "inert"));
    }

    // 2. Inline (non-teleported) DialogPortal { disabled: true } emits no teleport op
    //    and shields immediately inside `use_modal_layer`.
    start_portal_op_recording();
    click_and_pump(&mut harness, "#p4-inline-trigger");
    advance_frame_and_pump(&mut harness, 0.02);
    let inline_ops = take_portal_ops();
    stop_portal_op_recording();
    assert!(
        !inline_ops
            .iter()
            .any(|op| matches!(op, PortalOp::Teleport { .. })),
        "Disabled/inline DialogPortal must not emit PortalOp::Teleport, got: {inline_ops:?}"
    );
    {
        let base = harness.base();
        let deep_sibling = base.get_node(deep_sibling_id).unwrap();
        assert_eq!(deep_sibling.attr("aria-hidden".into()), Some("true"));
        assert!(deep_sibling.attr("inert".into()).is_some());

        let sidebar = base.get_node(sidebar_id).unwrap();
        assert_eq!(sidebar.attr("aria-hidden".into()), Some("true"));
        assert!(sidebar.attr("inert".into()).is_some());
    }

    click_and_pump(&mut harness, "#p4-inline-close");
    advance_frame_and_pump(&mut harness, 0.25);
    {
        let base = harness.base();
        let deep_sibling = base.get_node(deep_sibling_id).unwrap();
        assert_eq!(deep_sibling.attr("aria-hidden".into()), None);
        assert_eq!(deep_sibling.attr("inert".into()), None);

        let sidebar = base.get_node(sidebar_id).unwrap();
        assert_eq!(sidebar.attr("aria-hidden".into()), None);
        assert_eq!(sidebar.attr("inert".into()), None);
    }
}


#[component]
fn NativeAnnouncerShieldExclusionApp() -> Element {
    rsx! {
        div {
            id: "shield-test-root",
            div {
                id: "{foundation::announce::LIVE_ANNOUNCER_ID}",
                role: "status",
                "aria-live": "polite",
            }
            div {
                id: "ordinary-outside-sibling",
                "Outside"
            }
            dialog::DialogRoot {
                id: "modal-shield-dlg",
                default_open: true,
                dialog::DialogPopup {
                    id: "modal-shield-dlg-content",
                    "Modal Dialog"
                }
            }
        }
    }
}

#[test]
fn native_live_announcer_id_is_excluded_from_modal_shield_external_dom() {
    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    clear_active_overlay_stack();

    let harness = mount_native_scenario(NativeAnnouncerShieldExclusionApp);
    let base = harness.base();
    let announcer = base
        .get_node(harness.node(&format!("#{}", foundation::announce::LIVE_ANNOUNCER_ID)))
        .expect("announcer node");
    assert_ne!(
        announcer.attr("aria-hidden".into()),
        Some("true"),
        "LIVE_ANNOUNCER_ID must be excluded from modal aria-hidden shielding"
    );
    assert_eq!(
        announcer.attr("inert".into()),
        None,
        "LIVE_ANNOUNCER_ID must be excluded from modal inert shielding"
    );
}
