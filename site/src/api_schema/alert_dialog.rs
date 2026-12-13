use super::dialog::{
    DIALOG_CONTENT_PART, DIALOG_DESCRIPTION_PART, DIALOG_OVERLAY_PART, DIALOG_PORTAL_PART,
    DIALOG_TITLE_PART, DIALOG_TRIGGER_PART,
};
use super::{ComponentDoc, DataAttrDoc, KeyboardDoc, PartDoc, PropDoc};

pub(super) const ALERT_DIALOG_DOC: ComponentDoc = ComponentDoc {
    slug: "alert-dialog",
    title: "Alert Dialog",
    description: "Modal confirmation dialog that interrupts the user for a required decision, sharing DialogTrigger, DialogPortal, DialogOverlay, DialogContent, DialogTitle, and DialogDescription while defaulting initial focus to AlertDialogCancel.",
    keywords: "alert dialog alertdialog confirmation modal destructive cancel action focus trap",
    anatomy: "use monoxus::AlertDialog;\n\nrsx! {\n    AlertDialog::Root {\n        AlertDialog::Trigger { \"Delete\" }\n        AlertDialog::Portal {\n            AlertDialog::Overlay {}\n            AlertDialog::Content {\n                AlertDialog::Title { \"Confirm deletion\" }\n                AlertDialog::Description { \"This action cannot be undone.\" }\n                AlertDialog::Cancel { \"Cancel\" }\n                AlertDialog::Action { \"Continue\" }\n            }\n        }\n    }\n}",
    source_path: "crates/monoxus-dom-overlays-core/src/alert_dialog.rs",
    aria_url: "https://www.w3.org/WAI/ARIA/apg/patterns/alertdialog/",
    aria_label: "WAI-ARIA Alert and Message Dialogs Pattern",
    parts: &[
        PartDoc {
            name: "AlertDialogRoot",
            description: "Non-DOM fragment provider managing modal alert dialog open state, alertdialog role semantics, and shared DialogContext for descendant parts (DialogTrigger, DialogPortal, DialogOverlay, DialogContent, DialogTitle, DialogDescription, AlertDialogAction, AlertDialogCancel).",
            props: &[
                PropDoc { name: "open", type_simple: "bool", type_full: "Option<bool>", default: None, required: false, description: "Controlled open state value." },
                PropDoc { name: "default_open", type_simple: "bool", type_full: "bool", default: Some("false"), required: false, description: "Initial open state when uncontrolled." },
                PropDoc { name: "on_open_change", type_simple: "EventHandler<bool>", type_full: "Option<EventHandler<bool>>", default: None, required: false, description: "Callback invoked when open state changes." },
                PropDoc { name: "on_open_change_details", type_simple: "EventHandler<ChangeEvent<bool>>", type_full: "Option<EventHandler<ChangeEvent<bool>>>", default: None, required: false, description: "Callback invoked with full ChangeEvent details (reason, source, cancelation) when open state changes." },
                PropDoc { name: "on_open_change_complete", type_simple: "EventHandler<bool>", type_full: "Option<EventHandler<bool>>", default: None, required: false, description: "Callback invoked after open/close presence transitions complete." },
                PropDoc { name: "handle", type_simple: "AlertDialogHandleProp", type_full: "monoxus::foundation::overlay::AlertDialogHandleProp", default: None, required: false, description: "Optional detached overlay handle connecting external triggers or imperative open/close control." },
            ],
            data_attrs: &[],
            css_vars: &[],
        },
        DIALOG_TRIGGER_PART,
        DIALOG_PORTAL_PART,
        DIALOG_OVERLAY_PART,
        DIALOG_CONTENT_PART,
        DIALOG_TITLE_PART,
        DIALOG_DESCRIPTION_PART,
        PartDoc {
            name: "AlertDialogAction",
            description: "Confirmation button that runs its click handler and closes the alert dialog unless default action is prevented.",
            props: &[
                PropDoc { name: "on_click", type_simple: "EventHandler<MouseEvent>", type_full: "Option<EventHandler<MouseEvent>>", default: None, required: false, description: "Click handler chained before closing; call prevent_default() to keep the dialog open." },
            ],
            data_attrs: &[
                DataAttrDoc { name: "data-state", values: "\"open\" | \"closed\"", description: "Current alert dialog open state." },
            ],
            css_vars: &[],
        },
        PartDoc {
            name: "AlertDialogCancel",
            description: "Safe-default cancel button that registers itself as the initial open focus target inside AlertDialogRoot and closes the dialog on click.",
            props: &[
                PropDoc { name: "on_click", type_simple: "EventHandler<MouseEvent>", type_full: "Option<EventHandler<MouseEvent>>", default: None, required: false, description: "Click handler chained before closing; call prevent_default() to veto close." },
            ],
            data_attrs: &[
                DataAttrDoc { name: "data-state", values: "\"open\" | \"closed\"", description: "Current alert dialog open state." },
            ],
            css_vars: &[],
        },
    ],
    keyboard: &[
        KeyboardDoc { key: "Tab / Shift+Tab", description: "Cycles focus within DialogContent while the alert dialog is open." },
        KeyboardDoc { key: "Escape", description: "Closes the alert dialog and restores focus to DialogTrigger unless overridden via DialogContent." },
    ],
};
