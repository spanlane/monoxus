use monoxus::foundation::{
        overlay::{PortalHost, PresenceState},
        shared::ScopeHandle,
    };
use monoxus_dom_overlays_core::dialog::Dialog;

#[test]
fn dialog_family_reuses_portal_presence_focus_and_dismiss_foundations() {
    let mut dialog = Dialog::new(ScopeHandle::root("dialog").child("overlay"), true)
        .with_portal_host(PortalHost::named("layers"));
    let content_id = dialog.relationships().content_id().to_owned();
    let trigger_id = dialog.relationships().trigger_id().to_owned();
    let branch_id = format!("{content_id}-branch");
    let outside_id = String::from("outside");
    let stack = vec![String::from("background"), content_id.clone()];

    let lifecycle = dialog.lifecycle_mut();
    lifecycle.capture_restore_target(Some(trigger_id.clone()));
    lifecycle.set_autofocus_target(Some(branch_id.clone()));

    assert_eq!(lifecycle.portal_host(), &PortalHost::named("layers"));
    assert_eq!(lifecycle.presence().state(), PresenceState::Mounted);
    assert!(lifecycle.register_branch(branch_id.clone()));
    assert_eq!(lifecycle.focus_scope().root(), &content_id);
    assert_eq!(lifecycle.dismiss_layer().id(), &content_id);
    assert_eq!(
        lifecycle.focus_scope_mut().activate(),
        Some(branch_id.clone())
    );
    assert!(lifecycle.focus_scope_mut().focus(branch_id.clone()));
    assert_eq!(lifecycle.focus_scope_mut().deactivate(), Some(trigger_id));

    assert_eq!(
        lifecycle.presence_mut().sync(false),
        PresenceState::Suspended
    );
    assert!(lifecycle.presence().is_mounted());
    assert!(lifecycle.presence_mut().complete_unmount());

    assert_eq!(lifecycle.focus_guards_mut().retain(), 1);
    assert!(lifecycle.focus_guards().is_installed());
    assert!(lifecycle.dismiss_layer().blocks_outside_interaction());
    assert!(lifecycle.dismiss_layer().should_dismiss_escape(&stack));
    assert!(
        lifecycle
            .dismiss_layer()
            .should_dismiss_outside_pointer(Some(&outside_id), &stack)
    );
    assert!(
        !lifecycle
            .dismiss_layer()
            .should_dismiss_outside_focus(Some(&branch_id), &stack)
    );
}


#[cfg(feature = "native")]
mod native_lifecycle_tests {
    use crate::common::native_fixture::*;
    use crate::playground_fixtures::{playground_alert_dialog, playground_dialog};
    use keyboard_types::{Code, Key, NamedKey};

    #[test]
    fn test_native_dialog_and_alert_dialog_lifecycle() {
        let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());

        // -------------------------------------------------------------------------
        // 1. Dialog Playground Lifecycle
        // -------------------------------------------------------------------------
        let mut dialog_harness = mount_native_scenario(playground_dialog::DialogPlayground);

        // Initial state: trigger exists, content not mounted
        assert_rect_non_empty(&dialog_harness, "#dialog-trigger");
        assert!(
            dialog_harness.query("#dialog-content").is_none(),
            "Dialog content should not be mounted initially"
        );

        // Phase 1: Open dialog and verify Escape key dismiss + focus restore
        click_and_pump(&mut dialog_harness, "#dialog-trigger");

        assert!(
            dialog_harness.query("#dialog-overlay").is_some(),
            "Dialog overlay should mount when open"
        );
        assert_rect_non_empty(&dialog_harness, "#dialog-overlay");
        assert!(
            dialog_harness.query("#dialog-content").is_some(),
            "Dialog content should mount when open"
        );
        assert_rect_non_empty(&dialog_harness, "#dialog-content");

        // Escape key dismissal
        send_key_and_pump(
            &mut dialog_harness,
            Key::Named(NamedKey::Escape),
            Code::Escape,
        );
        advance_frame_and_pump(&mut dialog_harness, 0.25);

        assert!(
            dialog_harness.query("#dialog-content").is_none(),
            "Dialog content should be unmounted after Escape key"
        );
        assert_native_focus_id(&dialog_harness, "#dialog-trigger");

        // Phase 2: Open dialog and verify backdrop click dismiss + focus restore
        click_and_pump(&mut dialog_harness, "#dialog-trigger");
        assert!(
            dialog_harness.query("#dialog-content").is_some(),
            "Dialog content should be mounted after second click"
        );

        // Click backdrop (at (5.0, 5.0) on overlay outside centered content)
        let overlay_rect = dialog_harness.layout_rect("#dialog-overlay");
        click_at_and_pump(
            &mut dialog_harness,
            overlay_rect.x + 5.0,
            overlay_rect.y + 5.0,
        );
        advance_frame_and_pump(&mut dialog_harness, 0.25);

        assert!(
            dialog_harness.query("#dialog-content").is_none(),
            "Dialog content should be unmounted after clicking backdrop overlay"
        );
        assert_native_focus_id(&dialog_harness, "#dialog-trigger");

        // Phase 3: Open dialog and verify close button dismiss + focus restore
        click_and_pump(&mut dialog_harness, "#dialog-trigger");
        assert!(
            dialog_harness.query("#dialog-content").is_some(),
            "Dialog content should be mounted after third click"
        );

        click_and_pump(&mut dialog_harness, "#dialog-close");
        advance_frame_and_pump(&mut dialog_harness, 0.25);

        assert!(
            dialog_harness.query("#dialog-content").is_none(),
            "Dialog content should be unmounted after clicking close"
        );
        assert_native_focus_id(&dialog_harness, "#dialog-trigger");

