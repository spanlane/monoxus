#![allow(unused_imports)]

use crate::common::native_fixture::*;
use crate::playground_fixtures::{playground_dialog, playground_popover};
use dioxus::prelude::*;
use keyboard_types::{Code, Key, NamedKey};

/// Test 1: Popover floating and dismissal lifecycle
///
/// Verifies initial closed state, opening via trigger click, relative floating
/// placement below anchor, and multiple dismissal paths (close button, Escape key, and outside click).
#[test]
fn test_native_popover_floating_and_dismiss() {
    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut harness = mount_native_scenario(playground_popover::PopoverPlayground);

    // Initial state: trigger exists, content not mounted
    assert_rect_non_empty(&harness, "#popover-trigger");
    assert!(
        harness.query("#popover-content").is_none(),
        "Popover content should not be mounted initially"
    );

    // -------------------------------------------------------------------------
    // Phase 1: Open and verify relative floating placement
    // -------------------------------------------------------------------------
    click_and_pump(&mut harness, "#popover-trigger");

    assert!(
        harness.query("#popover-content").is_some(),
        "Popover content should be mounted after click"
    );
    assert_rect_non_empty(&harness, "#popover-content");

    // Geometric proof: Popover content is positioned relative to anchor
    assert_relative_below(&harness, "#popover-anchor", "#popover-content", 30.0);
    assert_relative_aligned(&harness, "#popover-anchor", "#popover-content", 30.0);

    // Dismissal path 1: Click close button
    click_and_pump(&mut harness, "#popover-close");
    advance_frame_and_pump(&mut harness, 0.35);

    assert!(
        harness.query("#popover-content").is_none(),
        "Popover content should be unmounted after close click"
    );

    // -------------------------------------------------------------------------
    // Phase 2: Open and verify Escape key dismissal
    // -------------------------------------------------------------------------
    click_and_pump(&mut harness, "#popover-trigger");
    assert!(
        harness.query("#popover-content").is_some(),
        "Popover content should be mounted after second click"
    );

    focus_node(&mut harness, "#popover-content");
    assert_native_focus_id(&harness, "#popover-content");
    send_key_and_pump(&mut harness, Key::Named(NamedKey::Escape), Code::Escape);
    advance_frame_and_pump(&mut harness, 0.35);

    assert!(
        harness.query("#popover-content").is_none(),
        "Popover content should be unmounted after Escape key"
    );

    // -------------------------------------------------------------------------
    // Phase 3: Open and verify outside click dismissal
    // -------------------------------------------------------------------------
    click_and_pump(&mut harness, "#popover-trigger");
    assert!(
        harness.query("#popover-content").is_some(),
        "Popover content should be mounted after third click"
    );

    // Click outside popover content and anchor/trigger (at page coordinates 5.0, 5.0)
    click_at_and_pump(&mut harness, 5.0, 5.0);
    advance_frame_and_pump(&mut harness, 0.35);

    assert!(
        harness.query("#popover-content").is_none(),
        "Popover content should be unmounted after outside click"
    );
}

/// Test 2: Tooltip trigger and arrow mounting
///
/// Verifies trigger mounting, pointer hover/focus interaction, provider delay,
/// arrow mounting, relative vertical/horizontal alignment, and unmount on pointer leave.

#[test]
fn test_native_popover_keyboard_activation_and_descendant_input() {
    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut harness = mount_native_scenario(playground_popover::PopoverPlayground);

    assert_rect_non_empty(&harness, "#popover-trigger");
    assert!(harness.query("#popover-content").is_none());

    // 1. Space key on focused trigger opens popover
    focus_node(&mut harness, "#popover-trigger");
    send_key_and_pump(&mut harness, Key::Character(" ".into()), Code::Space);

    assert!(
        harness.query("#popover-content").is_some(),
        "Popover content must mount after Space on trigger"
    );

    // 2. Typing Space in focused descendant input does NOT close popover
    focus_node(&mut harness, "#popover-nested-input");
    send_key_and_pump(&mut harness, Key::Character(" ".into()), Code::Space);
    assert!(
        harness.query("#popover-content").is_some(),
        "Popover must remain open when typing Space into descendant input"
    );

    // 3. Enter on PopoverClose closes popover and restores trigger focus
    focus_node(&mut harness, "#popover-close");
    send_key_and_pump(&mut harness, Key::Named(NamedKey::Enter), Code::Enter);
    advance_frame_and_pump(&mut harness, 0.35);

    assert!(
        harness.query("#popover-content").is_none(),
        "Popover content must unmount after Enter on PopoverClose"
    );
    assert!(harness.focused().is_some());
}

