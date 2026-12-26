use super::dialog::{
    DIALOG_BACKDROP_PART, DIALOG_CLOSE_PART, DIALOG_DESCRIPTION_PART, DIALOG_POPUP_PART,
    DIALOG_PORTAL_PART, DIALOG_TITLE_PART, DIALOG_TRIGGER_PART, DIALOG_VIEWPORT_PART,
};
use super::{ComponentDoc, KeyboardDoc, PartDoc, PropDoc};

pub(super) const ALERT_DIALOG_DOC: ComponentDoc = ComponentDoc {
    slug: "alert-dialog",
    title: "Alert Dialog",
    description: "Modal confirmation dialog that interrupts the user for a required decision with Backdrop/Viewport/Popup/Close anatomy and outside-pointer dismissal disabled by default.",
    keywords: "alert dialog alertdialog confirmation modal destructive cancel action close backdrop viewport popup focus trap",
    anatomy: "use monoxus::AlertDialog;\n\nrsx! {\n    AlertDialog {\n        AlertDialog::Trigger {}\n        AlertDialog::Portal {\n            AlertDialog::Backdrop {}\n            AlertDialog::Viewport {\n                AlertDialog::Popup {\n                    AlertDialog::Title {}\n                    AlertDialog::Description {}\n                    AlertDialog::Close {}\n                }\n            }\n        }\n    }\n}",
    source_path: "crates/monoxus-dom-overlays-core/src/alert_dialog.rs",
    parts: &[
        PartDoc {
            name: "AlertDialogRoot",
            description: "Non-DOM fragment provider managing modal alert dialog open state, alertdialog role semantics, and shared DialogContext for descendant parts.",
            props: &[
                PropDoc { name: "open", type_simple: "bool", type_full: "Option<bool>", default: None, required: false, description: "Controlled open state value." },
                PropDoc { name: "default_open", type_simple: "bool", type_full: "bool", default: Some("false"), required: false, description: "Initial open state when uncontrolled." },
                PropDoc { name: "on_open_change", type_simple: "EventHandler<bool>", type_full: "Option<EventHandler<bool>>", default: None, required: false, description: "Callback invoked when open state changes." },
                PropDoc { name: "on_open_change_details", type_simple: "EventHandler<ChangeEvent<bool>>", type_full: "Option<EventHandler<ChangeEvent<bool>>>", default: None, required: false, description: "Callback invoked with full ChangeEvent details (reason, source, cancelation) when open state changes." },
                PropDoc { name: "on_open_change_complete", type_simple: "EventHandler<bool>", type_full: "Option<EventHandler<bool>>", default: None, required: false, description: "Callback invoked after open/close presence transitions complete." },
                PropDoc { name: "trigger_id", type_simple: "String", type_full: "Option<String>", default: None, required: false, description: "Controlled active trigger ID for detached multi-trigger handles." },
                PropDoc { name: "default_trigger_id", type_simple: "String", type_full: "Option<String>", default: None, required: false, description: "Initial active trigger ID when uncontrolled and paired with a detached handle." },
                PropDoc { name: "handle", type_simple: "AlertDialog::HandleProp", type_full: "monoxus::AlertDialog::HandleProp", default: None, required: false, description: "Optional detached overlay handle connecting external triggers or imperative open/close control." },
            ],
            data_attrs: &[],
            css_vars: &[],
        },
        DIALOG_TRIGGER_PART,
        DIALOG_PORTAL_PART,
        DIALOG_BACKDROP_PART,
        DIALOG_VIEWPORT_PART,
        DIALOG_POPUP_PART,
        DIALOG_TITLE_PART,
        DIALOG_DESCRIPTION_PART,
        DIALOG_CLOSE_PART,
    ],
    keyboard: &[
        KeyboardDoc { key: "Tab / Shift + Tab", description: "Cycles focus within AlertDialog::Popup while the alert dialog is open." },
        KeyboardDoc { key: "Escape", description: "Closes the alert dialog and restores focus to AlertDialog::Trigger unless overridden via AlertDialog::Popup." },
    ],
};