        // -------------------------------------------------------------------------
        // 2. AlertDialog Playground Lifecycle
        // -------------------------------------------------------------------------
        let mut alert_harness = mount_native_scenario(playground_alert_dialog::AlertDialogPlayground);

        // Initial state: trigger exists, content not mounted
        assert_rect_non_empty(&alert_harness, "#alert-dialog-trigger");
        assert!(
            alert_harness.query("#alert-dialog-content").is_none(),
            "Alert dialog content should not be mounted initially"
        );

        // Interaction 1: Click trigger to open alert dialog
        click_and_pump(&mut alert_harness, "#alert-dialog-trigger");

        assert!(
            alert_harness.query("#alert-dialog-content").is_some(),
            "Alert dialog content should mount when open"
        );
        assert_rect_non_empty(&alert_harness, "#alert-dialog-content");

        // Verify modal backdrop: clicking overlay does NOT dismiss AlertDialog
        let overlay_rect = alert_harness.layout_rect("#alert-dialog-overlay");
        click_at_and_pump(
            &mut alert_harness,
            overlay_rect.x + 5.0,
            overlay_rect.y + 5.0,
        );
        advance_frame_and_pump(&mut alert_harness, 0.1);

        assert!(
            alert_harness.query("#alert-dialog-content").is_some(),
            "Alert dialog content must remain mounted when clicking backdrop"
        );

        // Interaction 2: Click cancel button to dismiss alert dialog
        click_and_pump(&mut alert_harness, "#alert-dialog-cancel");
        advance_frame_and_pump(&mut alert_harness, 0.25);

        assert!(
            alert_harness.query("#alert-dialog-content").is_none(),
            "Alert dialog content should be unmounted after cancel click"
        );
        assert_native_focus_id(&alert_harness, "#alert-dialog-trigger");
    }

    /// Test 5: Double-correction invariant guard test (AC-4)
    ///
    /// Verifies that:
    /// 1) `compute_coords_from_placement` produces identical results regardless of `floating.x` / `floating.y` input.
    /// 2) `NativeFloatingPlatform::get_element_rects` produces `floating.x == 0.0` and `floating.y == 0.0` for `Strategy::Fixed`.

    #[test]
    fn test_native_dialog_and_alert_dialog_keyboard_activation() {
        let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());

        // -------------------------------------------------------------------------
        // Part 1: Dialog with Descendant Input
        // -------------------------------------------------------------------------
        let mut dialog_harness = mount_native_scenario(playground_dialog::DialogPlayground);

        assert_rect_non_empty(&dialog_harness, "#dialog-trigger");
        assert!(dialog_harness.query("#dialog-content").is_none());

        // Enter on trigger opens dialog
        focus_node(&mut dialog_harness, "#dialog-trigger");
        send_key_and_pump(
            &mut dialog_harness,
            Key::Named(NamedKey::Enter),
            Code::Enter,
        );

        assert!(
            dialog_harness.query("#dialog-content").is_some(),
            "Dialog content must mount after Enter on DialogTrigger"
        );

        // Typing Space in descendant input does NOT close dialog
        focus_node(&mut dialog_harness, "#name");
        send_key_and_pump(&mut dialog_harness, Key::Character(" ".into()), Code::Space);
        assert!(
            dialog_harness.query("#dialog-content").is_some(),
            "Dialog must remain open when typing Space into descendant input"
        );

        // Space on DialogClose closes dialog and restores trigger focus
        focus_node(&mut dialog_harness, "#dialog-close");
        send_key_and_pump(&mut dialog_harness, Key::Character(" ".into()), Code::Space);
        advance_frame_and_pump(&mut dialog_harness, 0.25);

        assert!(
            dialog_harness.query("#dialog-content").is_none(),
            "Dialog content must unmount after Space on DialogClose"
        );
        assert_native_focus_id(&dialog_harness, "#dialog-trigger");

        // -------------------------------------------------------------------------
        // Part 2: AlertDialog Cancel and Action Keyboard Activation
        // -------------------------------------------------------------------------
        let mut alert_harness = mount_native_scenario(playground_alert_dialog::AlertDialogPlayground);

        // Space on AlertDialogTrigger opens modal
        focus_node(&mut alert_harness, "#alert-dialog-trigger");
        send_key_and_pump(&mut alert_harness, Key::Character(" ".into()), Code::Space);

        assert!(
            alert_harness.query("#alert-dialog-content").is_some(),
            "AlertDialog must open upon Space key on trigger"
        );

        // Enter on Cancel closes alert dialog and restores trigger focus
        focus_node(&mut alert_harness, "#alert-dialog-cancel");
        send_key_and_pump(&mut alert_harness, Key::Named(NamedKey::Enter), Code::Enter);
        advance_frame_and_pump(&mut alert_harness, 0.25);

        assert!(
            alert_harness.query("#alert-dialog-content").is_none(),
            "AlertDialog must close upon Enter on Cancel"
        );
        assert_native_focus_id(&alert_harness, "#alert-dialog-trigger");

        // Re-open with Enter
        send_key_and_pump(&mut alert_harness, Key::Named(NamedKey::Enter), Code::Enter);
        assert!(alert_harness.query("#alert-dialog-content").is_some());

        // Space on Action/Confirm closes alert dialog and restores trigger focus
        focus_node(&mut alert_harness, "#alert-dialog-confirm");
        send_key_and_pump(&mut alert_harness, Key::Character(" ".into()), Code::Space);
        advance_frame_and_pump(&mut alert_harness, 0.25);

        assert!(
            alert_harness.query("#alert-dialog-content").is_none(),
            "AlertDialog must close upon Space on Action"
        );
        assert_native_focus_id(&alert_harness, "#alert-dialog-trigger");
    }
}
