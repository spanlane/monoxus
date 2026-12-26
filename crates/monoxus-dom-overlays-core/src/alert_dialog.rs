use dioxus::prelude::*;
use monoxus_dom_foundation::foundation::{
    overlay::AlertDialogHandleProp,
    shared::ScopeHandle,
    state::{ControllableConfig, sync_signal, use_controllable_signal_config},
};
use ui_sdk::{agent::AgentHints, kernel::ChangeEvent};

use crate::dialog::{
    DialogNestedState, DialogRuntime,
    components::{use_dialog_agent_surface, use_dialog_handle_attachment, use_dialog_nesting},
    use_dialog_runtime,
};

pub use ui_sdk::alert_dialog::*;

pub type AlertDialogRuntime = monoxus_core::alert_dialog::AlertDialogRuntime<DialogRuntime>;

pub fn use_alert_dialog_runtime(alert: AlertDialog) -> AlertDialogRuntime {
    let dialog_runtime = use_dialog_runtime(alert.dialog().clone());
    monoxus_core::alert_dialog::AlertDialogRuntime::from_dialog_runtime(alert, dialog_runtime)
}

pub use crate::dialog::{
    CloseAutoFocusEvent, DialogBackdrop, DialogBackdropProps, DialogClose, DialogCloseProps,
    DialogDescription, DialogDescriptionProps, DialogPopup, DialogPopupProps, DialogPortal,
    DialogPortalProps, DialogTitle, DialogTitleProps, DialogTrigger, DialogTriggerProps,
    DialogViewport, DialogViewportProps, EscapeKeyDownEvent, FocusOutsideEvent,
    InteractOutsideEvent, OpenAutoFocusEvent, PointerDownOutsideEvent, PreventableEvent,
    use_dialog_payload,
};
pub type AlertDialogPreventableEvent = PreventableEvent<()>;

#[derive(Clone, PartialEq, Props)]
pub struct AlertDialogRootProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default)]
    pub open: Option<bool>,
    #[props(default = false)]
    pub default_open: bool,
    #[props(default)]
    pub on_open_change: Option<EventHandler<bool>>,
    #[props(default)]
    pub on_open_change_details: Option<EventHandler<ChangeEvent<bool>>>,
    #[props(default)]
    pub on_open_change_complete: Option<EventHandler<bool>>,
    /// Controlled active trigger ID for detached multi-trigger handles.
    #[props(default, into)]
    pub trigger_id: Option<String>,
    /// Initial active trigger ID for detached multi-trigger handles.
    #[props(default, into)]
    pub default_trigger_id: Option<String>,
    #[props(default, into)]
    pub handle: AlertDialogHandleProp,
    #[props(default)]
    pub agent: Option<AgentHints>,
    pub children: Element,
}

#[component]
pub fn AlertDialogRoot(props: AlertDialogRootProps) -> Element {
    let AlertDialogRootProps {
        id,
        open,
        default_open,
        on_open_change,
        on_open_change_details,
        on_open_change_complete,
        trigger_id: controlled_trigger_id,
        default_trigger_id,
        handle,
        agent,
        children,
    } = props;
    let open_ctl = use_controllable_signal_config(
        ControllableConfig::new(open, default_open)
            .with_explicit_default(default_open)
            .with_on_change(on_open_change)
            .with_on_change_details(on_open_change_details)
            .with_component("AlertDialog")
            .with_prop("open"),
    );
    let open_signal = open_ctl.signal();
    let is_open = open_signal();
    let (is_nested, nested_open_count) = use_dialog_nesting(is_open);

    let scope_id =
        monoxus_dom_foundation::foundation::shared::use_stable_id(id.clone().map(std::borrow::Cow::Owned));
    let scope = ScopeHandle::root("alert-dialog").child(scope_id);

    let mut alert = AlertDialog::new(scope, is_open);
    let mut nested_state = DialogNestedState::new(is_nested);
    nested_state.nested_open_dialog_count = nested_open_count;
    alert.dialog_mut().set_nested_state(nested_state);

    let any_handle = handle.as_any().cloned();
    if let Some(ref h) = any_handle {
        for tid in h.registered_trigger_ids() {
            alert
                .dialog_mut()
                .lifecycle_mut()
                .dismiss_layer_mut()
                .register_branch(tid);
        }
    }

    let root_id = alert.relationships().root_id().to_owned();
    let alert_runtime = use_alert_dialog_runtime(alert);
    alert_runtime
        .dialog_runtime()
        .set_on_open_change(on_open_change);
    alert_runtime
        .dialog_runtime()
        .set_on_open_change_complete(on_open_change_complete);
    let mut runtime_sig = use_signal(|| alert_runtime.dialog_runtime().clone());
    if runtime_sig.peek().dialog() != alert_runtime.dialog_runtime().dialog() {
        runtime_sig.set(alert_runtime.dialog_runtime().clone());
    }

    use_dialog_handle_attachment(
        any_handle.clone(),
        root_id,
        is_open,
        controlled_trigger_id,
        default_trigger_id,
        open_signal,
        open_ctl,
        alert_runtime.dialog_runtime(),
    );

    use_dialog_agent_surface(
        "alert-dialog",
        id.unwrap_or_else(|| String::from("alert-dialog")),
        agent.as_ref(),
        open_signal,
        open_ctl,
    );

    let trigger_id = use_signal(|| None);
    let title_id = use_signal(|| None);
    let description_id = use_signal(|| None);
    let mut handle_sig = use_signal(|| any_handle.clone());
    sync_signal(&mut handle_sig, any_handle);

    use_context_provider(|| crate::dialog::DialogContext {
        runtime: runtime_sig,
        open: open_signal,
        open_ctl,
        on_open_change,
        is_alert_dialog: true,
        trigger_id,
        title_id,
        description_id,
        handle: handle_sig,
    });

    rsx! {
        {children}
    }
}

pub use self::{
    AlertDialogRoot as Root, AlertDialogRootProps as RootProps, DialogBackdrop as Backdrop,
    DialogBackdropProps as BackdropProps, DialogClose as Close, DialogCloseProps as CloseProps,
    DialogDescription as Description, DialogDescriptionProps as DescriptionProps,
    DialogPopup as Popup, DialogPopupProps as PopupProps, DialogPortal as Portal,
    DialogPortalProps as PortalProps, DialogTitle as Title, DialogTitleProps as TitleProps,
    DialogTrigger as Trigger, DialogTriggerProps as TriggerProps, DialogViewport as Viewport,
    DialogViewportProps as ViewportProps, use_dialog_payload as use_payload,
};