/// Test 7: Dialog & AlertDialog Keyboard Activation, Descendant Input, and Action/Cancel

#[test]
fn test_native_popover_and_dialog_focus_visible_modality_and_pointer_dismiss_restoration() {
    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());

    // -------------------------------------------------------------------------
    // Part 1: PopoverPlayground (explicit Target open/close focus policies)
    // -------------------------------------------------------------------------
    let mut pop_harness = mount_native_scenario(playground_popover::PopoverPlayground);
    let restore_id = "#10:playground|7:popover|13:restore-focus";

    // a) Keyboard open (Space) + Keyboard Escape close -> Restore focus target HAS :focus-visible
    focus_node(&mut pop_harness, "#popover-trigger");
    send_key_and_pump(&mut pop_harness, Key::Character(" ".into()), Code::Space);
    advance_frame_and_pump(&mut pop_harness, 0.05);
    assert!(pop_harness.query("#popover-content").is_some());

    send_key_and_pump(&mut pop_harness, Key::Named(NamedKey::Escape), Code::Escape);
    advance_frame_and_pump(&mut pop_harness, 0.35);
    assert!(pop_harness.query("#popover-content").is_none());
    assert_native_focus_visible(&pop_harness, restore_id, true);

    // b) Keyboard open (Space), then unfocusable outside pointer click (5.0, 5.0)
    //    -> Restore focus target gets :focus=true and :focus-visible=false (no spurious ring)
    focus_node(&mut pop_harness, "#popover-trigger");
    send_key_and_pump(&mut pop_harness, Key::Character(" ".into()), Code::Space);
    advance_frame_and_pump(&mut pop_harness, 0.05);
    assert!(pop_harness.query("#popover-content").is_some());

    click_at_and_pump(&mut pop_harness, 5.0, 5.0);
    advance_frame_and_pump(&mut pop_harness, 0.35);
    assert!(pop_harness.query("#popover-content").is_none());
    assert_native_focus_visible(&pop_harness, restore_id, false);

    // -------------------------------------------------------------------------
    // Part 2: Non-modal Popover with default Trigger close policy does not steal outside click focus
    // -------------------------------------------------------------------------
    #[component]
    fn NonModalPopoverOutsideFocusScenario() -> Element {
        use monoxus_dom_overlays_core::popover::{PopoverClose, PopoverPopup, PopoverPositioner, PopoverPortal, PopoverRoot, PopoverTrigger};
        rsx! {
            div {
                style: "width: 600px; height: 400px; padding: 24px;",
                PopoverRoot {
                    id: "nm-pop",
                    PopoverTrigger { id: "nm-pop-trigger", "Open Popover" }
                    PopoverPortal {
                        PopoverPositioner { PopoverPopup {
                            id: "nm-pop-content",
                            PopoverClose { id: "nm-pop-close", "Close" }
                        } }
                    }
                }
                button {
                    id: "outside-action-btn",
                    style: "margin-top: 200px;",
                    "Outside Action"
                }
            }
        }
    }

    let mut nm_harness = mount_native_scenario(NonModalPopoverOutsideFocusScenario);
    focus_node(&mut nm_harness, "#nm-pop-trigger");
    send_key_and_pump(&mut nm_harness, Key::Named(NamedKey::Enter), Code::Enter);
    advance_frame_and_pump(&mut nm_harness, 0.05);
    assert!(nm_harness.query("#nm-pop-content").is_some());

    // Mouse-clicking #outside-action-btn dismisses non-modal popover WITHOUT stealing focus back to #nm-pop-trigger
    click_and_pump(&mut nm_harness, "#outside-action-btn");
    advance_frame_and_pump(&mut nm_harness, 0.1);
    assert_native_focus_visible(&nm_harness, "#outside-action-btn", false);

    // -------------------------------------------------------------------------
    // Part 3: Dialog keyboard open -> backdrop pointer click restores #dialog-trigger with :focus-visible=false
    // -------------------------------------------------------------------------
    let mut dlg_harness = mount_native_scenario(playground_dialog::DialogPlayground);
    focus_node(&mut dlg_harness, "#dialog-trigger");
    send_key_and_pump(&mut dlg_harness, Key::Named(NamedKey::Enter), Code::Enter);
    advance_frame_and_pump(&mut dlg_harness, 0.05);
    assert!(dlg_harness.query("#dialog-content").is_some());

    // Escape key close -> #dialog-trigger HAS :focus-visible=true
    send_key_and_pump(&mut dlg_harness, Key::Named(NamedKey::Escape), Code::Escape);
    advance_frame_and_pump(&mut dlg_harness, 0.25);
    assert!(dlg_harness.query("#dialog-content").is_none());
    assert_native_focus_visible(&dlg_harness, "#dialog-trigger", true);

    // Re-open via keyboard (Enter), then click unfocusable #dialog-overlay backdrop
    send_key_and_pump(&mut dlg_harness, Key::Named(NamedKey::Enter), Code::Enter);
    advance_frame_and_pump(&mut dlg_harness, 0.05);
    assert!(dlg_harness.query("#dialog-content").is_some());

    let overlay_rect = dlg_harness.layout_rect("#dialog-overlay");
    click_at_and_pump(&mut dlg_harness, overlay_rect.x + 5.0, overlay_rect.y + 5.0);
    advance_frame_and_pump(&mut dlg_harness, 0.25);
    assert!(dlg_harness.query("#dialog-content").is_none());
    assert_native_focus_visible(&dlg_harness, "#dialog-trigger", false);
}

