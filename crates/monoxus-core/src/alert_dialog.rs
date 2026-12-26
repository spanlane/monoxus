//! Host-neutral [`AlertDialogRuntime`] facade over [`crate::dialog::DialogRuntime`].

use std::borrow::Borrow;

use dioxus::prelude::*;
use ui_sdk::{
    alert_dialog::{AlertDialog, AlertDialogActionAttributes, AlertDialogCancelAttributes},
    dialog::{
        Dialog, DialogCloseAttributes, DialogContentAttributes, DialogDescriptionAttributes,
        DialogLifecycle, DialogOverlayAttributes, DialogPortalAttributes, DialogRelationships,
        DialogRootAttributes, DialogTitleAttributes, DialogTriggerAttributes,
        DialogViewportAttributes,
    },
};

use crate::{
    dialog::{DialogHostAdapter, DialogMountedHandle, DialogRuntime, use_dialog_runtime_with_host},
    foundation::state::DataState,
    host::HostHandle,
};

/// Host-neutral alert dialog runtime delegating presence, focus, and dismiss orchestration
/// to `R` (defaults to [`DialogRuntime`], or a thin host wrapper implementing
/// `Deref<Target = DialogRuntime>`).
#[derive(Clone)]
pub struct AlertDialogRuntime<R = DialogRuntime> {
    alert: AlertDialog,
    dialog_runtime: R,
}

/// Initializes a host-neutral [`AlertDialogRuntime`] over `host` and `adapter`.
pub fn use_alert_dialog_runtime_with_host(
    alert: AlertDialog,
    host: HostHandle,
    adapter: &'static dyn DialogHostAdapter,
) -> AlertDialogRuntime<DialogRuntime> {
    let dialog_runtime = use_dialog_runtime_with_host(alert.dialog().clone(), host, adapter);
    AlertDialogRuntime {
        alert,
        dialog_runtime,
    }
}

impl<R> AlertDialogRuntime<R> {
    /// Wraps an already-constructed host dialog runtime with its [`AlertDialog`] definition.
    pub const fn from_dialog_runtime(alert: AlertDialog, dialog_runtime: R) -> Self {
        Self {
            alert,
            dialog_runtime,
        }
    }

    pub fn alert(&self) -> &AlertDialog {
        &self.alert
    }

    pub fn dialog(&self) -> &Dialog {
        self.alert.dialog()
    }

    pub fn dialog_runtime(&self) -> &R {
        &self.dialog_runtime
    }

    pub const fn is_open(&self) -> bool {
        self.alert.is_open()
    }

    pub fn data_state(&self) -> DataState {
        self.alert.data_state()
    }

    pub fn relationships(&self) -> &DialogRelationships {
        self.alert.relationships()
    }

    pub fn lifecycle(&self) -> &DialogLifecycle {
        self.alert.lifecycle()
    }

    pub fn action_id(&self) -> &str {
        self.alert.action_id()
    }

    pub fn cancel_id(&self) -> &str {
        self.alert.cancel_id()
    }

    pub fn root(&self) -> DialogRootAttributes {
        self.alert.root()
    }

    pub fn portal(&self) -> DialogPortalAttributes {
        self.alert.portal()
    }

    pub fn overlay(&self) -> DialogOverlayAttributes {
        self.alert.overlay()
    }

    pub fn viewport(&self) -> DialogViewportAttributes {
        self.alert.viewport()
    }

    pub fn content(&self) -> DialogContentAttributes {
        self.alert.content()
    }

    pub fn title(&self) -> DialogTitleAttributes {
        self.alert.title()
    }

    pub fn description(&self) -> DialogDescriptionAttributes {
        self.alert.description()
    }

    pub fn close(&self) -> DialogCloseAttributes {
        self.alert.close()
    }

    pub fn action(&self) -> AlertDialogActionAttributes {
        self.alert.action()
    }

    pub fn cancel(&self) -> AlertDialogCancelAttributes {
        self.alert.cancel()
    }
}

impl<R> AlertDialogRuntime<R>
where
    R: Borrow<DialogRuntime> + Clone + 'static,
{
    pub fn trigger(&self) -> DialogTriggerAttributes {
        self.dialog_runtime.borrow().trigger()
    }

    pub fn should_render_portal(&self) -> bool {
        self.dialog_runtime.borrow().should_render_portal()
    }

    pub fn should_render_overlay(&self) -> bool {
        self.dialog_runtime.borrow().should_render_overlay()
    }

    pub fn should_render_content(&self) -> bool {
        self.dialog_runtime.borrow().should_render_content()
    }

    pub fn trigger_handle(&self) -> Option<DialogMountedHandle> {
        self.dialog_runtime.borrow().trigger_handle()
    }

    pub fn content_handle(&self) -> Option<DialogMountedHandle> {
        self.dialog_runtime.borrow().content_handle()
    }

    pub fn mounted_focus_target(&self, id: &str) -> Option<DialogMountedHandle> {
        self.dialog_runtime.borrow().mounted_focus_target(id)
    }

    pub fn capture_trigger(&self, mounted: DialogMountedHandle) {
        self.dialog_runtime.borrow().capture_trigger(mounted);
    }

    pub fn capture_content(&self, mounted: DialogMountedHandle) {
        self.dialog_runtime.borrow().capture_content(mounted);
    }

    pub fn capture_close(&self, mounted: DialogMountedHandle) {
        self.dialog_runtime.borrow().capture_close(mounted);
    }

    pub fn capture_action(&self, mounted: DialogMountedHandle) {
        self.dialog_runtime
            .borrow()
            .capture_focus_target(self.action_id().to_owned(), mounted);
    }

    pub fn capture_cancel(&self, mounted: DialogMountedHandle) {
        self.dialog_runtime
            .borrow()
            .capture_focus_target(self.cancel_id().to_owned(), mounted);
    }

    pub fn mount_trigger(&self) -> impl FnMut(MountedEvent) + 'static {
        self.dialog_runtime.borrow().mount_trigger()
    }

    pub fn mount_content(&self) -> impl FnMut(MountedEvent) + 'static {
        self.dialog_runtime.borrow().mount_content()
    }

    pub fn mount_close(&self) -> impl FnMut(MountedEvent) + 'static {
        self.dialog_runtime.borrow().mount_close()
    }

    pub fn mount_action(&self) -> impl FnMut(MountedEvent) + 'static {
        let runtime = self.clone();
        move |event| runtime.capture_action(event.data())
    }

    pub fn mount_cancel(&self) -> impl FnMut(MountedEvent) + 'static {
        let runtime = self.clone();
        move |event| runtime.capture_cancel(event.data())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{dialog::NOOP_DIALOG_HOST, host::NOOP_HOST};
    use dioxus::core::NoOpMutations;
    use ui_sdk::foundation::shared::ScopeHandle;

    #[test]
    fn alert_dialog_runtime_delegates_to_core_dialog_runtime() {
        let mut vdom = VirtualDom::new(|| {
            let scope = ScopeHandle::root("alert-dialog").child("core-test");
            let alert = AlertDialog::new(scope, true);
            let rt = use_alert_dialog_runtime_with_host(alert, NOOP_HOST, &NOOP_DIALOG_HOST);
            assert!(rt.is_open());
            assert!(rt.should_render_portal());
            assert!(rt.should_render_overlay());
            assert!(rt.should_render_content());
            assert_eq!(rt.action_id(), rt.action().id());
            assert_eq!(rt.cancel_id(), rt.cancel().id());
            rsx! {}
        });
        vdom.rebuild(&mut NoOpMutations);
    }
}
