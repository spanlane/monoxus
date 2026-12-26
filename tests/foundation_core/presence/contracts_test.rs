use monoxus::foundation::overlay::{Presence, PresenceController, PresenceState};
use monoxus::foundation::shared::ScopeHandle;
use monoxus_dom_overlays::tooltip::{Tooltip, TooltipRuntime};
use monoxus_dom_overlays_core::{
    alert_dialog::{AlertDialog, AlertDialogRuntime},
    dialog::{Dialog, DialogRuntime},
    popover::{Popover, PopoverRuntime},
};
use monoxus_dom_select::select::{Select, SelectRuntime};

#[test]
fn shared_presence_controller_exposes_close_cycle_handoff() {
    let mut controller = PresenceController::new(true).with_retained_mount(true);

    assert!(controller.should_render());
    assert_eq!(controller.state(), PresenceState::Mounted);

    let close = controller.sync(false);
    let first_cycle = close.started_close_cycle().unwrap();
    assert_eq!(close.state(), PresenceState::Suspended);
    assert!(close.should_render());
    assert_eq!(controller.active_close_cycle(), Some(first_cycle));

    let reopen = controller.sync(true);
    assert_eq!(reopen.invalidated_close_cycle(), Some(first_cycle));
    assert_eq!(controller.state(), PresenceState::Mounted);
    assert!(controller.should_render());

    let second_cycle = controller.sync(false).started_close_cycle().unwrap();
    assert_ne!(first_cycle, second_cycle);
    assert!(!controller.complete_close_cycle(first_cycle));
    assert_eq!(controller.state(), PresenceState::Suspended);
    assert!(controller.complete_close_cycle(second_cycle));
    assert_eq!(controller.state(), PresenceState::Unmounted);
    assert!(!controller.should_render());
}

#[test]
fn existing_presence_api_stays_compatible() {
    let mut presence = Presence::new(true).with_retained_mount(true);

    assert_eq!(presence.sync(false), PresenceState::Suspended);
    assert!(presence.complete_unmount());
    assert_eq!(presence.state(), PresenceState::Unmounted);
}

#[test]
fn phase_3_7_step_4_overlay_runtime_render_gate_handoff_is_public() {
    let _ = DialogRuntime::should_render_portal;
    let _ = DialogRuntime::should_render_overlay;
    let _ = DialogRuntime::should_render_content;
    let _ = AlertDialogRuntime::should_render_portal;
    let _ = AlertDialogRuntime::should_render_overlay;
    let _ = AlertDialogRuntime::should_render_content;
    let _ = PopoverRuntime::should_render_portal;
    let _ = PopoverRuntime::should_render_content;
    let _ = TooltipRuntime::should_render_portal;
    let _ = TooltipRuntime::should_render_content;
    let _ = SelectRuntime::should_render_portal;
    let _ = SelectRuntime::should_render_content;
}

#[test]
fn phase_3_7_step_4_overlay_models_still_publish_retained_mount_contract() {
    let dialog = Dialog::new(ScopeHandle::root("dialog").child("root"), true);
    let alert = AlertDialog::new(ScopeHandle::root("alert").child("root"), true);
    let popover = Popover::new(ScopeHandle::root("popover").child("root"), true);
    let tooltip = Tooltip::new(ScopeHandle::root("tooltip").child("root"), true);
    let select = Select::new(ScopeHandle::root("select").child("root")).with_open(true);

    for state in [
        dialog.lifecycle().presence().state(),
        alert.lifecycle().presence().state(),
        popover.lifecycle().presence().state(),
        tooltip.lifecycle().presence().state(),
        select.presence().state(),
    ] {
        assert_eq!(state, PresenceState::Mounted);
    }

    assert!(dialog.lifecycle().presence().retain_mount());
    assert!(alert.lifecycle().presence().retain_mount());
    assert!(popover.lifecycle().presence().retain_mount());
    assert!(tooltip.lifecycle().presence().retain_mount());
    assert!(select.presence().retain_mount());
}