/// Test 10: Tooltip :focus-visible modality gating and passive grace corridor without pointer capture

#[test]
fn test_native_non_modal_popover_outside_click_preserves_external_focus() {
    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());

    #[component]
    fn NonModalPopoverOutsideTargetScenario() -> Element {
        use monoxus_dom_overlays_core::popover::{PopoverClose, PopoverPopup, PopoverPositioner, PopoverPortal, PopoverRoot, PopoverTrigger};

        rsx! {
            div {
                style: "width: 600px; height: 400px; padding: 24px;",
                PopoverRoot {
                    id: "nm-outside-pop",
                    modal: false,
                    PopoverTrigger {
                        id: "nm-outside-pop-trigger",
                        style: "width: 120px; height: 36px;",
                        "Open"
                    }
                    PopoverPortal {
                        PopoverPositioner { PopoverPopup {
                            id: "nm-outside-pop-content",
                            style: "width: 160px; height: 80px;",
                            PopoverClose {
                                id: "nm-outside-pop-close",
                                style: "width: 80px; height: 32px;",
                                "Close"
                            }
                        } }
                    }
                }
                button {
                    r#type: "button",
                    "data-outside-focus-target": "true",
                    style: "margin-top: 180px; width: 140px; height: 36px;",
                    "External Target"
                }
            }
        }
    }

    let mut harness = mount_native_scenario(NonModalPopoverOutsideTargetScenario);
    let outside_btn_node = harness.node("[data-outside-focus-target='true']");

    focus_node(&mut harness, "#nm-outside-pop-trigger");
    send_key_and_pump(&mut harness, Key::Named(NamedKey::Enter), Code::Enter);
    advance_frame_and_pump(&mut harness, 0.05);
    assert!(harness.query("#nm-outside-pop-content").is_some());

    click_and_pump(&mut harness, "[data-outside-focus-target='true']");
    advance_frame_and_pump(&mut harness, 0.15);
    assert!(harness.query("#nm-outside-pop-content").is_none());
    assert_eq!(
        harness.base().active_focus_node_id(),
        Some(outside_btn_node),
        "Non-modal Popover outside click must keep focus on the clicked external button"
    );
}
